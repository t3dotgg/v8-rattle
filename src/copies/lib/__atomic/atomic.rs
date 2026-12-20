//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__atomic/atomic.h

use crate::include::v8_isolate::Isolate_Priority;
use crate::lib::__atomic::atomic::{
    __Cr___atomic_base_b8bb1, __Cr_atomic_93441, __Cr_atomic_d82f7, __atomic_base_BaseSpace_ptr_0,
    __atomic_base_Data_ptr_0, __atomic_base_EntryStackItem_ptr_0, __atomic_base_EnumSet_Flag_u16_0,
    __atomic_base_ForceState_0, __atomic_base_TimeTicks_0, __atomic_base_WaitState_0,
    __atomic_base_WasmDetectedFeatures_0, __atomic_base_bool_0, __atomic_base_const_MachineSignature_ptr_0,
    __atomic_base_f64_0, __atomic_base_i32_0, __atomic_base_isize_0, __atomic_base_usize_0, __atomic_base_void_ptr_0,
    atomic_EnumSet_Flag_u16, atomic_i32, atomic_isize,
};
use crate::lib::__atomic::memory_order::{memory_order, memory_order_seq_cst};
use crate::lib::__atomic::support::{
    __cxx_atomic_impl_EnumSet_Flag_u16, __cxx_atomic_impl_ForceState, __cxx_atomic_impl_TimeTicks,
    __cxx_atomic_impl_WasmDetectedFeatures, __cxx_atomic_impl_bool,
};
use crate::lib::__atomic::support::c11::__Cr___cxx_atomic_base_impl_4cd1b;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::platform::time::TimeTicks;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::signature::Signature;
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::LazyCompileDispatcher_Job_State;
use crate::src::copies::lib::__atomic::support::c11::{
    __cxx_atomic_fetch_add_isize, __cxx_atomic_fetch_add_u32, __cxx_atomic_fetch_and_isize, __cxx_atomic_fetch_and_u32,
    __cxx_atomic_fetch_and_u8, __cxx_atomic_fetch_or_isize, __cxx_atomic_fetch_or_u32, __cxx_atomic_fetch_or_u8,
    __cxx_atomic_fetch_sub_isize, __cxx_atomic_fetch_sub_u32, __cxx_atomic_fetch_xor_isize,
};
use crate::src::execution::isolate::Isolate_EntryStackItem;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::mutable_page::MutablePage_ConcurrentSweepingState;
use crate::src::init::v8::V8StartupState;
use crate::src::objects::backing_store::BackingStore_Flag;
use crate::src::objects::string_table::StringTable_Data;
use crate::src::wasm::wasm_features::WasmDetectedFeatures;

impl __atomic_base_bool_0 {
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool {
        Self::__Cr_load_memory_order_const_a0a8f(this, memory_order_seq_cst)
    }

    #[inline]
    pub unsafe fn __Cr_new_e995e() -> Self {
        Self { __a_: __cxx_atomic_impl_bool::new(false), _of: std::marker::PhantomData }
    }
}

impl __atomic_base_const_MachineSignature_ptr_0 {
    #[inline]
    pub unsafe fn to_MachineSignature_ptr(this: *const Self) -> *const Signature<MachineType> {
        Self::__Cr_load_memory_order_const_a0a8f(this, memory_order_seq_cst)
    }
}

impl __atomic_base_isize_0 {
    #[inline]
    pub unsafe fn to_isize(this: *const Self) -> isize {
        Self::__Cr_load_memory_order_const_a0a8f(this, memory_order_seq_cst)
    }

    #[inline]
    pub unsafe fn to_ConcurrentSweepingState(this: *const Self) -> MutablePage_ConcurrentSweepingState {
        Self::__Cr_load_memory_order_const_a0a8f(this, memory_order_seq_cst)
    }
}

impl __atomic_base_WaitState_0 {
    #[inline]
    pub unsafe fn to_u8(this: *const Self) -> u8 {
        Self::__Cr_load_memory_order_const_a0a8f(this, memory_order_seq_cst)
    }
}

impl __atomic_base_ForceState_0 {
    #[inline]
    pub unsafe fn to_u32(this: *const Self) -> u32 {
        Self::__Cr_load_memory_order_const_a0a8f(this, memory_order_seq_cst)
    }

    #[inline]
    pub unsafe fn __Cr_new_68e30() -> Self {
        Self { __a_: __cxx_atomic_impl_ForceState::new(0), _of: std::marker::PhantomData }
    }
}

impl __atomic_base_usize_0 {
    #[inline]
    pub unsafe fn to_usize(this: *const Self) -> usize {
        Self::__Cr_load_memory_order_const_a0a8f(this, memory_order_seq_cst)
    }
}

impl __atomic_base_i32_0 {
    #[inline]
    pub unsafe fn to_Priority(this: *const Self) -> Isolate_Priority {
        Self::__Cr_load_memory_order_const_a0a8f(this, memory_order_seq_cst)
    }

    #[inline]
    pub unsafe fn to_V8StartupState(this: *const Self) -> V8StartupState {
        Self::__Cr_load_memory_order_const_a0a8f(this, memory_order_seq_cst)
    }

    #[inline]
    pub unsafe fn to_State(this: *const Self) -> LazyCompileDispatcher_Job_State {
        Self::__Cr_load_memory_order_const_a0a8f(this, memory_order_seq_cst)
    }
}

impl __atomic_base_BaseSpace_ptr_0 {
    #[inline]
    pub unsafe fn to_BaseSpace_ptr(this: *const Self) -> *mut BaseSpace {
        Self::__Cr_load_memory_order_const_a0a8f(this, memory_order_seq_cst)
    }
}

impl __atomic_base_EntryStackItem_ptr_0 {
    #[inline]
    pub unsafe fn to_EntryStackItem_ptr(this: *const Self) -> *mut Isolate_EntryStackItem {
        Self::__Cr_load_memory_order_const_a0a8f(this, memory_order_seq_cst)
    }
}

impl __atomic_base_Data_ptr_0 {
    #[inline]
    pub unsafe fn to_Data_ptr(this: *const Self) -> *mut StringTable_Data {
        Self::__Cr_load_memory_order_const_a0a8f(this, memory_order_seq_cst)
    }
}

impl __atomic_base_void_ptr_0 {
    #[inline]
    pub unsafe fn to_void_ptr(this: *const Self) -> *mut rt::c_void {
        Self::__Cr_load_memory_order_const_a0a8f(this, memory_order_seq_cst)
    }
}

impl __atomic_base_EnumSet_Flag_u16_0 {
    #[inline]
    pub unsafe fn __Cr_new_a2aa3() -> Self {
        Self {
            __a_: __cxx_atomic_impl_EnumSet_Flag_u16::new(EnumSet::<BackingStore_Flag, u16>::base_new_6b22a()),
            _of: std::marker::PhantomData,
        }
    }
}

impl __atomic_base_TimeTicks_0 {
    #[inline]
    pub unsafe fn __Cr_new_ae268() -> Self {
        Self { __a_: __cxx_atomic_impl_TimeTicks::new(TimeTicks::new()), _of: std::marker::PhantomData }
    }
}

impl __atomic_base_WasmDetectedFeatures_0 {
    #[inline]
    pub unsafe fn __Cr_new_cf7bb() -> Self {
        Self {
            __a_: __cxx_atomic_impl_WasmDetectedFeatures::new(WasmDetectedFeatures::new()),
            _of: std::marker::PhantomData,
        }
    }
}

impl __Cr___atomic_base_b8bb1<i32> {
    #[inline]
    pub unsafe fn __Cr_new_cafbf() -> Self { Self { base: __atomic_base_i32_0::__Cr_new_3206b() } }

    #[inline]
    pub unsafe fn __Cr_op_post_inc_i32_e96f3(this: *mut Self, p1: i32) -> i32 {
        Self::fetch_add(this, 1, memory_order_seq_cst)
    }

    #[inline]
    pub unsafe fn __Cr_op_inc_99247(this: *mut Self) -> i32 {
        Self::fetch_add(this, 1, memory_order_seq_cst).wrapping_add(1)
    }

    #[inline]
    pub unsafe fn __Cr_op_dec_cd203(this: *mut Self) -> i32 {
        Self::fetch_sub(this, 1, memory_order_seq_cst).wrapping_sub(1)
    }
}

impl __Cr___atomic_base_b8bb1<u8> {
    #[inline]
    pub unsafe fn __Cr_new_3719b() -> Self { Self { base: __atomic_base_WaitState_0::__Cr_new_7cacf() } }

    #[inline]
    pub unsafe fn fetch_and(this: *mut Self, __op: u8, __m: memory_order) -> u8 {
        __cxx_atomic_fetch_and_u8(&raw mut (*this).base.__a_ as *mut __Cr___cxx_atomic_base_impl_4cd1b<u8>, __op, __m)
    }

    #[inline]
    pub unsafe fn fetch_or(this: *mut Self, __op: u8, __m: memory_order) -> u8 {
        __cxx_atomic_fetch_or_u8(&raw mut (*this).base.__a_ as *mut __Cr___cxx_atomic_base_impl_4cd1b<u8>, __op, __m)
    }

    #[inline]
    pub unsafe fn op_and_assign(this: *mut Self, __op: u8) -> u8 {
        Self::fetch_and(this, __op, memory_order_seq_cst) & __op
    }

    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, __op: u8) -> u8 {
        Self::fetch_or(this, __op, memory_order_seq_cst) | __op
    }
}

impl __Cr___atomic_base_b8bb1<u32> {
    #[inline]
    pub unsafe fn __Cr_new_b6edc() -> Self { Self { base: __atomic_base_ForceState_0::__Cr_new_68e30() } }

    #[inline]
    pub unsafe fn fetch_add_u32(this: *mut Self, __op: u32, __m: memory_order) -> u32 {
        __cxx_atomic_fetch_add_u32(&raw mut (*this).base.__a_ as *mut __Cr___cxx_atomic_base_impl_4cd1b<u32>, __op, __m)
    }

    #[inline]
    pub unsafe fn fetch_sub_u32(this: *mut Self, __op: u32, __m: memory_order) -> u32 {
        __cxx_atomic_fetch_sub_u32(&raw mut (*this).base.__a_ as *mut __Cr___cxx_atomic_base_impl_4cd1b<u32>, __op, __m)
    }

    #[inline]
    pub unsafe fn fetch_and_u32(this: *mut Self, __op: u32, __m: memory_order) -> u32 {
        __cxx_atomic_fetch_and_u32(&raw mut (*this).base.__a_ as *mut __Cr___cxx_atomic_base_impl_4cd1b<u32>, __op, __m)
    }

    #[inline]
    pub unsafe fn fetch_or_u32(this: *mut Self, __op: u32, __m: memory_order) -> u32 {
        __cxx_atomic_fetch_or_u32(&raw mut (*this).base.__a_ as *mut __Cr___cxx_atomic_base_impl_4cd1b<u32>, __op, __m)
    }

    #[inline]
    pub unsafe fn __Cr_op_post_inc_i32_c5872(this: *mut Self, p1: i32) -> u32 {
        Self::fetch_add_u32(this, 1, memory_order_seq_cst)
    }

    #[inline]
    pub unsafe fn __Cr_op_inc_dcc9a(this: *mut Self) -> u32 {
        Self::fetch_add_u32(this, 1, memory_order_seq_cst).wrapping_add(1)
    }
}

impl __Cr___atomic_base_b8bb1<isize> {
    #[inline]
    pub unsafe fn fetch_add_isize(this: *mut Self, __op: isize, __m: memory_order) -> isize {
        __cxx_atomic_fetch_add_isize(
            &raw mut (*this).base.__a_ as *mut __Cr___cxx_atomic_base_impl_4cd1b<isize>,
            __op,
            __m,
        )
    }

    #[inline]
    pub unsafe fn fetch_sub_isize(this: *mut Self, __op: isize, __m: memory_order) -> isize {
        __cxx_atomic_fetch_sub_isize(
            &raw mut (*this).base.__a_ as *mut __Cr___cxx_atomic_base_impl_4cd1b<isize>,
            __op,
            __m,
        )
    }

    #[inline]
    pub unsafe fn fetch_and_isize(this: *mut Self, __op: isize, __m: memory_order) -> isize {
        __cxx_atomic_fetch_and_isize(
            &raw mut (*this).base.__a_ as *mut __Cr___cxx_atomic_base_impl_4cd1b<isize>,
            __op,
            __m,
        )
    }

    #[inline]
    pub unsafe fn fetch_or_isize(this: *mut Self, __op: isize, __m: memory_order) -> isize {
        __cxx_atomic_fetch_or_isize(
            &raw mut (*this).base.__a_ as *mut __Cr___cxx_atomic_base_impl_4cd1b<isize>,
            __op,
            __m,
        )
    }

    #[inline]
    pub unsafe fn fetch_xor(this: *mut Self, __op: isize, __m: memory_order) -> isize {
        __cxx_atomic_fetch_xor_isize(
            &raw mut (*this).base.__a_ as *mut __Cr___cxx_atomic_base_impl_4cd1b<isize>,
            __op,
            __m,
        )
    }
}

impl __Cr___atomic_base_b8bb1<usize> {
    #[inline]
    pub unsafe fn __Cr_op_post_inc_i32_120d6(this: *mut Self, p1: i32) -> usize {
        Self::fetch_add_usize(this, 1, memory_order_seq_cst)
    }

    #[inline]
    pub unsafe fn __Cr_op_post_dec_i32_5636d(this: *mut Self, p1: i32) -> usize {
        Self::fetch_sub_usize(this, 1, memory_order_seq_cst)
    }

    #[inline]
    pub unsafe fn __Cr_op_inc_284ff(this: *mut Self) -> usize {
        Self::fetch_add_usize(this, 1, memory_order_seq_cst).wrapping_add(1)
    }

    #[inline]
    pub unsafe fn __Cr_op_dec_c1eef(this: *mut Self) -> usize {
        Self::fetch_sub_usize(this, 1, memory_order_seq_cst).wrapping_sub(1)
    }

    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __op: usize) -> usize {
        Self::fetch_add_usize(this, __op, memory_order_seq_cst).wrapping_add(__op)
    }

    #[inline]
    pub unsafe fn op_sub_assign(this: *mut Self, __op: usize) -> usize {
        Self::fetch_sub_usize(this, __op, memory_order_seq_cst).wrapping_sub(__op)
    }
}

impl __Cr_atomic_d82f7<bool, __atomic_base_bool_0> {
    #[inline]
    pub unsafe fn __Cr_new_19f88() -> Self {
        Self { base: __atomic_base_bool_0::__Cr_new_e995e(), _of: std::marker::PhantomData }
    }
}

impl atomic_i32 {
    #[inline]
    pub unsafe fn __Cr_new_927e9() -> Self {
        Self { base: __Cr___atomic_base_b8bb1::<i32>::__Cr_new_cafbf(), _of: std::marker::PhantomData }
    }
}

impl __Cr_atomic_d82f7<u8, __Cr___atomic_base_b8bb1<u8>> {
    #[inline]
    pub unsafe fn __Cr_new_81875() -> Self {
        Self { base: __Cr___atomic_base_b8bb1::<u8>::__Cr_new_3719b(), _of: std::marker::PhantomData }
    }
}

impl __Cr_atomic_d82f7<u32, __Cr___atomic_base_b8bb1<u32>> {
    #[inline]
    pub unsafe fn __Cr_new_4bc4e() -> Self {
        Self { base: __Cr___atomic_base_b8bb1::<u32>::__Cr_new_b6edc(), _of: std::marker::PhantomData }
    }
}

impl atomic_EnumSet_Flag_u16 {
    #[inline]
    pub unsafe fn __Cr_new_8e648() -> Self {
        Self { base: __atomic_base_EnumSet_Flag_u16_0::__Cr_new_a2aa3(), _of: std::marker::PhantomData }
    }
}

impl __Cr_atomic_d82f7<TimeTicks, __atomic_base_TimeTicks_0> {
    #[inline]
    pub unsafe fn __Cr_new_2005f() -> Self {
        Self { base: __atomic_base_TimeTicks_0::__Cr_new_ae268(), _of: std::marker::PhantomData }
    }
}

impl __Cr_atomic_d82f7<WasmDetectedFeatures, __atomic_base_WasmDetectedFeatures_0> {
    #[inline]
    pub unsafe fn __Cr_new_8403e() -> Self {
        Self { base: __atomic_base_WasmDetectedFeatures_0::__Cr_new_cf7bb(), _of: std::marker::PhantomData }
    }
}

impl __Cr_atomic_d82f7<u8, __atomic_base_WaitState_0> {
    #[inline]
    pub unsafe fn __Cr_new_dc3fc() -> Self {
        Self { base: __atomic_base_WaitState_0::__Cr_new_7cacf(), _of: std::marker::PhantomData }
    }
}

impl __Cr_atomic_93441<f64> {
    #[inline]
    pub unsafe fn new(__d: f64) -> Self { Self { base: __atomic_base_f64_0::new_T(__d) } }
}

pub unsafe fn atomic_store_isize(__o: *mut atomic_isize, __d: isize) {
    __atomic_base_isize_0::store(&raw mut (*__o).base.base, __d, memory_order_seq_cst);
}

pub unsafe fn atomic_load_isize(__o: *const atomic_isize) -> isize {
    __atomic_base_isize_0::__Cr_load_memory_order_const_a0a8f(&raw const (*__o).base.base, memory_order_seq_cst)
}

pub unsafe fn atomic_load_explicit_usize(
    __o: *const __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    __m: memory_order,
) -> usize {
    __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(&raw const (*__o).base.base, __m)
}

pub unsafe fn atomic_exchange_isize(__o: *mut atomic_isize, __d: isize) -> isize {
    __atomic_base_isize_0::exchange(&raw mut (*__o).base.base, __d, memory_order_seq_cst)
}

pub unsafe fn atomic_compare_exchange_strong_usize(
    __o: *mut __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    __e: *mut usize,
    __d: usize,
) -> bool {
    __atomic_base_usize_0::compare_exchange_strong(&raw mut (*__o).base.base, __e, __d, memory_order_seq_cst)
}

pub unsafe fn atomic_fetch_add_isize(__o: *mut atomic_isize, __op: isize) -> isize {
    __Cr___atomic_base_b8bb1::<isize>::fetch_add_isize(
        __o as *mut __Cr___atomic_base_b8bb1<isize>,
        __op,
        memory_order_seq_cst,
    )
}

pub unsafe fn atomic_fetch_sub_isize(__o: *mut atomic_isize, __op: isize) -> isize {
    __Cr___atomic_base_b8bb1::<isize>::fetch_sub_isize(
        __o as *mut __Cr___atomic_base_b8bb1<isize>,
        __op,
        memory_order_seq_cst,
    )
}

pub unsafe fn atomic_fetch_and_isize_0(__o: *mut atomic_isize, __op: isize) -> isize {
    __Cr___atomic_base_b8bb1::<isize>::fetch_and_isize(
        __o as *mut __Cr___atomic_base_b8bb1<isize>,
        __op,
        memory_order_seq_cst,
    )
}

pub unsafe fn atomic_fetch_or_isize_0(__o: *mut atomic_isize, __op: isize) -> isize {
    __Cr___atomic_base_b8bb1::<isize>::fetch_or_isize(
        __o as *mut __Cr___atomic_base_b8bb1<isize>,
        __op,
        memory_order_seq_cst,
    )
}

pub unsafe fn atomic_fetch_xor_isize_0(__o: *mut atomic_isize, __op: isize) -> isize {
    __Cr___atomic_base_b8bb1::<isize>::fetch_xor(
        __o as *mut __Cr___atomic_base_b8bb1<isize>,
        __op,
        memory_order_seq_cst,
    )
}
