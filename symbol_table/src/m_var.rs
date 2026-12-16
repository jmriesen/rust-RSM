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
use super::variable_name::Ident;
use serde::{Deserialize, Serialize};

use crate::key::{self, PathBound};
use value::Value;
const UCI_IS_LOCALVAR: u8 = 255;
use std::ffi::c_uchar;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct MVar<Key: key::PathType> {
    pub name: Ident,
    pub volset: c_uchar,
    pub uci: c_uchar,
    pub key: Key,
}

#[cfg_attr(test, mutants::skip)]
impl<Key: key::PathType> std::fmt::Display for MVar<Key> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = Value::from(self.clone());
        write!(f, "{}", String::from_utf8_lossy(value.content()))
    }
}

impl<Key: key::PathType> From<MVar<Key>> for Value {
    fn from(var: MVar<Key>) -> Self {
        assert_eq!(var.uci, UCI_IS_LOCALVAR, "Unimplemented");
        assert_eq!(var.volset, 0, "Unimplemented");

        let mut value = vec![];
        value.extend(var.name.contents());
        let key = var.key.borrow();
        if !key.is_empty() {
            key.push_to_vec(&mut value);
        }
        value
            .as_slice()
            .try_into()
            .expect("The longest variable + longest subscript should still fit in a value")
    }
}

impl<Key: key::PathType> MVar<Key> {
    pub fn new(name: Ident, key: Key) -> Self {
        //TODO All M vars are currently assumed to be local and have a vol set of 0;
        Self {
            name,
            key,
            uci: UCI_IS_LOCALVAR,
            volset: 0,
        }
    }
    pub fn to_nullable(self) -> MVar<PathBound> {
        MVar::<PathBound> {
            name: self.name,
            volset: self.volset,
            uci: self.uci,
            key: self.key.into(),
        }
    }

    pub fn copy_new_key<NewKey: key::PathType>(&self, key: NewKey) -> MVar<NewKey> {
        MVar::<NewKey> {
            name: self.name.clone(),
            volset: self.volset,
            uci: self.uci,
            key,
        }
    }

    #[cfg_attr(test, mutants::skip)]
    pub fn user_class_identification_is_local_var(&self) -> bool {
        self.uci == UCI_IS_LOCALVAR
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use super::test_helpers::var_m_nullable;
    #[test]
    fn no_subscripts() {
        assert_eq!(format!("{}", var_m_nullable("foo", &[])), "foo");
    }

    #[test]
    fn subscripts() {
        assert_eq!(
            format!("{}", var_m_nullable("foo", &["sub1"])),
            "foo(\"sub1\")"
        );
        assert_eq!(
            format!("{}", var_m_nullable("foo", &["sub1", "sub2"])),
            "foo(\"sub1\",\"sub2\")"
        );
        assert_eq!(format!("{}", var_m_nullable("foo", &["3"])), "foo(3)");
    }
}

#[cfg(test)]
pub mod test_helpers {
    use super::*;
    use crate::key::{Path, PathBound, PathType};
    use value::Value;
    #[must_use]
    pub fn var_m_nullable(name: &str, values: &[&str]) -> MVar<PathBound> {
        let values = values
            .iter()
            .map(|x| Value::try_from(*x).unwrap())
            .collect::<Vec<_>>();
        let key = PathBound::new(&values).unwrap();

        MVar::new(Ident::new(name.as_bytes()).unwrap(), key)
    }
    #[must_use]
    pub fn var_m(name: &str, values: &[&str]) -> MVar<Path> {
        let values = values
            .iter()
            .map(|x| Value::try_from(*x).unwrap())
            .collect::<Vec<_>>();
        let key = Path::new(&values).unwrap();

        MVar::new(Ident::new(name.as_bytes()).unwrap(), key)
    }
}

#[cfg(feature = "arbitrary")]
pub mod helpers {

    use super::{Ident, MVar};
    use arbitrary::Arbitrary;

    #[cfg_attr(test, mutants::skip)]
    impl<'a, Key> Arbitrary<'a> for MVar<Key>
    where
        Key: Arbitrary<'a> + crate::key::PathType,
    {
        fn arbitrary(u: &mut arbitrary::Unstructured<'a>) -> arbitrary::Result<Self> {
            Ok(MVar::new(Ident::arbitrary(u)?, Key::arbitrary(u)?))
        }
    }
}
