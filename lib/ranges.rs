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

use crate::experimental::redline::commands::minimize_command;
use crate::imports::__libcpp_verbose_abort;
use crate::include::v8_local_handle::{Data, Size};
use crate::lib::functional::invoke_2;
use crate::lib::initializer_list::initializer_list;
use crate::lib::utility::{IN_PLACE, in_place_t};
use crate::lib::vector::VectorWasmType;
use crate::src::base::iterator::Dec;
use crate::src::base::small_vector::{Begin, End};
use crate::src::base::vector::{ConstVector, Vector};
use crate::src::compiler::bytecode_analysis::LoopInfo;
use crate::src::maglev::maglev_ir::{
    ArgsFromToClosure, Call, CallForwardVarargs, CallKnownApiFunction, CallKnownBuiltin, CallKnownJSFunction,
    CallRuntime, CallSelf, Construct, ConstructForwardVarargs, ValueNode,
};
use crate::src::objects::js_duration_format::FieldStyle;
use crate::src::zone::zone_containers::ZoneVector;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __fn {
    pub _empty: u8,
}

impl __fn {
    #[inline]
    pub unsafe fn call<_Tp: Copy, const NP: usize>(self, __t: *mut [_Tp; NP]) -> *mut _Tp { (__t as *mut _Tp).add(0) }

    #[inline]
    pub unsafe fn call_2<_Tp: Copy, T: Copy, U: Copy>(self, __t: _Tp) -> T
    where
        ZoneVector<U>: Begin<_Tp, T>,
    {
        <ZoneVector<U> as Begin<_Tp, T>>::begin(__t)
    }

    #[inline]
    pub unsafe fn call_loop_info(self, __t: ConstVector<LoopInfo>) -> *const LoopInfo { __t.begin() }

    #[inline]
    pub unsafe fn call_i32(self, __t: iota_view) -> iota_view_iterator { __t.begin() }

    #[inline]
    pub unsafe fn call_value_node(self, __t: Vector<*mut ValueNode>) -> *mut *mut ValueNode { __t.begin() }
}

pub const BEGIN: __fn = __fn { _empty: 0 };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EndFn {
    pub _empty: u8,
}

impl EndFn {
    #[inline]
    pub unsafe fn call<_Tp: Copy, const NP: usize>(self, __t: *mut [_Tp; NP]) -> *mut _Tp { (__t as *mut _Tp).add(NP) }

    #[inline]
    pub unsafe fn call_2<_Tp: Copy, T: Copy, U: Copy>(self, __t: _Tp) -> T
    where
        ZoneVector<U>: End<_Tp, T>,
    {
        <ZoneVector<U> as End<_Tp, T>>::end(__t)
    }

    #[inline]
    pub unsafe fn call_loop_info(self, __t: ConstVector<LoopInfo>) -> *const LoopInfo { __t.end() }

    #[inline]
    pub unsafe fn call_i32(self, __t: iota_view) -> iota_view_iterator { __t.end() }

    #[inline]
    pub unsafe fn call_value_node(self, __t: Vector<*mut ValueNode>) -> *mut *mut ValueNode { __t.end() }
}

pub const END: EndFn = EndFn { _empty: 0 };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataFn {
    pub _empty: u8,
}

impl DataFn {
    #[inline]
    pub unsafe fn call_field_style(self, __t: initializer_list<FieldStyle>) -> *const FieldStyle { __t.data() }

    #[inline]
    pub unsafe fn call<_Tp: Copy, T: Copy, U: Copy>(self, __t: _Tp) -> T
    where
        U: Data<_Tp, T>,
    {
        <U as Data<_Tp, T>>::data(__t)
    }

    #[inline]
    pub unsafe fn call_2<T: Copy>(self, __t: Vector<T>) -> *mut T { __t.data() }

    #[inline]
    pub unsafe fn call_3<T: Copy>(self, __t: ConstVector<T>) -> *const T { __t.data() }

    #[inline]
    pub unsafe fn call_ref<T: Copy, U: Copy>(self, __t: *mut T) -> U
    where
        T: Data<*const T, U>,
    {
        <T as Data<*const T, U>>::data(__t)
    }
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
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        (*this).__value = (*this).__value.wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn dec(this: *mut Self) -> *mut Self {
        (*this).__value = (*this).__value.wrapping_sub(1);
        this
    }

    #[inline]
    pub unsafe fn add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__value = (*this).__value.wrapping_add(__n as i32);
        this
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
        rt::check!(this.__value <= this.__bound_sentinel, __libcpp_verbose_abort(c"%s".as_ptr(), c"iota_view.h:328: libc++ Hardening assertion bool(__value_ <= __bound_sentinel_) failed: iota_view: bound must be reachable from value\n".as_ptr()));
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

pub type MovableBoxHolderArgsFromToClosure_9 = __movable_box_holder<ArgsFromToClosure<4, CallKnownBuiltin>>;

pub type MovableBoxHolderArgsFromToClosure_8 = __movable_box_holder<ArgsFromToClosure<3, Construct>>;

pub type MovableBoxHolderArgsFromToClosure_3 = __movable_box_holder<ArgsFromToClosure<4, CallSelf>>;

pub type MovableBoxHolderArgsFromToClosure_4 = __movable_box_holder<ArgsFromToClosure<1, CallRuntime>>;

pub type MovableBoxHolderArgsFromToClosure_6 = __movable_box_holder<ArgsFromToClosure<1, CallKnownApiFunction>>;

pub type MovableBoxHolderArgsFromToClosure = __movable_box_holder<ArgsFromToClosure<3, ConstructForwardVarargs>>;

pub type MovableBoxHolderArgsFromToClosure_7 = __movable_box_holder<ArgsFromToClosure<2, Call>>;

pub type MovableBoxHolderArgsFromToClosure_2 = __movable_box_holder<ArgsFromToClosure<4, CallKnownJSFunction>>;

pub type MovableBoxHolderArgsFromToClosure_5 = __movable_box_holder<ArgsFromToClosure<2, CallForwardVarargs>>;

impl<_Tp: Copy> __movable_box_holder<_Tp> {
    #[inline]
    pub unsafe fn new(p1: in_place_t, __args: *mut _Tp) -> Self { Self { __val: *__args } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __movable_box<_Tp> {
    pub __holder: __movable_box_holder<_Tp>,
}

pub type MovableBoxArgsFromToClosure_3 = __movable_box<ArgsFromToClosure<3, ConstructForwardVarargs>>;

pub type MovableBoxArgsFromToClosure_8 = __movable_box<ArgsFromToClosure<4, CallKnownJSFunction>>;

pub type MovableBoxArgsFromToClosure_5 = __movable_box<ArgsFromToClosure<4, CallSelf>>;

pub type MovableBoxArgsFromToClosure_4 = __movable_box<ArgsFromToClosure<1, CallRuntime>>;

pub type MovableBoxArgsFromToClosure_9 = __movable_box<ArgsFromToClosure<2, CallForwardVarargs>>;

pub type MovableBoxArgsFromToClosure_2 = __movable_box<ArgsFromToClosure<1, CallKnownApiFunction>>;

pub type MovableBoxArgsFromToClosure_7 = __movable_box<ArgsFromToClosure<2, Call>>;

pub type MovableBoxArgsFromToClosure_6 = __movable_box<ArgsFromToClosure<3, Construct>>;

pub type MovableBoxArgsFromToClosure = __movable_box<ArgsFromToClosure<4, CallKnownBuiltin>>;

impl<_Tp: Copy> __movable_box<_Tp> {
    #[inline]
    pub unsafe fn new(__inplace: in_place_t, __args: *mut _Tp) -> Self {
        Self { __holder: __movable_box_holder::<_Tp>::new(__inplace, __args) }
    }

    #[inline]
    pub unsafe fn deref(this: *mut Self) -> *mut _Tp { &raw mut (*this).__holder.__val }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SizeFn {
    pub _empty: u8,
}

impl SizeFn {
    /// `[range.prim.size]`: `auto(t.size())` is a valid expression.
    #[inline]
    pub unsafe fn call_t_field_style(self, __t: initializer_list<FieldStyle>) -> usize { __t.size() }

    #[inline]
    pub unsafe fn call_t_u8_vector(self, __t: *const VectorWasmType) -> usize { VectorWasmType::size(__t) }

    #[inline]
    pub unsafe fn call_t<T: Copy>(self, __t: Vector<T>) -> usize { __t.size() }

    #[inline]
    pub unsafe fn call_t_2<T: Copy>(self, __t: ConstVector<T>) -> usize { __t.size() }

    #[inline]
    pub unsafe fn call_t_ref<T: Copy>(self, __t: *mut T) -> usize
    where
        T: Size,
    {
        <T as Size>::size(__t)
    }
}

pub const SIZE: SizeFn = SizeFn { _empty: 0 };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct transform_view<_Fn> {
    pub __func: __movable_box<_Fn>,
    pub __base: iota_view,
}

pub type TransformViewArgsFromToClosure = transform_view<ArgsFromToClosure<4, CallKnownBuiltin>>;

pub type TransformViewArgsFromToClosure_4 = transform_view<ArgsFromToClosure<1, CallKnownApiFunction>>;

pub type TransformViewArgsFromToClosure_6 = transform_view<ArgsFromToClosure<3, ConstructForwardVarargs>>;

pub type TransformViewArgsFromToClosure_2 = transform_view<ArgsFromToClosure<1, CallRuntime>>;

pub type TransformViewArgsFromToClosure_9 = transform_view<ArgsFromToClosure<4, CallSelf>>;

pub type TransformViewArgsFromToClosure_5 = transform_view<ArgsFromToClosure<3, Construct>>;

pub type TransformViewArgsFromToClosure_3 = transform_view<ArgsFromToClosure<2, Call>>;

pub type TransformViewArgsFromToClosure_8 = transform_view<ArgsFromToClosure<4, CallKnownJSFunction>>;

pub type TransformViewArgsFromToClosure_7 = transform_view<ArgsFromToClosure<2, CallForwardVarargs>>;

impl<_Fn: Copy> transform_view<_Fn> {
    #[inline]
    pub unsafe fn new(__base: iota_view, mut __func: _Fn) -> Self {
        Self { __func: __movable_box::<_Fn>::new(IN_PLACE, &raw mut __func), __base }
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> transform_view_iterator<_Fn> {
        transform_view_iterator::<_Fn>::new(this, BEGIN.call_i32((*this).__base))
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> transform_view_iterator<_Fn> {
        transform_view_iterator::<_Fn>::new(this, END.call_i32((*this).__base))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct transform_view_iterator<_Fn> {
    pub __parent: *mut transform_view<_Fn>,
    pub __current: iota_view_iterator,
}

pub type TransformViewIteratorArgsFromToClosure_3 = transform_view_iterator<ArgsFromToClosure<4, CallKnownBuiltin>>;

pub type TransformViewIteratorArgsFromToClosure_5 = transform_view_iterator<ArgsFromToClosure<1, CallRuntime>>;

pub type TransformViewIteratorArgsFromToClosure = transform_view_iterator<ArgsFromToClosure<2, Call>>;

pub type TransformViewIteratorArgsFromToClosure_7 = transform_view_iterator<ArgsFromToClosure<1, CallKnownApiFunction>>;

pub type TransformViewIteratorArgsFromToClosure_9 = transform_view_iterator<ArgsFromToClosure<3, Construct>>;

pub type TransformViewIteratorArgsFromToClosure_4 =
    transform_view_iterator<ArgsFromToClosure<3, ConstructForwardVarargs>>;

pub type TransformViewIteratorArgsFromToClosure_8 = transform_view_iterator<ArgsFromToClosure<2, CallForwardVarargs>>;

pub type TransformViewIteratorArgsFromToClosure_6 = transform_view_iterator<ArgsFromToClosure<4, CallKnownJSFunction>>;

pub type TransformViewIteratorArgsFromToClosure_2 = transform_view_iterator<ArgsFromToClosure<4, CallSelf>>;

impl<_Fn: Copy> transform_view_iterator<_Fn> {
    #[inline]
    pub unsafe fn new(__parent: *mut transform_view<_Fn>, __current: iota_view_iterator) -> Self {
        Self { __parent, __current }
    }

    #[inline]
    pub unsafe fn deref<T: Copy, const N: usize>(self) -> T
    where
        _Fn: minimize_command::Call<i32, T, N, (), 0>,
    {
        invoke_2::<*mut _Fn, i32, T, *mut _Fn, N>(
            __movable_box::<_Fn>::deref(&raw mut (*self.__parent).__func),
            self.__current.deref(),
        )
    }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        iota_view_iterator::inc(&raw mut (*this).__current);
        this
    }

    #[inline]
    pub unsafe fn dec(this: *mut Self) -> *mut Self {
        iota_view_iterator::dec(&raw mut (*this).__current);
        this
    }
}

#[inline]
pub unsafe fn eq_iterator<_Fn: Copy>(__x: transform_view_iterator<_Fn>, __y: transform_view_iterator<_Fn>) -> bool {
    eq(__x.__current, __y.__current)
}

impl<_Fn: Copy> Dec for transform_view_iterator<_Fn> {
    #[inline(always)]
    unsafe fn dec(this: *mut Self) -> *mut Self { transform_view_iterator::<_Fn>::dec(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransformFn {
    pub _empty: u8,
}

impl TransformFn {
    #[inline]
    pub unsafe fn call<_Fn: Copy>(self, __range: iota_view, __f: *mut _Fn) -> transform_view<_Fn> {
        transform_view::<_Fn>::new(__range, *__f)
    }
}

pub const TRANSFORM: TransformFn = TransformFn { _empty: 0 };
