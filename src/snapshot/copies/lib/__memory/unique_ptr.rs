// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/unique_ptr.h

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, __Cr_unique_ptr_654c_0654c, unique_ptr_PlatformEmbeddedFileWriterAIX,
    unique_ptr_PlatformEmbeddedFileWriterBase, unique_ptr_PlatformEmbeddedFileWriterMac,
    unique_ptr_PlatformEmbeddedFileWriterWin, unique_ptr_PlatformEmbeddedFileWriterZOS, unique_ptr_abec,
};
use crate::lib::__tree::{__tree_node_8a31, __tree_node_destructor};
use crate::src::snapshot::embedded::platform_embedded_file_writer_aix::{
    PlatformEmbeddedFileWriterAIX, PlatformEmbeddedFileWriterAIX_vtable,
};
use crate::src::snapshot::embedded::platform_embedded_file_writer_base::{
    EmbeddedTargetArch, EmbeddedTargetOs, PlatformEmbeddedFileWriterBase, PlatformEmbeddedFileWriterBase_vtable,
};
use crate::src::snapshot::embedded::platform_embedded_file_writer_generic::{
    PlatformEmbeddedFileWriterGeneric, PlatformEmbeddedFileWriterGeneric_vtable,
};
use crate::src::snapshot::embedded::platform_embedded_file_writer_mac::{
    PlatformEmbeddedFileWriterMac, PlatformEmbeddedFileWriterMac_vtable,
};
use crate::src::snapshot::embedded::platform_embedded_file_writer_win::{
    PlatformEmbeddedFileWriterWin, PlatformEmbeddedFileWriterWin_vtable,
};
use crate::src::snapshot::embedded::platform_embedded_file_writer_zos::{
    PlatformEmbeddedFileWriterZOS, PlatformEmbeddedFileWriterZOS_vtable,
};

impl __Cr_default_delete_b7b17<PlatformEmbeddedFileWriterAIX> {
    #[inline]
    pub unsafe fn call_PlatformEmbeddedFileWriterAIX_ptr(self, __ptr: *mut PlatformEmbeddedFileWriterAIX) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PlatformEmbeddedFileWriterAIX_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<PlatformEmbeddedFileWriterBase> {
    #[inline]
    pub unsafe fn call_PlatformEmbeddedFileWriterBase_ptr(self, __ptr: *mut PlatformEmbeddedFileWriterBase) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PlatformEmbeddedFileWriterBase_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<PlatformEmbeddedFileWriterGeneric> {
    #[inline]
    pub unsafe fn call_PlatformEmbeddedFileWriterGeneric_ptr(self, __ptr: *mut PlatformEmbeddedFileWriterGeneric) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PlatformEmbeddedFileWriterGeneric_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<PlatformEmbeddedFileWriterMac> {
    #[inline]
    pub unsafe fn call_PlatformEmbeddedFileWriterMac_ptr(self, __ptr: *mut PlatformEmbeddedFileWriterMac) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PlatformEmbeddedFileWriterMac_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<PlatformEmbeddedFileWriterWin> {
    #[inline]
    pub unsafe fn call_PlatformEmbeddedFileWriterWin_ptr(self, __ptr: *mut PlatformEmbeddedFileWriterWin) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PlatformEmbeddedFileWriterWin_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<PlatformEmbeddedFileWriterZOS> {
    #[inline]
    pub unsafe fn call_PlatformEmbeddedFileWriterZOS_ptr(self, __ptr: *mut PlatformEmbeddedFileWriterZOS) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PlatformEmbeddedFileWriterZOS_vtable)).delete)(__ptr);
        }
    }
}

impl rt::Destroy for unique_ptr_abec {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_abec) { unique_ptr_abec::__Cr_dtor_e5a2c(this) }
}

impl rt::Destroy for unique_ptr_PlatformEmbeddedFileWriterAIX {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_PlatformEmbeddedFileWriterAIX) {
        unique_ptr_PlatformEmbeddedFileWriterAIX::__Cr_dtor_d0701(this)
    }
}

impl rt::Destroy for unique_ptr_PlatformEmbeddedFileWriterBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_PlatformEmbeddedFileWriterBase) {
        unique_ptr_PlatformEmbeddedFileWriterBase::__Cr_dtor_cd888(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_654c_0654c {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_654c_0654c) { __Cr_unique_ptr_654c_0654c::__Cr_dtor_8e184(this) }
}

impl rt::Destroy for unique_ptr_PlatformEmbeddedFileWriterMac {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_PlatformEmbeddedFileWriterMac) {
        unique_ptr_PlatformEmbeddedFileWriterMac::__Cr_dtor_237b4(this)
    }
}

impl rt::Destroy for unique_ptr_PlatformEmbeddedFileWriterWin {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_PlatformEmbeddedFileWriterWin) {
        unique_ptr_PlatformEmbeddedFileWriterWin::__Cr_dtor_ea97b(this)
    }
}

impl rt::Destroy for unique_ptr_PlatformEmbeddedFileWriterZOS {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_PlatformEmbeddedFileWriterZOS) {
        unique_ptr_PlatformEmbeddedFileWriterZOS::__Cr_dtor_068d7(this)
    }
}

impl unique_ptr_abec {
    #[inline]
    pub unsafe fn __Cr_dtor_e5a2c(this: *mut Self) {
        Self::reset___tree_node_8a31_ptr(this, std::ptr::null_mut::<__tree_node_8a31>());
    }

    #[inline]
    pub unsafe fn reset___tree_node_8a31_ptr(this: *mut Self, __p: *mut __tree_node_8a31) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator<__tree_node_8a31>>::call___tree_node_8a31_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_PlatformEmbeddedFileWriterAIX {
    #[inline]
    pub unsafe fn __Cr_dtor_d0701(this: *mut Self) {
        Self::reset_PlatformEmbeddedFileWriterAIX_ptr(this, std::ptr::null_mut::<PlatformEmbeddedFileWriterAIX>());
    }

    #[inline]
    pub unsafe fn reset_PlatformEmbeddedFileWriterAIX_ptr(this: *mut Self, __p: *mut PlatformEmbeddedFileWriterAIX) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<PlatformEmbeddedFileWriterAIX> { _empty: 0, _of: std::marker::PhantomData }
                .call_PlatformEmbeddedFileWriterAIX_ptr(tmp);
        }
    }
}

impl unique_ptr_PlatformEmbeddedFileWriterBase {
    #[inline]
    pub unsafe fn __Cr_dtor_cd888(this: *mut Self) {
        Self::reset_PlatformEmbeddedFileWriterBase_ptr(this, std::ptr::null_mut::<PlatformEmbeddedFileWriterBase>());
    }

    #[inline]
    pub unsafe fn reset_PlatformEmbeddedFileWriterBase_ptr(this: *mut Self, __p: *mut PlatformEmbeddedFileWriterBase) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<PlatformEmbeddedFileWriterBase> { _empty: 0, _of: std::marker::PhantomData }
                .call_PlatformEmbeddedFileWriterBase_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_654c_0654c {
    #[inline]
    pub unsafe fn __Cr_dtor_8e184(this: *mut Self) {
        Self::reset_PlatformEmbeddedFileWriterGeneric_ptr(
            this,
            std::ptr::null_mut::<PlatformEmbeddedFileWriterGeneric>(),
        );
    }

    #[inline]
    pub unsafe fn reset_PlatformEmbeddedFileWriterGeneric_ptr(
        this: *mut Self,
        __p: *mut PlatformEmbeddedFileWriterGeneric,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<PlatformEmbeddedFileWriterGeneric> { _empty: 0, _of: std::marker::PhantomData }
                .call_PlatformEmbeddedFileWriterGeneric_ptr(tmp);
        }
    }
}

impl unique_ptr_PlatformEmbeddedFileWriterMac {
    #[inline]
    pub unsafe fn __Cr_dtor_237b4(this: *mut Self) {
        Self::reset_PlatformEmbeddedFileWriterMac_ptr(this, std::ptr::null_mut::<PlatformEmbeddedFileWriterMac>());
    }

    #[inline]
    pub unsafe fn reset_PlatformEmbeddedFileWriterMac_ptr(this: *mut Self, __p: *mut PlatformEmbeddedFileWriterMac) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<PlatformEmbeddedFileWriterMac> { _empty: 0, _of: std::marker::PhantomData }
                .call_PlatformEmbeddedFileWriterMac_ptr(tmp);
        }
    }
}

impl unique_ptr_PlatformEmbeddedFileWriterWin {
    #[inline]
    pub unsafe fn __Cr_dtor_ea97b(this: *mut Self) {
        Self::reset_PlatformEmbeddedFileWriterWin_ptr(this, std::ptr::null_mut::<PlatformEmbeddedFileWriterWin>());
    }

    #[inline]
    pub unsafe fn reset_PlatformEmbeddedFileWriterWin_ptr(this: *mut Self, __p: *mut PlatformEmbeddedFileWriterWin) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<PlatformEmbeddedFileWriterWin> { _empty: 0, _of: std::marker::PhantomData }
                .call_PlatformEmbeddedFileWriterWin_ptr(tmp);
        }
    }
}

impl unique_ptr_PlatformEmbeddedFileWriterZOS {
    #[inline]
    pub unsafe fn __Cr_dtor_068d7(this: *mut Self) {
        Self::reset_PlatformEmbeddedFileWriterZOS_ptr(this, std::ptr::null_mut::<PlatformEmbeddedFileWriterZOS>());
    }

    #[inline]
    pub unsafe fn reset_PlatformEmbeddedFileWriterZOS_ptr(this: *mut Self, __p: *mut PlatformEmbeddedFileWriterZOS) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<PlatformEmbeddedFileWriterZOS> { _empty: 0, _of: std::marker::PhantomData }
                .call_PlatformEmbeddedFileWriterZOS_ptr(tmp);
        }
    }
}

#[inline]
pub unsafe fn make_unique_PlatformEmbeddedFileWriterAIX_0(
    target_arch: EmbeddedTargetArch,
    target_os: EmbeddedTargetOs,
) -> unique_ptr_PlatformEmbeddedFileWriterAIX {
    let p_1 = rt::operator_new(size_of::<PlatformEmbeddedFileWriterAIX>()) as *mut PlatformEmbeddedFileWriterAIX;
    PlatformEmbeddedFileWriterAIX::ctor(p_1, target_arch, target_os);
    unique_ptr_PlatformEmbeddedFileWriterAIX::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_PlatformEmbeddedFileWriterMac_0(
    target_arch: EmbeddedTargetArch,
    target_os: EmbeddedTargetOs,
) -> unique_ptr_PlatformEmbeddedFileWriterMac {
    let p_1 = rt::operator_new(size_of::<PlatformEmbeddedFileWriterMac>()) as *mut PlatformEmbeddedFileWriterMac;
    PlatformEmbeddedFileWriterMac::ctor(p_1, target_arch, target_os);
    unique_ptr_PlatformEmbeddedFileWriterMac::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_PlatformEmbeddedFileWriterWin_0(
    target_arch: EmbeddedTargetArch,
    target_os: EmbeddedTargetOs,
) -> unique_ptr_PlatformEmbeddedFileWriterWin {
    let p_1 = rt::operator_new(size_of::<PlatformEmbeddedFileWriterWin>()) as *mut PlatformEmbeddedFileWriterWin;
    PlatformEmbeddedFileWriterWin::ctor(p_1, target_arch, target_os);
    unique_ptr_PlatformEmbeddedFileWriterWin::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_PlatformEmbeddedFileWriterZOS_0(
    target_arch: EmbeddedTargetArch,
    target_os: EmbeddedTargetOs,
) -> unique_ptr_PlatformEmbeddedFileWriterZOS {
    let p_1 = rt::operator_new(size_of::<PlatformEmbeddedFileWriterZOS>()) as *mut PlatformEmbeddedFileWriterZOS;
    PlatformEmbeddedFileWriterZOS::ctor(p_1, target_arch, target_os);
    unique_ptr_PlatformEmbeddedFileWriterZOS::new_165(p_1)
}
