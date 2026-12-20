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
use crate::lib::ostream::{basic_ostream, print_str, print_string};
use crate::lib::string::{add_move_move, add_move_str, basic_string};
use crate::lib::tuple::tuple;
use crate::lib::vector::{VectorStrAllocator, VectorStringAllocator};
use crate::src::compiler::node::Node;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::MatcherBaseImpl;
use crate::third_party::googletest::src::googlemock::src::gmock_matchers::format_matcher_description;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    MatchResultListener, Matcher, MatcherDescriberInterface, MatcherInterfaceVtable, make_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    UniversalTersePrinterStr, print_to_string, print_to_string_3, print_to_string_f32, print_to_string_f64,
    universal_terse_print_tuple_fields_to_strings,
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
    pub base: MatcherInterfaceVtable<*mut Node>,
    pub capture: *mut Capture,
}

impl CaptureEqMatcher {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherInterfaceVtable::<*mut Node>::destroy(this as *mut MatcherInterfaceVtable<*mut Node>);
    }

    #[inline]
    pub unsafe fn new(capture: *mut Capture) -> Self {
        let mut this = Self { base: MatcherInterfaceVtable::<*mut Node>::new(), capture };
        this.base.base.vptr = &raw const CAPTURE_EQ_MATCHER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        basic_ostream::shl_void(print_str(os, c"captured by ".as_ptr()), (*this).capture as *const rt::c_void);
        if (*(*this).capture).has_value() {
            basic_ostream::shl_void(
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
    pub describe_to: unsafe fn(*const CaptureEqMatcher, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const CaptureEqMatcher, *mut basic_ostream),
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
pub unsafe fn bit_eq<x_type: Copy>(gmock_p0: x_type) -> BitEqMatcherP<x_type> {
    // Creates a polymorphic matcher that matches anything whose bit representation
    // is equal to that of {x}.
    BitEqMatcherP::new(gmock_p0)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitEqMatcherP<x_type> {
    pub base: MatcherBaseImpl<BitEqMatcherP<x_type>, x_type>,
}

impl<x_type: Copy> BitEqMatcherP<x_type> {
    #[inline]
    pub unsafe fn new(p1: x_type) -> Self { Self { base: MatcherBaseImpl::<BitEqMatcherP<x_type>, x_type>::new(p1) } }
}

impl GmockImplVtable<f64, *const f64> {
    pub unsafe fn match_and_explain(
        this: *const Self,
        arg: *const f64,
        result_listener: *mut MatchResultListener,
    ) -> bool {
        rt::memcmp(arg as *const rt::c_void, &raw const (*this).x as *const rt::c_void, size_of::<f64>()) == 0
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, gmock_os: *mut basic_ostream) {
        // Creates a polymorphic matcher that matches anything whose bit representation
        // is equal to that of {x}.
        {
            rt::temp!(t, basic_string<i8>);
            Self::format_description(t.p(), this, true);
            print_string(gmock_os, t.live());
        }
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, gmock_os: *mut basic_ostream) {
        // Creates a polymorphic matcher that matches anything whose bit representation
        // is equal to that of {x}.
        {
            rt::temp!(t, basic_string<i8>);
            Self::format_description(t.p(), this, false);
            print_string(gmock_os, t.live());
        }
    }

    #[inline]
    pub unsafe fn new(gmock_p0: f64) -> Self {
        let mut this =
            Self { base: MatcherInterfaceVtable::<*const f64>::new(), x: gmock_p0, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const GMOCK_IMPL_F64_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherInterfaceVtable::<*const f64>::destroy(this as *mut MatcherInterfaceVtable<*const f64>);
    }
}

pub trait New<x_type>: Sized {
    unsafe fn new(gmock_p0: x_type) -> Self;
}

impl GmockImplVtable<f64, f64> {
    pub unsafe fn match_and_explain(
        this: *const Self,
        arg: *const f64,
        result_listener: *mut MatchResultListener,
    ) -> bool {
        rt::memcmp(arg as *const rt::c_void, &raw const (*this).x as *const rt::c_void, size_of::<f64>()) == 0
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, gmock_os: *mut basic_ostream) {
        // Creates a polymorphic matcher that matches anything whose bit representation
        // is equal to that of {x}.
        {
            rt::temp!(t, basic_string<i8>);
            Self::format_description(t.p(), this, true);
            print_string(gmock_os, t.live());
        }
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, gmock_os: *mut basic_ostream) {
        // Creates a polymorphic matcher that matches anything whose bit representation
        // is equal to that of {x}.
        {
            rt::temp!(t, basic_string<i8>);
            Self::format_description(t.p(), this, false);
            print_string(gmock_os, t.live());
        }
    }

    #[inline]
    pub unsafe fn new(gmock_p0: f64) -> Self {
        let mut this =
            Self { base: MatcherInterfaceVtable::<*const f64>::new(), x: gmock_p0, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const GMOCK_IMPL_F64_2_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherInterfaceVtable::<*const f64>::destroy(this as *mut MatcherInterfaceVtable<*const f64>);
    }
}

impl GmockImplVtable<f32, f32> {
    pub unsafe fn match_and_explain(
        this: *const Self,
        arg: *const f32,
        result_listener: *mut MatchResultListener,
    ) -> bool {
        rt::memcmp(arg as *const rt::c_void, &raw const (*this).x as *const rt::c_void, size_of::<f32>()) == 0
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, gmock_os: *mut basic_ostream) {
        // Creates a polymorphic matcher that matches anything whose bit representation
        // is equal to that of {x}.
        {
            rt::temp!(t, basic_string<i8>);
            Self::format_description_f32(t.p(), this, true);
            print_string(gmock_os, t.live());
        }
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, gmock_os: *mut basic_ostream) {
        // Creates a polymorphic matcher that matches anything whose bit representation
        // is equal to that of {x}.
        {
            rt::temp!(t, basic_string<i8>);
            Self::format_description_f32(t.p(), this, false);
            print_string(gmock_os, t.live());
        }
    }

    #[inline]
    pub unsafe fn format_description_f32(ret: *mut basic_string<i8>, this: *const Self, negation: bool) {
        // Creates a polymorphic matcher that matches anything whose bit representation
        // is equal to that of {x}.
        rt::object!(basic_string<i8>, gmock_description = <basic_string<i8>>::construct());
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            add_move_move(
                t_4.p(),
                {
                    add_move_str(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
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
            <basic_string<i8>>::assign_move(gmock_description, t_4.live());
        }
        if !<basic_string<i8>>::empty(gmock_description) {
            <basic_string<i8>>::construct_move(ret, gmock_description);
            return;
        }
        {
            let mut t = rt::room!([*const i8; 1]);
            rt::temp!(t_2, VectorStrAllocator);
            let mut t_3 = rt::room!(tuple<f32>);
            rt::temp!(t_4, VectorStringAllocator);
            format_matcher_description(
                ret,
                negation,
                c"BitEq".as_ptr(),
                {
                    VectorStrAllocator::construct_from_initializer_list(
                        t_2.p(),
                        initializer_list::<*const i8> {
                            __begin: {
                                t = [c"x".as_ptr()];
                                &raw const t
                            } as *const *const i8,
                            __size: 1,
                        },
                    );
                    t_2.live()
                },
                {
                    universal_terse_print_tuple_fields_to_strings::<f32>(t_4.p(), {
                        t_3 = tuple::<f32>::from_t((*this).x);
                        &raw const t_3
                    });
                    t_4.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn new(gmock_p0: f32) -> Self {
        let mut this =
            Self { base: MatcherInterfaceVtable::<*const f32>::new(), x: gmock_p0, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const GMOCK_IMPL_F32_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherInterfaceVtable::<*const f32>::destroy(this as *mut MatcherInterfaceVtable<*const f32>);
    }
}

impl New<f64> for GmockImplVtable<f64, *const f64> {
    #[inline(always)]
    unsafe fn new(gmock_p0: f64) -> Self { GmockImplVtable::<f64, *const f64>::new(gmock_p0) }
}

impl New<f64> for GmockImplVtable<f64, f64> {
    #[inline(always)]
    unsafe fn new(gmock_p0: f64) -> Self { GmockImplVtable::<f64, f64>::new(gmock_p0) }
}

impl New<f32> for GmockImplVtable<f32, f32> {
    #[inline(always)]
    unsafe fn new(gmock_p0: f32) -> Self { GmockImplVtable::<f32, f32>::new(gmock_p0) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GmockImplVtable<x_type, arg_type> {
    pub base: MatcherInterfaceVtable<*const x_type>,
    /// Creates a polymorphic matcher that matches anything whose bit representation
    /// is equal to that of {x}.
    pub x: x_type,
    pub _of: std::marker::PhantomData<arg_type>,
}

impl<arg_type: Copy> GmockImplVtable<f64, arg_type> {
    #[inline]
    pub unsafe fn format_description(ret: *mut basic_string<i8>, this: *const Self, negation: bool) {
        // Creates a polymorphic matcher that matches anything whose bit representation
        // is equal to that of {x}.
        rt::object!(basic_string<i8>, gmock_description = <basic_string<i8>>::construct());
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            add_move_move(
                t_4.p(),
                {
                    add_move_str(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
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
            <basic_string<i8>>::assign_move(gmock_description, t_4.live());
        }
        if !<basic_string<i8>>::empty(gmock_description) {
            <basic_string<i8>>::construct_move(ret, gmock_description);
            return;
        }
        {
            let mut t = rt::room!([*const i8; 1]);
            rt::temp!(t_2, VectorStrAllocator);
            let mut t_3 = rt::room!(tuple<f64>);
            rt::temp!(t_4, VectorStringAllocator);
            format_matcher_description(
                ret,
                negation,
                c"BitEq".as_ptr(),
                {
                    VectorStrAllocator::construct_from_initializer_list(
                        t_2.p(),
                        initializer_list::<*const i8> {
                            __begin: {
                                t = [c"x".as_ptr()];
                                &raw const t
                            } as *const *const i8,
                            __size: 1,
                        },
                    );
                    t_2.live()
                },
                {
                    universal_terse_print_tuple_fields_to_strings::<f64>(t_4.p(), {
                        t_3 = tuple::<f64>::from_t((*this).x);
                        &raw const t_3
                    });
                    t_4.live()
                },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GmockImplVtable_2<x_type, arg_type> {
    pub destroy: unsafe fn(*mut GmockImplVtable<x_type, arg_type>),
    pub delete: unsafe fn(*mut GmockImplVtable<x_type, arg_type>),
    pub describe_to: unsafe fn(*const GmockImplVtable<x_type, arg_type>, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const GmockImplVtable<x_type, arg_type>, *mut basic_ostream),
    pub match_and_explain:
        unsafe fn(*const GmockImplVtable<x_type, arg_type>, *const x_type, *mut MatchResultListener) -> bool,
    pub _of: std::marker::PhantomData<arg_type>,
}

pub static GMOCK_IMPL_F64_VTABLE: rt::Const<(rt::VTable<GmockImplVtable_2<f64, *const f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GmockImplVtable_2::<f64, *const f64> {
            destroy: GmockImplVtable::<f64, *const f64>::destroy,
            delete: |p0| unsafe {
                GmockImplVtable::<f64, *const f64>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: GmockImplVtable::<f64, *const f64>::describe_to,
            describe_negation_to: GmockImplVtable::<f64, *const f64>::describe_negation_to,
            match_and_explain: GmockImplVtable::<f64, *const f64>::match_and_explain,
            _of: std::marker::PhantomData,
        },
    },));

pub static GMOCK_IMPL_F64_2_VTABLE: rt::Const<(rt::VTable<GmockImplVtable_2<f64, f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GmockImplVtable_2::<f64, f64> {
            destroy: GmockImplVtable::<f64, f64>::destroy,
            delete: |p0| unsafe {
                GmockImplVtable::<f64, f64>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: GmockImplVtable::<f64, f64>::describe_to,
            describe_negation_to: GmockImplVtable::<f64, f64>::describe_negation_to,
            match_and_explain: GmockImplVtable::<f64, f64>::match_and_explain,
            _of: std::marker::PhantomData,
        },
    },));

pub static GMOCK_IMPL_F32_VTABLE: rt::Const<(rt::VTable<GmockImplVtable_2<f32, f32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GmockImplVtable_2::<f32, f32> {
            destroy: GmockImplVtable::<f32, f32>::destroy,
            delete: |p0| unsafe {
                GmockImplVtable::<f32, f32>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: GmockImplVtable::<f32, f32>::describe_to,
            describe_negation_to: GmockImplVtable::<f32, f32>::describe_negation_to,
            match_and_explain: GmockImplVtable::<f32, f32>::match_and_explain,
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
    pub base: MatcherBaseImpl<IsInt32MatcherP, i32>,
}

impl IsInt32MatcherP {
    #[inline]
    pub unsafe fn new(p1: i32) -> Self { Self { base: MatcherBaseImpl::<Self, i32>::new(p1) } }
}

impl IsInt32MatcherPGmockImpl {
    pub unsafe fn match_and_explain(
        this: *const Self,
        arg: *const Local<Value>,
        result_listener: *mut MatchResultListener,
    ) -> bool {
        Value::is_int32(Local::<Value>::arrow(arg))
            && Maybe::<i32>::from_just_mut(&mut Value::int32_value(
                Local::<Value>::arrow(arg),
                Isolate::get_current_context(Isolate::get_current()),
            )) == (*this).expected
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, gmock_os: *mut basic_ostream) {
        // Creates a polymorphic matcher that matches JSValue to Int32.
        {
            rt::temp!(t, basic_string<i8>);
            Self::format_description(t.p(), this, true);
            print_string(gmock_os, t.live());
        }
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, gmock_os: *mut basic_ostream) {
        // Creates a polymorphic matcher that matches JSValue to Int32.
        {
            rt::temp!(t, basic_string<i8>);
            Self::format_description(t.p(), this, false);
            print_string(gmock_os, t.live());
        }
    }

    #[inline]
    pub unsafe fn format_description(ret: *mut basic_string<i8>, this: *const Self, negation: bool) {
        // Creates a polymorphic matcher that matches JSValue to Int32.
        rt::object!(basic_string<i8>, gmock_description = <basic_string<i8>>::construct());
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            add_move_move(
                t_4.p(),
                {
                    add_move_str(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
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
                    print_to_string::<i32>(t_3.p(), &raw const (*this).expected);
                    t_3.live()
                },
            );
            <basic_string<i8>>::assign_move(gmock_description, t_4.live());
        }
        if !<basic_string<i8>>::empty(gmock_description) {
            <basic_string<i8>>::construct_move(ret, gmock_description);
            return;
        }
        {
            let mut t = rt::room!([*const i8; 1]);
            rt::temp!(t_2, VectorStrAllocator);
            let mut t_3 = rt::room!(tuple<i32>);
            rt::temp!(t_4, VectorStringAllocator);
            format_matcher_description(
                ret,
                negation,
                c"IsInt32".as_ptr(),
                {
                    VectorStrAllocator::construct_from_initializer_list(
                        t_2.p(),
                        initializer_list::<*const i8> {
                            __begin: {
                                t = [c"expected".as_ptr()];
                                &raw const t
                            } as *const *const i8,
                            __size: 1,
                        },
                    );
                    t_2.live()
                },
                {
                    universal_terse_print_tuple_fields_to_strings::<i32>(t_4.p(), {
                        t_3 = tuple::<i32>::from_t((*this).expected);
                        &raw const t_3
                    });
                    t_4.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn new(gmock_p0: i32) -> Self {
        let mut this = Self { base: MatcherInterfaceVtable::<*const Local<Value>>::new(), expected: gmock_p0 };
        this.base.base.vptr = &raw const IS_INT32_MATCHER_P_GMOCK_IMPL_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherInterfaceVtable::<*const Local<Value>>::destroy(
            this as *mut MatcherInterfaceVtable<*const Local<Value>>,
        );
    }
}

impl New<i32> for IsInt32MatcherPGmockImpl {
    #[inline(always)]
    unsafe fn new(gmock_p0: i32) -> Self { IsInt32MatcherPGmockImpl::new(gmock_p0) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsInt32MatcherPGmockImpl {
    pub base: MatcherInterfaceVtable<*const Local<Value>>,
    /// Creates a polymorphic matcher that matches JSValue to Int32.
    pub expected: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsInt32MatcherPGmockImplVtable {
    pub destroy: unsafe fn(*mut IsInt32MatcherPGmockImpl),
    pub delete: unsafe fn(*mut IsInt32MatcherPGmockImpl),
    pub describe_to: unsafe fn(*const IsInt32MatcherPGmockImpl, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const IsInt32MatcherPGmockImpl, *mut basic_ostream),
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
    pub base: MatcherBaseImpl<IsStringMatcherP>,
}

impl IsStringMatcherP {
    #[inline]
    pub unsafe fn new(p1: *const i8) -> Self { Self { base: <MatcherBaseImpl<Self>>::new(p1) } }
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
        strcmp((*this).expected, Utf8Value::deref(utf8)) == 0
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, gmock_os: *mut basic_ostream) {
        // Creates a polymorphic matcher that matches JSValue to String.
        {
            rt::temp!(t, basic_string<i8>);
            Self::format_description(t.p(), this, true);
            print_string(gmock_os, t.live());
        }
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, gmock_os: *mut basic_ostream) {
        // Creates a polymorphic matcher that matches JSValue to String.
        {
            rt::temp!(t, basic_string<i8>);
            Self::format_description(t.p(), this, false);
            print_string(gmock_os, t.live());
        }
    }

    #[inline]
    pub unsafe fn format_description(ret: *mut basic_string<i8>, this: *const Self, negation: bool) {
        // Creates a polymorphic matcher that matches JSValue to String.
        rt::object!(basic_string<i8>, gmock_description = <basic_string<i8>>::construct());
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            add_move_move(
                t_4.p(),
                {
                    add_move_str(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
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
            <basic_string<i8>>::assign_move(gmock_description, t_4.live());
        }
        if !<basic_string<i8>>::empty(gmock_description) {
            <basic_string<i8>>::construct_move(ret, gmock_description);
            return;
        }
        {
            let mut t = rt::room!([*const i8; 1]);
            rt::temp!(t_2, VectorStrAllocator);
            let mut t_3 = rt::room!(tuple<*const i8>);
            rt::temp!(t_4, VectorStringAllocator);
            format_matcher_description(
                ret,
                negation,
                c"IsString".as_ptr(),
                {
                    VectorStrAllocator::construct_from_initializer_list(
                        t_2.p(),
                        initializer_list::<*const i8> {
                            __begin: {
                                t = [c"expected".as_ptr()];
                                &raw const t
                            } as *const *const i8,
                            __size: 1,
                        },
                    );
                    t_2.live()
                },
                {
                    universal_terse_print_tuple_fields_to_strings::<*const i8>(t_4.p(), {
                        t_3 = tuple::<*const i8>::from_t((*this).expected);
                        &raw const t_3
                    });
                    t_4.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn new(gmock_p0: *const i8) -> Self {
        let mut this = Self { base: MatcherInterfaceVtable::<*const Local<Value>>::new(), expected: gmock_p0 };
        this.base.base.vptr = &raw const IS_STRING_MATCHER_P_GMOCK_IMPL_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherInterfaceVtable::<*const Local<Value>>::destroy(
            this as *mut MatcherInterfaceVtable<*const Local<Value>>,
        );
    }
}

impl New<*const i8> for IsStringMatcherPGmockImpl {
    #[inline(always)]
    unsafe fn new(gmock_p0: *const i8) -> Self { IsStringMatcherPGmockImpl::new(gmock_p0) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsStringMatcherPGmockImpl {
    pub base: MatcherInterfaceVtable<*const Local<Value>>,
    /// Creates a polymorphic matcher that matches JSValue to String.
    pub expected: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsStringMatcherPGmockImplVtable {
    pub destroy: unsafe fn(*mut IsStringMatcherPGmockImpl),
    pub delete: unsafe fn(*mut IsStringMatcherPGmockImpl),
    pub describe_to: unsafe fn(*const IsStringMatcherPGmockImpl, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const IsStringMatcherPGmockImpl, *mut basic_ostream),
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
    pub unsafe fn describe_negation_to(this: *const Self, gmock_os: *mut basic_ostream) {
        // Creates a polymorphic matcher that matches JSValue to Undefined.
        {
            rt::temp!(t, basic_string<i8>);
            Self::format_description(t.p(), this, true);
            print_string(gmock_os, t.live());
        }
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, gmock_os: *mut basic_ostream) {
        // Creates a polymorphic matcher that matches JSValue to Undefined.
        {
            rt::temp!(t, basic_string<i8>);
            Self::format_description(t.p(), this, false);
            print_string(gmock_os, t.live());
        }
    }

    #[inline]
    pub unsafe fn format_description(ret: *mut basic_string<i8>, this: *const Self, negation: bool) {
        // Creates a polymorphic matcher that matches JSValue to Undefined.
        let mut gmock_description = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(
                t.p(),
                if negation { c"isn't".as_ptr() } else { c"is".as_ptr() },
                rt::zeroed!(allocator<i8>),
            );
            add_move_str(&raw mut gmock_description, t.live(), c" Undefined".as_ptr());
        }
        let _gmock_description = rt::guard(&raw mut gmock_description);
        if !<basic_string<i8>>::empty(&raw const gmock_description) {
            <basic_string<i8>>::construct_move(ret, &raw mut gmock_description);
            return;
        }
        format_matcher_description(
            ret,
            negation,
            c"IsUndefined".as_ptr(),
            &rt::scoped(VectorStrAllocator::new()).0,
            &rt::scoped(VectorStringAllocator::new()).0,
        );
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatcherInterfaceVtable::<*const Local<Value>>::new() };
        this.base.base.vptr = &raw const IS_UNDEFINED_MATCHER_GMOCK_IMPL_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherInterfaceVtable::<*const Local<Value>>::destroy(
            this as *mut MatcherInterfaceVtable<*const Local<Value>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsUndefinedMatcherGmockImpl {
    pub base: MatcherInterfaceVtable<*const Local<Value>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsUndefinedMatcherGmockImplVtable {
    pub destroy: unsafe fn(*mut IsUndefinedMatcherGmockImpl),
    pub delete: unsafe fn(*mut IsUndefinedMatcherGmockImpl),
    pub describe_to: unsafe fn(*const IsUndefinedMatcherGmockImpl, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const IsUndefinedMatcherGmockImpl, *mut basic_ostream),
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
        ) as *const MatcherInterfaceVtable<*mut Node>,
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

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, gmock_os: *mut basic_ostream) {
        // Creates a polymorphic matcher that matches any floating point NaN value.
        {
            rt::temp!(t, basic_string<i8>);
            Self::format_description(t.p(), this, true);
            print_string(gmock_os, t.live());
        }
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, gmock_os: *mut basic_ostream) {
        // Creates a polymorphic matcher that matches any floating point NaN value.
        {
            rt::temp!(t, basic_string<i8>);
            Self::format_description(t.p(), this, false);
            print_string(gmock_os, t.live());
        }
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatcherInterfaceVtable::<*const f64>::new(), _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const GMOCK_IMPL_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherInterfaceVtable::<*const f64>::destroy(this as *mut MatcherInterfaceVtable<*const f64>);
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

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, gmock_os: *mut basic_ostream) {
        // Creates a polymorphic matcher that matches any floating point NaN value.
        {
            rt::temp!(t, basic_string<i8>);
            Self::format_description(t.p(), this, true);
            print_string(gmock_os, t.live());
        }
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, gmock_os: *mut basic_ostream) {
        // Creates a polymorphic matcher that matches any floating point NaN value.
        {
            rt::temp!(t, basic_string<i8>);
            Self::format_description(t.p(), this, false);
            print_string(gmock_os, t.live());
        }
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatcherInterfaceVtable::<*const f64>::new(), _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const GMOCK_IMPL_2_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherInterfaceVtable::<*const f64>::destroy(this as *mut MatcherInterfaceVtable<*const f64>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsNaNMatcherGmockImpl<arg_type> {
    pub base: MatcherInterfaceVtable<*const f64>,
    pub _of: std::marker::PhantomData<arg_type>,
}

impl<arg_type: Copy> IsNaNMatcherGmockImpl<arg_type> {
    #[inline]
    pub unsafe fn format_description(ret: *mut basic_string<i8>, this: *const Self, negation: bool) {
        // Creates a polymorphic matcher that matches any floating point NaN value.
        let mut gmock_description = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(
                t.p(),
                if negation { c"isn't".as_ptr() } else { c"is".as_ptr() },
                rt::zeroed!(allocator<i8>),
            );
            add_move_str(&raw mut gmock_description, t.live(), c" not a number".as_ptr());
        }
        let _gmock_description = rt::guard(&raw mut gmock_description);
        if !<basic_string<i8>>::empty(&raw const gmock_description) {
            <basic_string<i8>>::construct_move(ret, &raw mut gmock_description);
            return;
        }
        format_matcher_description(
            ret,
            negation,
            c"IsNaN".as_ptr(),
            &rt::scoped(VectorStrAllocator::new()).0,
            &rt::scoped(VectorStringAllocator::new()).0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsNaNMatcherGmockImpl_2<arg_type> {
    pub destroy: unsafe fn(*mut IsNaNMatcherGmockImpl<arg_type>),
    pub delete: unsafe fn(*mut IsNaNMatcherGmockImpl<arg_type>),
    pub describe_to: unsafe fn(*const IsNaNMatcherGmockImpl<arg_type>, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const IsNaNMatcherGmockImpl<arg_type>, *mut basic_ostream),
    pub match_and_explain:
        unsafe fn(*const IsNaNMatcherGmockImpl<arg_type>, *const f64, *mut MatchResultListener) -> bool,
    pub _of: std::marker::PhantomData<arg_type>,
}

pub static GMOCK_IMPL_VTABLE: rt::Const<(rt::VTable<IsNaNMatcherGmockImpl_2<*const f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsNaNMatcherGmockImpl_2::<*const f64> {
            destroy: IsNaNMatcherGmockImpl::<*const f64>::destroy,
            delete: |p0| unsafe {
                IsNaNMatcherGmockImpl::<*const f64>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: IsNaNMatcherGmockImpl::<*const f64>::describe_to,
            describe_negation_to: IsNaNMatcherGmockImpl::<*const f64>::describe_negation_to,
            match_and_explain: IsNaNMatcherGmockImpl::<*const f64>::match_and_explain,
            _of: std::marker::PhantomData,
        },
    },));

pub static GMOCK_IMPL_2_VTABLE: rt::Const<(rt::VTable<IsNaNMatcherGmockImpl_2<f64>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IsNaNMatcherGmockImpl_2::<f64> {
        destroy: IsNaNMatcherGmockImpl::<f64>::destroy,
        delete: |p0| unsafe {
            IsNaNMatcherGmockImpl::<f64>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: IsNaNMatcherGmockImpl::<f64>::describe_to,
        describe_negation_to: IsNaNMatcherGmockImpl::<f64>::describe_negation_to,
        match_and_explain: IsNaNMatcherGmockImpl::<f64>::match_and_explain,
        _of: std::marker::PhantomData,
    },
},));
