//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__new/allocate.h

use crate::lib::__new::allocate::__Cr___is_overaligned_for_new_usize_e19b5;
use crate::lib::__utility::element_count::__element_count;
use crate::src::copies::lib::__vector::vector::vector_i32;
use crate::src::handles::handles::Handle_Name;
use crate::test_::common::collector::Collector_i8_Chunk;
use crate::test_::common::copies::lib::__memory::unique_ptr::unique_ptr_WasmFunctionCompiler;
use crate::test_::common::copies::src::handles::handles::DirectHandleUnchecked_JSFunction;
use crate::test_::shared::copies::lib::__memory::shared_ptr::__shared_ptr_emplace_TestPlatform_38ed;

#[inline]
pub unsafe fn __libcpp_allocate_f9f8(
    __n: __element_count,
    __align: usize,
) -> *mut __shared_ptr_emplace_TestPlatform_38ed {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_TestPlatform_38ed>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_TestPlatform_38ed;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_TestPlatform_38ed
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_WasmFunctionCompiler(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_WasmFunctionCompiler {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_WasmFunctionCompiler>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_WasmFunctionCompiler;
    }
    rt::operator_new(size) as *mut unique_ptr_WasmFunctionCompiler
}

#[inline]
pub unsafe fn __libcpp_allocate_vector_i32(__n: __element_count, __align: usize) -> *mut vector_i32 {
    let size: usize = __n.wrapping_mul(size_of::<vector_i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut vector_i32;
    }
    rt::operator_new(size) as *mut vector_i32
}

#[inline]
pub unsafe fn __libcpp_allocate_Chunk(__n: __element_count, __align: usize) -> *mut Collector_i8_Chunk {
    let size: usize = __n.wrapping_mul(size_of::<Collector_i8_Chunk>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Collector_i8_Chunk;
    }
    rt::operator_new(size) as *mut Collector_i8_Chunk
}

#[inline]
pub unsafe fn __libcpp_allocate_DirectHandleUnchecked_JSFunction(
    __n: __element_count,
    __align: usize,
) -> *mut DirectHandleUnchecked_JSFunction {
    let size: usize = __n.wrapping_mul(size_of::<DirectHandleUnchecked_JSFunction>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut DirectHandleUnchecked_JSFunction;
    }
    rt::operator_new(size) as *mut DirectHandleUnchecked_JSFunction
}

#[inline]
pub unsafe fn __libcpp_allocate_Handle_Name(__n: __element_count, __align: usize) -> *mut Handle_Name {
    let size: usize = __n.wrapping_mul(size_of::<Handle_Name>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Handle_Name;
    }
    rt::operator_new(size) as *mut Handle_Name
}

#[inline]
pub unsafe fn __libcpp_deallocate_e58c(
    __ptr: *mut __shared_ptr_emplace_TestPlatform_38ed,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_TestPlatform_38ed>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_WasmFunctionCompiler(
    __ptr: *mut unique_ptr_WasmFunctionCompiler,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_WasmFunctionCompiler>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_vector_i32(__ptr: *mut vector_i32, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<vector_i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Chunk(__ptr: *mut Collector_i8_Chunk, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Collector_i8_Chunk>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_DirectHandleUnchecked_JSFunction(
    __ptr: *mut DirectHandleUnchecked_JSFunction,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<DirectHandleUnchecked_JSFunction>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Handle_Name(__ptr: *mut Handle_Name, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Handle_Name>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}
