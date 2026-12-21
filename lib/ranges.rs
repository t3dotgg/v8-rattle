// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__ranges/access.h, third_party/libc++/src/include/__ranges/data.h, third_party/libc++/src/include/__ranges/iota_view.h, third_party/libc++/src/include/__ranges/movable_box.h, third_party/libc++/src/include/__ranges/size.h, third_party/libc++/src/include/__ranges/transform_view.h

use crate::imports::__libcpp_verbose_abort;
use crate::include::v8_local_handle::{Local, LocalVector};
use crate::lib::algorithm::{Call, Call_2, InvokeHashEqHash};
use crate::lib::functional::invoke;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::allocator;
use crate::lib::utility::{IN_PLACE, in_place_t};
use crate::lib::vector::vector;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::Vector;
use crate::src::handles::handles::{DirectHandle, DirectHandleVector, MapHandles};
use crate::src::maglev::maglev_ir::{
    ArgsFromToClosure, CallWithSpreadArgsNoSpreadClosure, ConstInput, ConstructWithSpreadArgsNoSpreadClosure, Input,
    NodeBaseInputsClosure, NodeBaseInputsClosure_2, StackArgsClosure,
};
use crate::src::maglev::maglev_loop_peeler::ExitEdge;
use crate::src::maglev::x64::maglev_assembler_x64::Deref;
use crate::src::objects::js_duration_format::FieldStyle;
use crate::src::objects::map::Map;
use crate::src::wasm::wasm_module::WasmMemory;
use crate::src::zone::zone_containers::ZoneVector;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __fn {
    pub _empty: u8,
}

impl __fn {
    #[inline]
    pub unsafe fn call<_Tp: Copy, const NP: usize>(self, __t: Ptr<[_Tp; NP]>) -> Ptr<_Tp> { __t.cast::<_Tp>().add(0) }

    #[inline]
    pub unsafe fn call_2<T: Copy>(self, __t: Vector<T>) -> Ptr<T> { __t.begin() }

    #[inline]
    pub unsafe fn call_ref<T: Copy>(self, __t: Ptr<ZoneVector<T>>) -> Ptr<T> { __t.begin_mut() }

    #[inline]
    pub unsafe fn call_wasm_memory(
        self,
        __t: Ptr<vector<WasmMemory, allocator<WasmMemory>>>,
    ) -> __wrap_iter<Ptr<WasmMemory>> {
        __t.begin()
    }

    #[inline]
    pub unsafe fn call_exit_edge(self, __t: Ptr<ZoneVector<ExitEdge>>) -> Ptr<ExitEdge> { __t.begin() }

    #[inline]
    pub unsafe fn call_i32(self, __t: iota_view) -> iota_view_iterator { __t.begin() }
}

impl<T: Copy> Call<Vector<T>, T, Ptr<Vector<T>>> for __fn {
    #[inline(always)]
    unsafe fn call(&self, __t: Vector<T>) -> Ptr<T> { __fn::call_2::<T>(*self, __t) }
}

impl<T: Copy> Call<Ptr<ZoneVector<T>>, T, Ptr<ZoneVector<T>>> for __fn {
    #[inline(always)]
    unsafe fn call(&self, __t: Ptr<ZoneVector<T>>) -> Ptr<T> { __fn::call_ref::<T>(*self, __t) }
}

pub const BEGIN: __fn = __fn { _empty: 0 };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EndFn {
    pub _empty: u8,
}

impl EndFn {
    #[inline]
    pub unsafe fn call<_Tp: Copy, const NP: usize>(self, __t: Ptr<[_Tp; NP]>) -> Ptr<_Tp> { __t.cast::<_Tp>().add(NP) }

    #[inline]
    pub unsafe fn call_2<T: Copy>(self, __t: Vector<T>) -> Ptr<T> { __t.end() }

    #[inline]
    pub unsafe fn call_ref<T: Copy>(self, __t: Ptr<ZoneVector<T>>) -> Ptr<T> { __t.end_mut() }

    #[inline]
    pub unsafe fn call_wasm_memory(
        self,
        __t: Ptr<vector<WasmMemory, allocator<WasmMemory>>>,
    ) -> __wrap_iter<Ptr<WasmMemory>> {
        __t.end()
    }

    #[inline]
    pub unsafe fn call_exit_edge(self, __t: Ptr<ZoneVector<ExitEdge>>) -> Ptr<ExitEdge> { __t.end() }

    #[inline]
    pub unsafe fn call_i32(self, __t: iota_view) -> iota_view_iterator { __t.end() }
}

impl<T: Copy> Call_2<Vector<T>, T, Ptr<Vector<T>>> for EndFn {
    #[inline(always)]
    unsafe fn call(&self, __t: Vector<T>) -> Ptr<T> { EndFn::call_2::<T>(*self, __t) }
}

impl<T: Copy> Call_2<Ptr<ZoneVector<T>>, T, Ptr<ZoneVector<T>>> for EndFn {
    #[inline(always)]
    unsafe fn call(&self, __t: Ptr<ZoneVector<T>>) -> Ptr<T> { EndFn::call_ref::<T>(*self, __t) }
}

pub const END: EndFn = EndFn { _empty: 0 };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataFn {
    pub _empty: u8,
}

impl DataFn {
    #[inline]
    pub unsafe fn call_field_style(self, __t: initializer_list<FieldStyle>) -> Ptr<FieldStyle> { __t.data() }

    #[inline]
    pub unsafe fn call_u8_vector(self, __t: Ptr<vector<u8, allocator<u8>>>) -> Ptr<u8> { __t.data() }

    #[inline]
    pub unsafe fn call<T: Copy>(self, __t: Vector<T>) -> Ptr<T> { __t.data() }

    #[inline]
    pub unsafe fn call_vector<T: Copy>(self, __t: Ptr<vector<T, allocator<T>>>) -> Ptr<T> { __t.data_mut() }

    #[inline]
    pub unsafe fn call_local_vector<T: Copy>(self, __t: Ptr<LocalVector<T>>) -> Ptr<Local<T>> { __t.data() }

    #[inline]
    pub unsafe fn call_u8_unique_array(self, __t: Ptr<UniqueArray<u8>>) -> Ptr<u8> { __t.data() }

    #[inline]
    pub unsafe fn call_map_handles(self, __t: Ptr<MapHandles>) -> Ptr<DirectHandle<Map>> { __t.data() }

    #[inline]
    pub unsafe fn call_map(self, __t: Ptr<DirectHandleVector<Map>>) -> Ptr<DirectHandle<Map>> { __t.data_mut() }
}

pub const DATA: DataFn = DataFn { _empty: 0 };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iota_view {
    pub __value: i32,
    pub __bound_sentinel: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iota_view_iterator {
    pub __value: i32,
}

impl iota_view_iterator {
    #[inline]
    pub unsafe fn new(__value: i32) -> Self { Self { __value } }

    #[inline]
    pub unsafe fn deref(self) -> i32 { self.__value }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        self.m().__value = self.__value.wrapping_add(1);
        self.p()
    }

    #[inline]
    pub unsafe fn dec(&self) -> Ptr<Self> {
        self.m().__value = self.__value.wrapping_sub(1);
        self.p()
    }

    #[inline]
    pub unsafe fn add_assign(&self, __n: isize) -> Ptr<Self> {
        self.m().__value = self.__value.wrapping_add(__n as i32);
        self.p()
    }
}

#[inline]
pub unsafe fn eq(__x: iota_view_iterator, __y: iota_view_iterator) -> bool { __x.__value == __y.__value }

#[inline]
pub unsafe fn sub(__x: iota_view_iterator, __y: iota_view_iterator) -> isize {
    __x.__value as isize - __y.__value as isize
}

impl iota_view {
    #[inline]
    pub unsafe fn new(__value: i32, __bound_sentinel: i32) -> Self {
        let this = Self { __value, __bound_sentinel };
        // Validate the precondition if possible.
        rt::check!(this.__value <= this.__bound_sentinel, __libcpp_verbose_abort(c"%s".as_ptr(), c"iota_view.h:328: libc++ Hardening assertion bool(__value_ <= __bound_sentinel_) failed: iota_view: bound must be reachable from value\n".as_ptr() as *mut i8));
        this
    }

    #[inline]
    pub unsafe fn begin(self) -> iota_view_iterator { iota_view_iterator::new(self.__value) }

    #[inline]
    pub unsafe fn end(self) -> iota_view_iterator { iota_view_iterator::new(self.__bound_sentinel) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IotaFn {
    pub _empty: u8,
}

impl IotaFn {
    #[inline]
    pub unsafe fn call(self, __start: i32, __bound_sentinel: i32) -> iota_view {
        iota_view::new(__start, __bound_sentinel)
    }
}

pub const IOTA: IotaFn = IotaFn { _empty: 0 };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __movable_box_holder<_Tp> {
    pub __val: _Tp,
}

impl<_Tp: Copy> __movable_box_holder<_Tp> {
    #[inline]
    pub unsafe fn new(p1: in_place_t, __args: Ptr<_Tp>) -> Self { Self { __val: *__args } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __movable_box<_Tp> {
    pub __holder: __movable_box_holder<_Tp>,
}

impl<_Tp: Copy> __movable_box<_Tp> {
    #[inline]
    pub unsafe fn new(__inplace: in_place_t, __args: Ptr<_Tp>) -> Self {
        Self { __holder: __movable_box_holder::new(__inplace, __args) }
    }

    #[inline]
    pub unsafe fn deref(&self) -> Ptr<_Tp> { self.__holder.__val.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SizeFn {
    pub _empty: u8,
}

impl SizeFn {
    /// `[range.prim.size]`: `auto(t.size())` is a valid expression.
    #[inline]
    pub unsafe fn call_value_field_style(self, __t: initializer_list<FieldStyle>) -> usize { __t.size() }

    #[inline]
    pub unsafe fn call_value<T: Copy>(self, __t: Ptr<vector<T, allocator<T>>>) -> usize { __t.size() }

    #[inline]
    pub unsafe fn call_value_2<T: Copy>(self, __t: Vector<T>) -> usize { __t.size() }

    #[inline]
    pub unsafe fn call_value_local_vector_ref<T: Copy>(self, __t: Ptr<LocalVector<T>>) -> usize { __t.size() }

    #[inline]
    pub unsafe fn call_value_u8_unique_array(self, __t: Ptr<UniqueArray<u8>>) -> usize { __t.size() }

    #[inline]
    pub unsafe fn call_value_map_handles(self, __t: Ptr<MapHandles>) -> usize { __t.size() }

    #[inline]
    pub unsafe fn call_value_map(self, __t: Ptr<DirectHandleVector<Map>>) -> usize { __t.size() }
}

pub const SIZE: SizeFn = SizeFn { _empty: 0 };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct transform_view<_Fn> {
    pub __func: __movable_box<_Fn>,
    pub __base: iota_view,
}

impl<_Fn: Copy> transform_view<_Fn> {
    #[inline]
    pub unsafe fn new(__base: iota_view, mut __func: _Fn) -> Self {
        Self { __func: __movable_box::new(IN_PLACE, __func.p()), __base }
    }

    #[inline]
    pub unsafe fn begin(&self) -> transform_view_iterator<_Fn> {
        transform_view_iterator::new(self.p(), BEGIN.call_i32(self.__base))
    }

    #[inline]
    pub unsafe fn end(&self) -> transform_view_iterator<_Fn> {
        transform_view_iterator::new(self.p(), END.call_i32(self.__base))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct transform_view_iterator<_Fn> {
    pub __parent: Ptr<transform_view<_Fn>>,
    pub __current: iota_view_iterator,
}

impl<_Fn: Copy> transform_view_iterator<_Fn> {
    #[inline]
    pub unsafe fn new(__parent: Ptr<transform_view<_Fn>>, __current: iota_view_iterator) -> Self {
        Self { __parent, __current }
    }

    #[inline]
    pub unsafe fn deref(self) -> Input
    where
        Ptr<_Fn>: InvokeHashEqHash<i32, Input, Ptr<_Fn>, i32, (), (), (), (), (), (), (), (), (), (), (), ()>,
    {
        invoke::<Ptr<_Fn>, i32, _, _, _, (), (), (), (), (), (), (), (), (), (), (), ()>(
            self.__parent.__func.deref(),
            self.__current.deref(),
        )
    }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        self.__current.inc();
        self.p()
    }

    #[inline]
    pub unsafe fn dec(&self) -> Ptr<Self> {
        self.__current.dec();
        self.p()
    }
}

impl transform_view_iterator<NodeBaseInputsClosure_2> {
    #[inline]
    pub unsafe fn deref_false(self) -> ConstInput { invoke(self.__parent.__func.deref(), self.__current.deref()) }
}

impl<T: Copy> transform_view_iterator<ArgsFromToClosure<3, T>> {
    #[inline]
    pub unsafe fn deref_2(self) -> Input { invoke(self.__parent.__func.deref(), self.__current.deref()) }
}

impl<T: Copy> transform_view_iterator<ArgsFromToClosure<1, T>> {
    #[inline]
    pub unsafe fn deref_2(self) -> Input { invoke(self.__parent.__func.deref(), self.__current.deref()) }
}

impl<T: Copy> transform_view_iterator<ArgsFromToClosure<2, T>> {
    #[inline]
    pub unsafe fn deref_2(self) -> Input { invoke(self.__parent.__func.deref(), self.__current.deref()) }
}

impl<T: Copy> transform_view_iterator<ArgsFromToClosure<4, T>> {
    #[inline]
    pub unsafe fn deref_2(self) -> Input { invoke(self.__parent.__func.deref(), self.__current.deref()) }
}

#[inline]
pub unsafe fn eq_iterator<_Fn: Copy>(__x: transform_view_iterator<_Fn>, __y: transform_view_iterator<_Fn>) -> bool {
    eq(__x.__current, __y.__current)
}

rt::forward!(transform_view_iterator<StackArgsClosure> as Deref: deref(self) -> Input = Self::deref);
rt::forward!(transform_view_iterator<CallWithSpreadArgsNoSpreadClosure> as Deref: deref(self) -> Input = Self::deref);
rt::forward!(transform_view_iterator<ConstructWithSpreadArgsNoSpreadClosure> as Deref: deref(self) -> Input = Self::deref);
rt::forward!(transform_view_iterator<NodeBaseInputsClosure> as Deref: deref(self) -> Input = Self::deref);

impl<T: Copy> Deref for transform_view_iterator<ArgsFromToClosure<3, T>> {
    #[inline(always)]
    unsafe fn deref(&self) -> Input { transform_view_iterator::<ArgsFromToClosure<3, T>>::deref_2(*self) }
}

impl<T: Copy> Deref for transform_view_iterator<ArgsFromToClosure<1, T>> {
    #[inline(always)]
    unsafe fn deref(&self) -> Input { transform_view_iterator::<ArgsFromToClosure<1, T>>::deref_2(*self) }
}

impl<T: Copy> Deref for transform_view_iterator<ArgsFromToClosure<2, T>> {
    #[inline(always)]
    unsafe fn deref(&self) -> Input { transform_view_iterator::<ArgsFromToClosure<2, T>>::deref_2(*self) }
}

impl<T: Copy> Deref for transform_view_iterator<ArgsFromToClosure<4, T>> {
    #[inline(always)]
    unsafe fn deref(&self) -> Input { transform_view_iterator::<ArgsFromToClosure<4, T>>::deref_2(*self) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransformFn {
    pub _empty: u8,
}

impl TransformFn {
    #[inline]
    pub unsafe fn call<_Fn: Copy>(self, __range: iota_view, __f: Ptr<_Fn>) -> transform_view<_Fn> {
        transform_view::new(__range, *__f)
    }
}

pub const TRANSFORM: TransformFn = TransformFn { _empty: 0 };
