//! Incremental transaction export from a stable framed journal.

use crate::commit_codec::{CommitRecord, decode_commit};
use crate::read_record_frame::read_record_frame;
use std::io::{self, Read};
use std::num::{NonZeroU32, NonZeroUsize};

/// A page of commits and the journal endpoint verified during scanning.
#[derive(Debug, Eq, PartialEq)]
pub struct CommitPage {
    /// Page entries immediately after the requested cursor.
    pub commits: Vec<CommitRecord>,
    /// Highest contiguous transaction revision.
    pub endpoint: u64,
}

/// Validates the entire journal and retains a bounded page after the cursor.
///
/// The reader must start at the beginning of a stable journal. Memory for
/// retained commits is bounded by the page size and frame size.
///
/// # Errors
///
/// Reports malformed records, revision gaps, I/O failures and future cursors.
pub fn read_commit_page(
    reader: &mut impl Read,
    max_payload: NonZeroU32,
    cursor: u64,
    limit: NonZeroUsize,
) -> io::Result<CommitPage> {
    let mut endpoint = 0_u64;
    let mut commits = Vec::new();
    while let Some(payload) = read_record_frame(reader, max_payload)? {
        let commit = decode_commit(&payload)?;
        if endpoint.checked_add(1) != Some(commit.revision()) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "noncontiguous journal revisions",
            ));
        }
        endpoint = commit.revision();
        if endpoint > cursor && commits.len() < limit.get() {
            commits.push(commit);
        }
    }
    if endpoint < cursor {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "cursor beyond journal",
        ));
    }
    Ok(CommitPage { commits, endpoint })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commit_codec::encode_commit;
    use crate::mutation::Mutation;
    use crate::record_frame::record_frame;

    #[test]
    fn pages_commits_and_rejects_invalid_revisions() {
        let max = NonZeroU32::new(64).expect("positive payload limit");
        let create = |revision| {
            let payload = encode_commit(revision, &[Mutation::Delete { key: vec![] }], max)
                .expect("encode journal commit");
            record_frame(&payload, max).expect("frame encoded commit")
        };
        let mut journal = create(1);
        journal.extend(create(2));
        journal.extend(create(3));
        let limit = NonZeroUsize::MIN;
        let page = read_commit_page(&mut journal.as_slice(), max, 1, limit)
            .expect("page after first commit");
        assert_eq!(page.endpoint, 3);
        assert_eq!(page.commits[0].revision(), 2);
        assert_eq!(
            read_commit_page(&mut journal.as_slice(), max, 3, limit)
                .expect("page at journal endpoint")
                .commits,
            []
        );
        assert!(read_commit_page(&mut journal.as_slice(), max, 4, limit).is_err());
        journal.extend(create(5));
        assert!(read_commit_page(&mut journal.as_slice(), max, 0, limit).is_err());
    }
}
