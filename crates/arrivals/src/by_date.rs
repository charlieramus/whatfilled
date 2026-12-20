use whatfilled_ntfs::Listing;

use crate::{
    Arrived, Category, Grown, Period, Sum, arrived_on, categories, describe, files, grown_among,
    large,
};

/// All files of one list, sorted by when they arrived. Making this once and then asking for many
/// periods is much faster than [`arrived`](crate::arrived), and gives the same answers.
#[derive(Debug, Default)]
pub struct ByDate {
    files: Vec<Dated>,
    /// Positions in [`Listing::entries`].
    large: Vec<usize>,
    /// For each of [`Listing::entries`]. One byte each, because working it out needs the name, and
    /// going through all names takes long.
    categories: Vec<Category>,
}

/// A file, and what most questions about it need.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dated {
    /// See [`arrived_on`].
    pub date: u64,
    pub bytes: u64,
    /// Position in [`Listing::entries`].
    pub at: usize,
}

impl ByDate {
    pub fn new(listing: &Listing) -> ByDate {
        let mut dated = Vec::new();
        dated.reserve_exact(files(listing).count());
        dated.extend(files(listing).map(|(at, file)| Dated {
            date: arrived_on(file),
            bytes: file.on_disk,
            at,
        }));
        dated.sort_unstable_by_key(|file| (file.date, file.at));
        ByDate {
            files: dated,
            large: large(listing).collect(),
            categories: listing.entries.iter().map(Category::of).collect(),
        }
    }

    /// All files, in three parts: those that arrived before the period, in it, and after it.
    pub fn split(&self, period: Period) -> [&[Dated]; 3] {
        let until = period.until.min(period.now);
        let start = self.files.partition_point(|file| file.date < period.from);
        let (before, rest) = self.files.split_at(start);
        let (inside, after) = rest.split_at(rest.partition_point(|file| file.date <= until));
        [before, inside, after]
    }

    /// The total of [`Self::arrived`] alone, which takes much less time.
    pub fn total(&self, period: Period) -> Sum {
        let [_, inside, _] = self.split(period);
        add_up(inside)
    }

    /// What kind of files make up [`Self::total`], in the order of [`Category::ALL`]. Together they
    /// are exactly that total.
    pub fn by_category(&self, period: Period) -> [(Category, Sum); 8] {
        let [_, inside, _] = self.split(period);
        categories::add_up(
            inside
                .iter()
                .map(|file| (self.category(file.at), file.bytes)),
        )
    }

    /// What kind of file this is, by its position in [`Listing::entries`].
    pub fn category(&self, at: usize) -> Category {
        let category = self.categories.get(at).copied();
        category.unwrap_or(Category::Other)
    }

    /// The same as [`arrived`](crate::arrived). `listing` must be the one that this was made from.
    pub fn arrived(&self, listing: &Listing, period: Period) -> Arrived {
        let [_, inside, _] = self.split(period);
        let now = self.files.partition_point(|file| file.date <= period.now);
        let in_future = add_up(self.files.get(now..).unwrap_or_default());
        let files = inside.iter().map(|file| file.at).collect();
        describe(listing, files, in_future)
    }

    /// The same as [`may_have_grown`](crate::may_have_grown). `listing` must be the one that this
    /// was made from.
    pub fn may_have_grown(&self, listing: &Listing, period: Period) -> Grown {
        grown_among(listing, self.large.iter().copied(), period)
    }
}

fn add_up(files: &[Dated]) -> Sum {
    let mut sum = Sum::default();
    files.iter().for_each(|file| sum.add(file.bytes));
    sum
}
