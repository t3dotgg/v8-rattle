//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__new/allocate.h

use crate::lib::__hash_table::{
    __hash_node_459f, __hash_node_9506, __hash_node_base_9383, __hash_node_base___hash_node_string_void_ptr_ptr,
    __hash_node_base___hash_node_usize_void_ptr_ptr, __hash_node_base_db03, __hash_node_string_void_ptr,
    __hash_node_usize_void_ptr,
};
use crate::lib::__tree::{
    __tree_node_2ade, __tree_node_6122, __tree_node_7f6d, __tree_node_Region_ptr_void_ptr, __tree_node_string_void_ptr,
};
use crate::lib::__utility::element_count::__element_count;
use crate::lib::__utility::pair::pair_string_string;
use crate::lib::string::string;
use crate::lib::third_party::abseil_cpp::absl::types::source_location::SourceLocation;
use crate::src::base::platform::platform::OS_SharedLibraryAddress;
use crate::src::base::platform::platform_linux::MemoryRegion;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::AlignedType_8;
use crate::third_party::abseil_cpp::absl::status::internal::status_internal::Payload;

#[inline]
pub unsafe fn __Cr___is_overaligned_for_new_usize_d9a6f(__align: usize) -> bool { __align > 16 }

#[inline]
pub unsafe fn __Cr___is_overaligned_for_new_usize_e19b5(__align: usize) -> bool { __align > 16 }

#[inline]
pub unsafe fn __libcpp_allocate_SourceLocation(__n: __element_count, __align: usize) -> *mut SourceLocation {
    let size: usize = __n.wrapping_mul(size_of::<SourceLocation>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut SourceLocation;
    }
    rt::operator_new(size) as *mut SourceLocation
}

#[inline]
pub unsafe fn __libcpp_allocate_AlignedType_8(__n: __element_count, __align: usize) -> *mut AlignedType_8 {
    let size: usize = __n.wrapping_mul(size_of::<AlignedType_8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut AlignedType_8;
    }
    rt::operator_new(size) as *mut AlignedType_8
}

#[inline]
pub unsafe fn __libcpp_allocate_Payload(__n: __element_count, __align: usize) -> *mut Payload {
    let size: usize = __n.wrapping_mul(size_of::<Payload>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Payload;
    }
    rt::operator_new(size) as *mut Payload
}

#[inline]
pub unsafe fn __libcpp_allocate_i8(__n: __element_count, __align: usize) -> *mut i8 {
    let size: usize = __n.wrapping_mul(size_of::<i8>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut i8;
    }
    rt::operator_new(size) as *mut i8
}

#[inline]
pub unsafe fn __libcpp_allocate_19b4(__n: __element_count, __align: usize) -> *mut __hash_node_9506 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_9506>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_9506;
    }
    rt::operator_new(size) as *mut __hash_node_9506
}

#[inline]
pub unsafe fn __libcpp_allocate___hash_node_usize_void_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut __hash_node_usize_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_usize_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_usize_void_ptr;
    }
    rt::operator_new(size) as *mut __hash_node_usize_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_b243(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_9383 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_9383>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_9383;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_9383
}

#[inline]
pub unsafe fn __libcpp_allocate_7821(
    __n: __element_count,
    __align: usize,
) -> *mut *mut __hash_node_base___hash_node_usize_void_ptr_ptr {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base___hash_node_usize_void_ptr_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base___hash_node_usize_void_ptr_ptr;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base___hash_node_usize_void_ptr_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_a25c(__n: __element_count, __align: usize) -> *mut __tree_node_6122 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_6122>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_6122;
    }
    rt::operator_new(size) as *mut __tree_node_6122
}

#[inline]
pub unsafe fn __libcpp_allocate___tree_node_Region_ptr_void_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut __tree_node_Region_ptr_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_Region_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_Region_ptr_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node_Region_ptr_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_usize(__n: __element_count, __align: usize) -> *mut usize {
    let size: usize = __n.wrapping_mul(size_of::<usize>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut usize;
    }
    rt::operator_new(size) as *mut usize
}

#[inline]
pub unsafe fn __libcpp_allocate_MemoryRegion(__n: __element_count, __align: usize) -> *mut MemoryRegion {
    let size: usize = __n.wrapping_mul(size_of::<MemoryRegion>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut MemoryRegion;
    }
    rt::operator_new(size) as *mut MemoryRegion
}

#[inline]
pub unsafe fn __libcpp_allocate_SharedLibraryAddress(
    __n: __element_count,
    __align: usize,
) -> *mut OS_SharedLibraryAddress {
    let size: usize = __n.wrapping_mul(size_of::<OS_SharedLibraryAddress>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut OS_SharedLibraryAddress;
    }
    rt::operator_new(size) as *mut OS_SharedLibraryAddress
}

#[inline]
pub unsafe fn __libcpp_allocate_i32(__n: __element_count, __align: usize) -> *mut i32 {
    let size: usize = __n.wrapping_mul(size_of::<i32>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        return rt::operator_new_aligned(size, __align) as *mut i32;
    }
    rt::operator_new(size) as *mut i32
}

#[inline]
pub unsafe fn __libcpp_deallocate_SourceLocation(__ptr: *mut SourceLocation, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<SourceLocation>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_AlignedType_8(__ptr: *mut AlignedType_8, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<AlignedType_8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Payload(__ptr: *mut Payload, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Payload>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_i8(__ptr: *mut i8, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<i8>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_4ad1(__ptr: *mut __hash_node_459f, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_459f>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_2a7f(__ptr: *mut __hash_node_9506, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_9506>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_abb0(__ptr: *mut __hash_node_9506, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_9506>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate___hash_node_string_void_ptr(
    __ptr: *mut __hash_node_string_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_string_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate___hash_node_usize_void_ptr(
    __ptr: *mut __hash_node_usize_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_usize_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_5b3c(__ptr: *mut *mut __hash_node_base_db03, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_db03>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_16f6(__ptr: *mut *mut __hash_node_base_9383, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_9383>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_0f42(__ptr: *mut *mut __hash_node_base_9383, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_9383>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_a8ca(
    __ptr: *mut *mut __hash_node_base___hash_node_string_void_ptr_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base___hash_node_string_void_ptr_ptr>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_a18e(
    __ptr: *mut *mut __hash_node_base___hash_node_usize_void_ptr_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base___hash_node_usize_void_ptr_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_3c09(__ptr: *mut __tree_node_7f6d, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_7f6d>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_f8b0(__ptr: *mut __tree_node_6122, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_6122>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_6554(__ptr: *mut __tree_node_2ade, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_2ade>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate___tree_node_string_void_ptr(
    __ptr: *mut __tree_node_string_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_string_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate___tree_node_Region_ptr_void_ptr(
    __ptr: *mut __tree_node_Region_ptr_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_Region_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_string_string(
    __ptr: *mut pair_string_string,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<pair_string_string>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_string_ptr(__ptr: *mut *mut string, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut string>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_string(__ptr: *mut string, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<string>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_usize(__ptr: *mut usize, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<usize>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_MemoryRegion(__ptr: *mut MemoryRegion, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<MemoryRegion>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_SharedLibraryAddress(
    __ptr: *mut OS_SharedLibraryAddress,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<OS_SharedLibraryAddress>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_i32(__ptr: *mut i32, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<i32>());
    if __Cr___is_overaligned_for_new_usize_d9a6f(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}
