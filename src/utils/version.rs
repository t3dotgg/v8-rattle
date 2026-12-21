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
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn get_embedder() -> Ptr<i8> { *VERSION_EMBEDDER.p() }

    #[inline]
    pub unsafe fn is_candidate() -> bool { *VERSION_CANDIDATE.p() }

    #[inline]
    pub unsafe fn get_version() -> Ptr<i8> { *VERSION_STRING.p() }
}

// Define SONAME to have the build system put a specific SONAME into the
// shared library instead the generic SONAME generated from the V8 version
// number. This define is mainly used by the build system script.

pub static VERSION_MAJOR: rt::Global<i32> = rt::Global::new(15);

pub static VERSION_MINOR: rt::Global<i32> = rt::Global::new(9);

pub static VERSION_BUILD: rt::Global<i32> = rt::Global::new(128);

pub static VERSION_PATCH: rt::Global<i32> = rt::Global::new(73);

pub static VERSION_EMBEDDER: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(rt::EMPTY.as_ptr()));

pub static VERSION_CANDIDATE: rt::Global<bool> = rt::Global::new(false);

pub static VERSION_SONAME: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(rt::EMPTY.as_ptr()));

pub static VERSION_STRING: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"15.9.128.73".as_ptr()));

impl Version {
    pub unsafe fn hash() -> u32 {
        let hasher = Hasher::new();
        (*(*(*hasher.add_i32(*VERSION_MAJOR.p())).add_i32(*VERSION_MINOR.p())).add_i32(*VERSION_BUILD.p()))
            .add_i32(*VERSION_PATCH.p());
        hasher.add_range(one_byte_vector(*VERSION_EMBEDDER.p()));
        hasher.hash() as u32
    }

    /// Calculate the V8 version string.
    pub unsafe fn get_string(str_: Vector<i8>) {
        let candidate: Ptr<i8> = if Self::is_candidate() { c" (candidate)".p() } else { Ptr::new(rt::EMPTY.as_ptr()) };
        if Self::get_patch() > 0 {
            snprintf(
                span::from_value(str_),
                c"%d.%d.%d.%d%s%s".p(),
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
                span::from_value(str_),
                c"%d.%d.%d%s%s".p(),
                rt::va!(Self::get_major(), Self::get_minor(), Self::get_build(), Self::get_embedder(), candidate),
            );
        }
    }

    /// Calculate the SONAME for the V8 shared library.
    pub unsafe fn get_soname(str_: Vector<i8>) {
        if (*VERSION_SONAME.p()).is_null() || **VERSION_SONAME.p() == 0 {
            // Generate generic SONAME if no specific SONAME is defined.
            let candidate: Ptr<i8> =
                if Self::is_candidate() { c"-candidate".p() } else { Ptr::new(rt::EMPTY.as_ptr()) };
            if Self::get_patch() > 0 {
                snprintf(
                    span::from_value(str_),
                    c"libv8-%d.%d.%d.%d%s%s.so".p(),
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
                    span::from_value(str_),
                    c"libv8-%d.%d.%d%s%s.so".p(),
                    rt::va!(Self::get_major(), Self::get_minor(), Self::get_build(), Self::get_embedder(), candidate),
                );
            }
        } else {
            // Use specific SONAME.
            snprintf(span::from_value(str_), c"%s".p(), rt::va!(*VERSION_SONAME.p()));
        }
    }
}
