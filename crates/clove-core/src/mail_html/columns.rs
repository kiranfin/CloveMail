//! How wide the columns of a table are, so that the cells of all rows line up.

use super::Width;

/// Most columns that get a width of their own.
pub const MAX_COLUMNS: usize = 64;

/// What one cell asks of the columns it stands in, in pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wanted {
    /// The first of its columns.
    pub at: usize,
    /// How many it takes.
    pub span: usize,
    /// Its longest word or picture, below which it cannot go.
    pub min: f32,
    /// Its longest line.
    pub want: f32,
    /// The width the mail asks for.
    pub wish: Option<Width>,
}

/// How a column shares the room of its table: it starts at `min`, takes its part of what is
/// left by `grow` and stops at `max`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Column {
    /// Never narrower than this.
    pub min: f32,
    /// Never wider than this.
    pub max: Option<f32>,
    /// Its part of the room that is left.
    pub grow: f32,
}

impl Column {
    /// Several columns as one, as a cell that spans them sees them.
    #[must_use]
    pub fn spanning(columns: &[Self], spacing: f32) -> Self {
        let gaps = spacing * count(columns.len().saturating_sub(1));
        Self {
            min: columns.iter().map(|c| c.min).sum::<f32>() + gaps,
            max: columns
                .iter()
                .map(|c| c.max)
                .sum::<Option<f32>>()
                .map(|max| max + gaps),
            grow: columns.iter().map(|c| c.grow).sum(),
        }
    }

    /// The width it would like to have.
    fn wanted(self) -> f32 {
        self.max
            .unwrap_or_else(|| self.min + (self.grow - 1.) / SHARE)
    }
}

fn count(number: usize) -> f32 {
    f32::from(u16::try_from(number).unwrap_or(u16::MAX))
}

/// How much a pixel that a column lacks counts. A column that lacks none still gets a
/// little, and that little must not take a noticeable part from the others.
const SHARE: f32 = 100.;

/// A column with a width asked for gets it before the others get anything.
const FIRST: f32 = 1000.;

/// The smallest and the wanted width of a table with these columns.
#[must_use]
pub fn total(columns: &[Column], spacing: f32) -> (f32, f32) {
    let gaps = spacing * count(columns.len().saturating_sub(1));
    let min: f32 = columns.iter().map(|c| c.min).sum();
    let want: f32 = columns.iter().map(|c| c.wanted()).sum();
    (min + gaps, want + gaps)
}

/// One side of a span: what the cells ask for, spread evenly over the columns it lacks in.
fn spread(of: &mut [f32], needed: f32, spacing: f32) {
    let gaps = spacing * count(of.len().saturating_sub(1));
    let lacking = needed - of.iter().sum::<f32>() - gaps;
    if lacking > 0. {
        let each = lacking / count(of.len());
        for width in of {
            *width += each;
        }
    }
}

/// The columns of a table of `number` columns with `room` for them. Percentages are taken of
/// that room. `stretched` says that the table has a width of its own, which its columns have
/// to fill.
#[must_use]
pub fn columns(
    cells: &[Wanted],
    number: usize,
    room: f32,
    spacing: f32,
    stretched: bool,
) -> Vec<Column> {
    let number = number.min(MAX_COLUMNS);
    let mut min = vec![0.; number];
    let mut want = vec![0.; number];
    let mut asked: Vec<Option<f32>> = vec![None; number];
    let single = cells.iter().filter(|c| c.span == 1 && c.at < number);
    for cell in single {
        min[cell.at] = f32::max(min[cell.at], cell.min);
        want[cell.at] = f32::max(want[cell.at], cell.want);
        let pixels = cell.wish.map(|wish| match wish {
            Width::Pixels(wide) => f32::from(wide),
            Width::Percent(share) => room * f32::from(share) / 100.,
        });
        asked[cell.at] = asked[cell.at].into_iter().chain(pixels).reduce(f32::max);
    }
    for cell in cells.iter().filter(|c| c.span > 1 && c.at < number) {
        let end = (cell.at + cell.span).min(number);
        spread(&mut min[cell.at..end], cell.min, spacing);
        spread(&mut want[cell.at..end], cell.want.max(cell.min), spacing);
    }
    let mut found: Vec<Column> = (0..number)
        .map(|at| match asked[at] {
            Some(asked) => Column {
                min: min[at],
                max: Some(asked.max(min[at])),
                grow: (asked - min[at]).max(0.) * SHARE * FIRST + 1.,
            },
            None => Column {
                min: min[at],
                max: None,
                grow: (want[at] - min[at]).max(0.) * SHARE + 1.,
            },
        })
        .collect();
    if stretched && found.iter().all(|c| c.max.is_some()) {
        for column in &mut found {
            column.max = None;
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cell(at: usize, span: usize, min: f32, want: f32, wish: Option<Width>) -> Wanted {
        Wanted {
            at,
            span,
            min,
            want,
            wish,
        }
    }

    #[test]
    fn no_column_is_narrower_than_its_longest_word() {
        let cells = [
            cell(0, 1, 30., 30., Some(Width::Pixels(10))),
            cell(1, 1, 80., 400., None),
            cell(0, 1, 50., 60., None),
        ];

        let found = columns(&cells, 2, 600., 0., false);

        assert_eq!((found[0].min, found[0].max), (50., Some(50.)));
        assert_eq!((found[1].min, found[1].max), (80., None));
        assert_eq!(total(&found, 0.), (130., 450.));
    }

    #[test]
    fn columns_that_lack_nothing_take_no_room_from_the_one_that_does() {
        let mut cells = vec![cell(0, 1, 40., 70., None)];
        cells.extend((1..13).map(|at| cell(at, 1, 20., 20., None)));

        let found = columns(&cells, 13, 600., 0., false);

        let (min, want) = total(&found, 0.);
        let first = found[0].grow / found.iter().map(|c| c.grow).sum::<f32>();
        assert!((found[0].min + (want - min) * first - 70.).abs() < 1.);
    }

    #[test]
    fn percentages_are_taken_of_the_room() {
        let half = Some(Width::Percent(50));
        let cells = [cell(0, 1, 20., 20., half), cell(1, 1, 90., 90., half)];

        let found = columns(&cells, 2, 600., 0., false);

        assert_eq!((found[0].max, found[1].max), (Some(300.), Some(300.)));
    }

    #[test]
    fn a_cell_over_two_columns_widens_both_and_lines_up_with_them() {
        let cells = [
            cell(0, 2, 100., 200., None),
            cell(0, 1, 10., 10., None),
            cell(1, 1, 30., 30., None),
        ];

        let found = columns(&cells, 2, 600., 4., false);

        assert_eq!((found[0].min, found[1].min), (38., 58.));
        let both = Column::spanning(&found, 4.);
        assert_eq!(both.min, 100.);
        assert_eq!(total(&found, 4.), (100., 200.));
    }

    #[test]
    fn a_stretched_table_fills_its_width_although_all_columns_ask_for_less() {
        let cells = [cell(0, 1, 10., 10., Some(Width::Pixels(100)))];

        let found = columns(&cells, 1, 600., 0., true);

        assert_eq!(found[0].max, None);
    }
}
