// Copyright 2009 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/version.cc, src/utils/version.h

use crate::lib::span::__Cr_span_af3c9;
use crate::src::base::hashing::Hasher;
use crate::src::base::strings::SNPrintF;
use crate::src::base::vector::{OneByteVector, base_Vector_02473};

// Define SONAME to have the build system put a specific SONAME into the
// shared library instead the generic SONAME generated from the V8 version
// number. This define is mainly used by the build system script.

pub static Version_major_: rt::Global<i32> = rt::Global::new(15);

pub static Version_minor_: rt::Global<i32> = rt::Global::new(9);

pub static Version_build_: rt::Global<i32> = rt::Global::new(128);

pub static Version_patch_: rt::Global<i32> = rt::Global::new(73);

pub static Version_embedder_: rt::Global<*const i8> = rt::Global::new(rt::EMPTY.as_ptr());

pub static Version_candidate_: rt::Global<bool> = rt::Global::new(false);

pub static Version_soname_: rt::Global<*const i8> = rt::Global::new(rt::EMPTY.as_ptr());

pub static Version_version_string_: rt::Global<*const i8> = rt::Global::new(c"15.9.128.73".as_ptr());

impl Version {
    pub unsafe fn Hash() -> u32 {
        let mut hasher = Hasher::new();
        Hasher::Add_i32(
            Hasher::Add_i32(
                Hasher::Add_i32(Hasher::Add_i32(&raw mut hasher, *Version_major_.p()), *Version_minor_.p()),
                *Version_build_.p(),
            ),
            *Version_patch_.p(),
        );
        Hasher::AddRange_Vector_const_u8(&raw mut hasher, OneByteVector(*Version_embedder_.p()));
        hasher.hash() as u32
    }

    /// Calculate the V8 version string.
    pub unsafe fn GetString(str_: base_Vector_02473<i8>) {
        let candidate: *const i8 = if Self::IsCandidate() { c" (candidate)".as_ptr() } else { rt::EMPTY.as_ptr() };
        if Self::GetPatch() > 0 {
            SNPrintF(
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(str_),
                c"%d.%d.%d.%d%s%s".as_ptr(),
                rt::va!(
                    Self::GetMajor(),
                    Self::GetMinor(),
                    Self::GetBuild(),
                    Self::GetPatch(),
                    Self::GetEmbedder(),
                    candidate
                ),
            );
        } else {
            SNPrintF(
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(str_),
                c"%d.%d.%d%s%s".as_ptr(),
                rt::va!(Self::GetMajor(), Self::GetMinor(), Self::GetBuild(), Self::GetEmbedder(), candidate),
            );
        }
    }

    /// Calculate the SONAME for the V8 shared library.
    pub unsafe fn GetSONAME(str_: base_Vector_02473<i8>) {
        if (*Version_soname_.p()).is_null() || **Version_soname_.p() == 0 {
            // Generate generic SONAME if no specific SONAME is defined.
            let candidate: *const i8 = if Self::IsCandidate() { c"-candidate".as_ptr() } else { rt::EMPTY.as_ptr() };
            if Self::GetPatch() > 0 {
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(str_),
                    c"libv8-%d.%d.%d.%d%s%s.so".as_ptr(),
                    rt::va!(
                        Self::GetMajor(),
                        Self::GetMinor(),
                        Self::GetBuild(),
                        Self::GetPatch(),
                        Self::GetEmbedder(),
                        candidate
                    ),
                );
            } else {
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(str_),
                    c"libv8-%d.%d.%d%s%s.so".as_ptr(),
                    rt::va!(Self::GetMajor(), Self::GetMinor(), Self::GetBuild(), Self::GetEmbedder(), candidate),
                );
            }
        } else {
            // Use specific SONAME.
            SNPrintF(
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(str_),
                c"%s".as_ptr(),
                rt::va!(*Version_soname_.p()),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Version {
    pub _empty: u8,
}

impl Version {
    /// Return the various version components.
    #[inline]
    pub unsafe fn GetMajor() -> i32 { *Version_major_.p() }

    #[inline]
    pub unsafe fn GetMinor() -> i32 { *Version_minor_.p() }

    #[inline]
    pub unsafe fn GetBuild() -> i32 { *Version_build_.p() }

    #[inline]
    pub unsafe fn GetPatch() -> i32 { *Version_patch_.p() }

    #[inline]
    pub unsafe fn GetEmbedder() -> *const i8 { *Version_embedder_.p() }

    #[inline]
    pub unsafe fn IsCandidate() -> bool { *Version_candidate_.p() }

    #[inline]
    pub unsafe fn GetVersion() -> *const i8 { *Version_version_string_.p() }
}
