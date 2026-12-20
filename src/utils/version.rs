// Copyright 2009 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/version.cc, src/utils/version.h

use crate::lib::span::span;
use crate::src::base::hashing::Hasher;
use crate::src::base::strings::snprintf;
use crate::src::base::vector::{Vector, one_byte_vector};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Version {
    pub _empty: u8,
}

impl Version {
    /// Return the various version components.
    #[inline]
    pub unsafe fn get_major() -> i32 { *VERSION_MAJOR.p() }

    #[inline]
    pub unsafe fn get_minor() -> i32 { *VERSION_MINOR.p() }

    #[inline]
    pub unsafe fn get_build() -> i32 { *VERSION_BUILD.p() }

    #[inline]
    pub unsafe fn get_patch() -> i32 { *VERSION_PATCH.p() }

    #[inline]
    pub unsafe fn get_embedder() -> *const i8 { *VERSION_EMBEDDER.p() }

    #[inline]
    pub unsafe fn is_candidate() -> bool { *VERSION_CANDIDATE.p() }

    #[inline]
    pub unsafe fn get_version() -> *const i8 { *VERSION_STRING.p() }
}

// Define SONAME to have the build system put a specific SONAME into the
// shared library instead the generic SONAME generated from the V8 version
// number. This define is mainly used by the build system script.

pub static VERSION_MAJOR: rt::Global<i32> = rt::Global::new(15);

pub static VERSION_MINOR: rt::Global<i32> = rt::Global::new(9);

pub static VERSION_BUILD: rt::Global<i32> = rt::Global::new(128);

pub static VERSION_PATCH: rt::Global<i32> = rt::Global::new(73);

pub static VERSION_EMBEDDER: rt::Global<*const i8> = rt::Global::new(rt::EMPTY.as_ptr());

pub static VERSION_CANDIDATE: rt::Global<bool> = rt::Global::new(false);

pub static VERSION_SONAME: rt::Global<*const i8> = rt::Global::new(rt::EMPTY.as_ptr());

pub static VERSION_STRING: rt::Global<*const i8> = rt::Global::new(c"15.9.128.73".as_ptr());

impl Version {
    pub unsafe fn hash() -> u32 {
        let mut hasher = Hasher::new();
        Hasher::add_i32(
            Hasher::add_i32(
                Hasher::add_i32(Hasher::add_i32(&raw mut hasher, *VERSION_MAJOR.p()), *VERSION_MINOR.p()),
                *VERSION_BUILD.p(),
            ),
            *VERSION_PATCH.p(),
        );
        Hasher::add_range_vector(&raw mut hasher, one_byte_vector(*VERSION_EMBEDDER.p()));
        hasher.hash() as u32
    }

    /// Calculate the V8 version string.
    pub unsafe fn get_string(str_: Vector<i8>) {
        let candidate: *const i8 = if Self::is_candidate() { c" (candidate)".as_ptr() } else { rt::EMPTY.as_ptr() };
        if Self::get_patch() > 0 {
            snprintf(
                <span<i8>>::from_value(str_),
                c"%d.%d.%d.%d%s%s".as_ptr(),
                rt::va!(
                    Self::get_major(),
                    Self::get_minor(),
                    Self::get_build(),
                    Self::get_patch(),
                    Self::get_embedder(),
                    candidate
                ),
            );
        } else {
            snprintf(
                <span<i8>>::from_value(str_),
                c"%d.%d.%d%s%s".as_ptr(),
                rt::va!(Self::get_major(), Self::get_minor(), Self::get_build(), Self::get_embedder(), candidate),
            );
        }
    }

    /// Calculate the SONAME for the V8 shared library.
    pub unsafe fn get_soname(str_: Vector<i8>) {
        if (*VERSION_SONAME.p()).is_null() || **VERSION_SONAME.p() == 0 {
            // Generate generic SONAME if no specific SONAME is defined.
            let candidate: *const i8 = if Self::is_candidate() { c"-candidate".as_ptr() } else { rt::EMPTY.as_ptr() };
            if Self::get_patch() > 0 {
                snprintf(
                    <span<i8>>::from_value(str_),
                    c"libv8-%d.%d.%d.%d%s%s.so".as_ptr(),
                    rt::va!(
                        Self::get_major(),
                        Self::get_minor(),
                        Self::get_build(),
                        Self::get_patch(),
                        Self::get_embedder(),
                        candidate
                    ),
                );
            } else {
                snprintf(
                    <span<i8>>::from_value(str_),
                    c"libv8-%d.%d.%d%s%s.so".as_ptr(),
                    rt::va!(Self::get_major(), Self::get_minor(), Self::get_build(), Self::get_embedder(), candidate),
                );
            }
        } else {
            // Use specific SONAME.
            snprintf(<span<i8>>::from_value(str_), c"%s".as_ptr(), rt::va!(*VERSION_SONAME.p()));
        }
    }
}
