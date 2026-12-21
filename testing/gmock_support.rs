// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From testing/gmock-support.h

use std::marker::PhantomData;
use std::ptr;
use crate::imports::strcmp;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_primitive::Utf8Value;
use crate::include::v8_value::Value;
use crate::lib::initializer_list::initializer_list;
use crate::lib::math::isnan_f64;
use crate::lib::memory::allocator;
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::string::{add_string, add_string_string, string};
use crate::lib::tuple::{tuple_1, tuple_1_2};
use crate::lib::vector::vector;
use crate::src::compiler::node::Node;
use crate::test_::unittests::copies::lib::tuple::{TupleF32, TupleF64};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::NewWithScopesClosure;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    MatcherBaseImpl, MatcherBaseImpl_2, NewWithGmockP0, NewWithGmockP0I32,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::Print;
use crate::third_party::googletest::src::googlemock::src::gmock_matchers::format_matcher_description;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    DescribeTo, MatchAndExplain, MatchResultListener, Matcher, MatcherDescriberInterface, MatcherInterface,
    make_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    TersePrintPrefixToStrings, UniversalPrinter, UniversalTersePrinter, UniversalTersePrinterStr, print_to_string,
    print_to_string_2, universal_terse_print_tuple_fields_to_strings,
};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Capture {
    pub value: Ptr<Node>,
    pub has_value: bool,
}

impl Capture {
    #[inline]
    pub unsafe fn new() -> Self { Self { value: Ptr::null(), has_value: false } }

    #[inline]
    pub unsafe fn value(&self) -> Ptr<Ptr<Node>> { self.value.p() }

    #[inline]
    pub unsafe fn has_value(self) -> bool { self.has_value }

    #[inline]
    pub unsafe fn set_value(&self, value: Ptr<Node>) {
        // DCHECK(!has_value());
        self.m().value = value;
        self.m().has_value = true;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CaptureEqMatcher {
    pub base: MatcherInterface<Ptr<Node>>,
    pub capture: Ptr<Capture>,
}

rt::derives!(CaptureEqMatcher, base: MatcherInterface<Ptr<Node>>);

impl CaptureEqMatcher {
    #[inline]
    pub unsafe fn destroy(&self) { MatcherInterface::<Ptr<Node>>::destroy(self); }

    #[inline]
    pub unsafe fn new(capture: Ptr<Capture>) -> Self {
        let mut this = Self { base: MatcherInterface::<Ptr<Node>>::new_node(), capture };
        this.vptr = Ptr::new(rt::table!(CAPTURE_EQ_MATCHER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        print_str(os, c"captured by ".p()).shl_void(self.capture.cast());
        if self.capture.has_value() {
            print_str(os, c" which has value ".p()).shl_void((*self.capture.value()).cast());
        }
    }

    #[inline]
    pub unsafe fn match_and_explain(&self, value: Ptr<Node>, listener: Ptr<MatchResultListener>) -> bool {
        if !self.capture.has_value() {
            self.capture.set_value(value);
            return true;
        }
        if value != *self.capture.value() {
            listener.shl_i8::<23>(Ptr::new(rt::literal(b"which is not equal to \0"))).shl_ptr(self.capture.value());
            return false;
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CaptureEqMatcherVtable {
    pub destroy: unsafe fn(*mut CaptureEqMatcher),
    pub delete: unsafe fn(*mut CaptureEqMatcher),
    pub describe_to: unsafe fn(*const CaptureEqMatcher, *mut ostream),
    pub describe_negation_to: unsafe fn(*const CaptureEqMatcher, *mut ostream),
    pub match_and_explain: unsafe fn(*const CaptureEqMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static CAPTURE_EQ_MATCHER_VTABLE: rt::Const<(rt::VTable<CaptureEqMatcherVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CaptureEqMatcherVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
        },
        match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
    },
},));

/// Creates a polymorphic matcher that matches anything whose bit representation
/// is equal to that of {x}.
#[inline]
pub unsafe fn bit_eq<x_type: Copy, T: Copy>(gmock_p0: x_type) -> BitEqMatcherP<x_type, T>
where
    T: NewWithScopesClosure<x_type, x_type>,
{
    // Creates a polymorphic matcher that matches anything whose bit representation
    // is equal to that of {x}.
    BitEqMatcherP::<x_type, T>::new(gmock_p0)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitEqMatcherP<x_type, T = TupleF32> {
    pub base: MatcherBaseImpl<BitEqMatcherP<x_type, T>, T>,
    pub _of: PhantomData<x_type>,
}

rt::derives!([x_type: Copy, T: Copy] BitEqMatcherP<x_type, T>, base: MatcherBaseImpl<BitEqMatcherP<x_type, T>, T>);

impl<x_type: Copy, T: Copy> BitEqMatcherP<x_type, T> {
    #[inline]
    pub unsafe fn new(p1: x_type) -> Self
    where
        T: NewWithScopesClosure<x_type, x_type>,
    {
        Self { base: MatcherBaseImpl::<BitEqMatcherP<x_type, T>, T>::new::<x_type>(p1), _of: PhantomData }
    }
}

impl<x_type: Copy, arg_type: Copy> BitEqMatcherPGmockImpl<x_type, arg_type> {
    pub unsafe fn match_and_explain(&self, arg: Ptr<x_type>, result_listener: Ptr<MatchResultListener>) -> bool {
        rt::memcmp(arg.cast::<rt::c_void>(), self.x.p().cast::<rt::c_void>(), size_of::<x_type>()) == 0
    }

    #[inline]
    pub unsafe fn describe_negation_to<T: Copy>(&self, gmock_os: Ptr<ostream>)
    where
        UniversalPrinter: Print<x_type>,
        T: New<x_type>,
        Ptr<T>: TersePrintPrefixToStrings,
    {
        // Creates a polymorphic matcher that matches anything whose bit representation
        // is equal to that of {x}.
        rt::object!(string, t = self.format_description::<T>(true));
        print_string(gmock_os, t);
    }

    #[inline]
    pub unsafe fn describe_to<T: Copy>(&self, gmock_os: Ptr<ostream>)
    where
        UniversalPrinter: Print<x_type>,
        T: New<x_type>,
        Ptr<T>: TersePrintPrefixToStrings,
    {
        // Creates a polymorphic matcher that matches anything whose bit representation
        // is equal to that of {x}.
        rt::object!(string, t = self.format_description::<T>(false));
        print_string(gmock_os, t);
    }

    #[inline]
    pub unsafe fn format_description<T: Copy>(&self, ret: Ptr<string>, negation: bool)
    where
        UniversalPrinter: Print<x_type>,
        T: New<x_type>,
        Ptr<T>: TersePrintPrefixToStrings,
    {
        // Creates a polymorphic matcher that matches anything whose bit representation
        // is equal to that of {x}.
        rt::scoped!(string, gmock_description = string::new());
        {
            rt::scoped!(
                string,
                t = string::with_value(if negation { c"isn't".p() } else { c"is".p() }, rt::zeroed!(allocator<i8>))
            );
            rt::object!(string, t_2 = add_string(t.p(), c" bitwise equal to ".p()));
            rt::object!(string, t_3 = print_to_string::<x_type, UniversalTersePrinter, UniversalPrinter>(self.x.p()));
            rt::object!(string, t_4 = add_string_string(t_2, t_3));
            gmock_description.assign_move(t_4);
        }
        if !gmock_description.empty() {
            *ret.m() = string::new_move(gmock_description.p());
            return;
        }
        rt::scoped!(
            vector<Ptr<i8>, allocator<Ptr<i8>>>,
            t = vector::from_initializer_list(initializer_list::of(&[c"x".p()]))
        );
        let mut t_2 = <T as New<x_type>>::new(self.x);
        rt::object!(vector<string, allocator<string>>, t_3 = universal_terse_print_tuple_fields_to_strings::<T>(t_2.p()));
        format_matcher_description(ret, negation, c"BitEq".p(), t.p(), t_3);
    }

    #[inline]
    pub unsafe fn destroy(&self) { MatcherInterface::<Ptr<x_type>>::destroy(self); }
}

pub trait New<_Tp0>: Sized {
    unsafe fn new(__t: _Tp0) -> Self;
}

impl<x_type: Copy, arg_type: Copy, T: Copy> DescribeTo<T> for BitEqMatcherPGmockImpl<x_type, arg_type>
where
    UniversalPrinter: Print<x_type>,
    T: New<x_type>,
    Ptr<T>: TersePrintPrefixToStrings,
{
    #[inline(always)]
    unsafe fn describe_to(&self, gmock_os: Ptr<ostream>) {
        BitEqMatcherPGmockImpl::<x_type, arg_type>::describe_to::<T>(self, gmock_os)
    }
}

impl<x_type: Copy, arg_type: Copy> MatchAndExplain<Ptr<x_type>> for BitEqMatcherPGmockImpl<x_type, arg_type> {
    #[inline(always)]
    unsafe fn match_and_explain(&self, arg: Ptr<x_type>, result_listener: Ptr<MatchResultListener>) -> bool {
        BitEqMatcherPGmockImpl::<x_type, arg_type>::match_and_explain(self, arg, result_listener)
    }
}

rt::forward!(BitEqMatcherPGmockImpl<f64, Ptr<f64>> as NewWithGmockP0: new(gmock_p0: f64) -> Self = Self::new);
rt::forward!(BitEqMatcherPGmockImpl<f64, f64> as NewWithGmockP0: new(gmock_p0: f64) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitEqMatcherPGmockImpl<x_type, arg_type> {
    pub base: MatcherInterface<Ptr<x_type>>,
    /// Creates a polymorphic matcher that matches anything whose bit representation
    /// is equal to that of {x}.
    pub x: x_type,
    pub _of: PhantomData<arg_type>,
}

rt::derives!([x_type: Copy, arg_type: Copy] BitEqMatcherPGmockImpl<x_type, arg_type>, base: MatcherInterface<Ptr<x_type>>);

impl BitEqMatcherPGmockImpl<f64, Ptr<f64>> {
    #[inline]
    pub unsafe fn new(gmock_p0: f64) -> Self {
        let mut this = Self { base: MatcherInterface::<Ptr<f64>>::new_f64(), x: gmock_p0, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(BIT_EQ_MATCHER_P_GMOCK_IMPL_F64_VTABLE));
        this
    }
}

impl BitEqMatcherPGmockImpl<f64, f64> {
    #[inline]
    pub unsafe fn new(gmock_p0: f64) -> Self {
        let mut this = Self { base: MatcherInterface::<Ptr<f64>>::new_f64(), x: gmock_p0, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(BIT_EQ_MATCHER_P_GMOCK_IMPL_F64_2_VTABLE));
        this
    }
}

impl BitEqMatcherPGmockImpl<f32, f32> {
    #[inline]
    pub unsafe fn new(gmock_p0: f32) -> Self {
        let mut this = Self { base: MatcherInterface::<Ptr<f32>>::new_f32(), x: gmock_p0, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(BIT_EQ_MATCHER_P_GMOCK_IMPL_F32_VTABLE));
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitEqMatcherPGmockImplVtable<x_type, arg_type> {
    pub destroy: unsafe fn(*mut BitEqMatcherPGmockImpl<x_type, arg_type>),
    pub delete: unsafe fn(*mut BitEqMatcherPGmockImpl<x_type, arg_type>),
    pub describe_to: unsafe fn(*const BitEqMatcherPGmockImpl<x_type, arg_type>, *mut ostream),
    pub describe_negation_to: unsafe fn(*const BitEqMatcherPGmockImpl<x_type, arg_type>, *mut ostream),
    pub match_and_explain:
        unsafe fn(*const BitEqMatcherPGmockImpl<x_type, arg_type>, *const x_type, *mut MatchResultListener) -> bool,
    pub _of: PhantomData<arg_type>,
}

pub static BIT_EQ_MATCHER_P_GMOCK_IMPL_F64_VTABLE: rt::Const<(
    rt::VTable<BitEqMatcherPGmockImplVtable<f64, Ptr<f64>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BitEqMatcherPGmockImplVtable::<f64, Ptr<f64>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to::<TupleF64>(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to::<TupleF64>(Ptr::new(p1)) },
        match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
        _of: PhantomData,
    },
},));

pub static BIT_EQ_MATCHER_P_GMOCK_IMPL_F64_2_VTABLE: rt::Const<(rt::VTable<BitEqMatcherPGmockImplVtable<f64, f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BitEqMatcherPGmockImplVtable::<f64, f64> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to::<TupleF64>(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to::<TupleF64>(Ptr::new(p1)) },
            match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
            _of: PhantomData,
        },
    },));

pub static BIT_EQ_MATCHER_P_GMOCK_IMPL_F32_VTABLE: rt::Const<(rt::VTable<BitEqMatcherPGmockImplVtable<f32, f32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BitEqMatcherPGmockImplVtable::<f32, f32> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to::<TupleF32>(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to::<TupleF32>(Ptr::new(p1)) },
            match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
            _of: PhantomData,
        },
    },));

/// Creates a polymorphic matcher that matches JSValue to Int32.
#[inline]
pub unsafe fn is_int32(gmock_p0: i32) -> IsInt32MatcherP {
    // Creates a polymorphic matcher that matches JSValue to Int32.
    IsInt32MatcherP::new(gmock_p0)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsInt32MatcherP {
    pub base: MatcherBaseImpl<IsInt32MatcherP>,
}

rt::derives!(IsInt32MatcherP, base: MatcherBaseImpl<IsInt32MatcherP>);

impl IsInt32MatcherP {
    #[inline]
    pub unsafe fn new(p1: i32) -> Self { Self { base: MatcherBaseImpl::new(p1) } }
}

impl IsInt32MatcherPGmockImpl {
    pub unsafe fn match_and_explain(&self, arg: Ptr<Local<Value>>, result_listener: Ptr<MatchResultListener>) -> bool {
        arg.is_int32()
            && Ptr::to(&mut arg.int32_value(Isolate::get_current().get_current_context())).from_just_move()
                == self.expected
    }

    #[inline]
    pub unsafe fn describe_negation_to(&self, gmock_os: Ptr<ostream>) {
        // Creates a polymorphic matcher that matches JSValue to Int32.
        rt::object!(string, t = self.format_description(true));
        print_string(gmock_os, t);
    }

    #[inline]
    pub unsafe fn describe_to(&self, gmock_os: Ptr<ostream>) {
        // Creates a polymorphic matcher that matches JSValue to Int32.
        rt::object!(string, t = self.format_description(false));
        print_string(gmock_os, t);
    }

    #[inline]
    pub unsafe fn format_description(&self, ret: Ptr<string>, negation: bool) {
        // Creates a polymorphic matcher that matches JSValue to Int32.
        rt::scoped!(string, gmock_description = string::new());
        {
            rt::scoped!(
                string,
                t = string::with_value(if negation { c"isn't".p() } else { c"is".p() }, rt::zeroed!(allocator<i8>))
            );
            rt::object!(string, t_2 = add_string(t.p(), c" Int32 ".p()));
            rt::object!(string, t_3 = print_to_string_2::<i32>(self.expected.p()));
            rt::object!(string, t_4 = add_string_string(t_2, t_3));
            gmock_description.assign_move(t_4);
        }
        if !gmock_description.empty() {
            *ret.m() = string::new_move(gmock_description.p());
            return;
        }
        rt::scoped!(
            vector<Ptr<i8>, allocator<Ptr<i8>>>,
            t = vector::from_initializer_list(initializer_list::of(&[c"expected".p()]))
        );
        let mut t_2 = tuple_1_2::new(self.expected);
        rt::object!(vector<string, allocator<string>>, t_3 = universal_terse_print_tuple_fields_to_strings::<tuple_1_2>(t_2.p()));
        format_matcher_description(ret, negation, c"IsInt32".p(), t.p(), t_3);
    }

    #[inline]
    pub unsafe fn new(gmock_p0: i32) -> Self {
        let mut this = Self { base: MatcherInterface::<Ptr<Local<Value>>>::new_value(), expected: gmock_p0 };
        this.vptr = Ptr::new(rt::table!(IS_INT32_MATCHER_P_GMOCK_IMPL_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { MatcherInterface::<Ptr<Local<Value>>>::destroy(self); }
}

rt::forward!(IsInt32MatcherPGmockImpl as NewWithGmockP0I32<i32>: new(gmock_p0: i32) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsInt32MatcherPGmockImpl {
    pub base: MatcherInterface<Ptr<Local<Value>>>,
    /// Creates a polymorphic matcher that matches JSValue to Int32.
    pub expected: i32,
}

rt::derives!(IsInt32MatcherPGmockImpl, base: MatcherInterface<Ptr<Local<Value>>>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsInt32MatcherPGmockImplVtable {
    pub destroy: unsafe fn(*mut IsInt32MatcherPGmockImpl),
    pub delete: unsafe fn(*mut IsInt32MatcherPGmockImpl),
    pub describe_to: unsafe fn(*const IsInt32MatcherPGmockImpl, *mut ostream),
    pub describe_negation_to: unsafe fn(*const IsInt32MatcherPGmockImpl, *mut ostream),
    pub match_and_explain:
        unsafe fn(*const IsInt32MatcherPGmockImpl, *const Local<Value>, *mut MatchResultListener) -> bool,
}

pub static IS_INT32_MATCHER_P_GMOCK_IMPL_VTABLE: rt::Const<(rt::VTable<IsInt32MatcherPGmockImplVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IsInt32MatcherPGmockImplVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
        },
    },));

/// Creates a polymorphic matcher that matches JSValue to String.
#[inline]
pub unsafe fn is_string(gmock_p0: Ptr<i8>) -> IsStringMatcherP {
    // Creates a polymorphic matcher that matches JSValue to String.
    IsStringMatcherP::new(gmock_p0)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsStringMatcherP {
    pub base: MatcherBaseImpl<IsStringMatcherP, tuple_1<Ptr<i8>>>,
}

rt::derives!(IsStringMatcherP, base: MatcherBaseImpl<IsStringMatcherP, tuple_1<Ptr<i8>>>);

impl IsStringMatcherP {
    #[inline]
    pub unsafe fn new(p1: Ptr<i8>) -> Self { Self { base: MatcherBaseImpl::new(p1) } }
}

impl IsStringMatcherPGmockImpl {
    pub unsafe fn match_and_explain(&self, arg: Ptr<Local<Value>>, result_listener: Ptr<MatchResultListener>) -> bool {
        if !arg.is_string() {
            return false;
        }
        rt::object!(utf8 = Utf8Value::construct(Isolate::get_current(), *arg));
        strcmp(self.expected.raw(), (*utf8).deref_mut().raw()) == 0
    }

    #[inline]
    pub unsafe fn describe_negation_to(&self, gmock_os: Ptr<ostream>) {
        // Creates a polymorphic matcher that matches JSValue to String.
        rt::object!(string, t = self.format_description(true));
        print_string(gmock_os, t);
    }

    #[inline]
    pub unsafe fn describe_to(&self, gmock_os: Ptr<ostream>) {
        // Creates a polymorphic matcher that matches JSValue to String.
        rt::object!(string, t = self.format_description(false));
        print_string(gmock_os, t);
    }

    #[inline]
    pub unsafe fn format_description(&self, ret: Ptr<string>, negation: bool) {
        // Creates a polymorphic matcher that matches JSValue to String.
        rt::scoped!(string, gmock_description = string::new());
        {
            rt::scoped!(
                string,
                t = string::with_value(if negation { c"isn't".p() } else { c"is".p() }, rt::zeroed!(allocator<i8>))
            );
            rt::object!(string, t_2 = add_string(t.p(), c" String ".p()));
            rt::object!(string, t_3 = print_to_string::<Ptr<i8>, UniversalTersePrinterStr, ()>(self.expected.p()));
            rt::object!(string, t_4 = add_string_string(t_2, t_3));
            gmock_description.assign_move(t_4);
        }
        if !gmock_description.empty() {
            *ret.m() = string::new_move(gmock_description.p());
            return;
        }
        rt::scoped!(
            vector<Ptr<i8>, allocator<Ptr<i8>>>,
            t = vector::from_initializer_list(initializer_list::of(&[c"expected".p()]))
        );
        let mut t_2 = tuple_1::new(self.expected);
        rt::object!(vector<string, allocator<string>>, t_3 = universal_terse_print_tuple_fields_to_strings::<tuple_1<Ptr<i8>>>(t_2.p()));
        format_matcher_description(ret, negation, c"IsString".p(), t.p(), t_3);
    }

    #[inline]
    pub unsafe fn new(gmock_p0: Ptr<i8>) -> Self {
        let mut this = Self { base: MatcherInterface::<Ptr<Local<Value>>>::new_value(), expected: gmock_p0 };
        this.vptr = Ptr::new(rt::table!(IS_STRING_MATCHER_P_GMOCK_IMPL_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { MatcherInterface::<Ptr<Local<Value>>>::destroy(self); }
}

rt::forward!(IsStringMatcherPGmockImpl as NewWithGmockP0I32<Ptr<i8>>: new(gmock_p0: Ptr<i8>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsStringMatcherPGmockImpl {
    pub base: MatcherInterface<Ptr<Local<Value>>>,
    /// Creates a polymorphic matcher that matches JSValue to String.
    pub expected: Ptr<i8>,
}

rt::derives!(IsStringMatcherPGmockImpl, base: MatcherInterface<Ptr<Local<Value>>>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsStringMatcherPGmockImplVtable {
    pub destroy: unsafe fn(*mut IsStringMatcherPGmockImpl),
    pub delete: unsafe fn(*mut IsStringMatcherPGmockImpl),
    pub describe_to: unsafe fn(*const IsStringMatcherPGmockImpl, *mut ostream),
    pub describe_negation_to: unsafe fn(*const IsStringMatcherPGmockImpl, *mut ostream),
    pub match_and_explain:
        unsafe fn(*const IsStringMatcherPGmockImpl, *const Local<Value>, *mut MatchResultListener) -> bool,
}

pub static IS_STRING_MATCHER_P_GMOCK_IMPL_VTABLE: rt::Const<(rt::VTable<IsStringMatcherPGmockImplVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IsStringMatcherPGmockImplVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
        },
    },));

/// Creates a polymorphic matcher that matches JSValue to Undefined.
#[inline]
pub unsafe fn is_undefined() -> IsUndefinedMatcher {
    // Creates a polymorphic matcher that matches JSValue to Undefined.
    IsUndefinedMatcher { _empty: 0 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsUndefinedMatcher {
    pub _empty: u8,
}

impl IsUndefinedMatcherGmockImpl {
    pub unsafe fn match_and_explain(&self, arg: Ptr<Local<Value>>, result_listener: Ptr<MatchResultListener>) -> bool {
        arg.is_undefined()
    }

    #[inline]
    pub unsafe fn describe_negation_to(&self, gmock_os: Ptr<ostream>) {
        // Creates a polymorphic matcher that matches JSValue to Undefined.
        rt::object!(string, t = self.format_description(true));
        print_string(gmock_os, t);
    }

    #[inline]
    pub unsafe fn describe_to(&self, gmock_os: Ptr<ostream>) {
        // Creates a polymorphic matcher that matches JSValue to Undefined.
        rt::object!(string, t = self.format_description(false));
        print_string(gmock_os, t);
    }

    #[inline]
    pub unsafe fn format_description(&self, ret: Ptr<string>, negation: bool) {
        // Creates a polymorphic matcher that matches JSValue to Undefined.
        rt::object!(string, mut gmock_description = add_string(Ptr::to(&mut rt::scoped(string::with_value(if negation { c"isn't".p() } else { c"is".p() }, rt::zeroed!(allocator<i8>))).0), c" Undefined".p()));
        if !gmock_description.empty() {
            *ret.m() = string::new_move(gmock_description.p());
            return;
        }
        format_matcher_description(
            ret,
            negation,
            c"IsUndefined".p(),
            Ptr::to(&mut rt::scoped(vector::<Ptr<i8>, allocator<Ptr<i8>>>::new()).0),
            Ptr::to(&mut rt::scoped(vector::<string, allocator<string>>::new()).0),
        );
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatcherInterface::<Ptr<Local<Value>>>::new_value() };
        this.vptr = Ptr::new(rt::table!(IS_UNDEFINED_MATCHER_GMOCK_IMPL_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { MatcherInterface::<Ptr<Local<Value>>>::destroy(self); }
}

rt::forward!(IsUndefinedMatcherGmockImpl as gmock_matchers::New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsUndefinedMatcherGmockImpl {
    pub base: MatcherInterface<Ptr<Local<Value>>>,
}

rt::derives!(IsUndefinedMatcherGmockImpl, base: MatcherInterface<Ptr<Local<Value>>>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsUndefinedMatcherGmockImplVtable {
    pub destroy: unsafe fn(*mut IsUndefinedMatcherGmockImpl),
    pub delete: unsafe fn(*mut IsUndefinedMatcherGmockImpl),
    pub describe_to: unsafe fn(*const IsUndefinedMatcherGmockImpl, *mut ostream),
    pub describe_negation_to: unsafe fn(*const IsUndefinedMatcherGmockImpl, *mut ostream),
    pub match_and_explain:
        unsafe fn(*const IsUndefinedMatcherGmockImpl, *const Local<Value>, *mut MatchResultListener) -> bool,
}

pub static IS_UNDEFINED_MATCHER_GMOCK_IMPL_VTABLE: rt::Const<(rt::VTable<IsUndefinedMatcherGmockImplVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IsUndefinedMatcherGmockImplVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
        },
    },));

/// capture_eq(capture) captures the value passed in during matching as long as it
/// is unset, and once set, compares the value for equality with the argument.
#[inline]
pub unsafe fn capture_eq(ret: Ptr<Matcher<Ptr<Node>>>, capture: Ptr<Capture>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<CaptureEqMatcher>()).cast::<CaptureEqMatcher>(),
            CaptureEqMatcher::new(capture),
        )
        .cast(),
    );
}

/// Creates a polymorphic matcher that matches any floating point NaN value.
#[inline]
pub unsafe fn is_nan() -> IsNaNMatcher {
    // Creates a polymorphic matcher that matches any floating point NaN value.
    IsNaNMatcher { _empty: 0 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsNaNMatcher {
    pub _empty: u8,
}

impl<arg_type: Copy> IsNaNMatcherGmockImpl<arg_type> {
    pub unsafe fn match_and_explain(&self, arg: Ptr<f64>, result_listener: Ptr<MatchResultListener>) -> bool {
        isnan_f64(*arg)
    }

    #[inline]
    pub unsafe fn describe_negation_to(&self, gmock_os: Ptr<ostream>) {
        // Creates a polymorphic matcher that matches any floating point NaN value.
        rt::object!(string, t = self.format_description(true));
        print_string(gmock_os, t);
    }

    #[inline]
    pub unsafe fn describe_to(&self, gmock_os: Ptr<ostream>) {
        // Creates a polymorphic matcher that matches any floating point NaN value.
        rt::object!(string, t = self.format_description(false));
        print_string(gmock_os, t);
    }

    #[inline]
    pub unsafe fn format_description(&self, ret: Ptr<string>, negation: bool) {
        // Creates a polymorphic matcher that matches any floating point NaN value.
        rt::object!(string, mut gmock_description = add_string(Ptr::to(&mut rt::scoped(string::with_value(if negation { c"isn't".p() } else { c"is".p() }, rt::zeroed!(allocator<i8>))).0), c" not a number".p()));
        if !gmock_description.empty() {
            *ret.m() = string::new_move(gmock_description.p());
            return;
        }
        format_matcher_description(
            ret,
            negation,
            c"IsNaN".p(),
            Ptr::to(&mut rt::scoped(vector::<Ptr<i8>, allocator<Ptr<i8>>>::new()).0),
            Ptr::to(&mut rt::scoped(vector::<string, allocator<string>>::new()).0),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { MatcherInterface::<Ptr<f64>>::destroy(self); }
}

rt::forward!(IsNaNMatcherGmockImpl<Ptr<f64>> as gmock_matchers::New: new() -> Self = Self::new);
rt::forward!(IsNaNMatcherGmockImpl<f64> as gmock_matchers::New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsNaNMatcherGmockImpl<arg_type> {
    pub base: MatcherInterface<Ptr<f64>>,
    pub _of: PhantomData<arg_type>,
}

rt::derives!([arg_type: Copy] IsNaNMatcherGmockImpl<arg_type>, base: MatcherInterface<Ptr<f64>>);

impl IsNaNMatcherGmockImpl<Ptr<f64>> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatcherInterface::<Ptr<f64>>::new_f64(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(IS_NAN_MATCHER_GMOCK_IMPL_VTABLE));
        this
    }
}

impl IsNaNMatcherGmockImpl<f64> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatcherInterface::<Ptr<f64>>::new_f64(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(IS_NAN_MATCHER_GMOCK_IMPL_2_VTABLE));
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsNaNMatcherGmockImplVtable<arg_type> {
    pub destroy: unsafe fn(*mut IsNaNMatcherGmockImpl<arg_type>),
    pub delete: unsafe fn(*mut IsNaNMatcherGmockImpl<arg_type>),
    pub describe_to: unsafe fn(*const IsNaNMatcherGmockImpl<arg_type>, *mut ostream),
    pub describe_negation_to: unsafe fn(*const IsNaNMatcherGmockImpl<arg_type>, *mut ostream),
    pub match_and_explain:
        unsafe fn(*const IsNaNMatcherGmockImpl<arg_type>, *const f64, *mut MatchResultListener) -> bool,
    pub _of: PhantomData<arg_type>,
}

pub static IS_NAN_MATCHER_GMOCK_IMPL_VTABLE: rt::Const<(rt::VTable<IsNaNMatcherGmockImplVtable<Ptr<f64>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IsNaNMatcherGmockImplVtable::<Ptr<f64>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
            _of: PhantomData,
        },
    },));

pub static IS_NAN_MATCHER_GMOCK_IMPL_2_VTABLE: rt::Const<(rt::VTable<IsNaNMatcherGmockImplVtable<f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IsNaNMatcherGmockImplVtable::<f64> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
            _of: PhantomData,
        },
    },));

rt::derives!(IsNaNMatcher as MatcherBaseImpl_2<IsNaNMatcher>);
