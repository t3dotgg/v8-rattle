// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/array_cookie.h

use crate::lib::__memory::array_cookie::__itanium_array_cookie;
use crate::test_::common::copies::lib::__memory::unique_ptr::{
    unique_ptr_ExportType_destroyer, unique_ptr_ExternType_destroyer, unique_ptr_Extern_destroyer,
    unique_ptr_Frame_destroyer, unique_ptr_FuncType_destroyer, unique_ptr_GlobalType_destroyer,
    unique_ptr_ImportType_destroyer, unique_ptr_MemoryType_destroyer, unique_ptr_TableType_destroyer,
    unique_ptr_ValType_destroyer,
};
use crate::third_party::wasm_api::wasm::Val;

// Return the element count in the array cookie located before the given pointer.
//
// In the Itanium ABI [1]
// ----------------------
// The element count is stored immediately before the first element of the array. If the preferred alignment
// of array elements (which is different from the ABI alignment) is more than that of size_t, additional
// padding bytes exist before the array cookie. Assuming array elements of size and alignment 16 bytes, that
// gives us the following layout:
//
// |ooooooooxxxxxxxxaaaaaaaaaaaaaaaabbbbbbbbbbbbbbbbccccccccccccccccdddddddddddddddd|
//  ^^^^^^^^        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
//     |    ^^^^^^^^                               |
//     |       |                              array elements
//  padding    |
//       element count
//
//
// In the Itanium ABI with ARM differences [2]
// -------------------------------------------
// The array cookie is stored at the very start of the allocation and it has the following form:
//
//    struct array_cookie {
//      std::size_t element_size; // element_size != 0
//      std::size_t element_count;
//    };
//
// Assuming elements of size and alignment 32 bytes, this gives us the following layout:
//
//  |xxxxxxxxXXXXXXXXooooooooooooooooaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaabbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb|
//   ^^^^^^^^        ^^^^^^^^^^^^^^^^
//      |    ^^^^^^^^        |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
// element size  |        padding                                 |
//         element count                                     array elements
//
// We must be careful to take into account the alignment of the array cookie, which may result in padding
// bytes between the element count and the first element of the array. Note that for ARM, the compiler
// aligns the array cookie using the ABI alignment, not the preferred alignment of array elements.
//
// [1]: https://itanium-cxx-abi.github.io/cxx-abi/abi.html#array-cookies
// [2]: https://developer.apple.com/documentation/xcode/writing-arm64-code-for-apple-platforms#Handle-C++-differences
pub unsafe fn __get_array_cookie_unique_ptr_ExportType_destroyer(
    __ptr: *const unique_ptr_ExportType_destroyer,
) -> usize {
    let array_cookie_start: *const i8 =
        (__ptr as *const i8).offset((size_of::<__itanium_array_cookie>() as isize).wrapping_neg());
    let mut cookie = rt::room!(__itanium_array_cookie);
    // This is necessary to avoid violating strict aliasing. It's valid because _ArrayCookie is an
    // implicit lifetime type.
    rt::memcpy_inline(
        &raw mut cookie as *mut rt::c_void,
        array_cookie_start as *const rt::c_void,
        size_of::<__itanium_array_cookie>(),
    );
    cookie.__element_count
}

pub unsafe fn __get_array_cookie_unique_ptr_Extern_destroyer(__ptr: *const unique_ptr_Extern_destroyer) -> usize {
    let array_cookie_start: *const i8 =
        (__ptr as *const i8).offset((size_of::<__itanium_array_cookie>() as isize).wrapping_neg());
    let mut cookie = rt::room!(__itanium_array_cookie);
    // This is necessary to avoid violating strict aliasing. It's valid because _ArrayCookie is an
    // implicit lifetime type.
    rt::memcpy_inline(
        &raw mut cookie as *mut rt::c_void,
        array_cookie_start as *const rt::c_void,
        size_of::<__itanium_array_cookie>(),
    );
    cookie.__element_count
}

pub unsafe fn __get_array_cookie_unique_ptr_ExternType_destroyer(
    __ptr: *const unique_ptr_ExternType_destroyer,
) -> usize {
    let array_cookie_start: *const i8 =
        (__ptr as *const i8).offset((size_of::<__itanium_array_cookie>() as isize).wrapping_neg());
    let mut cookie = rt::room!(__itanium_array_cookie);
    // This is necessary to avoid violating strict aliasing. It's valid because _ArrayCookie is an
    // implicit lifetime type.
    rt::memcpy_inline(
        &raw mut cookie as *mut rt::c_void,
        array_cookie_start as *const rt::c_void,
        size_of::<__itanium_array_cookie>(),
    );
    cookie.__element_count
}

pub unsafe fn __get_array_cookie_unique_ptr_Frame_destroyer(__ptr: *const unique_ptr_Frame_destroyer) -> usize {
    let array_cookie_start: *const i8 =
        (__ptr as *const i8).offset((size_of::<__itanium_array_cookie>() as isize).wrapping_neg());
    let mut cookie = rt::room!(__itanium_array_cookie);
    // This is necessary to avoid violating strict aliasing. It's valid because _ArrayCookie is an
    // implicit lifetime type.
    rt::memcpy_inline(
        &raw mut cookie as *mut rt::c_void,
        array_cookie_start as *const rt::c_void,
        size_of::<__itanium_array_cookie>(),
    );
    cookie.__element_count
}

pub unsafe fn __get_array_cookie_unique_ptr_FuncType_destroyer(__ptr: *const unique_ptr_FuncType_destroyer) -> usize {
    let array_cookie_start: *const i8 =
        (__ptr as *const i8).offset((size_of::<__itanium_array_cookie>() as isize).wrapping_neg());
    let mut cookie = rt::room!(__itanium_array_cookie);
    // This is necessary to avoid violating strict aliasing. It's valid because _ArrayCookie is an
    // implicit lifetime type.
    rt::memcpy_inline(
        &raw mut cookie as *mut rt::c_void,
        array_cookie_start as *const rt::c_void,
        size_of::<__itanium_array_cookie>(),
    );
    cookie.__element_count
}

pub unsafe fn __get_array_cookie_unique_ptr_GlobalType_destroyer(
    __ptr: *const unique_ptr_GlobalType_destroyer,
) -> usize {
    let array_cookie_start: *const i8 =
        (__ptr as *const i8).offset((size_of::<__itanium_array_cookie>() as isize).wrapping_neg());
    let mut cookie = rt::room!(__itanium_array_cookie);
    // This is necessary to avoid violating strict aliasing. It's valid because _ArrayCookie is an
    // implicit lifetime type.
    rt::memcpy_inline(
        &raw mut cookie as *mut rt::c_void,
        array_cookie_start as *const rt::c_void,
        size_of::<__itanium_array_cookie>(),
    );
    cookie.__element_count
}

pub unsafe fn __get_array_cookie_unique_ptr_ImportType_destroyer(
    __ptr: *const unique_ptr_ImportType_destroyer,
) -> usize {
    let array_cookie_start: *const i8 =
        (__ptr as *const i8).offset((size_of::<__itanium_array_cookie>() as isize).wrapping_neg());
    let mut cookie = rt::room!(__itanium_array_cookie);
    // This is necessary to avoid violating strict aliasing. It's valid because _ArrayCookie is an
    // implicit lifetime type.
    rt::memcpy_inline(
        &raw mut cookie as *mut rt::c_void,
        array_cookie_start as *const rt::c_void,
        size_of::<__itanium_array_cookie>(),
    );
    cookie.__element_count
}

pub unsafe fn __get_array_cookie_unique_ptr_MemoryType_destroyer(
    __ptr: *const unique_ptr_MemoryType_destroyer,
) -> usize {
    let array_cookie_start: *const i8 =
        (__ptr as *const i8).offset((size_of::<__itanium_array_cookie>() as isize).wrapping_neg());
    let mut cookie = rt::room!(__itanium_array_cookie);
    // This is necessary to avoid violating strict aliasing. It's valid because _ArrayCookie is an
    // implicit lifetime type.
    rt::memcpy_inline(
        &raw mut cookie as *mut rt::c_void,
        array_cookie_start as *const rt::c_void,
        size_of::<__itanium_array_cookie>(),
    );
    cookie.__element_count
}

pub unsafe fn __get_array_cookie_unique_ptr_TableType_destroyer(__ptr: *const unique_ptr_TableType_destroyer) -> usize {
    let array_cookie_start: *const i8 =
        (__ptr as *const i8).offset((size_of::<__itanium_array_cookie>() as isize).wrapping_neg());
    let mut cookie = rt::room!(__itanium_array_cookie);
    // This is necessary to avoid violating strict aliasing. It's valid because _ArrayCookie is an
    // implicit lifetime type.
    rt::memcpy_inline(
        &raw mut cookie as *mut rt::c_void,
        array_cookie_start as *const rt::c_void,
        size_of::<__itanium_array_cookie>(),
    );
    cookie.__element_count
}

pub unsafe fn __get_array_cookie_unique_ptr_ValType_destroyer(__ptr: *const unique_ptr_ValType_destroyer) -> usize {
    let array_cookie_start: *const i8 =
        (__ptr as *const i8).offset((size_of::<__itanium_array_cookie>() as isize).wrapping_neg());
    let mut cookie = rt::room!(__itanium_array_cookie);
    // This is necessary to avoid violating strict aliasing. It's valid because _ArrayCookie is an
    // implicit lifetime type.
    rt::memcpy_inline(
        &raw mut cookie as *mut rt::c_void,
        array_cookie_start as *const rt::c_void,
        size_of::<__itanium_array_cookie>(),
    );
    cookie.__element_count
}

pub unsafe fn __get_array_cookie_Val(__ptr: *const Val) -> usize {
    let array_cookie_start: *const i8 =
        (__ptr as *const i8).offset((size_of::<__itanium_array_cookie>() as isize).wrapping_neg());
    let mut cookie = rt::room!(__itanium_array_cookie);
    // This is necessary to avoid violating strict aliasing. It's valid because _ArrayCookie is an
    // implicit lifetime type.
    rt::memcpy_inline(
        &raw mut cookie as *mut rt::c_void,
        array_cookie_start as *const rt::c_void,
        size_of::<__itanium_array_cookie>(),
    );
    cookie.__element_count
}
