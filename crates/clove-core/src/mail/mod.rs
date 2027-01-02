//! Accounts and mails as the app knows them, and the rules about them. What holds an address,
//! a name or a subject does not write it out when it is debug printed, so that none of it can
//! reach the log by accident.

mod account;
mod address;
mod checks;
mod clean;
mod draft;
mod emptying;
mod file_kind;
mod file_name;
mod file_size;
mod folder_edit;
mod folder_name;
mod folder_order;
mod folder_shown;
mod folder_tree;
mod folders;
mod link_target;
mod message;
mod picture_size;
mod preset;
mod send_settings;

pub use account::{
    Account, AccountError, AccountId, AccountSettings, AddressColor, AddressSymbol, Server, SignIn,
    Tls,
};
pub use address::{AddressError, EmailAddress, Mailbox};
pub use checks::Checks;
pub use clean::{clean_name, clean_subject, preview};
pub use draft::{AccountDraft, DraftError};
pub use emptying::{EmptyEvery, EveryUnit};
pub use file_kind::{media_type_of, opens_safely};
pub use file_name::safe_file_name;
pub use file_size::file_size;
pub use folder_edit::{
    FolderNameError, KnownFolder, matching_folders, new_folder_path, renamed_folder_path,
};
pub use folder_name::{decode_folder_name, encode_folder_name};
pub use folder_order::{moved, siblings};
pub use folder_shown::{every_row, shown_folders};
pub use folder_tree::{FolderRow, TreeFolder, folder_rows};
pub(crate) use folders::usual_folder_names;
pub use folders::{ServerFolder, SpecialUse, folder_for, folder_roles, new_folder_name};
pub use link_target::{LinkTarget, host_of};
pub use message::{
    Action, Attachment, Body, Envelope, Flags, FolderId, FolderRole, InlinePicture, Message,
    MessageKey, ReplyHeaders, inbox_order,
};
pub use picture_size::{decoded_pixels, may_be_see_through};
pub use preset::{
    Preset, Provider, microsoft_servers, preset_as, preset_for, provider_of, sending_server,
    sending_server_as,
};
pub use send_settings::{SendSettings, SendWay, parse_aliases};
