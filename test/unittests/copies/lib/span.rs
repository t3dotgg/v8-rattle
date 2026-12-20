// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===---------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/span

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::include::v8_local_handle::{Local_String_, MaybeLocal_Value};
use crate::lib::__fwd::span::dynamic_extent;
use crate::lib::__iterator::wrap_iter::__wrap_iter_usize_ptr;
use crate::lib::__ranges::data::data;
use crate::lib::__ranges::size::size;
use crate::lib::array::array_i32_3;
use crate::lib::string_view::string_view;
use crate::src::base::vector::{Vector_const_i32, Vector_const_u8, Vector_i32, Vector_u8};
use crate::src::common::simd128::Simd128;
use crate::src::compiler::turboshaft::index::V_Word32;
use crate::src::copies::lib::__iterator::wrap_iter::{
    __Cr___wrap_iter_const_u16_ptr_b8fd7, __Cr___wrap_iter_u16_ptr_d44c5, __wrap_iter_const_f32_ptr,
    __wrap_iter_const_f64_ptr, __wrap_iter_const_i32_ptr, __wrap_iter_const_u32_ptr, __wrap_iter_const_u8_ptr,
    __wrap_iter_const_usize_ptr, __wrap_iter_f32_ptr, __wrap_iter_f64_ptr, __wrap_iter_i32_ptr, __wrap_iter_isize_ptr,
    __wrap_iter_u32_ptr, __wrap_iter_u8_ptr, op_sub_i32_ptr,
};
use crate::src::copies::lib::__memory::pointer_traits::{
    to_address_i32, to_address_u16, to_address_u32, to_address_u8, to_address_usize,
};
use crate::src::copies::lib::__vector::vector::vector_i32;
use crate::src::copies::lib::array::{array_i32_10, array_string_view_1};
use crate::src::copies::lib::span::{
    span_CharacterRange, span_MaybeLocal_Value, span_const_Local_String_, span_const_f32, span_const_f64,
    span_const_i32, span_const_string_view, span_const_u16, span_const_u32, span_const_u8, span_const_usize, span_i32,
    span_u16, span_u32, span_u8, span_usize,
};
use crate::src::regexp::regexp_ast::CharacterRange;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::wasm_debug::DebugSideTable_Entry_Value;
use crate::src::wasm::wasm_module_builder::ZoneBuffer;
use crate::test_::common::copies::lib::__iterator::wrap_iter::__wrap_iter_const_isize_ptr;
use crate::test_::unittests::base::hashing_unittest::Foo;
use crate::test_::unittests::base::small_vector_unittest::NonTrivial_i32;
use crate::test_::unittests::compiler::run_variables_unittest::TestCase;
use crate::test_::unittests::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_const_Foo_ptr, __wrap_iter_const_NonTrivial_i32_ptr, __wrap_iter_const_i16_ptr,
    __wrap_iter_const_i64_ptr, __wrap_iter_const_i8_ptr, __wrap_iter_const_u64_ptr, __wrap_iter_i16_ptr,
    __wrap_iter_i64_ptr, __wrap_iter_i8_ptr, __wrap_iter_u64_ptr,
};
use crate::test_::unittests::copies::lib::__memory::pointer_traits::{
    __Cr_to_address_Entry_Entry_ptr_183_01f4e, __Cr_to_address_Entry_Entry_ptr_183_713fc,
    __Cr_to_address_Entry_Entry_ptr_183_ca21a, __Cr_to_address_LogEntry_LogEntry_ptr_183_3f323,
    __Cr_to_address_LogEntry_LogEntry_ptr_183_65545, __Cr_to_address_const_Snapshot_Snapshot_ptr_183_41216,
    __Cr_to_address_const_Snapshot_Snapshot_ptr_183_d3eb5, to_address_FMOperation, to_address_Float32, to_address_Foo,
    to_address_Local_String_, to_address_NonTrivial_i32, to_address_Simd128, to_address___wrap_iter_i32_ptr,
    to_address_const_FMOperation, to_address_const_FMOperation_f32, to_address_const_FMOperation_f64,
    to_address_const_Float32, to_address_const_PrecomputedFixed, to_address_const_PrecomputedPrecision,
    to_address_const_PrecomputedShortest, to_address_const_Simd128, to_address_const_V_Word32, to_address_const_Value,
    to_address_const_i16, to_address_const_i8, to_address_const_isize, to_address_f32, to_address_f64, to_address_i16,
    to_address_i32_ptr, to_address_i64, to_address_i8, to_address_isize, to_address_u64,
};
use crate::test_::unittests::copies::lib::__vector::vector::vector_Local_String_;
use crate::test_::unittests::copies::lib::array::{
    array_CharacterRange_1, array_TestCase_11, array_TestCase_6, array_i32_0, array_i8_2048, array_i8_3072,
    array_i8_4096, array_i8_80, array_u16_10, array_u8_256,
};
use crate::test_::unittests::copies::src::base::vector::Vector_NonTrivial_i32;
use crate::test_::unittests::copies::src::compiler::turboshaft::layered_hash_map::{
    turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_73d97,
    turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_eedc8,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::snapshot_table::{
    SnapshotTable_bool_KeyData_LogEntry, SnapshotTable_bool_KeyData_Snapshot, SnapshotTable_i32_LogEntry,
    SnapshotTable_i32_Snapshot,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer_c194_Entry;
use crate::test_::unittests::gay_fixed::PrecomputedFixed;
use crate::test_::unittests::gay_precision::PrecomputedPrecision;
use crate::test_::unittests::gay_shortest::PrecomputedShortest;
use crate::test_::unittests::wasm::run_wasm_f16_unittest::FMOperation;
use crate::test_::unittests::wasm::run_wasm_relaxed_simd_unittest::{FMOperation_f32, FMOperation_f64};
use crate::test_::unittests::wasm::run_wasm_simd_unittest::SwizzleTestArgs;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_f64_128 {
    pub __data_: *const f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_f32_128 {
    pub __data_: *const f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_i32_128 {
    pub __data_: *const i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_i32_3 {
    pub __data_: *const i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_i64_128 {
    pub __data_: *const i64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_isize_128 {
    pub __data_: *const isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_i16_128 {
    pub __data_: *const i16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_i8_128 {
    pub __data_: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_u8_128 {
    pub __data_: *const u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_u32_128 {
    pub __data_: *const u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_u64_128 {
    pub __data_: *const u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_usize_128 {
    pub __data_: *const usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_u16_128 {
    pub __data_: *const u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_f64_0 {
    pub __data_: *mut f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_f64_128 {
    pub __data_: *mut f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_f32_0 {
    pub __data_: *mut f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_f32_128 {
    pub __data_: *mut f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_i32_0 {
    pub __data_: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_i32_128 {
    pub __data_: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_i32_3 {
    pub __data_: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_i64_0 {
    pub __data_: *mut i64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_i64_128 {
    pub __data_: *mut i64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_isize_0 {
    pub __data_: *mut isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_isize_128 {
    pub __data_: *mut isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_i16_0 {
    pub __data_: *mut i16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_i16_128 {
    pub __data_: *mut i16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_i8_0 {
    pub __data_: *mut i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_i8_128 {
    pub __data_: *mut i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_u8_0 {
    pub __data_: *mut u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_u8_128 {
    pub __data_: *mut u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_u32_0 {
    pub __data_: *mut u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_u32_128 {
    pub __data_: *mut u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_u64_0 {
    pub __data_: *mut u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_u64_128 {
    pub __data_: *mut u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_usize_0 {
    pub __data_: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_usize_128 {
    pub __data_: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_u16_0 {
    pub __data_: *mut u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_u16_128 {
    pub __data_: *mut u16,
}

impl span_f64_0 {
    #[inline]
    pub unsafe fn new_f64_ptr(__first: *mut f64, __count: usize) -> Self {
        let this = Self { __data_: to_address_f64(__first) };
        rt::check!(0 == __count, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:261: libc++ Hardening assertion _Extent == __count failed: size mismatch in span's constructor (iterator, len)\n".as_ptr()));
        rt::check!(__count == 0 || !to_address_f64(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:263: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_f32_0 {
    #[inline]
    pub unsafe fn new_f32_ptr(__first: *mut f32, __count: usize) -> Self {
        let this = Self { __data_: to_address_f32(__first) };
        rt::check!(0 == __count, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:261: libc++ Hardening assertion _Extent == __count failed: size mismatch in span's constructor (iterator, len)\n".as_ptr()));
        rt::check!(__count == 0 || !to_address_f32(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:263: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_i32_0 {
    #[inline]
    pub unsafe fn new_i32_ptr(__first: *mut i32, __count: usize) -> Self {
        let this = Self { __data_: to_address_i32(__first) };
        rt::check!(0 == __count, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:261: libc++ Hardening assertion _Extent == __count failed: size mismatch in span's constructor (iterator, len)\n".as_ptr()));
        rt::check!(__count == 0 || !to_address_i32(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:263: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_i64_0 {
    #[inline]
    pub unsafe fn new_i64_ptr(__first: *mut i64, __count: usize) -> Self {
        let this = Self { __data_: to_address_i64(__first) };
        rt::check!(0 == __count, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:261: libc++ Hardening assertion _Extent == __count failed: size mismatch in span's constructor (iterator, len)\n".as_ptr()));
        rt::check!(__count == 0 || !to_address_i64(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:263: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_isize_0 {
    #[inline]
    pub unsafe fn new_isize_ptr(__first: *mut isize, __count: usize) -> Self {
        let this = Self { __data_: to_address_isize(__first) };
        rt::check!(0 == __count, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:261: libc++ Hardening assertion _Extent == __count failed: size mismatch in span's constructor (iterator, len)\n".as_ptr()));
        rt::check!(__count == 0 || !to_address_isize(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:263: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_i16_0 {
    #[inline]
    pub unsafe fn new_i16_ptr(__first: *mut i16, __count: usize) -> Self {
        let this = Self { __data_: to_address_i16(__first) };
        rt::check!(0 == __count, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:261: libc++ Hardening assertion _Extent == __count failed: size mismatch in span's constructor (iterator, len)\n".as_ptr()));
        rt::check!(__count == 0 || !to_address_i16(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:263: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_i8_0 {
    #[inline]
    pub unsafe fn new_i8_ptr(__first: *mut i8, __count: usize) -> Self {
        let this = Self { __data_: to_address_i8(__first) };
        rt::check!(0 == __count, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:261: libc++ Hardening assertion _Extent == __count failed: size mismatch in span's constructor (iterator, len)\n".as_ptr()));
        rt::check!(__count == 0 || !to_address_i8(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:263: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_u8_0 {
    #[inline]
    pub unsafe fn new_u8_ptr(__first: *mut u8, __count: usize) -> Self {
        let this = Self { __data_: to_address_u8(__first) };
        rt::check!(0 == __count, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:261: libc++ Hardening assertion _Extent == __count failed: size mismatch in span's constructor (iterator, len)\n".as_ptr()));
        rt::check!(__count == 0 || !to_address_u8(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:263: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_u32_0 {
    #[inline]
    pub unsafe fn new_u32_ptr(__first: *mut u32, __count: usize) -> Self {
        let this = Self { __data_: to_address_u32(__first) };
        rt::check!(0 == __count, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:261: libc++ Hardening assertion _Extent == __count failed: size mismatch in span's constructor (iterator, len)\n".as_ptr()));
        rt::check!(__count == 0 || !to_address_u32(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:263: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_u64_0 {
    #[inline]
    pub unsafe fn new_u64_ptr(__first: *mut u64, __count: usize) -> Self {
        let this = Self { __data_: to_address_u64(__first) };
        rt::check!(0 == __count, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:261: libc++ Hardening assertion _Extent == __count failed: size mismatch in span's constructor (iterator, len)\n".as_ptr()));
        rt::check!(__count == 0 || !to_address_u64(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:263: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_usize_0 {
    #[inline]
    pub unsafe fn new_usize_ptr(__first: *mut usize, __count: usize) -> Self {
        let this = Self { __data_: to_address_usize(__first) };
        rt::check!(0 == __count, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:261: libc++ Hardening assertion _Extent == __count failed: size mismatch in span's constructor (iterator, len)\n".as_ptr()));
        rt::check!(__count == 0 || !to_address_usize(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:263: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_u16_0 {
    #[inline]
    pub unsafe fn new_u16_ptr(__first: *mut u16, __count: usize) -> Self {
        let this = Self { __data_: to_address_u16(__first) };
        rt::check!(0 == __count, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:261: libc++ Hardening assertion _Extent == __count failed: size mismatch in span's constructor (iterator, len)\n".as_ptr()));
        rt::check!(__count == 0 || !to_address_u16(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:263: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_f64_128 {
    #[inline]
    pub unsafe fn new(__arr: *const [f64; 128]) -> Self { Self { __data_: __arr as *const f64 } }
}

impl span_const_f32_128 {
    #[inline]
    pub unsafe fn new(__arr: *const [f32; 128]) -> Self { Self { __data_: __arr as *const f32 } }
}

impl span_const_i32_128 {
    #[inline]
    pub unsafe fn new(__arr: *const [i32; 128]) -> Self { Self { __data_: __arr as *const i32 } }
}

impl span_const_i32_3 {
    #[inline]
    pub unsafe fn new(__arr: *const [i32; 3]) -> Self { Self { __data_: __arr as *const i32 } }
}

impl span_const_i64_128 {
    #[inline]
    pub unsafe fn new(__arr: *const [i64; 128]) -> Self { Self { __data_: __arr as *const i64 } }
}

impl span_const_isize_128 {
    #[inline]
    pub unsafe fn new(__arr: *const [isize; 128]) -> Self { Self { __data_: __arr as *const isize } }
}

impl span_const_i16_128 {
    #[inline]
    pub unsafe fn new(__arr: *const [i16; 128]) -> Self { Self { __data_: __arr as *const i16 } }
}

impl span_const_i8_128 {
    #[inline]
    pub unsafe fn new(__arr: *const [i8; 128]) -> Self { Self { __data_: __arr as *const i8 } }
}

impl span_const_u8_128 {
    #[inline]
    pub unsafe fn new(__arr: *const [u8; 128]) -> Self { Self { __data_: __arr as *const u8 } }
}

impl span_const_u32_128 {
    #[inline]
    pub unsafe fn new(__arr: *const [u32; 128]) -> Self { Self { __data_: __arr as *const u32 } }
}

impl span_const_u64_128 {
    #[inline]
    pub unsafe fn new(__arr: *const [u64; 128]) -> Self { Self { __data_: __arr as *const u64 } }
}

impl span_const_usize_128 {
    #[inline]
    pub unsafe fn new(__arr: *const [usize; 128]) -> Self { Self { __data_: __arr as *const usize } }
}

impl span_const_u16_128 {
    #[inline]
    pub unsafe fn new(__arr: *const [u16; 128]) -> Self { Self { __data_: __arr as *const u16 } }
}

impl span_f64_128 {
    #[inline]
    pub unsafe fn new(__arr: *mut [f64; 128]) -> Self { Self { __data_: __arr as *mut f64 } }
}

impl span_f32_128 {
    #[inline]
    pub unsafe fn new(__arr: *mut [f32; 128]) -> Self { Self { __data_: __arr as *mut f32 } }
}

impl span_i32_128 {
    #[inline]
    pub unsafe fn new(__arr: *mut [i32; 128]) -> Self { Self { __data_: __arr as *mut i32 } }
}

impl span_i32_3 {
    #[inline]
    pub unsafe fn new(__arr: *mut [i32; 3]) -> Self { Self { __data_: __arr as *mut i32 } }
}

impl span_i64_128 {
    #[inline]
    pub unsafe fn new(__arr: *mut [i64; 128]) -> Self { Self { __data_: __arr as *mut i64 } }
}

impl span_isize_128 {
    #[inline]
    pub unsafe fn new(__arr: *mut [isize; 128]) -> Self { Self { __data_: __arr as *mut isize } }
}

impl span_i16_128 {
    #[inline]
    pub unsafe fn new(__arr: *mut [i16; 128]) -> Self { Self { __data_: __arr as *mut i16 } }
}

impl span_i8_128 {
    #[inline]
    pub unsafe fn new(__arr: *mut [i8; 128]) -> Self { Self { __data_: __arr as *mut i8 } }
}

impl span_u8_128 {
    #[inline]
    pub unsafe fn new(__arr: *mut [u8; 128]) -> Self { Self { __data_: __arr as *mut u8 } }
}

impl span_u32_128 {
    #[inline]
    pub unsafe fn new(__arr: *mut [u32; 128]) -> Self { Self { __data_: __arr as *mut u32 } }
}

impl span_u64_128 {
    #[inline]
    pub unsafe fn new(__arr: *mut [u64; 128]) -> Self { Self { __data_: __arr as *mut u64 } }
}

impl span_usize_128 {
    #[inline]
    pub unsafe fn new(__arr: *mut [usize; 128]) -> Self { Self { __data_: __arr as *mut usize } }
}

impl span_u16_128 {
    #[inline]
    pub unsafe fn new(__arr: *mut [u16; 128]) -> Self { Self { __data_: __arr as *mut u16 } }
}

impl span_const_f64_128 {
    #[inline]
    pub unsafe fn size(self) -> usize { 128 }
}

impl span_const_f32_128 {
    #[inline]
    pub unsafe fn size(self) -> usize { 128 }
}

impl span_const_i32_128 {
    #[inline]
    pub unsafe fn size(self) -> usize { 128 }
}

impl span_const_i32_3 {
    #[inline]
    pub unsafe fn size(self) -> usize { 3 }
}

impl span_const_i64_128 {
    #[inline]
    pub unsafe fn size(self) -> usize { 128 }
}

impl span_const_isize_128 {
    #[inline]
    pub unsafe fn size(self) -> usize { 128 }
}

impl span_const_i16_128 {
    #[inline]
    pub unsafe fn size(self) -> usize { 128 }
}

impl span_const_i8_128 {
    #[inline]
    pub unsafe fn size(self) -> usize { 128 }
}

impl span_const_u8_128 {
    #[inline]
    pub unsafe fn size(self) -> usize { 128 }
}

impl span_const_u32_128 {
    #[inline]
    pub unsafe fn size(self) -> usize { 128 }
}

impl span_const_u64_128 {
    #[inline]
    pub unsafe fn size(self) -> usize { 128 }
}

impl span_const_usize_128 {
    #[inline]
    pub unsafe fn size(self) -> usize { 128 }
}

impl span_const_u16_128 {
    #[inline]
    pub unsafe fn size(self) -> usize { 128 }
}

impl span_f64_0 {
    #[inline]
    pub unsafe fn size(self) -> usize { 0 }
}

impl span_f64_128 {
    #[inline]
    pub unsafe fn size(self) -> usize { 128 }
}

impl span_f32_0 {
    #[inline]
    pub unsafe fn size(self) -> usize { 0 }
}

impl span_f32_128 {
    #[inline]
    pub unsafe fn size(self) -> usize { 128 }
}

impl span_i32_0 {
    #[inline]
    pub unsafe fn size(self) -> usize { 0 }
}

impl span_i32_128 {
    #[inline]
    pub unsafe fn size(self) -> usize { 128 }
}

impl span_i32_3 {
    #[inline]
    pub unsafe fn size(self) -> usize { 3 }
}

impl span_i64_0 {
    #[inline]
    pub unsafe fn size(self) -> usize { 0 }
}

impl span_i64_128 {
    #[inline]
    pub unsafe fn size(self) -> usize { 128 }
}

impl span_isize_0 {
    #[inline]
    pub unsafe fn size(self) -> usize { 0 }
}

impl span_isize_128 {
    #[inline]
    pub unsafe fn size(self) -> usize { 128 }
}

impl span_i16_0 {
    #[inline]
    pub unsafe fn size(self) -> usize { 0 }
}

impl span_i16_128 {
    #[inline]
    pub unsafe fn size(self) -> usize { 128 }
}

impl span_i8_0 {
    #[inline]
    pub unsafe fn size(self) -> usize { 0 }
}

impl span_i8_128 {
    #[inline]
    pub unsafe fn size(self) -> usize { 128 }
}

impl span_u8_0 {
    #[inline]
    pub unsafe fn size(self) -> usize { 0 }
}

impl span_u8_128 {
    #[inline]
    pub unsafe fn size(self) -> usize { 128 }
}

impl span_u32_0 {
    #[inline]
    pub unsafe fn size(self) -> usize { 0 }
}

impl span_u32_128 {
    #[inline]
    pub unsafe fn size(self) -> usize { 128 }
}

impl span_u64_0 {
    #[inline]
    pub unsafe fn size(self) -> usize { 0 }
}

impl span_u64_128 {
    #[inline]
    pub unsafe fn size(self) -> usize { 128 }
}

impl span_usize_0 {
    #[inline]
    pub unsafe fn size(self) -> usize { 0 }
}

impl span_usize_128 {
    #[inline]
    pub unsafe fn size(self) -> usize { 128 }
}

impl span_u16_0 {
    #[inline]
    pub unsafe fn size(self) -> usize { 0 }
}

impl span_u16_128 {
    #[inline]
    pub unsafe fn size(self) -> usize { 128 }
}

impl span_const_f64_128 {
    #[inline]
    pub unsafe fn data(self) -> *const f64 { self.__data_ }
}

impl span_const_f32_128 {
    #[inline]
    pub unsafe fn data(self) -> *const f32 { self.__data_ }
}

impl span_const_i32_128 {
    #[inline]
    pub unsafe fn data(self) -> *const i32 { self.__data_ }
}

impl span_const_i32_3 {
    #[inline]
    pub unsafe fn data(self) -> *const i32 { self.__data_ }
}

impl span_const_i64_128 {
    #[inline]
    pub unsafe fn data(self) -> *const i64 { self.__data_ }
}

impl span_const_isize_128 {
    #[inline]
    pub unsafe fn data(self) -> *const isize { self.__data_ }
}

impl span_const_i16_128 {
    #[inline]
    pub unsafe fn data(self) -> *const i16 { self.__data_ }
}

impl span_const_i8_128 {
    #[inline]
    pub unsafe fn data(self) -> *const i8 { self.__data_ }
}

impl span_const_u8_128 {
    #[inline]
    pub unsafe fn data(self) -> *const u8 { self.__data_ }
}

impl span_const_u32_128 {
    #[inline]
    pub unsafe fn data(self) -> *const u32 { self.__data_ }
}

impl span_const_u64_128 {
    #[inline]
    pub unsafe fn data(self) -> *const u64 { self.__data_ }
}

impl span_const_usize_128 {
    #[inline]
    pub unsafe fn data(self) -> *const usize { self.__data_ }
}

impl span_const_u16_128 {
    #[inline]
    pub unsafe fn data(self) -> *const u16 { self.__data_ }
}

impl span_f64_0 {
    #[inline]
    pub unsafe fn data(self) -> *mut f64 { self.__data_ }
}

impl span_f64_128 {
    #[inline]
    pub unsafe fn data(self) -> *mut f64 { self.__data_ }
}

impl span_f32_0 {
    #[inline]
    pub unsafe fn data(self) -> *mut f32 { self.__data_ }
}

impl span_f32_128 {
    #[inline]
    pub unsafe fn data(self) -> *mut f32 { self.__data_ }
}

impl span_i32_0 {
    #[inline]
    pub unsafe fn data(self) -> *mut i32 { self.__data_ }
}

impl span_i32_128 {
    #[inline]
    pub unsafe fn data(self) -> *mut i32 { self.__data_ }
}

impl span_i32_3 {
    #[inline]
    pub unsafe fn data(self) -> *mut i32 { self.__data_ }
}

impl span_i64_0 {
    #[inline]
    pub unsafe fn data(self) -> *mut i64 { self.__data_ }
}

impl span_i64_128 {
    #[inline]
    pub unsafe fn data(self) -> *mut i64 { self.__data_ }
}

impl span_isize_0 {
    #[inline]
    pub unsafe fn data(self) -> *mut isize { self.__data_ }
}

impl span_isize_128 {
    #[inline]
    pub unsafe fn data(self) -> *mut isize { self.__data_ }
}

impl span_i16_0 {
    #[inline]
    pub unsafe fn data(self) -> *mut i16 { self.__data_ }
}

impl span_i16_128 {
    #[inline]
    pub unsafe fn data(self) -> *mut i16 { self.__data_ }
}

impl span_i8_0 {
    #[inline]
    pub unsafe fn data(self) -> *mut i8 { self.__data_ }
}

impl span_i8_128 {
    #[inline]
    pub unsafe fn data(self) -> *mut i8 { self.__data_ }
}

impl span_u8_0 {
    #[inline]
    pub unsafe fn data(self) -> *mut u8 { self.__data_ }
}

impl span_u8_128 {
    #[inline]
    pub unsafe fn data(self) -> *mut u8 { self.__data_ }
}

impl span_u32_0 {
    #[inline]
    pub unsafe fn data(self) -> *mut u32 { self.__data_ }
}

impl span_u32_128 {
    #[inline]
    pub unsafe fn data(self) -> *mut u32 { self.__data_ }
}

impl span_u64_0 {
    #[inline]
    pub unsafe fn data(self) -> *mut u64 { self.__data_ }
}

impl span_u64_128 {
    #[inline]
    pub unsafe fn data(self) -> *mut u64 { self.__data_ }
}

impl span_usize_0 {
    #[inline]
    pub unsafe fn data(self) -> *mut usize { self.__data_ }
}

impl span_usize_128 {
    #[inline]
    pub unsafe fn data(self) -> *mut usize { self.__data_ }
}

impl span_u16_0 {
    #[inline]
    pub unsafe fn data(self) -> *mut u16 { self.__data_ }
}

impl span_u16_128 {
    #[inline]
    pub unsafe fn data(self) -> *mut u16 { self.__data_ }
}

impl span_const_f64_128 {
    // [span.iter], span iterator support
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_const_f64_ptr { __wrap_iter_const_f64_ptr::new(self.data()) }
}

impl span_const_f32_128 {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_const_f32_ptr { __wrap_iter_const_f32_ptr::new(self.data()) }
}

impl span_const_i32_128 {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_const_i32_ptr { __wrap_iter_const_i32_ptr::new(self.data()) }
}

impl span_const_i64_128 {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_const_i64_ptr { __wrap_iter_const_i64_ptr::new(self.data()) }
}

impl span_const_isize_128 {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_const_isize_ptr { __wrap_iter_const_isize_ptr::new(self.data()) }
}

impl span_const_i16_128 {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_const_i16_ptr { __wrap_iter_const_i16_ptr::new(self.data()) }
}

impl span_const_i8_128 {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_const_i8_ptr { __wrap_iter_const_i8_ptr::new(self.data()) }
}

impl span_const_u8_128 {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_const_u8_ptr { __wrap_iter_const_u8_ptr::new(self.data()) }
}

impl span_const_u32_128 {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_const_u32_ptr { __wrap_iter_const_u32_ptr::new(self.data()) }
}

impl span_const_u64_128 {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_const_u64_ptr { __wrap_iter_const_u64_ptr::new(self.data()) }
}

impl span_const_usize_128 {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_const_usize_ptr { __wrap_iter_const_usize_ptr::new(self.data()) }
}

impl span_const_u16_128 {
    #[inline]
    pub unsafe fn begin(self) -> __Cr___wrap_iter_const_u16_ptr_b8fd7 {
        __Cr___wrap_iter_const_u16_ptr_b8fd7::new(self.data())
    }
}

impl span_f64_0 {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_f64_ptr { __wrap_iter_f64_ptr::new(self.data()) }
}

impl span_f64_128 {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_f64_ptr { __wrap_iter_f64_ptr::new(self.data()) }
}

impl span_f32_0 {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_f32_ptr { __wrap_iter_f32_ptr::new(self.data()) }
}

impl span_f32_128 {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_f32_ptr { __wrap_iter_f32_ptr::new(self.data()) }
}

impl span_i32_0 {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_i32_ptr { __wrap_iter_i32_ptr::new(self.data()) }
}

impl span_i32_128 {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_i32_ptr { __wrap_iter_i32_ptr::new(self.data()) }
}

impl span_i64_0 {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_i64_ptr { __wrap_iter_i64_ptr::new(self.data()) }
}

impl span_i64_128 {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_i64_ptr { __wrap_iter_i64_ptr::new(self.data()) }
}

impl span_isize_0 {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_isize_ptr { __wrap_iter_isize_ptr::new(self.data()) }
}

impl span_isize_128 {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_isize_ptr { __wrap_iter_isize_ptr::new(self.data()) }
}

impl span_i16_0 {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_i16_ptr { __wrap_iter_i16_ptr::new(self.data()) }
}

impl span_i16_128 {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_i16_ptr { __wrap_iter_i16_ptr::new(self.data()) }
}

impl span_i8_0 {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_i8_ptr { __wrap_iter_i8_ptr::new(self.data()) }
}

impl span_i8_128 {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_i8_ptr { __wrap_iter_i8_ptr::new(self.data()) }
}

impl span_u8_0 {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_u8_ptr { __wrap_iter_u8_ptr::new(self.data()) }
}

impl span_u8_128 {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_u8_ptr { __wrap_iter_u8_ptr::new(self.data()) }
}

impl span_u32_0 {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_u32_ptr { __wrap_iter_u32_ptr::new_u32_ptr(self.data()) }
}

impl span_u32_128 {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_u32_ptr { __wrap_iter_u32_ptr::new_u32_ptr(self.data()) }
}

impl span_u64_0 {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_u64_ptr { __wrap_iter_u64_ptr::new(self.data()) }
}

impl span_u64_128 {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_u64_ptr { __wrap_iter_u64_ptr::new(self.data()) }
}

impl span_usize_0 {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_usize_ptr { __wrap_iter_usize_ptr::__Cr_new_usize_ptr_d20ed(self.data()) }
}

impl span_usize_128 {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_usize_ptr { __wrap_iter_usize_ptr::__Cr_new_usize_ptr_d20ed(self.data()) }
}

impl span_u16_0 {
    #[inline]
    pub unsafe fn begin(self) -> __Cr___wrap_iter_u16_ptr_d44c5 { __Cr___wrap_iter_u16_ptr_d44c5::new(self.data()) }
}

impl span_u16_128 {
    #[inline]
    pub unsafe fn begin(self) -> __Cr___wrap_iter_u16_ptr_d44c5 { __Cr___wrap_iter_u16_ptr_d44c5::new(self.data()) }
}

impl span_const_f64_128 {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_const_f64_ptr {
        __wrap_iter_const_f64_ptr::new(self.data().add(self.size()))
    }
}

impl span_const_f32_128 {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_const_f32_ptr {
        __wrap_iter_const_f32_ptr::new(self.data().add(self.size()))
    }
}

impl span_const_i32_128 {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_const_i32_ptr {
        __wrap_iter_const_i32_ptr::new(self.data().add(self.size()))
    }
}

impl span_const_i64_128 {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_const_i64_ptr {
        __wrap_iter_const_i64_ptr::new(self.data().add(self.size()))
    }
}

impl span_const_isize_128 {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_const_isize_ptr {
        __wrap_iter_const_isize_ptr::new(self.data().add(self.size()))
    }
}

impl span_const_i16_128 {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_const_i16_ptr {
        __wrap_iter_const_i16_ptr::new(self.data().add(self.size()))
    }
}

impl span_const_i8_128 {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_const_i8_ptr { __wrap_iter_const_i8_ptr::new(self.data().add(self.size())) }
}

impl span_const_u8_128 {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_const_u8_ptr { __wrap_iter_const_u8_ptr::new(self.data().add(self.size())) }
}

impl span_const_u32_128 {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_const_u32_ptr {
        __wrap_iter_const_u32_ptr::new(self.data().add(self.size()))
    }
}

impl span_const_u64_128 {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_const_u64_ptr {
        __wrap_iter_const_u64_ptr::new(self.data().add(self.size()))
    }
}

impl span_const_usize_128 {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_const_usize_ptr {
        __wrap_iter_const_usize_ptr::new(self.data().add(self.size()))
    }
}

impl span_const_u16_128 {
    #[inline]
    pub unsafe fn end(self) -> __Cr___wrap_iter_const_u16_ptr_b8fd7 {
        __Cr___wrap_iter_const_u16_ptr_b8fd7::new(self.data().add(self.size()))
    }
}

impl span_f64_0 {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_f64_ptr { __wrap_iter_f64_ptr::new(self.data().add(self.size())) }
}

impl span_f64_128 {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_f64_ptr { __wrap_iter_f64_ptr::new(self.data().add(self.size())) }
}

impl span_f32_0 {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_f32_ptr { __wrap_iter_f32_ptr::new(self.data().add(self.size())) }
}

impl span_f32_128 {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_f32_ptr { __wrap_iter_f32_ptr::new(self.data().add(self.size())) }
}

impl span_i32_0 {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_i32_ptr { __wrap_iter_i32_ptr::new(self.data().add(self.size())) }
}

impl span_i32_128 {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_i32_ptr { __wrap_iter_i32_ptr::new(self.data().add(self.size())) }
}

impl span_i64_0 {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_i64_ptr { __wrap_iter_i64_ptr::new(self.data().add(self.size())) }
}

impl span_i64_128 {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_i64_ptr { __wrap_iter_i64_ptr::new(self.data().add(self.size())) }
}

impl span_isize_0 {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_isize_ptr { __wrap_iter_isize_ptr::new(self.data().add(self.size())) }
}

impl span_isize_128 {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_isize_ptr { __wrap_iter_isize_ptr::new(self.data().add(self.size())) }
}

impl span_i16_0 {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_i16_ptr { __wrap_iter_i16_ptr::new(self.data().add(self.size())) }
}

impl span_i16_128 {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_i16_ptr { __wrap_iter_i16_ptr::new(self.data().add(self.size())) }
}

impl span_i8_0 {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_i8_ptr { __wrap_iter_i8_ptr::new(self.data().add(self.size())) }
}

impl span_i8_128 {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_i8_ptr { __wrap_iter_i8_ptr::new(self.data().add(self.size())) }
}

impl span_u8_0 {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_u8_ptr { __wrap_iter_u8_ptr::new(self.data().add(self.size())) }
}

impl span_u8_128 {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_u8_ptr { __wrap_iter_u8_ptr::new(self.data().add(self.size())) }
}

impl span_u32_0 {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_u32_ptr { __wrap_iter_u32_ptr::new_u32_ptr(self.data().add(self.size())) }
}

impl span_u32_128 {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_u32_ptr { __wrap_iter_u32_ptr::new_u32_ptr(self.data().add(self.size())) }
}

impl span_u64_0 {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_u64_ptr { __wrap_iter_u64_ptr::new(self.data().add(self.size())) }
}

impl span_u64_128 {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_u64_ptr { __wrap_iter_u64_ptr::new(self.data().add(self.size())) }
}

impl span_usize_0 {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_usize_ptr {
        __wrap_iter_usize_ptr::__Cr_new_usize_ptr_d20ed(self.data().add(self.size()))
    }
}

impl span_usize_128 {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_usize_ptr {
        __wrap_iter_usize_ptr::__Cr_new_usize_ptr_d20ed(self.data().add(self.size()))
    }
}

impl span_u16_0 {
    #[inline]
    pub unsafe fn end(self) -> __Cr___wrap_iter_u16_ptr_d44c5 {
        __Cr___wrap_iter_u16_ptr_d44c5::new(self.data().add(self.size()))
    }
}

impl span_u16_128 {
    #[inline]
    pub unsafe fn end(self) -> __Cr___wrap_iter_u16_ptr_d44c5 {
        __Cr___wrap_iter_u16_ptr_d44c5::new(self.data().add(self.size()))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_i64 {
    pub __data_: *const i64,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_isize {
    pub __data_: *const isize,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_i16 {
    pub __data_: *const i16,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_i8 {
    pub __data_: *const i8,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_u64 {
    pub __data_: *const u64,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_Foo {
    pub __data_: *const Foo,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_NonTrivial_i32 {
    pub __data_: *const NonTrivial_i32,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_PrecomputedFixed {
    pub __data_: *const PrecomputedFixed,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_PrecomputedPrecision {
    pub __data_: *const PrecomputedPrecision,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_PrecomputedShortest {
    pub __data_: *const PrecomputedShortest,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_Float32 {
    pub __data_: *const Float32,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_Simd128 {
    pub __data_: *const Simd128,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_TestCase {
    pub __data_: *const TestCase,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_const_Snapshot_3c66b {
    pub __data_: *const SnapshotTable_bool_KeyData_Snapshot,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_const_Snapshot_a62bf {
    pub __data_: *const SnapshotTable_i32_Snapshot,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_V_Word32 {
    pub __data_: *const V_Word32,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_Value {
    pub __data_: *const DebugSideTable_Entry_Value,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_FMOperation_f64 {
    pub __data_: *const FMOperation_f64,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_FMOperation_f32 {
    pub __data_: *const FMOperation_f32,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_FMOperation {
    pub __data_: *const FMOperation,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_SwizzleTestArgs {
    pub __data_: *const SwizzleTestArgs,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_f64 {
    pub __data_: *mut f64,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_f32 {
    pub __data_: *mut f32,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_i32_ptr {
    pub __data_: *mut *mut i32,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_i64 {
    pub __data_: *mut i64,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_isize {
    pub __data_: *mut isize,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_i16 {
    pub __data_: *mut i16,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_i8 {
    pub __data_: *mut i8,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_u64 {
    pub __data_: *mut u64,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_NonTrivial_i32 {
    pub __data_: *mut NonTrivial_i32,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_Float32 {
    pub __data_: *mut Float32,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_Simd128 {
    pub __data_: *mut Simd128,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_Entry_58b61 {
    pub __data_: *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_73d97,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_Entry_ee6c6 {
    pub __data_: *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_eedc8,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_LogEntry_eb12c {
    pub __data_: *mut SnapshotTable_bool_KeyData_LogEntry,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_LogEntry_ea8e8 {
    pub __data_: *mut SnapshotTable_i32_LogEntry,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_span_Entry_11a94 {
    pub __data_: *mut ValueNumberingReducer_c194_Entry,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_FMOperation {
    pub __data_: *mut FMOperation,
    pub __size_: usize,
}

impl crate::lib::span::span_i8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __data_: std::ptr::null_mut::<i8>(), __size_: 0 } }
}

impl span_const_f64 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __data_: std::ptr::null::<f64>(), __size_: 0 } }
}

impl span_const_f32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __data_: std::ptr::null::<f32>(), __size_: 0 } }
}

impl span_const_i64 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __data_: std::ptr::null::<i64>(), __size_: 0 } }
}

impl span_const_isize {
    #[inline]
    pub unsafe fn new() -> Self { Self { __data_: std::ptr::null::<isize>(), __size_: 0 } }
}

impl span_const_i16 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __data_: std::ptr::null::<i16>(), __size_: 0 } }
}

impl span_const_i8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __data_: std::ptr::null::<i8>(), __size_: 0 } }
}

impl span_const_u32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __data_: std::ptr::null::<u32>(), __size_: 0 } }
}

impl span_const_u64 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __data_: std::ptr::null::<u64>(), __size_: 0 } }
}

impl span_const_usize {
    #[inline]
    pub unsafe fn new() -> Self { Self { __data_: std::ptr::null::<usize>(), __size_: 0 } }
}

impl span_f64 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __data_: std::ptr::null_mut::<f64>(), __size_: 0 } }
}

impl span_f32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __data_: std::ptr::null_mut::<f32>(), __size_: 0 } }
}

impl span_i64 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __data_: std::ptr::null_mut::<i64>(), __size_: 0 } }
}

impl span_isize {
    #[inline]
    pub unsafe fn new() -> Self { Self { __data_: std::ptr::null_mut::<isize>(), __size_: 0 } }
}

impl span_i16 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __data_: std::ptr::null_mut::<i16>(), __size_: 0 } }
}

impl span_i8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __data_: std::ptr::null_mut::<i8>(), __size_: 0 } }
}

impl span_u32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __data_: std::ptr::null_mut::<u32>(), __size_: 0 } }
}

impl span_u64 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __data_: std::ptr::null_mut::<u64>(), __size_: 0 } }
}

impl span_usize {
    #[inline]
    pub unsafe fn new() -> Self { Self { __data_: std::ptr::null_mut::<usize>(), __size_: 0 } }
}

impl span_u16 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __data_: std::ptr::null_mut::<u16>(), __size_: 0 } }
}

impl __Cr_span_Entry_58b61 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __data_: std::ptr::null_mut::<turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_73d97>(),
            __size_: 0,
        }
    }
}

impl __Cr_span_Entry_ee6c6 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __data_: std::ptr::null_mut::<turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_eedc8>(),
            __size_: 0,
        }
    }
}

impl span_const_isize {
    #[inline]
    pub unsafe fn new_const_isize_ptr(__first: *const isize, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_isize(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_isize(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_i16 {
    #[inline]
    pub unsafe fn new_const_i16_ptr(__first: *const i16, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_i16(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_i16(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_i8 {
    #[inline]
    pub unsafe fn new_const_i8_ptr(__first: *const i8, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_i8(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_i8(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_u16 {
    #[inline]
    pub unsafe fn new_u16_ptr(__first: *mut u16, __count: usize) -> Self {
        let this = Self { __data_: to_address_u16(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_u16(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_Local_String_ {
    #[inline]
    pub unsafe fn new_Local_String__ptr(__first: *mut Local_String_, __count: usize) -> Self {
        let this = Self { __data_: to_address_Local_String_(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_Local_String_(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_Foo {
    #[inline]
    pub unsafe fn new_Foo_ptr(__first: *mut Foo, __count: usize) -> Self {
        let this = Self { __data_: to_address_Foo(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_Foo(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_PrecomputedFixed {
    #[inline]
    pub unsafe fn new_const_PrecomputedFixed_ptr(__first: *const PrecomputedFixed, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_PrecomputedFixed(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_PrecomputedFixed(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_PrecomputedPrecision {
    #[inline]
    pub unsafe fn new_const_PrecomputedPrecision_ptr(__first: *const PrecomputedPrecision, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_PrecomputedPrecision(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_PrecomputedPrecision(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_PrecomputedShortest {
    #[inline]
    pub unsafe fn new_const_PrecomputedShortest_ptr(__first: *const PrecomputedShortest, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_PrecomputedShortest(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_PrecomputedShortest(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_Float32 {
    #[inline]
    pub unsafe fn new_const_Float32_ptr(__first: *const Float32, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_Float32(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_Float32(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_Simd128 {
    #[inline]
    pub unsafe fn new_const_Simd128_ptr(__first: *const Simd128, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_Simd128(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_Simd128(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_const_Snapshot_3c66b {
    #[inline]
    pub unsafe fn new_const_Snapshot_ptr(__first: *const SnapshotTable_bool_KeyData_Snapshot, __count: usize) -> Self {
        let this = Self { __data_: __Cr_to_address_const_Snapshot_Snapshot_ptr_183_41216(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_const_Snapshot_Snapshot_ptr_183_41216(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_const_Snapshot_a62bf {
    #[inline]
    pub unsafe fn new_const_Snapshot_ptr(__first: *const SnapshotTable_i32_Snapshot, __count: usize) -> Self {
        let this = Self { __data_: __Cr_to_address_const_Snapshot_Snapshot_ptr_183_d3eb5(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_const_Snapshot_Snapshot_ptr_183_d3eb5(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_V_Word32 {
    #[inline]
    pub unsafe fn new_const_V_Word32_ptr(__first: *const V_Word32, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_V_Word32(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_V_Word32(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_Value {
    #[inline]
    pub unsafe fn new_const_Value_ptr(__first: *const DebugSideTable_Entry_Value, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_Value(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_Value(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_FMOperation_f64 {
    #[inline]
    pub unsafe fn new_const_FMOperation_f64_ptr(__first: *const FMOperation_f64, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_FMOperation_f64(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_FMOperation_f64(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_FMOperation_f32 {
    #[inline]
    pub unsafe fn new_const_FMOperation_f32_ptr(__first: *const FMOperation_f32, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_FMOperation_f32(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_FMOperation_f32(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_FMOperation {
    #[inline]
    pub unsafe fn new_const_FMOperation_ptr(__first: *const FMOperation, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_FMOperation(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_FMOperation(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_i32_ptr {
    #[inline]
    pub unsafe fn new_i32_ptr_ptr(__first: *mut *mut i32, __count: usize) -> Self {
        let this = Self { __data_: to_address_i32_ptr(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_i32_ptr(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_NonTrivial_i32 {
    #[inline]
    pub unsafe fn new_NonTrivial_i32_ptr(__first: *mut NonTrivial_i32, __count: usize) -> Self {
        let this = Self { __data_: to_address_NonTrivial_i32(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_NonTrivial_i32(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_Float32 {
    #[inline]
    pub unsafe fn new_Float32_ptr(__first: *mut Float32, __count: usize) -> Self {
        let this = Self { __data_: to_address_Float32(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_Float32(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_Simd128 {
    #[inline]
    pub unsafe fn new_Simd128_ptr(__first: *mut Simd128, __count: usize) -> Self {
        let this = Self { __data_: to_address_Simd128(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_Simd128(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_Entry_58b61 {
    #[inline]
    pub unsafe fn new_Entry_ptr(
        __first: *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_73d97,
        __count: usize,
    ) -> Self {
        let this = Self { __data_: __Cr_to_address_Entry_Entry_ptr_183_01f4e(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_Entry_Entry_ptr_183_01f4e(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_Entry_ee6c6 {
    #[inline]
    pub unsafe fn new_Entry_ptr(
        __first: *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_eedc8,
        __count: usize,
    ) -> Self {
        let this = Self { __data_: __Cr_to_address_Entry_Entry_ptr_183_ca21a(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_Entry_Entry_ptr_183_ca21a(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_LogEntry_eb12c {
    #[inline]
    pub unsafe fn new_LogEntry_ptr(__first: *mut SnapshotTable_bool_KeyData_LogEntry, __count: usize) -> Self {
        let this = Self { __data_: __Cr_to_address_LogEntry_LogEntry_ptr_183_65545(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_LogEntry_LogEntry_ptr_183_65545(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_LogEntry_ea8e8 {
    #[inline]
    pub unsafe fn new_LogEntry_ptr(__first: *mut SnapshotTable_i32_LogEntry, __count: usize) -> Self {
        let this = Self { __data_: __Cr_to_address_LogEntry_LogEntry_ptr_183_3f323(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_LogEntry_LogEntry_ptr_183_3f323(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl __Cr_span_Entry_11a94 {
    #[inline]
    pub unsafe fn new_Entry_ptr(__first: *mut ValueNumberingReducer_c194_Entry, __count: usize) -> Self {
        let this = Self { __data_: __Cr_to_address_Entry_Entry_ptr_183_713fc(__first), __size_: __count };
        rt::check!(__count == 0 || !__Cr_to_address_Entry_Entry_ptr_183_713fc(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_FMOperation {
    #[inline]
    pub unsafe fn new_FMOperation_ptr(__first: *mut FMOperation, __count: usize) -> Self {
        let this = Self { __data_: to_address_FMOperation(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_FMOperation(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_i32 {
    #[inline]
    pub unsafe fn new_7c8f(__first: __wrap_iter_i32_ptr, __last: __wrap_iter_i32_ptr) -> Self {
        let this = Self {
            __data_: to_address___wrap_iter_i32_ptr(__first),
            __size_: op_sub_i32_ptr(__last, __first) as usize,
        };
        rt::check!(op_sub_i32_ptr(__last, __first) >= 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:448: libc++ Hardening assertion __last - __first >= 0 failed: invalid range in span's constructor (iterator, sentinel)\n".as_ptr()));
        this
    }
}

impl span_const_f64 {
    #[inline]
    pub unsafe fn new_128(__arr: *const [f64; 128]) -> Self { Self { __data_: __arr as *const f64, __size_: 128 } }
}

impl span_const_f32 {
    #[inline]
    pub unsafe fn new_128(__arr: *const [f32; 128]) -> Self { Self { __data_: __arr as *const f32, __size_: 128 } }
}

impl span_const_i32 {
    #[inline]
    pub unsafe fn new_128(__arr: *const [i32; 128]) -> Self { Self { __data_: __arr as *const i32, __size_: 128 } }

    #[inline]
    pub unsafe fn new_3(__arr: *const [i32; 3]) -> Self { Self { __data_: __arr as *const i32, __size_: 3 } }
}

impl span_const_i64 {
    #[inline]
    pub unsafe fn new_128(__arr: *const [i64; 128]) -> Self { Self { __data_: __arr as *const i64, __size_: 128 } }
}

impl span_const_isize {
    #[inline]
    pub unsafe fn new_128(__arr: *const [isize; 128]) -> Self { Self { __data_: __arr as *const isize, __size_: 128 } }
}

impl span_const_i16 {
    #[inline]
    pub unsafe fn new_128(__arr: *const [i16; 128]) -> Self { Self { __data_: __arr as *const i16, __size_: 128 } }
}

impl span_const_i8 {
    #[inline]
    pub unsafe fn new_128(__arr: *const [i8; 128]) -> Self { Self { __data_: __arr as *const i8, __size_: 128 } }
}

impl span_const_string_view {
    #[inline]
    pub unsafe fn new_1(__arr: *const [string_view; 1]) -> Self {
        Self { __data_: __arr as *const string_view, __size_: 1 }
    }

    #[inline]
    pub unsafe fn new_2(__arr: *const [string_view; 2]) -> Self {
        Self { __data_: __arr as *const string_view, __size_: 2 }
    }
}

impl span_const_u8 {
    #[inline]
    pub unsafe fn new_128(__arr: *const [u8; 128]) -> Self { Self { __data_: __arr as *const u8, __size_: 128 } }

    #[inline]
    pub unsafe fn new_26(__arr: *const [u8; 26]) -> Self { Self { __data_: __arr as *const u8, __size_: 26 } }

    #[inline]
    pub unsafe fn new_33(__arr: *const [u8; 33]) -> Self { Self { __data_: __arr as *const u8, __size_: 33 } }

    #[inline]
    pub unsafe fn new_35(__arr: *const [u8; 35]) -> Self { Self { __data_: __arr as *const u8, __size_: 35 } }

    #[inline]
    pub unsafe fn new_48(__arr: *const [u8; 48]) -> Self { Self { __data_: __arr as *const u8, __size_: 48 } }

    #[inline]
    pub unsafe fn new_4(__arr: *const [u8; 4]) -> Self { Self { __data_: __arr as *const u8, __size_: 4 } }

    #[inline]
    pub unsafe fn new_8(__arr: *const [u8; 8]) -> Self { Self { __data_: __arr as *const u8, __size_: 8 } }
}

impl span_const_u32 {
    #[inline]
    pub unsafe fn new_128(__arr: *const [u32; 128]) -> Self { Self { __data_: __arr as *const u32, __size_: 128 } }
}

impl span_const_u64 {
    #[inline]
    pub unsafe fn new_128(__arr: *const [u64; 128]) -> Self { Self { __data_: __arr as *const u64, __size_: 128 } }
}

impl span_const_usize {
    #[inline]
    pub unsafe fn new_128(__arr: *const [usize; 128]) -> Self { Self { __data_: __arr as *const usize, __size_: 128 } }
}

impl span_const_u16 {
    #[inline]
    pub unsafe fn new_128(__arr: *const [u16; 128]) -> Self { Self { __data_: __arr as *const u16, __size_: 128 } }
}

impl span_f64 {
    #[inline]
    pub unsafe fn new_128(__arr: *mut [f64; 128]) -> Self { Self { __data_: __arr as *mut f64, __size_: 128 } }
}

impl span_f32 {
    #[inline]
    pub unsafe fn new_128(__arr: *mut [f32; 128]) -> Self { Self { __data_: __arr as *mut f32, __size_: 128 } }
}

impl span_i32 {
    #[inline]
    pub unsafe fn new_10(__arr: *mut [i32; 10]) -> Self { Self { __data_: __arr as *mut i32, __size_: 10 } }

    #[inline]
    pub unsafe fn new_128(__arr: *mut [i32; 128]) -> Self { Self { __data_: __arr as *mut i32, __size_: 128 } }

    #[inline]
    pub unsafe fn new_3(__arr: *mut [i32; 3]) -> Self { Self { __data_: __arr as *mut i32, __size_: 3 } }
}

impl span_i64 {
    #[inline]
    pub unsafe fn new_128(__arr: *mut [i64; 128]) -> Self { Self { __data_: __arr as *mut i64, __size_: 128 } }
}

impl span_isize {
    #[inline]
    pub unsafe fn new_128(__arr: *mut [isize; 128]) -> Self { Self { __data_: __arr as *mut isize, __size_: 128 } }
}

impl span_i16 {
    #[inline]
    pub unsafe fn new_128(__arr: *mut [i16; 128]) -> Self { Self { __data_: __arr as *mut i16, __size_: 128 } }
}

impl span_i8 {
    #[inline]
    pub unsafe fn new_128(__arr: *mut [i8; 128]) -> Self { Self { __data_: __arr as *mut i8, __size_: 128 } }
}

impl span_u8 {
    #[inline]
    pub unsafe fn new_128(__arr: *mut [u8; 128]) -> Self { Self { __data_: __arr as *mut u8, __size_: 128 } }
}

impl span_u32 {
    #[inline]
    pub unsafe fn new_128(__arr: *mut [u32; 128]) -> Self { Self { __data_: __arr as *mut u32, __size_: 128 } }
}

impl span_u64 {
    #[inline]
    pub unsafe fn new_128(__arr: *mut [u64; 128]) -> Self { Self { __data_: __arr as *mut u64, __size_: 128 } }
}

impl span_usize {
    #[inline]
    pub unsafe fn new_128(__arr: *mut [usize; 128]) -> Self { Self { __data_: __arr as *mut usize, __size_: 128 } }
}

impl span_u16 {
    #[inline]
    pub unsafe fn new_128(__arr: *mut [u16; 128]) -> Self { Self { __data_: __arr as *mut u16, __size_: 128 } }
}

impl span_MaybeLocal_Value {
    #[inline]
    pub unsafe fn new_1(__arr: *mut [MaybeLocal_Value; 1]) -> Self {
        Self { __data_: __arr as *mut MaybeLocal_Value, __size_: 1 }
    }

    #[inline]
    pub unsafe fn new_2(__arr: *mut [MaybeLocal_Value; 2]) -> Self {
        Self { __data_: __arr as *mut MaybeLocal_Value, __size_: 2 }
    }
}

impl crate::lib::span::span_i8 {
    #[inline]
    pub unsafe fn new_i8_2048(__arr: *mut array_i8_2048) -> Self {
        Self { __data_: array_i8_2048::data(__arr), __size_: 2048 }
    }

    #[inline]
    pub unsafe fn new_i8_3072(__arr: *mut array_i8_3072) -> Self {
        Self { __data_: array_i8_3072::data(__arr), __size_: 3072 }
    }

    #[inline]
    pub unsafe fn new_i8_4096(__arr: *mut array_i8_4096) -> Self {
        Self { __data_: array_i8_4096::data(__arr), __size_: 4096 }
    }

    #[inline]
    pub unsafe fn new_i8_80(__arr: *mut array_i8_80) -> Self { Self { __data_: array_i8_80::data(__arr), __size_: 80 } }
}

impl span_const_i32 {
    #[inline]
    pub unsafe fn new_i32_3(__arr: *mut array_i32_3) -> Self { Self { __data_: array_i32_3::data(__arr), __size_: 3 } }
}

impl span_const_string_view {
    #[inline]
    pub unsafe fn new_string_view_1(__arr: *mut array_string_view_1) -> Self {
        Self { __data_: array_string_view_1::data(__arr), __size_: 1 }
    }
}

impl span_const_u8 {
    #[inline]
    pub unsafe fn new_u8_256(__arr: *mut array_u8_256) -> Self {
        Self { __data_: array_u8_256::data(__arr), __size_: 256 }
    }
}

impl span_const_u16 {
    #[inline]
    pub unsafe fn new_u16_10(__arr: *mut array_u16_10) -> Self {
        Self { __data_: array_u16_10::data(__arr), __size_: 10 }
    }
}

impl span_i32 {
    #[inline]
    pub unsafe fn new_i32_0(__arr: *mut array_i32_0) -> Self { Self { __data_: array_i32_0::data(__arr), __size_: 0 } }

    #[inline]
    pub unsafe fn new_i32_10(__arr: *mut array_i32_10) -> Self {
        Self { __data_: array_i32_10::data(__arr), __size_: 10 }
    }

    #[inline]
    pub unsafe fn new_i32_3_array_i32_3_ref(__arr: *mut array_i32_3) -> Self {
        Self { __data_: array_i32_3::data(__arr), __size_: 3 }
    }
}

impl span_CharacterRange {
    #[inline]
    pub unsafe fn new_CharacterRange_1(__arr: *mut array_CharacterRange_1) -> Self {
        Self { __data_: array_CharacterRange_1::data(__arr), __size_: 1 }
    }
}

impl span_const_i32 {
    #[inline]
    pub unsafe fn new_i32_3_461(__arr: *const array_i32_3) -> Self {
        Self { __data_: array_i32_3::data_const(__arr), __size_: 3 }
    }
}

impl span_const_TestCase {
    #[inline]
    pub unsafe fn new_TestCase_11(__arr: *const array_TestCase_11) -> Self {
        Self { __data_: array_TestCase_11::data(__arr), __size_: 11 }
    }

    #[inline]
    pub unsafe fn new_TestCase_6(__arr: *const array_TestCase_6) -> Self {
        Self { __data_: array_TestCase_6::data(__arr), __size_: 6 }
    }
}

impl span_const_i32 {
    #[inline]
    pub unsafe fn new_Vector_const_i32(__r: Vector_const_i32) -> Self {
        Self { __data_: data.call_Vector_const_i32_ref(__r), __size_: size.call_Vector_const_i32_ref(__r) }
    }

    #[inline]
    pub unsafe fn new_Vector_i32_ref(__r: Vector_i32) -> Self {
        Self {
            __data_: data.__data_call_Vector_i32_ref_Vector_i32_ref_const_54_f4f20(__r),
            __size_: size.__size_call_Vector_i32_ref_Vector_i32_ref_const_83_0a145(__r),
        }
    }
}

impl span_const_u8 {
    #[inline]
    pub unsafe fn new_Vector_const_u8_ref(__r: Vector_const_u8) -> Self {
        Self {
            __data_: data.__data_call_Vector_const_u8_ref_Vector_const_u8_ref_const_54_5099e(__r),
            __size_: size.__size_call_Vector_const_u8_ref_Vector_const_u8_ref_const_83_5af51(__r),
        }
    }

    #[inline]
    pub unsafe fn new_Vector_u8(__r: Vector_u8) -> Self {
        Self { __data_: data.call_Vector_u8_ref(__r), __size_: size.call_Vector_u8_ref(__r) }
    }

    #[inline]
    pub unsafe fn new_ZoneBuffer_ref(__r: *mut ZoneBuffer) -> Self {
        Self { __data_: data.call_ZoneBuffer_ref(__r), __size_: size.call_ZoneBuffer_ref(__r) }
    }
}

impl span_const_Local_String_ {
    #[inline]
    pub unsafe fn new_vector_Local_String__ref(__r: *mut vector_Local_String_) -> Self {
        Self { __data_: data.call_vector_Local_String__ref(__r), __size_: size.call_vector_Local_String__ref(__r) }
    }
}

impl span_const_NonTrivial_i32 {
    #[inline]
    pub unsafe fn new_Vector_NonTrivial_i32(__r: Vector_NonTrivial_i32) -> Self {
        Self { __data_: data.call_Vector_NonTrivial_i32_ref(__r), __size_: size.call_Vector_NonTrivial_i32_ref(__r) }
    }
}

impl span_i32 {
    #[inline]
    pub unsafe fn __Cr_new_Vector_i32_ref_Vector_i32_ref_465_5ed63(__r: Vector_i32) -> Self {
        Self {
            __data_: data.__data_call_Vector_i32_ref_Vector_i32_ref_const_54_2a9b0(__r),
            __size_: size.__size_call_Vector_i32_ref_Vector_i32_ref_const_83_ff1c2(__r),
        }
    }

    #[inline]
    pub unsafe fn new_vector_i32_ref(__r: *mut vector_i32) -> Self {
        Self { __data_: data.call_vector_i32_ref(__r), __size_: size.call_vector_i32_ref(__r) }
    }

    #[inline]
    pub unsafe fn __Cr_new_Vector_i32_ref_Vector_i32_ref_465_0f627(__r: Vector_i32) -> Self {
        Self {
            __data_: data.__data_call_Vector_i32_ref_Vector_i32_ref_const_54_f4f20(__r),
            __size_: size.__size_call_Vector_i32_ref_Vector_i32_ref_const_83_0a145(__r),
        }
    }
}

impl span_const_i32 {
    #[inline]
    pub unsafe fn new_const_i32_3(__other: span_const_i32_3) -> Self {
        Self { __data_: __other.data(), __size_: __other.size() }
    }

    #[inline]
    pub unsafe fn new_i32_18446744073709551615(__other: span_i32) -> Self {
        Self { __data_: __other.data(), __size_: __other.size() }
    }
}

impl span_i32 {
    #[inline]
    pub unsafe fn new_i32_3(__other: span_i32_3) -> Self { Self { __data_: __other.data(), __size_: __other.size() } }
}

impl crate::src::copies::lib::span::span_const_i8 {
    #[inline]
    pub unsafe fn first(self, __count: usize) -> Self {
        rt::check!(__count <= self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:485: libc++ Hardening assertion __count <= size() failed: span<T>::first(count): count out of range\n".as_ptr()));
        Self::new_const_i8_ptr(self.data(), __count)
    }
}

impl span_const_i32 {
    #[inline]
    pub unsafe fn first(self, __count: usize) -> Self {
        rt::check!(__count <= self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:485: libc++ Hardening assertion __count <= size() failed: span<T>::first(count): count out of range\n".as_ptr()));
        Self::new_const_i32_ptr(self.data(), __count)
    }
}

impl span_i32 {
    #[inline]
    pub unsafe fn first(self, __count: usize) -> Self {
        rt::check!(__count <= self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:485: libc++ Hardening assertion __count <= size() failed: span<T>::first(count): count out of range\n".as_ptr()));
        Self::new_i32_ptr(self.data(), __count)
    }
}

impl span_const_i32 {
    #[inline]
    pub unsafe fn last(self, __count: usize) -> Self {
        rt::check!(__count <= self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:491: libc++ Hardening assertion __count <= size() failed: span<T>::last(count): count out of range\n".as_ptr()));
        Self::new_const_i32_ptr(self.data().add(self.size()).offset((__count as isize).wrapping_neg()), __count)
    }
}

impl span_i32 {
    #[inline]
    pub unsafe fn last(self, __count: usize) -> Self {
        rt::check!(__count <= self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:491: libc++ Hardening assertion __count <= size() failed: span<T>::last(count): count out of range\n".as_ptr()));
        Self::new_i32_ptr(self.data().add(self.size()).offset((__count as isize).wrapping_neg()), __count)
    }
}

impl span_const_i32 {
    #[inline]
    pub unsafe fn subspan(self, __offset: usize, __count: usize) -> Self {
        rt::check!(__offset <= self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:505: libc++ Hardening assertion __offset <= size() failed: span<T>::subspan(offset, count): offset out of range\n".as_ptr()));
        if __count == dynamic_extent {
            return Self::new_const_i32_ptr(self.data().add(__offset), self.size().wrapping_sub(__offset));
        }
        rt::check!(__count <= self.size().wrapping_sub(__offset), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:509: libc++ Hardening assertion __count <= size() - __offset failed: span<T>::subspan(offset, count): offset + count out of range\n".as_ptr()));
        Self::new_const_i32_ptr(self.data().add(__offset), __count)
    }
}

impl __Cr_span_const_Snapshot_3c66b {
    #[inline]
    pub unsafe fn subspan(self, __offset: usize, __count: usize) -> Self {
        rt::check!(__offset <= self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:505: libc++ Hardening assertion __offset <= size() failed: span<T>::subspan(offset, count): offset out of range\n".as_ptr()));
        if __count == dynamic_extent {
            return Self::new_const_Snapshot_ptr(self.data().add(__offset), self.size().wrapping_sub(__offset));
        }
        rt::check!(__count <= self.size().wrapping_sub(__offset), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:509: libc++ Hardening assertion __count <= size() - __offset failed: span<T>::subspan(offset, count): offset + count out of range\n".as_ptr()));
        Self::new_const_Snapshot_ptr(self.data().add(__offset), __count)
    }
}

impl __Cr_span_const_Snapshot_a62bf {
    #[inline]
    pub unsafe fn subspan(self, __offset: usize, __count: usize) -> Self {
        rt::check!(__offset <= self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:505: libc++ Hardening assertion __offset <= size() failed: span<T>::subspan(offset, count): offset out of range\n".as_ptr()));
        if __count == dynamic_extent {
            return Self::new_const_Snapshot_ptr(self.data().add(__offset), self.size().wrapping_sub(__offset));
        }
        rt::check!(__count <= self.size().wrapping_sub(__offset), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:509: libc++ Hardening assertion __count <= size() - __offset failed: span<T>::subspan(offset, count): offset + count out of range\n".as_ptr()));
        Self::new_const_Snapshot_ptr(self.data().add(__offset), __count)
    }
}

impl span_i32 {
    #[inline]
    pub unsafe fn subspan(self, __offset: usize, __count: usize) -> Self {
        rt::check!(__offset <= self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:505: libc++ Hardening assertion __offset <= size() failed: span<T>::subspan(offset, count): offset out of range\n".as_ptr()));
        if __count == dynamic_extent {
            return Self::new_i32_ptr(self.data().add(__offset), self.size().wrapping_sub(__offset));
        }
        rt::check!(__count <= self.size().wrapping_sub(__offset), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:509: libc++ Hardening assertion __count <= size() - __offset failed: span<T>::subspan(offset, count): offset + count out of range\n".as_ptr()));
        Self::new_i32_ptr(self.data().add(__offset), __count)
    }
}

impl span_const_i64 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_isize {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_i16 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_i8 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_u64 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_Foo {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_NonTrivial_i32 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_PrecomputedFixed {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_PrecomputedPrecision {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_PrecomputedShortest {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_Float32 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_Simd128 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_TestCase {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_const_Snapshot_3c66b {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_const_Snapshot_a62bf {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_V_Word32 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_Value {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_FMOperation_f64 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_FMOperation_f32 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_FMOperation {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_SwizzleTestArgs {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_f64 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_f32 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_i32_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_i64 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_isize {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_i16 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_i8 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_u64 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_NonTrivial_i32 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_Float32 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_Simd128 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_Entry_58b61 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_Entry_ee6c6 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_LogEntry_eb12c {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_LogEntry_ea8e8 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_Entry_11a94 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_FMOperation {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl __Cr_span_const_Snapshot_3c66b {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.__size_ == 0 }
}

impl __Cr_span_const_Snapshot_a62bf {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.__size_ == 0 }
}

impl span_i32 {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.__size_ == 0 }
}

impl span_const_isize {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const isize {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_i16 {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const i16 {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_i8 {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const i8 {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_PrecomputedFixed {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const PrecomputedFixed {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_PrecomputedPrecision {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const PrecomputedPrecision {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_PrecomputedShortest {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const PrecomputedShortest {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_Float32 {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const Float32 {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_Simd128 {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const Simd128 {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_TestCase {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const TestCase {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl __Cr_span_const_Snapshot_3c66b {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const SnapshotTable_bool_KeyData_Snapshot {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl __Cr_span_const_Snapshot_a62bf {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const SnapshotTable_i32_Snapshot {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_i32_ptr {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut *mut i32 {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl __Cr_span_Entry_58b61 {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_73d97 {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl __Cr_span_Entry_ee6c6 {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_eedc8 {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl __Cr_span_Entry_11a94 {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut ValueNumberingReducer_c194_Entry {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_CharacterRange {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut CharacterRange {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl __Cr_span_const_Snapshot_3c66b {
    #[inline]
    pub unsafe fn front(self) -> *const SnapshotTable_bool_KeyData_Snapshot {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"span:533: libc++ Hardening assertion !empty() failed: span<T>::front() on empty span\n".as_ptr()
            )
        );
        self.__data_.add(0)
    }
}

impl __Cr_span_const_Snapshot_a62bf {
    #[inline]
    pub unsafe fn front(self) -> *const SnapshotTable_i32_Snapshot {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"span:533: libc++ Hardening assertion !empty() failed: span<T>::front() on empty span\n".as_ptr()
            )
        );
        self.__data_.add(0)
    }
}

impl span_i32 {
    #[inline]
    pub unsafe fn front(self) -> *mut i32 {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"span:533: libc++ Hardening assertion !empty() failed: span<T>::front() on empty span\n".as_ptr()
            )
        );
        self.__data_.add(0)
    }

    #[inline]
    pub unsafe fn back(self) -> *mut i32 {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"span:538: libc++ Hardening assertion !empty() failed: span<T>::back() on empty span\n".as_ptr()
            )
        );
        self.__data_.add(self.size().wrapping_sub(1))
    }
}

impl span_const_i64 {
    #[inline]
    pub unsafe fn data(self) -> *const i64 { self.__data_ }
}

impl span_const_isize {
    #[inline]
    pub unsafe fn data(self) -> *const isize { self.__data_ }
}

impl span_const_i16 {
    #[inline]
    pub unsafe fn data(self) -> *const i16 { self.__data_ }
}

impl span_const_i8 {
    #[inline]
    pub unsafe fn data(self) -> *const i8 { self.__data_ }
}

impl span_const_u64 {
    #[inline]
    pub unsafe fn data(self) -> *const u64 { self.__data_ }
}

impl span_const_Foo {
    #[inline]
    pub unsafe fn data(self) -> *const Foo { self.__data_ }
}

impl span_const_NonTrivial_i32 {
    #[inline]
    pub unsafe fn data(self) -> *const NonTrivial_i32 { self.__data_ }
}

impl span_const_Float32 {
    #[inline]
    pub unsafe fn data(self) -> *const Float32 { self.__data_ }
}

impl span_const_Simd128 {
    #[inline]
    pub unsafe fn data(self) -> *const Simd128 { self.__data_ }
}

impl __Cr_span_const_Snapshot_3c66b {
    #[inline]
    pub unsafe fn data(self) -> *const SnapshotTable_bool_KeyData_Snapshot { self.__data_ }
}

impl __Cr_span_const_Snapshot_a62bf {
    #[inline]
    pub unsafe fn data(self) -> *const SnapshotTable_i32_Snapshot { self.__data_ }
}

impl span_const_V_Word32 {
    #[inline]
    pub unsafe fn data(self) -> *const V_Word32 { self.__data_ }
}

impl span_const_Value {
    #[inline]
    pub unsafe fn data(self) -> *const DebugSideTable_Entry_Value { self.__data_ }
}

impl span_const_FMOperation_f64 {
    #[inline]
    pub unsafe fn data(self) -> *const FMOperation_f64 { self.__data_ }
}

impl span_const_FMOperation_f32 {
    #[inline]
    pub unsafe fn data(self) -> *const FMOperation_f32 { self.__data_ }
}

impl span_const_FMOperation {
    #[inline]
    pub unsafe fn data(self) -> *const FMOperation { self.__data_ }
}

impl span_const_SwizzleTestArgs {
    #[inline]
    pub unsafe fn data(self) -> *const SwizzleTestArgs { self.__data_ }
}

impl span_f64 {
    #[inline]
    pub unsafe fn data(self) -> *mut f64 { self.__data_ }
}

impl span_f32 {
    #[inline]
    pub unsafe fn data(self) -> *mut f32 { self.__data_ }
}

impl span_i32_ptr {
    #[inline]
    pub unsafe fn data(self) -> *mut *mut i32 { self.__data_ }
}

impl span_i64 {
    #[inline]
    pub unsafe fn data(self) -> *mut i64 { self.__data_ }
}

impl span_isize {
    #[inline]
    pub unsafe fn data(self) -> *mut isize { self.__data_ }
}

impl span_i16 {
    #[inline]
    pub unsafe fn data(self) -> *mut i16 { self.__data_ }
}

impl span_i8 {
    #[inline]
    pub unsafe fn data(self) -> *mut i8 { self.__data_ }
}

impl span_u64 {
    #[inline]
    pub unsafe fn data(self) -> *mut u64 { self.__data_ }
}

impl span_NonTrivial_i32 {
    #[inline]
    pub unsafe fn data(self) -> *mut NonTrivial_i32 { self.__data_ }
}

impl span_Float32 {
    #[inline]
    pub unsafe fn data(self) -> *mut Float32 { self.__data_ }
}

impl span_Simd128 {
    #[inline]
    pub unsafe fn data(self) -> *mut Simd128 { self.__data_ }
}

impl __Cr_span_LogEntry_eb12c {
    #[inline]
    pub unsafe fn data(self) -> *mut SnapshotTable_bool_KeyData_LogEntry { self.__data_ }
}

impl __Cr_span_LogEntry_ea8e8 {
    #[inline]
    pub unsafe fn data(self) -> *mut SnapshotTable_i32_LogEntry { self.__data_ }
}

impl span_FMOperation {
    #[inline]
    pub unsafe fn data(self) -> *mut FMOperation { self.__data_ }
}

impl span_const_f64 {
    // [span.iter], span iterator support
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_const_f64_ptr { __wrap_iter_const_f64_ptr::new(self.data()) }
}

impl span_const_f32 {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_const_f32_ptr { __wrap_iter_const_f32_ptr::new(self.data()) }
}

impl span_const_i64 {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_const_i64_ptr { __wrap_iter_const_i64_ptr::new(self.data()) }
}

impl span_const_isize {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_const_isize_ptr { __wrap_iter_const_isize_ptr::new(self.data()) }
}

impl span_const_i16 {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_const_i16_ptr { __wrap_iter_const_i16_ptr::new(self.data()) }
}

impl span_const_i8 {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_const_i8_ptr { __wrap_iter_const_i8_ptr::new(self.data()) }
}

impl span_const_u32 {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_const_u32_ptr { __wrap_iter_const_u32_ptr::new(self.data()) }
}

impl span_const_u64 {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_const_u64_ptr { __wrap_iter_const_u64_ptr::new(self.data()) }
}

impl span_const_usize {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_const_usize_ptr { __wrap_iter_const_usize_ptr::new(self.data()) }
}

impl span_const_Foo {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_const_Foo_ptr { __wrap_iter_const_Foo_ptr::new(self.data()) }
}

impl span_const_NonTrivial_i32 {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_const_NonTrivial_i32_ptr {
        __wrap_iter_const_NonTrivial_i32_ptr::new(self.data())
    }
}

impl span_f64 {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_f64_ptr { __wrap_iter_f64_ptr::new(self.data()) }
}

impl span_f32 {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_f32_ptr { __wrap_iter_f32_ptr::new(self.data()) }
}

impl span_i32 {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_i32_ptr { __wrap_iter_i32_ptr::new(self.data()) }
}

impl span_i64 {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_i64_ptr { __wrap_iter_i64_ptr::new(self.data()) }
}

impl span_isize {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_isize_ptr { __wrap_iter_isize_ptr::new(self.data()) }
}

impl span_i16 {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_i16_ptr { __wrap_iter_i16_ptr::new(self.data()) }
}

impl span_i8 {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_i8_ptr { __wrap_iter_i8_ptr::new(self.data()) }
}

impl span_u32 {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_u32_ptr { __wrap_iter_u32_ptr::new_u32_ptr(self.data()) }
}

impl span_u64 {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_u64_ptr { __wrap_iter_u64_ptr::new(self.data()) }
}

impl span_usize {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter_usize_ptr { __wrap_iter_usize_ptr::__Cr_new_usize_ptr_d20ed(self.data()) }
}

impl span_u16 {
    #[inline]
    pub unsafe fn begin(self) -> __Cr___wrap_iter_u16_ptr_d44c5 { __Cr___wrap_iter_u16_ptr_d44c5::new(self.data()) }
}

impl span_const_f64 {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_const_f64_ptr {
        __wrap_iter_const_f64_ptr::new(self.data().add(self.size()))
    }
}

impl span_const_f32 {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_const_f32_ptr {
        __wrap_iter_const_f32_ptr::new(self.data().add(self.size()))
    }
}

impl span_const_i64 {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_const_i64_ptr {
        __wrap_iter_const_i64_ptr::new(self.data().add(self.size()))
    }
}

impl span_const_isize {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_const_isize_ptr {
        __wrap_iter_const_isize_ptr::new(self.data().add(self.size()))
    }
}

impl span_const_i16 {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_const_i16_ptr {
        __wrap_iter_const_i16_ptr::new(self.data().add(self.size()))
    }
}

impl span_const_i8 {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_const_i8_ptr { __wrap_iter_const_i8_ptr::new(self.data().add(self.size())) }
}

impl span_const_u32 {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_const_u32_ptr {
        __wrap_iter_const_u32_ptr::new(self.data().add(self.size()))
    }
}

impl span_const_u64 {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_const_u64_ptr {
        __wrap_iter_const_u64_ptr::new(self.data().add(self.size()))
    }
}

impl span_const_usize {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_const_usize_ptr {
        __wrap_iter_const_usize_ptr::new(self.data().add(self.size()))
    }
}

impl span_const_Foo {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_const_Foo_ptr {
        __wrap_iter_const_Foo_ptr::new(self.data().add(self.size()))
    }
}

impl span_const_NonTrivial_i32 {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_const_NonTrivial_i32_ptr {
        __wrap_iter_const_NonTrivial_i32_ptr::new(self.data().add(self.size()))
    }
}

impl span_f64 {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_f64_ptr { __wrap_iter_f64_ptr::new(self.data().add(self.size())) }
}

impl span_f32 {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_f32_ptr { __wrap_iter_f32_ptr::new(self.data().add(self.size())) }
}

impl span_i32 {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_i32_ptr { __wrap_iter_i32_ptr::new(self.data().add(self.size())) }
}

impl span_i64 {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_i64_ptr { __wrap_iter_i64_ptr::new(self.data().add(self.size())) }
}

impl span_isize {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_isize_ptr { __wrap_iter_isize_ptr::new(self.data().add(self.size())) }
}

impl span_i16 {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_i16_ptr { __wrap_iter_i16_ptr::new(self.data().add(self.size())) }
}

impl span_i8 {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_i8_ptr { __wrap_iter_i8_ptr::new(self.data().add(self.size())) }
}

impl span_u32 {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_u32_ptr { __wrap_iter_u32_ptr::new_u32_ptr(self.data().add(self.size())) }
}

impl span_u64 {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_u64_ptr { __wrap_iter_u64_ptr::new(self.data().add(self.size())) }
}

impl span_usize {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter_usize_ptr {
        __wrap_iter_usize_ptr::__Cr_new_usize_ptr_d20ed(self.data().add(self.size()))
    }
}

impl span_u16 {
    #[inline]
    pub unsafe fn end(self) -> __Cr___wrap_iter_u16_ptr_d44c5 {
        __Cr___wrap_iter_u16_ptr_d44c5::new(self.data().add(self.size()))
    }
}
