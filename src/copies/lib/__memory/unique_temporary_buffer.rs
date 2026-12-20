// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/unique_temporary_buffer.h

use crate::lib::__new::align_val_t::align_val_t;
use crate::lib::__new::allocate::__Cr___is_overaligned_for_new_usize_e19b5;
use crate::src::compiler::backend::instruction_selector_impl::CaseInfo;
use crate::src::compiler::turboshaft::operations::SwitchOp_Case;
use crate::src::copies::lib::__memory::unique_ptr::{
    unique_ptr_557f, unique_ptr_7d83, unique_ptr_CaseInfo_0ab5, unique_ptr_Case_21d1, unique_ptr_Tree_ptr_79af,
    unique_ptr_WasmExport_8839, unique_ptr_ccbe,
};
use crate::src::copies::lib::__new::allocate::{
    __libcpp_deallocate_unsized_Case, __libcpp_deallocate_unsized_CaseInfo, __libcpp_deallocate_unsized_Tree_ptr,
    __libcpp_deallocate_unsized_WasmExport, __libcpp_deallocate_unsized_eeb8,
    __libcpp_deallocate_unsized_pair_i32_Node_ptr, __libcpp_deallocate_unsized_pair_span_const_u8_span_const_u8,
};
use crate::src::copies::lib::__utility::pair::{
    pair_i32_Node_ptr, pair_span_const_u8_f2cd, pair_span_const_u8_span_const_u8,
};
use crate::src::regexp::regexp_ast::Tree;
use crate::src::wasm::wasm_module::WasmExport;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __temporary_buffer_deleter_pair_i32_Node_ptr {
    pub __count_: isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __temporary_buffer_deleter_pair_span_const_u8_span_const_u8 {
    pub __count_: isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __temporary_buffer_deleter_eeab {
    pub __count_: isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __temporary_buffer_deleter_CaseInfo {
    pub __count_: isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __temporary_buffer_deleter_Case {
    pub __count_: isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __temporary_buffer_deleter_Tree_ptr {
    pub __count_: isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __temporary_buffer_deleter_WasmExport {
    pub __count_: isize,
}

impl __temporary_buffer_deleter_pair_i32_Node_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __count_: 0 } }
}

impl __temporary_buffer_deleter_CaseInfo {
    #[inline]
    pub unsafe fn new() -> Self { Self { __count_: 0 } }
}

impl __temporary_buffer_deleter_Case {
    #[inline]
    pub unsafe fn new() -> Self { Self { __count_: 0 } }
}

impl __temporary_buffer_deleter_Tree_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __count_: 0 } }
}

impl __temporary_buffer_deleter_WasmExport {
    #[inline]
    pub unsafe fn new() -> Self { Self { __count_: 0 } }
}

impl __temporary_buffer_deleter_pair_i32_Node_ptr {
    #[inline]
    pub unsafe fn new_isize(__count: isize) -> Self { Self { __count_: __count } }
}

impl __temporary_buffer_deleter_pair_span_const_u8_span_const_u8 {
    #[inline]
    pub unsafe fn new(__count: isize) -> Self { Self { __count_: __count } }
}

impl __temporary_buffer_deleter_eeab {
    #[inline]
    pub unsafe fn new(__count: isize) -> Self { Self { __count_: __count } }
}

impl __temporary_buffer_deleter_CaseInfo {
    #[inline]
    pub unsafe fn new_isize(__count: isize) -> Self { Self { __count_: __count } }
}

impl __temporary_buffer_deleter_Case {
    #[inline]
    pub unsafe fn new_isize(__count: isize) -> Self { Self { __count_: __count } }
}

impl __temporary_buffer_deleter_Tree_ptr {
    #[inline]
    pub unsafe fn new_isize(__count: isize) -> Self { Self { __count_: __count } }
}

impl __temporary_buffer_deleter_WasmExport {
    #[inline]
    pub unsafe fn new_isize(__count: isize) -> Self { Self { __count_: __count } }
}

impl __temporary_buffer_deleter_pair_i32_Node_ptr {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut pair_i32_Node_ptr) {
        __libcpp_deallocate_unsized_pair_i32_Node_ptr(__ptr, align_of::<pair_i32_Node_ptr>());
    }
}

impl __temporary_buffer_deleter_pair_span_const_u8_span_const_u8 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut pair_span_const_u8_span_const_u8) {
        __libcpp_deallocate_unsized_pair_span_const_u8_span_const_u8(
            __ptr,
            align_of::<pair_span_const_u8_span_const_u8>(),
        );
    }
}

impl __temporary_buffer_deleter_eeab {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut pair_span_const_u8_f2cd) {
        __libcpp_deallocate_unsized_eeb8(__ptr, align_of::<pair_span_const_u8_f2cd>());
    }
}

impl __temporary_buffer_deleter_CaseInfo {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut CaseInfo) {
        __libcpp_deallocate_unsized_CaseInfo(__ptr, align_of::<CaseInfo>());
    }
}

impl __temporary_buffer_deleter_Case {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut SwitchOp_Case) {
        __libcpp_deallocate_unsized_Case(__ptr, align_of::<SwitchOp_Case>());
    }
}

impl __temporary_buffer_deleter_Tree_ptr {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut *mut Tree) {
        __libcpp_deallocate_unsized_Tree_ptr(__ptr, align_of::<*mut Tree>());
    }
}

impl __temporary_buffer_deleter_WasmExport {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut WasmExport) {
        __libcpp_deallocate_unsized_WasmExport(__ptr, align_of::<WasmExport>());
    }
}

#[inline]
pub unsafe fn __allocate_unique_temporary_buffer_pair_i32_Node_ptr(mut __count: isize) -> unique_ptr_557f {
    let mut ptr: *mut pair_i32_Node_ptr = std::ptr::null_mut::<pair_i32_Node_ptr>();
    let max_count =
        ((!0isize ^ (1 << (size_of::<isize>() * 8 - 1))) as usize / size_of::<pair_i32_Node_ptr>()) as isize;
    if __count > max_count {
        __count = max_count;
    }
    while __count > 0 {
        if __Cr___is_overaligned_for_new_usize_e19b5(align_of::<pair_i32_Node_ptr>()) {
            let al: align_val_t = align_of::<pair_i32_Node_ptr>();
            ptr = rt::operator_new_aligned_nothrow((__count as usize).wrapping_mul(size_of::<pair_i32_Node_ptr>()), al)
                as *mut pair_i32_Node_ptr;
        } else {
            ptr = rt::operator_new_nothrow((__count as usize).wrapping_mul(size_of::<pair_i32_Node_ptr>()))
                as *mut pair_i32_Node_ptr;
        }
        if !ptr.is_null() {
            break;
        }
        __count = __count / 2;
    }
    unique_ptr_557f::new_2833(ptr, __temporary_buffer_deleter_pair_i32_Node_ptr::new_isize(__count))
}

#[inline]
pub unsafe fn __allocate_unique_temporary_buffer_pair_span_const_u8_span_const_u8(
    mut __count: isize,
) -> unique_ptr_7d83 {
    let mut ptr: *mut pair_span_const_u8_span_const_u8 = std::ptr::null_mut::<pair_span_const_u8_span_const_u8>();
    let max_count = ((!0isize ^ (1 << (size_of::<isize>() * 8 - 1))) as usize
        / size_of::<pair_span_const_u8_span_const_u8>()) as isize;
    if __count > max_count {
        __count = max_count;
    }
    while __count > 0 {
        if __Cr___is_overaligned_for_new_usize_e19b5(align_of::<pair_span_const_u8_span_const_u8>()) {
            let al: align_val_t = align_of::<pair_span_const_u8_span_const_u8>();
            ptr = rt::operator_new_aligned_nothrow(
                (__count as usize).wrapping_mul(size_of::<pair_span_const_u8_span_const_u8>()),
                al,
            ) as *mut pair_span_const_u8_span_const_u8;
        } else {
            ptr = rt::operator_new_nothrow(
                (__count as usize).wrapping_mul(size_of::<pair_span_const_u8_span_const_u8>()),
            ) as *mut pair_span_const_u8_span_const_u8;
        }
        if !ptr.is_null() {
            break;
        }
        __count = __count / 2;
    }
    unique_ptr_7d83::new_d3f1(ptr, __temporary_buffer_deleter_pair_span_const_u8_span_const_u8::new(__count))
}

#[inline]
pub unsafe fn __allocate_unique_temporary_buffer_602d(mut __count: isize) -> unique_ptr_ccbe {
    let mut ptr: *mut pair_span_const_u8_f2cd = std::ptr::null_mut::<pair_span_const_u8_f2cd>();
    let max_count =
        ((!0isize ^ (1 << (size_of::<isize>() * 8 - 1))) as usize / size_of::<pair_span_const_u8_f2cd>()) as isize;
    if __count > max_count {
        __count = max_count;
    }
    while __count > 0 {
        if __Cr___is_overaligned_for_new_usize_e19b5(align_of::<pair_span_const_u8_f2cd>()) {
            let al: align_val_t = align_of::<pair_span_const_u8_f2cd>();
            ptr = rt::operator_new_aligned_nothrow(
                (__count as usize).wrapping_mul(size_of::<pair_span_const_u8_f2cd>()),
                al,
            ) as *mut pair_span_const_u8_f2cd;
        } else {
            ptr = rt::operator_new_nothrow((__count as usize).wrapping_mul(size_of::<pair_span_const_u8_f2cd>()))
                as *mut pair_span_const_u8_f2cd;
        }
        if !ptr.is_null() {
            break;
        }
        __count = __count / 2;
    }
    unique_ptr_ccbe::new_c693(ptr, __temporary_buffer_deleter_eeab::new(__count))
}

#[inline]
pub unsafe fn __allocate_unique_temporary_buffer_CaseInfo(mut __count: isize) -> unique_ptr_CaseInfo_0ab5 {
    let mut ptr: *mut CaseInfo = std::ptr::null_mut::<CaseInfo>();
    let max_count = ((!0isize ^ (1 << (size_of::<isize>() * 8 - 1))) as usize / size_of::<CaseInfo>()) as isize;
    if __count > max_count {
        __count = max_count;
    }
    while __count > 0 {
        if __Cr___is_overaligned_for_new_usize_e19b5(align_of::<CaseInfo>()) {
            let al: align_val_t = align_of::<CaseInfo>();
            ptr = rt::operator_new_aligned_nothrow((__count as usize).wrapping_mul(size_of::<CaseInfo>()), al)
                as *mut CaseInfo;
        } else {
            ptr = rt::operator_new_nothrow((__count as usize).wrapping_mul(size_of::<CaseInfo>())) as *mut CaseInfo;
        }
        if !ptr.is_null() {
            break;
        }
        __count = __count / 2;
    }
    unique_ptr_CaseInfo_0ab5::new_0a30(ptr, __temporary_buffer_deleter_CaseInfo::new_isize(__count))
}

#[inline]
pub unsafe fn __allocate_unique_temporary_buffer_Case(mut __count: isize) -> unique_ptr_Case_21d1 {
    let mut ptr: *mut SwitchOp_Case = std::ptr::null_mut::<SwitchOp_Case>();
    let max_count = ((!0isize ^ (1 << (size_of::<isize>() * 8 - 1))) as usize / size_of::<SwitchOp_Case>()) as isize;
    if __count > max_count {
        __count = max_count;
    }
    while __count > 0 {
        if __Cr___is_overaligned_for_new_usize_e19b5(align_of::<SwitchOp_Case>()) {
            let al: align_val_t = align_of::<SwitchOp_Case>();
            ptr = rt::operator_new_aligned_nothrow((__count as usize).wrapping_mul(size_of::<SwitchOp_Case>()), al)
                as *mut SwitchOp_Case;
        } else {
            ptr = rt::operator_new_nothrow((__count as usize).wrapping_mul(size_of::<SwitchOp_Case>()))
                as *mut SwitchOp_Case;
        }
        if !ptr.is_null() {
            break;
        }
        __count = __count / 2;
    }
    unique_ptr_Case_21d1::new_bdb2(ptr, __temporary_buffer_deleter_Case::new_isize(__count))
}

#[inline]
pub unsafe fn __allocate_unique_temporary_buffer_Tree_ptr(mut __count: isize) -> unique_ptr_Tree_ptr_79af {
    let mut ptr: *mut *mut Tree = std::ptr::null_mut::<*mut Tree>();
    let max_count = ((!0isize ^ (1 << (size_of::<isize>() * 8 - 1))) as usize / size_of::<*mut Tree>()) as isize;
    if __count > max_count {
        __count = max_count;
    }
    while __count > 0 {
        if __Cr___is_overaligned_for_new_usize_e19b5(align_of::<*mut Tree>()) {
            let al: align_val_t = align_of::<*mut Tree>();
            ptr = rt::operator_new_aligned_nothrow((__count as usize).wrapping_mul(size_of::<*mut Tree>()), al)
                as *mut *mut Tree;
        } else {
            ptr = rt::operator_new_nothrow((__count as usize).wrapping_mul(size_of::<*mut Tree>())) as *mut *mut Tree;
        }
        if !ptr.is_null() {
            break;
        }
        __count = __count / 2;
    }
    unique_ptr_Tree_ptr_79af::new_56aa(ptr, __temporary_buffer_deleter_Tree_ptr::new_isize(__count))
}

#[inline]
pub unsafe fn __allocate_unique_temporary_buffer_WasmExport(mut __count: isize) -> unique_ptr_WasmExport_8839 {
    let mut ptr: *mut WasmExport = std::ptr::null_mut::<WasmExport>();
    let max_count = ((!0isize ^ (1 << (size_of::<isize>() * 8 - 1))) as usize / size_of::<WasmExport>()) as isize;
    if __count > max_count {
        __count = max_count;
    }
    while __count > 0 {
        if __Cr___is_overaligned_for_new_usize_e19b5(align_of::<WasmExport>()) {
            let al: align_val_t = align_of::<WasmExport>();
            ptr = rt::operator_new_aligned_nothrow((__count as usize).wrapping_mul(size_of::<WasmExport>()), al)
                as *mut WasmExport;
        } else {
            ptr = rt::operator_new_nothrow((__count as usize).wrapping_mul(size_of::<WasmExport>())) as *mut WasmExport;
        }
        if !ptr.is_null() {
            break;
        }
        __count = __count / 2;
    }
    unique_ptr_WasmExport_8839::new_d8e8(ptr, __temporary_buffer_deleter_WasmExport::new_isize(__count))
}
