//! Group links as [`Group::links`](crate::Group::links) reports them.

use alloc::string::String;

use hdf5_pure_metadata::__private::group::v2::{GroupLink, NamedLinkTarget};

/// A link in a group: its name, what it refers to, and its creation index.
///
/// [`Group::links`](crate::Group::links) returns one for every link in a group.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Link {
    name: String,
    kind: LinkKind,
    creation_order: Option<u64>,
}

impl Link {
    /// Returns the link of an object this session has staged and not yet committed.
    pub(crate) fn staged(name: String) -> Self {
        Self {
            name,
            kind: LinkKind::Hard,
            creation_order: None,
        }
    }

    /// Returns the link name, with U+FFFD in place of bytes that are not UTF-8.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns the kind of the link, with the stored target of a soft or an external link.
    pub fn kind(&self) -> &LinkKind {
        &self.kind
    }

    /// Returns the link's creation index, or [`None`] if the group does not track creation order
    /// or the link is staged.
    pub fn creation_order(&self) -> Option<u64> {
        self.creation_order
    }
}

impl From<GroupLink> for Link {
    fn from(link: GroupLink) -> Self {
        let GroupLink {
            name,
            target,
            creation_order,
        } = link;
        Self {
            name,
            kind: match target {
                NamedLinkTarget::Hard(_) => LinkKind::Hard,
                NamedLinkTarget::Soft(target_path) => LinkKind::Soft { target_path },
                NamedLinkTarget::External {
                    filename,
                    object_path,
                } => LinkKind::External {
                    filename,
                    object_path,
                },
                NamedLinkTarget::UserDefined(kind) => LinkKind::UserDefined { class: kind.get() },
            },
            creation_order,
        }
    }
}

/// The kind of a [`Link`], with the target it stores.
///
/// The targets are reported as stored. Nothing checks that they exist. The kinds are defined in
/// "The Link Message" of the [format specification, version 4.0][spec]. libhdf5 calls the kind
/// `H5L_type_t`.
///
/// [spec]: https://support.hdfgroup.org/documentation/hdf5/latest/_f_m_t4.html#subsubsec_fmt4_dataobject_hdr_msg_link
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LinkKind {
    /// Refers to an object in this file.
    Hard,
    /// Refers to a path in this file.
    Soft {
        /// The stored path, resolved from the group holding the link unless it is absolute.
        target_path: String,
    },
    /// Refers to an object in another file.
    External {
        /// The stored name of the other file, with U+FFFD in place of bytes that are not UTF-8.
        filename: String,
        /// The path of the object in that file, with U+FFFD in place of bytes that are not UTF-8.
        object_path: String,
    },
    /// Refers to whatever the application that registered the link class defines.
    UserDefined {
        /// The link class, from 65 to 255.
        class: u8,
    },
}
