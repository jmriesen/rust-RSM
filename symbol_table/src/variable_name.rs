/*
 * Package: Rust Reference Standard M
 *
 * Jacob Riesen <jacobriesen@gmail.com>
 * https://github.com/jmriesen/rust-RSM
 *
 * Based on Reference Standard M by David Wicksell
 * Copyright © 2020-2024 Fourth Watch Software LC
 * https://gitlab.com/Reference-Standard-M/rsm
 *
 * Which was based on MUMPS V1 by Raymond Douglas Newman
 * Copyright © 1999-2018
 * https://gitlab.com/Reference-Standard-M/mumpsv1
 *
 * This program is free software: you can redistribute it and/or modify it
 * under the terms of the GNU Affero General Public License (AGPL) as
 * published by the Free Software Foundation, either version 3 of the
 * License, or (at your option) any later version.
 *
 * This program is distributed in the hope that it will be useful, but
 * WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU Affero
 * General Public License for more details.
 *
 * You should have received a copy of the GNU Affero General Public License
 * along with this program. If not, see https://www.gnu.org/licenses/.
 *
 * SPDX-License-Identifier: AGPL-3.0-or-later
 */

//NOTE I am specificity not using an ArraryString since it could contain non utf-8 data.
pub const MAX_VAR_NAME_SIZE: usize = 32;
use core::fmt;
use std::{hash::Hash, os::raw::c_uchar};

use arrayvec::ArrayVec;
use serde::{Deserialize, Serialize};
use thiserror::Error;
/// The name of a M variable.
///
/// Any variable who's name starts with $ is considered an intrinsic.
/// The maximum length of a variable name is `MAX_VAR_NAME_SIZE`
#[derive(Clone, Hash, PartialEq, Eq, Deserialize, Serialize)]
pub struct Ident(ArrayVec<c_uchar, MAX_VAR_NAME_SIZE>);

/// All the ways in we can fail to build a Identifier.
#[derive(Error, Debug)]
pub enum CreationError {
    #[error("variable names are not allowed to contain null bytes")]
    ContainsNullByte,
    #[error("The max length of a name is {MAX_VAR_NAME_SIZE}")]
    ExceedsMaxLength,
}

impl Ident {
    /// Intrinsics start with a '$' and are built in variables.
    #[must_use]
    pub fn is_intrinsic(&self) -> bool {
        self.contents().first() == Some(&b'$')
    }

    /// Returns the raw representation.
    ///
    /// This should only be used inside of self, or from the ffi crate.
    #[must_use]
    pub fn contents(&self) -> &[u8] {
        &self.0[..]
    }
    /// Creates a new Variable Name.
    ///
    /// This can fail if bytes is to long.
    // NOTE I am not 100% sold on this API.
    // Be prepared for it to change
    pub fn new(bytes: &[u8]) -> Result<Self, CreationError> {
        if bytes.contains(&0) {
            Err(CreationError::ContainsNullByte)
        } else if bytes.len() > MAX_VAR_NAME_SIZE {
            Err(CreationError::ExceedsMaxLength)
        } else {
            let mut array = ArrayVec::new();
            array.extend(bytes.iter().copied());
            Ok(Self(array))
        }
    }
}

impl TryFrom<&str> for Ident {
    type Error = CreationError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::new(value.as_bytes())
    }
}

#[cfg_attr(test, mutants::skip)]
impl fmt::Display for Ident {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", std::str::from_utf8(&self.0[..]).unwrap())
    }
}

#[cfg_attr(test, mutants::skip)]
impl fmt::Debug for Ident {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("VariableName")
            .field("utf8", &std::str::from_utf8(&self.0[..]))
            .field("raw", &self.0)
            .finish()
    }
}

#[cfg(test)]
pub mod test_helpers {
    use crate::Ident;

    #[test]
    fn display() {
        assert_eq!(format!("{}", Ident::new(b"foo").unwrap()), "foo")
    }
}

#[cfg(feature = "arbitrary")]
pub mod helpers {
    use arbitrary::Arbitrary;

    use super::{Ident, MAX_VAR_NAME_SIZE};

    #[cfg_attr(test, mutants::skip)]
    impl<'a> Arbitrary<'a> for Ident {
        fn arbitrary(u: &mut arbitrary::Unstructured<'a>) -> arbitrary::Result<Self> {
            let len = u.int_in_range(1..=MAX_VAR_NAME_SIZE)?;
            let name = Ident(
                u.arbitrary_iter()?
                    //TODO figure out if these constraints are accurate
                    .filter(|x| x.is_ok_and(|x: u8| x.is_ascii()))
                    .filter(|x| x.is_ok_and(|x: u8| x != 0))
                    .take(len)
                    .collect::<Result<_, _>>()?,
            );
            // Intrinsic variables and naked varialbes are special.
            // Fuzzing over them is not yet supported.
            if name.is_intrinsic() || name.0.is_empty() {
                Err(arbitrary::Error::IncorrectFormat)
            } else {
                Ok(name)
            }
        }
    }
}
