// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From testing/gmock-support.h

use crate::imports::strcmp;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::Maybe;
use crate::include::v8_primitive::Utf8Value;
use crate::include::v8_value::Value;
use crate::lib::initializer_list::initializer_list;
use crate::lib::math::isnan_f64;
use crate::lib::memory::allocator;
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::string::{add, add_str_string, string};
use crate::lib::tuple::{tuple_1, tuple_1_3};
use crate::lib::vector::vector;
use crate::src::compiler::node::Node;
use crate::test_::common::copies::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    print_to_string_f32, print_to_string_f64,
};
use crate::test_::unittests::copies::lib::tuple::{TupleF32, TupleF64};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_printers;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::NewWithU;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{MatcherBaseImpl, NewWithGmockP0};
use crate::third_party::googletest::src::googlemock::src::gmock_matchers::format_matcher_description;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    DescribeTo, MatchResultListener, Matcher, MatcherDescriberInterface, MatcherInterface, make_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    UniversalTersePrinterStr, print_to_string_2, print_to_string_3, universal_terse_print_tuple_fields_to_strings,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Capture {
    pub value: *mut Node,
    pub has_value: bool,
}

impl Capture {
    #[inline]
    pub unsafe fn new() -> Self { Self { value: std::ptr::null_mut::<Node>(), has_value: false } }

    #[inline]
    pub unsafe fn value(this: *const Self) -> *const *mut Node { &raw const (*this).value }

    #[inline]
    pub unsafe fn has_value(self) -> bool { self.has_value }

    #[inline]
    pub unsafe fn set_value(this: *mut Self, value: *mut Node) {
        (*this).value = value;
        (*this).has_value = true;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CaptureEqMatcher {
    pub base: MatcherInterface<*mut Node>,
    pub capture: *mut Capture,
}

impl CaptureEqMatcher {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherInterface::<*mut Node>::destroy_node(this as *mut MatcherInterface<*mut Node>);
    }

    #[inline]
    pub unsafe fn new(capture: *mut Capture) -> Self {
        let mut this = Self { base: MatcherInterface::<*mut Node>::new_node(), capture };
        this.base.base.vptr = rt::table!(CAPTURE_EQ_MATCHER_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut ostream) {
        ostream::shl_void(print_str(os, c"captured by ".as_ptr()), (*this).capture as *const rt::c_void);
        if (*(*this).capture).has_value() {
            ostream::shl_void(
                print_str(os, c" which has value ".as_ptr()),
                *Capture::value((*this).capture) as *const rt::c_void,
            );
        }
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, value: *mut Node, listener: *mut MatchResultListener) -> bool {
        if !(*(*this).capture).has_value() {
            Capture::set_value((*this).capture, value);
            return true;
        }
        if value != *Capture::value((*this).capture) {
            MatchResultListener::shl_node(
                MatchResultListener::shl_i8::<23>(listener, rt::literal(b"which is not equal to \0")),
                Capture::value((*this).capture),
            );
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
    type_info: std::ptr::null(),
    slots: CaptureEqMatcherVtable {
        destroy: CaptureEqMatcher::destroy,
        delete: |p0| unsafe {
            CaptureEqMatcher::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: CaptureEqMatcher::describe_to,
        describe_negation_to: |p0, p1| unsafe {
            MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
        },
        match_and_explain: CaptureEqMatcher::match_and_explain,
    },
},));

/// Creates a polymorphic matcher that matches anything whose bit representation
/// is equal to that of {x}.
#[inline]
pub unsafe fn bit_eq<x_type: Copy, T: Copy>(gmock_p0: x_type) -> BitEqMatcherP<x_type, T>
where
    T: NewWithU<x_type, x_type>,
{
    // Creates a polymorphic matcher that matches anything whose bit representation
    // is equal to that of {x}.
    BitEqMatcherP::<x_type, T>::new(gmock_p0)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitEqMatcherP<x_type, T = TupleF32> {
    pub base: MatcherBaseImpl<BitEqMatcherP<x_type, T>, T>,
    pub _of: std::marker::PhantomData<x_type>,
}

impl<x_type: Copy, T: Copy> BitEqMatcherP<x_type, T> {
    #[inline]
    pub unsafe fn new(p1: x_type) -> Self
    where
        T: NewWithU<x_type, x_type>,
    {
        Self { base: MatcherBaseImpl::<BitEqMatcherP<x_type, T>, T>::new::<x_type>(p1), _of: std::marker::PhantomData }
    }
}

pub trait FormatDescription: Sized {
    unsafe fn format_description(ret: *mut string, this: *const Self, negation: bool);
}

impl BitEqMatcherPGmockImpl<f64, *const f64> {
    pub unsafe fn match_and_explain(
        this: *const Self,
        arg: *const f64,
        result_listener: *mut MatchResultListener,
    ) -> bool {
        rt::memcmp(arg as *const rt::c_void, &raw const (*this).x as *const rt::c_void, size_of::<f64>()) == 0
    }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, gmock_os: *mut ostream) {
        Self::describe_negation_to(this, gmock_os)
    }

    pub unsafe fn describe_to_by_pointer(this: *const Self, gmock_os: *mut ostream) {
        Self::describe_to(this, gmock_os)
    }

    #[inline]
    pub unsafe fn new(gmock_p0: f64) -> Self {
        let mut this =
            Self { base: MatcherInterface::<*const f64>::new_f64(), x: gmock_p0, _of: std::marker::PhantomData };
        this.base.base.vptr = rt::table!(BIT_EQ_MATCHER_P_GMOCK_IMPL_F64_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherInterface::<*const f64>::destroy_f64(this as *mut MatcherInterface<*const f64>);
    }
}

impl BitEqMatcherPGmockImpl<f64, f64> {
    pub unsafe fn match_and_explain(
        this: *const Self,
        arg: *const f64,
        result_listener: *mut MatchResultListener,
    ) -> bool {
        rt::memcmp(arg as *const rt::c_void, &raw const (*this).x as *const rt::c_void, size_of::<f64>()) == 0
    }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, gmock_os: *mut ostream) {
        Self::describe_negation_to(this, gmock_os)
    }

    pub unsafe fn describe_to_by_pointer(this: *const Self, gmock_os: *mut ostream) {
        Self::describe_to(this, gmock_os)
    }

    #[inline]
    pub unsafe fn new(gmock_p0: f64) -> Self {
        let mut this =
            Self { base: MatcherInterface::<*const f64>::new_f64(), x: gmock_p0, _of: std::marker::PhantomData };
        this.base.base.vptr = rt::table!(BIT_EQ_MATCHER_P_GMOCK_IMPL_F64_2_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherInterface::<*const f64>::destroy_f64(this as *mut MatcherInterface<*const f64>);
    }
}

impl BitEqMatcherPGmockImpl<f32, f32> {
    pub unsafe fn match_and_explain(
        this: *const Self,
        arg: *const f32,
        result_listener: *mut MatchResultListener,
    ) -> bool {
        rt::memcmp(arg as *const rt::c_void, &raw const (*this).x as *const rt::c_void, size_of::<f32>()) == 0
    }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, gmock_os: *mut ostream) {
        Self::describe_negation_to(this, gmock_os)
    }

    pub unsafe fn describe_to_by_pointer(this: *const Self, gmock_os: *mut ostream) {
        Self::describe_to(this, gmock_os)
    }

    #[inline]
    pub unsafe fn format_description(ret: *mut string, this: *const Self, negation: bool) {
        // Creates a polymorphic matcher that matches anything whose bit representation
        // is equal to that of {x}.
        rt::scoped!(string, gmock_description = string::new());
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            add(
                t_4.p(),
                {
                    add_str_string(
                        t_2.p(),
                        {
                            *t.p() = string::with_s(
                                if negation { c"isn't".as_ptr() } else { c"is".as_ptr() },
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        },
                        c" bitwise equal to ".as_ptr(),
                    );
                    t_2.live()
                },
                {
                    print_to_string_f32(t_3.p(), &raw const (*this).x);
                    t_3.live()
                },
            );
            string::assign_move(&raw mut gmock_description, t_4.live());
        }
        if !string::empty(&raw const gmock_description) {
            *ret = string::new_move(&raw mut gmock_description);
            return;
        }
        {
            rt::temp!(t, vector<*const i8, allocator<*const i8>>);
            let mut t_2 = rt::room!(TupleF32);
            rt::temp!(t_3, vector<string, allocator<string>>);
            format_matcher_description(
                ret,
                negation,
                c"BitEq".as_ptr(),
                {
                    *t.p() =
                        vector::<*const i8, allocator<*const i8>>::from_initializer_list(
                            initializer_list::<*const i8>::of(&[c"x".as_ptr()]),
                        );
                    t.live()
                },
                {
                    universal_terse_print_tuple_fields_to_strings::<TupleF32, f32>(t_3.p(), {
                        t_2 = TupleF32::from_copy((*this).x);
                        &raw const t_2
                    });
                    t_3.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn new(gmock_p0: f32) -> Self {
        let mut this =
            Self { base: MatcherInterface::<*const f32>::new_f32(), x: gmock_p0, _of: std::marker::PhantomData };
        this.base.base.vptr = rt::table!(BIT_EQ_MATCHER_P_GMOCK_IMPL_F32_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherInterface::<*const f32>::destroy_f32(this as *mut MatcherInterface<*const f32>);
    }
}

impl<x_type: Copy, arg_type: Copy> DescribeTo<()> for BitEqMatcherPGmockImpl<x_type, arg_type>
where
    Self: FormatDescription,
{
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, gmock_os: *mut ostream) {
        BitEqMatcherPGmockImpl::<x_type, arg_type>::describe_to(this, gmock_os)
    }
}

impl<arg_type: Copy> FormatDescription for BitEqMatcherPGmockImpl<f64, arg_type> {
    #[inline(always)]
    unsafe fn format_description(ret: *mut string, this: *const Self, negation: bool) {
        BitEqMatcherPGmockImpl::<f64, arg_type>::format_description(ret, this, negation)
    }
}

rt::forward!(BitEqMatcherPGmockImpl<f64, *const f64> as NewWithGmockP0<f64>: new(gmock_p0: f64) -> Self = BitEqMatcherPGmockImpl::<f64, *const f64>::new);
rt::forward!(BitEqMatcherPGmockImpl<f64, f64> as NewWithGmockP0<f64>: new(gmock_p0: f64) -> Self = BitEqMatcherPGmockImpl::<f64, f64>::new);
rt::forward!(BitEqMatcherPGmockImpl<f32, f32> as FormatDescription: format_description(ret: *mut string, this: *const Self, negation: bool) = BitEqMatcherPGmockImpl::<f32, f32>::format_description);
rt::forward!(BitEqMatcherPGmockImpl<f32, f32> as NewWithGmockP0<f32>: new(gmock_p0: f32) -> Self = BitEqMatcherPGmockImpl::<f32, f32>::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitEqMatcherPGmockImpl<x_type, arg_type> {
    pub base: MatcherInterface<*const x_type>,
    /// Creates a polymorphic matcher that matches anything whose bit representation
    /// is equal to that of {x}.
    pub x: x_type,
    pub _of: std::marker::PhantomData<arg_type>,
}

impl<x_type: Copy, arg_type: Copy> BitEqMatcherPGmockImpl<x_type, arg_type> {
    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, gmock_os: *mut ostream)
    where
        Self: FormatDescription,
    {
        // Creates a polymorphic matcher that matches anything whose bit representation
        // is equal to that of {x}.
        {
            rt::temp!(t, string);
            <Self as FormatDescription>::format_description(t.p(), this, true);
            print_string(gmock_os, t.live());
        }
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, gmock_os: *mut ostream)
    where
        Self: FormatDescription,
    {
        // Creates a polymorphic matcher that matches anything whose bit representation
        // is equal to that of {x}.
        {
            rt::temp!(t, string);
            <Self as FormatDescription>::format_description(t.p(), this, false);
            print_string(gmock_os, t.live());
        }
    }
}

impl<arg_type: Copy> BitEqMatcherPGmockImpl<f64, arg_type> {
    #[inline]
    pub unsafe fn format_description(ret: *mut string, this: *const Self, negation: bool) {
        // Creates a polymorphic matcher that matches anything whose bit representation
        // is equal to that of {x}.
        rt::scoped!(string, gmock_description = string::new());
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            add(
                t_4.p(),
                {
                    add_str_string(
                        t_2.p(),
                        {
                            *t.p() = string::with_s(
                                if negation { c"isn't".as_ptr() } else { c"is".as_ptr() },
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        },
                        c" bitwise equal to ".as_ptr(),
                    );
                    t_2.live()
                },
                {
                    print_to_string_f64(t_3.p(), &raw const (*this).x);
                    t_3.live()
                },
            );
            string::assign_move(&raw mut gmock_description, t_4.live());
        }
        if !string::empty(&raw const gmock_description) {
            *ret = string::new_move(&raw mut gmock_description);
            return;
        }
        {
            rt::temp!(t, vector<*const i8, allocator<*const i8>>);
            let mut t_2 = rt::room!(TupleF64);
            rt::temp!(t_3, vector<string, allocator<string>>);
            format_matcher_description(
                ret,
                negation,
                c"BitEq".as_ptr(),
                {
                    *t.p() =
                        vector::<*const i8, allocator<*const i8>>::from_initializer_list(
                            initializer_list::<*const i8>::of(&[c"x".as_ptr()]),
                        );
                    t.live()
                },
                {
                    universal_terse_print_tuple_fields_to_strings::<TupleF64, f64>(t_3.p(), {
                        t_2 = TupleF64::new((*this).x);
                        &raw const t_2
                    });
                    t_3.live()
                },
            );
        }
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
    pub _of: std::marker::PhantomData<arg_type>,
}

pub static BIT_EQ_MATCHER_P_GMOCK_IMPL_F64_VTABLE: rt::Const<(
    rt::VTable<BitEqMatcherPGmockImplVtable<f64, *const f64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BitEqMatcherPGmockImplVtable::<f64, *const f64> {
        destroy: BitEqMatcherPGmockImpl::<f64, *const f64>::destroy,
        delete: |p0| unsafe {
            BitEqMatcherPGmockImpl::<f64, *const f64>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: BitEqMatcherPGmockImpl::<f64, *const f64>::describe_to_by_pointer,
        describe_negation_to: BitEqMatcherPGmockImpl::<f64, *const f64>::describe_negation_to_by_pointer,
        match_and_explain: BitEqMatcherPGmockImpl::<f64, *const f64>::match_and_explain,
        _of: std::marker::PhantomData,
    },
},));

pub static BIT_EQ_MATCHER_P_GMOCK_IMPL_F64_2_VTABLE: rt::Const<(rt::VTable<BitEqMatcherPGmockImplVtable<f64, f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BitEqMatcherPGmockImplVtable::<f64, f64> {
            destroy: BitEqMatcherPGmockImpl::<f64, f64>::destroy,
            delete: |p0| unsafe {
                BitEqMatcherPGmockImpl::<f64, f64>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: BitEqMatcherPGmockImpl::<f64, f64>::describe_to_by_pointer,
            describe_negation_to: BitEqMatcherPGmockImpl::<f64, f64>::describe_negation_to_by_pointer,
            match_and_explain: BitEqMatcherPGmockImpl::<f64, f64>::match_and_explain,
            _of: std::marker::PhantomData,
        },
    },));

pub static BIT_EQ_MATCHER_P_GMOCK_IMPL_F32_VTABLE: rt::Const<(rt::VTable<BitEqMatcherPGmockImplVtable<f32, f32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BitEqMatcherPGmockImplVtable::<f32, f32> {
            destroy: BitEqMatcherPGmockImpl::<f32, f32>::destroy,
            delete: |p0| unsafe {
                BitEqMatcherPGmockImpl::<f32, f32>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: BitEqMatcherPGmockImpl::<f32, f32>::describe_to_by_pointer,
            describe_negation_to: BitEqMatcherPGmockImpl::<f32, f32>::describe_negation_to_by_pointer,
            match_and_explain: BitEqMatcherPGmockImpl::<f32, f32>::match_and_explain,
            _of: std::marker::PhantomData,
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

impl IsInt32MatcherP {
    #[inline]
    pub unsafe fn new(p1: i32) -> Self { Self { base: <MatcherBaseImpl<Self>>::new::<i32>(p1) } }
}

impl IsInt32MatcherPGmockImpl {
    pub unsafe fn match_and_explain(
        this: *const Self,
        arg: *const Local<Value>,
        result_listener: *mut MatchResultListener,
    ) -> bool {
        Value::is_int32(Local::<Value>::arrow(arg))
            && Maybe::<i32>::from_just_move(&mut Value::int32_value(
                Local::<Value>::arrow(arg),
                Isolate::get_current_context(Isolate::get_current()),
            )) == (*this).expected
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, gmock_os: *mut ostream) {
        // Creates a polymorphic matcher that matches JSValue to Int32.
        {
            rt::temp!(t, string);
            Self::format_description(t.p(), this, true);
            print_string(gmock_os, t.live());
        }
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, gmock_os: *mut ostream) {
        // Creates a polymorphic matcher that matches JSValue to Int32.
        {
            rt::temp!(t, string);
            Self::format_description(t.p(), this, false);
            print_string(gmock_os, t.live());
        }
    }

    #[inline]
    pub unsafe fn format_description(ret: *mut string, this: *const Self, negation: bool) {
        // Creates a polymorphic matcher that matches JSValue to Int32.
        rt::scoped!(string, gmock_description = string::new());
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            add(
                t_4.p(),
                {
                    add_str_string(
                        t_2.p(),
                        {
                            *t.p() = string::with_s(
                                if negation { c"isn't".as_ptr() } else { c"is".as_ptr() },
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        },
                        c" Int32 ".as_ptr(),
                    );
                    t_2.live()
                },
                {
                    print_to_string_2::<i32>(t_3.p(), &raw const (*this).expected);
                    t_3.live()
                },
            );
            string::assign_move(&raw mut gmock_description, t_4.live());
        }
        if !string::empty(&raw const gmock_description) {
            *ret = string::new_move(&raw mut gmock_description);
            return;
        }
        {
            rt::temp!(t, vector<*const i8, allocator<*const i8>>);
            let mut t_2 = rt::room!(tuple_1_3);
            rt::temp!(t_3, vector<string, allocator<string>>);
            format_matcher_description(
                ret,
                negation,
                c"IsInt32".as_ptr(),
                {
                    *t.p() =
                        vector::<*const i8, allocator<*const i8>>::from_initializer_list(
                            initializer_list::<*const i8>::of(&[c"expected".as_ptr()]),
                        );
                    t.live()
                },
                {
                    universal_terse_print_tuple_fields_to_strings::<tuple_1_3, i32>(t_3.p(), {
                        t_2 = tuple_1_3::new((*this).expected);
                        &raw const t_2
                    });
                    t_3.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn new(gmock_p0: i32) -> Self {
        let mut this = Self { base: MatcherInterface::<*const Local<Value>>::new_value(), expected: gmock_p0 };
        this.base.base.vptr = rt::table!(IS_INT32_MATCHER_P_GMOCK_IMPL_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherInterface::<*const Local<Value>>::destroy_value(this as *mut MatcherInterface<*const Local<Value>>);
    }
}

rt::forward!(IsInt32MatcherPGmockImpl as NewWithGmockP0<i32>: new(gmock_p0: i32) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsInt32MatcherPGmockImpl {
    pub base: MatcherInterface<*const Local<Value>>,
    /// Creates a polymorphic matcher that matches JSValue to Int32.
    pub expected: i32,
}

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
        type_info: std::ptr::null(),
        slots: IsInt32MatcherPGmockImplVtable {
            destroy: IsInt32MatcherPGmockImpl::destroy,
            delete: |p0| unsafe {
                IsInt32MatcherPGmockImpl::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: IsInt32MatcherPGmockImpl::describe_to,
            describe_negation_to: IsInt32MatcherPGmockImpl::describe_negation_to,
            match_and_explain: IsInt32MatcherPGmockImpl::match_and_explain,
        },
    },));

/// Creates a polymorphic matcher that matches JSValue to String.
#[inline]
pub unsafe fn is_string(gmock_p0: *const i8) -> IsStringMatcherP {
    // Creates a polymorphic matcher that matches JSValue to String.
    IsStringMatcherP::new(gmock_p0)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsStringMatcherP {
    pub base: MatcherBaseImpl<IsStringMatcherP, tuple_1<*const i8>>,
}

impl IsStringMatcherP {
    #[inline]
    pub unsafe fn new(p1: *const i8) -> Self {
        Self { base: MatcherBaseImpl::<Self, tuple_1<*const i8>>::new::<*const i8>(p1) }
    }
}

impl IsStringMatcherPGmockImpl {
    pub unsafe fn match_and_explain(
        this: *const Self,
        arg: *const Local<Value>,
        result_listener: *mut MatchResultListener,
    ) -> bool {
        if !Value::is_string(Local::<Value>::arrow(arg)) {
            return false;
        }
        rt::object!(utf8 = Utf8Value::construct(Isolate::get_current(), *arg));
        strcmp((*this).expected, Utf8Value::deref_mut(utf8)) == 0
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, gmock_os: *mut ostream) {
        // Creates a polymorphic matcher that matches JSValue to String.
        {
            rt::temp!(t, string);
            Self::format_description(t.p(), this, true);
            print_string(gmock_os, t.live());
        }
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, gmock_os: *mut ostream) {
        // Creates a polymorphic matcher that matches JSValue to String.
        {
            rt::temp!(t, string);
            Self::format_description(t.p(), this, false);
            print_string(gmock_os, t.live());
        }
    }

    #[inline]
    pub unsafe fn format_description(ret: *mut string, this: *const Self, negation: bool) {
        // Creates a polymorphic matcher that matches JSValue to String.
        rt::scoped!(string, gmock_description = string::new());
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            add(
                t_4.p(),
                {
                    add_str_string(
                        t_2.p(),
                        {
                            *t.p() = string::with_s(
                                if negation { c"isn't".as_ptr() } else { c"is".as_ptr() },
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        },
                        c" String ".as_ptr(),
                    );
                    t_2.live()
                },
                {
                    print_to_string_3::<*const i8, UniversalTersePrinterStr, ()>(t_3.p(), &raw const (*this).expected);
                    t_3.live()
                },
            );
            string::assign_move(&raw mut gmock_description, t_4.live());
        }
        if !string::empty(&raw const gmock_description) {
            *ret = string::new_move(&raw mut gmock_description);
            return;
        }
        {
            rt::temp!(t, vector<*const i8, allocator<*const i8>>);
            let mut t_2 = rt::room!(tuple_1<*const i8>);
            rt::temp!(t_3, vector<string, allocator<string>>);
            format_matcher_description(
                ret,
                negation,
                c"IsString".as_ptr(),
                {
                    *t.p() =
                        vector::<*const i8, allocator<*const i8>>::from_initializer_list(
                            initializer_list::<*const i8>::of(&[c"expected".as_ptr()]),
                        );
                    t.live()
                },
                {
                    gtest_printers::universal_terse_print_tuple_fields_to_strings(t_3.p(), {
                        t_2 = tuple_1::<*const i8>::from_copy((*this).expected);
                        &raw const t_2
                    });
                    t_3.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn new(gmock_p0: *const i8) -> Self {
        let mut this = Self { base: MatcherInterface::<*const Local<Value>>::new_value(), expected: gmock_p0 };
        this.base.base.vptr = rt::table!(IS_STRING_MATCHER_P_GMOCK_IMPL_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherInterface::<*const Local<Value>>::destroy_value(this as *mut MatcherInterface<*const Local<Value>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsStringMatcherPGmockImpl {
    pub base: MatcherInterface<*const Local<Value>>,
    /// Creates a polymorphic matcher that matches JSValue to String.
    pub expected: *const i8,
}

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
        type_info: std::ptr::null(),
        slots: IsStringMatcherPGmockImplVtable {
            destroy: IsStringMatcherPGmockImpl::destroy,
            delete: |p0| unsafe {
                IsStringMatcherPGmockImpl::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: IsStringMatcherPGmockImpl::describe_to,
            describe_negation_to: IsStringMatcherPGmockImpl::describe_negation_to,
            match_and_explain: IsStringMatcherPGmockImpl::match_and_explain,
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
    pub unsafe fn match_and_explain(
        this: *const Self,
        arg: *const Local<Value>,
        result_listener: *mut MatchResultListener,
    ) -> bool {
        Value::is_undefined(Local::<Value>::arrow(arg))
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, gmock_os: *mut ostream) {
        // Creates a polymorphic matcher that matches JSValue to Undefined.
        {
            rt::temp!(t, string);
            Self::format_description(t.p(), this, true);
            print_string(gmock_os, t.live());
        }
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, gmock_os: *mut ostream) {
        // Creates a polymorphic matcher that matches JSValue to Undefined.
        {
            rt::temp!(t, string);
            Self::format_description(t.p(), this, false);
            print_string(gmock_os, t.live());
        }
    }

    #[inline]
    pub unsafe fn format_description(ret: *mut string, this: *const Self, negation: bool) {
        // Creates a polymorphic matcher that matches JSValue to Undefined.
        let mut gmock_description = rt::room!(string);
        add_str_string(
            &raw mut gmock_description,
            &mut rt::scoped(string::with_s(
                if negation { c"isn't".as_ptr() } else { c"is".as_ptr() },
                rt::zeroed!(allocator<i8>),
            ))
            .0,
            c" Undefined".as_ptr(),
        );
        let _gmock_description = rt::guard(&raw mut gmock_description);
        if !string::empty(&raw const gmock_description) {
            *ret = string::new_move(&raw mut gmock_description);
            return;
        }
        format_matcher_description(
            ret,
            negation,
            c"IsUndefined".as_ptr(),
            &rt::scoped(vector::<*const i8, allocator<*const i8>>::new()).0,
            &rt::scoped(vector::<string, allocator<string>>::new()).0,
        );
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatcherInterface::<*const Local<Value>>::new_value() };
        this.base.base.vptr = rt::table!(IS_UNDEFINED_MATCHER_GMOCK_IMPL_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherInterface::<*const Local<Value>>::destroy_value(this as *mut MatcherInterface<*const Local<Value>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsUndefinedMatcherGmockImpl {
    pub base: MatcherInterface<*const Local<Value>>,
}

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
        type_info: std::ptr::null(),
        slots: IsUndefinedMatcherGmockImplVtable {
            destroy: IsUndefinedMatcherGmockImpl::destroy,
            delete: |p0| unsafe {
                IsUndefinedMatcherGmockImpl::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: IsUndefinedMatcherGmockImpl::describe_to,
            describe_negation_to: IsUndefinedMatcherGmockImpl::describe_negation_to,
            match_and_explain: IsUndefinedMatcherGmockImpl::match_and_explain,
        },
    },));

/// capture_eq(capture) captures the value passed in during matching as long as it
/// is unset, and once set, compares the value for equality with the argument.
#[inline]
pub unsafe fn capture_eq(ret: *mut Matcher<*mut Node>, capture: *mut Capture) {
    make_matcher::<*mut Node>(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<CaptureEqMatcher>()) as *mut CaptureEqMatcher,
            CaptureEqMatcher::new(capture),
        ) as *const MatcherInterface<*mut Node>,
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

impl IsNaNMatcherGmockImpl<*const f64> {
    pub unsafe fn match_and_explain(
        this: *const Self,
        arg: *const f64,
        result_listener: *mut MatchResultListener,
    ) -> bool {
        isnan_f64(*arg)
    }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, gmock_os: *mut ostream) {
        Self::describe_negation_to(this, gmock_os)
    }

    pub unsafe fn describe_to_by_pointer(this: *const Self, gmock_os: *mut ostream) {
        Self::describe_to(this, gmock_os)
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatcherInterface::<*const f64>::new_f64(), _of: std::marker::PhantomData };
        this.base.base.vptr = rt::table!(IS_NAN_MATCHER_GMOCK_IMPL_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherInterface::<*const f64>::destroy_f64(this as *mut MatcherInterface<*const f64>);
    }
}

impl IsNaNMatcherGmockImpl<f64> {
    pub unsafe fn match_and_explain(
        this: *const Self,
        arg: *const f64,
        result_listener: *mut MatchResultListener,
    ) -> bool {
        isnan_f64(*arg)
    }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, gmock_os: *mut ostream) {
        Self::describe_negation_to(this, gmock_os)
    }

    pub unsafe fn describe_to_by_pointer(this: *const Self, gmock_os: *mut ostream) {
        Self::describe_to(this, gmock_os)
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatcherInterface::<*const f64>::new_f64(), _of: std::marker::PhantomData };
        this.base.base.vptr = rt::table!(IS_NAN_MATCHER_GMOCK_IMPL_2_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherInterface::<*const f64>::destroy_f64(this as *mut MatcherInterface<*const f64>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsNaNMatcherGmockImpl<arg_type> {
    pub base: MatcherInterface<*const f64>,
    pub _of: std::marker::PhantomData<arg_type>,
}

impl<arg_type: Copy> IsNaNMatcherGmockImpl<arg_type> {
    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, gmock_os: *mut ostream) {
        // Creates a polymorphic matcher that matches any floating point NaN value.
        {
            rt::temp!(t, string);
            Self::format_description(t.p(), this, true);
            print_string(gmock_os, t.live());
        }
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, gmock_os: *mut ostream) {
        // Creates a polymorphic matcher that matches any floating point NaN value.
        {
            rt::temp!(t, string);
            Self::format_description(t.p(), this, false);
            print_string(gmock_os, t.live());
        }
    }

    #[inline]
    pub unsafe fn format_description(ret: *mut string, this: *const Self, negation: bool) {
        // Creates a polymorphic matcher that matches any floating point NaN value.
        let mut gmock_description = rt::room!(string);
        add_str_string(
            &raw mut gmock_description,
            &mut rt::scoped(string::with_s(
                if negation { c"isn't".as_ptr() } else { c"is".as_ptr() },
                rt::zeroed!(allocator<i8>),
            ))
            .0,
            c" not a number".as_ptr(),
        );
        let _gmock_description = rt::guard(&raw mut gmock_description);
        if !string::empty(&raw const gmock_description) {
            *ret = string::new_move(&raw mut gmock_description);
            return;
        }
        format_matcher_description(
            ret,
            negation,
            c"IsNaN".as_ptr(),
            &rt::scoped(vector::<*const i8, allocator<*const i8>>::new()).0,
            &rt::scoped(vector::<string, allocator<string>>::new()).0,
        );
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
    pub _of: std::marker::PhantomData<arg_type>,
}

pub static IS_NAN_MATCHER_GMOCK_IMPL_VTABLE: rt::Const<(rt::VTable<IsNaNMatcherGmockImplVtable<*const f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsNaNMatcherGmockImplVtable::<*const f64> {
            destroy: IsNaNMatcherGmockImpl::<*const f64>::destroy,
            delete: |p0| unsafe {
                IsNaNMatcherGmockImpl::<*const f64>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: IsNaNMatcherGmockImpl::<*const f64>::describe_to_by_pointer,
            describe_negation_to: IsNaNMatcherGmockImpl::<*const f64>::describe_negation_to_by_pointer,
            match_and_explain: IsNaNMatcherGmockImpl::<*const f64>::match_and_explain,
            _of: std::marker::PhantomData,
        },
    },));

pub static IS_NAN_MATCHER_GMOCK_IMPL_2_VTABLE: rt::Const<(rt::VTable<IsNaNMatcherGmockImplVtable<f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsNaNMatcherGmockImplVtable::<f64> {
            destroy: IsNaNMatcherGmockImpl::<f64>::destroy,
            delete: |p0| unsafe {
                IsNaNMatcherGmockImpl::<f64>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: IsNaNMatcherGmockImpl::<f64>::describe_to_by_pointer,
            describe_negation_to: IsNaNMatcherGmockImpl::<f64>::describe_negation_to_by_pointer,
            match_and_explain: IsNaNMatcherGmockImpl::<f64>::match_and_explain,
            _of: std::marker::PhantomData,
        },
    },));
