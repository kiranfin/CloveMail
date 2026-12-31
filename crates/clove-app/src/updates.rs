//! The search for a newer version and its download. The window shows what comes of it, and
//! the settings show it too.

use std::{fs, mem::Discriminant, path::PathBuf, sync::Arc, time::Duration};

use clove_core::release::{Release, Version, is_offered};
use clove_sync::{Progress, UpdateError, load_installer};
use gpui_kit::{AppContext as _, AsyncApp, Context, EventEmitter, WeakEntity};

use crate::{services::UpdateServices, strings};

/// The version that is running.
pub(crate) const VERSION: &str = env!("CARGO_PKG_VERSION");
/// How often the progress of a download is drawn.
const DRAW_EVERY: Duration = Duration::from_millis(100);

/// Who wants to know about newer versions, which decides what is said about the answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Asked {
    /// The app at its start. It only speaks up about a version the user has not skipped.
    AtStart,
    /// The settings, which show the answer in place.
    ByHand,
}

/// Why a newer version could not be loaded, as far as the user can tell them apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LoadProblem {
    Unreachable,
    NotVerified,
    NotSaved,
}

impl LoadProblem {
    fn of(error: &UpdateError) -> Self {
        match error {
            UpdateError::Signature | UpdateError::NotListed | UpdateError::Checksum => {
                Self::NotVerified
            }
            UpdateError::File(_) => Self::NotSaved,
            _ => Self::Unreachable,
        }
    }

    /// What the user is told.
    pub(crate) fn text(self) -> strings::Text {
        match self {
            Self::Unreachable => strings::LOAD_UNREACHABLE,
            Self::NotVerified => strings::LOAD_NOT_VERIFIED,
            Self::NotSaved => strings::LOAD_NOT_SAVED,
        }
    }
}

/// How far the updating has come.
pub(crate) enum Step {
    Idle,
    Checking,
    /// A search by hand found nothing newer.
    Current,
    CheckFailed,
    Found(Release),
    Loading(Release, Arc<Progress>),
    LoadFailed(Release, LoadProblem),
    /// The installer is verified and the app closes for it.
    Ready(Release, PathBuf),
}

/// What the window has to do.
pub(crate) enum UpdateEvent {
    /// Keep this version as skipped.
    Skipped(String),
    /// The installer is verified; the app has to close so that it can run.
    Ready(PathBuf),
}

/// The updating of this Clove Mail.
pub(crate) struct Updates {
    services: UpdateServices,
    /// Where installers are loaded to.
    folder: PathBuf,
    step: Step,
    asked: Asked,
    /// The version the user has skipped, as the settings said when last asked.
    skipped: Option<String>,
    /// Whether a dialog should show the step, once nothing else is in the way.
    wanted: bool,
    /// Counts searches and downloads, so that one that was given up no longer reports.
    round: u64,
}

impl EventEmitter<UpdateEvent> for Updates {}

impl Updates {
    pub(crate) fn new(services: UpdateServices, folder: PathBuf, cx: &mut Context<Self>) -> Self {
        Self::clear_leftovers(folder.clone(), cx);
        Self {
            services,
            folder,
            step: Step::Idle,
            asked: Asked::AtStart,
            skipped: None,
            wanted: false,
            round: 0,
        }
    }

    /// Removes the installers of earlier times, such as the one that set up this version.
    fn clear_leftovers(folder: PathBuf, cx: &mut Context<Self>) {
        cx.background_spawn(async move {
            if let Err(error) = fs::remove_dir_all(folder)
                && error.kind() != std::io::ErrorKind::NotFound
            {
                tracing::warn!(%error, "an old download stays");
            }
        })
        .detach();
    }

    pub(crate) fn step(&self) -> &Step {
        &self.step
    }

    /// The kind of the step, to notice that the dialog has turned into another.
    pub(crate) fn step_kind(&self) -> Discriminant<Step> {
        std::mem::discriminant(&self.step)
    }

    /// Whether there is something a dialog should show now.
    pub(crate) fn wants_dialog(&self) -> bool {
        let shows = matches!(
            self.step,
            Step::Found(_) | Step::Loading(..) | Step::LoadFailed(..)
        );
        self.wanted && shows
    }

    /// Whether Setup can replace this Clove Mail.
    pub(crate) fn installed(&self) -> bool {
        self.services.installer.is_installed()
    }

    /// Searches for a newer version. One that is being loaded stays as it is.
    pub(crate) fn check(&mut self, asked: Asked, skipped: Option<String>, cx: &mut Context<Self>) {
        self.skipped = skipped;
        match self.step {
            Step::Loading(..) | Step::Ready(..) => {}
            // The answer is for whoever asked by hand.
            Step::Checking => {
                if asked == Asked::ByHand {
                    self.asked = asked;
                }
            }
            _ => {
                self.asked = asked;
                self.wanted = false;
                self.step = Step::Checking;
                self.search(cx);
            }
        }
        cx.notify();
    }

    fn search(&mut self, cx: &mut Context<Self>) {
        self.round += 1;
        let round = self.round;
        let releases = self.services.releases.clone();
        let asking = cx.background_spawn(async move { releases.latest() });
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let answer = asking.await;
            // The window is closing if this is gone.
            let _ = this.update(cx, |this, cx| {
                if this.round == round {
                    this.answered(answer, cx);
                }
            });
        })
        .detach();
    }

    fn answered(&mut self, answer: Result<Release, UpdateError>, cx: &mut Context<Self>) {
        let by_hand = self.asked == Asked::ByHand;
        self.step = match answer {
            Ok(release) if self.offers(&release, by_hand) => {
                self.wanted = !by_hand;
                Step::Found(release)
            }
            Ok(_) if by_hand => Step::Current,
            Ok(_) => Step::Idle,
            Err(error) => {
                tracing::warn!(%error, "the search for a newer version failed");
                if by_hand {
                    Step::CheckFailed
                } else {
                    Step::Idle
                }
            }
        };
        cx.notify();
    }

    fn offers(&self, release: &Release, by_hand: bool) -> bool {
        let skipped = self.skipped.as_deref();
        Version::parse(VERSION)
            .is_some_and(|current| is_offered(release.version, current, skipped, by_hand))
    }

    /// Brings up the dialog about what was found.
    pub(crate) fn show(&mut self, cx: &mut Context<Self>) {
        self.wanted = true;
        cx.notify();
    }

    /// Puts the dialog away. What was found stays, so that the settings can show it.
    pub(crate) fn dismiss(&mut self, cx: &mut Context<Self>) {
        self.wanted = false;
        if let Step::LoadFailed(release, _) = &self.step {
            self.step = Step::Found(release.clone());
        }
        cx.notify();
    }

    /// Never offers this version again on its own.
    pub(crate) fn skip(&mut self, cx: &mut Context<Self>) {
        if let Step::Found(release) = &self.step {
            cx.emit(UpdateEvent::Skipped(release.version.to_string()));
        }
        self.step = Step::Idle;
        self.wanted = false;
        cx.notify();
    }

    /// Loads and checks the version that was found, or opens its page if this Clove Mail
    /// cannot replace itself.
    pub(crate) fn install(&mut self, cx: &mut Context<Self>) {
        let release = match &self.step {
            Step::Found(release) | Step::LoadFailed(release, _) => release.clone(),
            _ => return,
        };
        if !self.installed() {
            cx.open_url(&release.page());
            return self.dismiss(cx);
        }
        self.round += 1;
        let progress = Arc::<Progress>::default();
        self.step = Step::Loading(release.clone(), progress.clone());
        self.wanted = true;
        self.load(release, progress, cx);
        Self::draw_while_loading(self.round, cx);
        cx.notify();
    }

    fn load(&self, release: Release, progress: Arc<Progress>, cx: &mut Context<Self>) {
        let round = self.round;
        // A folder of its own, so that a download that was given up cannot spoil this one.
        let folder = self.folder.join(format!("{}-{round}", std::process::id()));
        let releases = self.services.releases.clone();
        let key = self.services.key.clone();
        let wanted = release.clone();
        let loading = cx.background_spawn(async move {
            load_installer(releases.as_ref(), &wanted, &folder, &key, &progress)
        });
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let loaded = loading.await;
            // The window is closing if this is gone.
            let _ = this.update(cx, |this, cx| {
                if this.round == round {
                    this.loaded(release, loaded, cx);
                }
            });
        })
        .detach();
    }

    fn loaded(
        &mut self,
        release: Release,
        loaded: Result<PathBuf, UpdateError>,
        cx: &mut Context<Self>,
    ) {
        match loaded {
            Ok(setup) => {
                // Closed first, so that a question of quitting is not behind this dialog.
                self.wanted = false;
                self.step = Step::Ready(release, setup.clone());
                cx.emit(UpdateEvent::Ready(setup));
            }
            Err(error) => {
                tracing::error!(%error, "the newer version was not loaded");
                self.step = Step::LoadFailed(release, LoadProblem::of(&error));
            }
        }
        cx.notify();
    }

    fn draw_while_loading(round: u64, cx: &mut Context<Self>) {
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            loop {
                cx.background_executor().timer(DRAW_EVERY).await;
                let going = this.update(cx, |this, cx| {
                    cx.notify();
                    this.round == round && matches!(this.step, Step::Loading(..))
                });
                if !matches!(going, Ok(true)) {
                    break;
                }
            }
        })
        .detach();
    }

    /// Stops the download. The version stays found.
    pub(crate) fn cancel(&mut self, cx: &mut Context<Self>) {
        if let Step::Loading(release, progress) = &self.step {
            progress.cancel();
            self.step = Step::Found(release.clone());
            self.round += 1;
            self.wanted = false;
            cx.notify();
        }
    }

    /// The user would rather keep the app open than update it now.
    pub(crate) fn drop_ready(&mut self, cx: &mut Context<Self>) {
        if let Step::Ready(release, setup) = &self.step {
            if let Err(error) = fs::remove_file(setup) {
                tracing::warn!(%error, "the download stays");
            }
            self.step = Step::Found(release.clone());
            cx.notify();
        }
    }

    /// Hands the verified installer over, to be started once the app has ended.
    pub(crate) fn hand_over(&self, setup: PathBuf) {
        self.services.start_at_the_end(setup);
    }
}
