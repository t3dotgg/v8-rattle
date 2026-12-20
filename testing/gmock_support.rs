// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From testing/gmock-support.h

use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::imports::strcmp;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::Maybe;
use crate::include::v8_primitive::String__Utf8Value;
use crate::include::v8_value::Value;
use crate::lib::__math::traits::isnan_f64;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__vector::vector::{vector_const_i8_ptr, vector_string};
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734,
};
use crate::lib::tuple::__Cr_tuple_39ed7;
use crate::src::compiler::node::Node;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MakeMatcher_Node_ptr;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    UniversalTersePrintTupleFieldsToStrings_tuple_const_i8_ptr, UniversalTersePrintTupleFieldsToStrings_tuple_f32,
    UniversalTersePrintTupleFieldsToStrings_tuple_f64, UniversalTersePrintTupleFieldsToStrings_tuple_i32,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::internal_MatcherBaseImpl_30369;
use crate::third_party::googletest::src::googlemock::src::gmock_matchers::FormatMatcherDescription;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    MatchResultListener, Matcher, MatcherDescriberInterface, MatcherInterface,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    PrintToString_const_i8_ptr, PrintToString_f32, PrintToString_f64, testing_PrintToString_T_1230_49503,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Capture_Node_ptr {
    pub value_: *mut Node,
    pub has_value_: bool,
}

impl Capture_Node_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { value_: std::ptr::null_mut::<Node>(), has_value_: false } }

    #[inline]
    pub unsafe fn value(this: *const Self) -> *const *mut Node { &raw const (*this).value_ }

    #[inline]
    pub unsafe fn has_value(self) -> bool { self.has_value_ }

    #[inline]
    pub unsafe fn SetValue(this: *mut Self, value: *mut Node) {
        (*this).value_ = value;
        (*this).has_value_ = true;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CaptureEqMatcher_Node_ptr {
    pub base: MatcherInterface<*mut Node>,
    pub capture_: *mut Capture_Node_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CaptureEqMatcher_Node_ptr_vtable {
    pub destroy: unsafe fn(*mut CaptureEqMatcher_Node_ptr),
    pub delete: unsafe fn(*mut CaptureEqMatcher_Node_ptr),
    pub DescribeTo: unsafe fn(*const CaptureEqMatcher_Node_ptr, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const CaptureEqMatcher_Node_ptr, *mut ostream),
    pub MatchAndExplain: unsafe fn(*const CaptureEqMatcher_Node_ptr, *mut Node, *mut MatchResultListener) -> bool,
}

pub static CaptureEqMatcher_Node_ptr_VTABLE: rt::Const<(rt::VTable<CaptureEqMatcher_Node_ptr_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CaptureEqMatcher_Node_ptr_vtable {
            destroy: CaptureEqMatcher_Node_ptr::dtor,
            delete: |p0| unsafe {
                CaptureEqMatcher_Node_ptr::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: CaptureEqMatcher_Node_ptr::DescribeTo,
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
            },
            MatchAndExplain: CaptureEqMatcher_Node_ptr::MatchAndExplain,
        },
    },));

impl CaptureEqMatcher_Node_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        MatcherInterface::<*mut Node>::testing_dtor_5905b(this as *mut MatcherInterface<*mut Node>);
    }

    #[inline]
    pub unsafe fn new(capture: *mut Capture_Node_ptr) -> Self {
        let mut this = Self { base: MatcherInterface::<*mut Node>::testing_new_71ab3(), capture_: capture };
        this.base.base.vptr = &raw const CaptureEqMatcher_Node_ptr_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, os: *mut ostream) {
        ostream::op_shl_void_ptr(
            op_shl_char_traits_i8_i8_ptr(os, c"captured by ".as_ptr()),
            (*this).capture_ as *const rt::c_void,
        );
        if (*(*this).capture_).has_value() {
            ostream::op_shl_void_ptr(
                op_shl_char_traits_i8_i8_ptr(os, c" which has value ".as_ptr()),
                *Capture_Node_ptr::value((*this).capture_) as *const rt::c_void,
            );
        }
    }

    #[inline]
    pub unsafe fn MatchAndExplain(this: *const Self, value: *mut Node, listener: *mut MatchResultListener) -> bool {
        if !(*(*this).capture_).has_value() {
            Capture_Node_ptr::SetValue((*this).capture_, value);
            return true;
        }
        if value != *Capture_Node_ptr::value((*this).capture_) {
            MatchResultListener::op_shl_Node_ptr(
                MatchResultListener::op_shl::<23>(listener, c"which is not equal to ".as_ptr() as *const [i8; 23]),
                Capture_Node_ptr::value((*this).capture_),
            );
            return false;
        }
        true
    }
}

/// Creates a polymorphic matcher that matches anything whose bit representation
/// is equal to that of {x}.
#[inline]
pub unsafe fn BitEq<x_type: Copy>(gmock_p0: x_type) -> BitEqMatcherP<x_type> {
    // Creates a polymorphic matcher that matches anything whose bit representation
    // is equal to that of {x}.
    BitEqMatcherP::<x_type>::new(gmock_p0)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitEqMatcherP<x_type> {
    pub base: internal_MatcherBaseImpl_30369<BitEqMatcherP<x_type>, x_type>,
}

impl<x_type: Copy> BitEqMatcherP<x_type> {
    #[inline]
    pub unsafe fn new(p1: x_type) -> Self {
        Self { base: internal_MatcherBaseImpl_30369::<BitEqMatcherP<x_type>, x_type>::new(p1) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitEqMatcherP_gmock_Impl<x_type, arg_type> {
    pub base: MatcherInterface<*const x_type>,
    /// Creates a polymorphic matcher that matches anything whose bit representation
    /// is equal to that of {x}.
    pub x: x_type,
    pub _of: std::marker::PhantomData<arg_type>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitEqMatcherP_gmock_Impl_vtable<x_type, arg_type> {
    pub destroy: unsafe fn(*mut BitEqMatcherP_gmock_Impl<x_type, arg_type>),
    pub delete: unsafe fn(*mut BitEqMatcherP_gmock_Impl<x_type, arg_type>),
    pub DescribeTo: unsafe fn(*const BitEqMatcherP_gmock_Impl<x_type, arg_type>, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const BitEqMatcherP_gmock_Impl<x_type, arg_type>, *mut ostream),
    pub MatchAndExplain:
        unsafe fn(*const BitEqMatcherP_gmock_Impl<x_type, arg_type>, *const x_type, *mut MatchResultListener) -> bool,
    pub _of: std::marker::PhantomData<arg_type>,
}

pub static BitEqMatcherP_f64_gmock_Impl_f64_ref_VTABLE: rt::Const<(rt::VTable<BitEqMatcherP_gmock_Impl_vtable<f64, *const f64>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: BitEqMatcherP_gmock_Impl_vtable::<f64, *const f64> { destroy: BitEqMatcherP_gmock_Impl::<f64, *const f64>::testing_dtor_5112b, delete: |p0| unsafe {
        BitEqMatcherP_gmock_Impl::<f64, *const f64>::testing_dtor_5112b(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, DescribeTo: BitEqMatcherP_gmock_Impl::<f64, *const f64>::testing_DescribeTo_ostream_ptr_const_efd1d, DescribeNegationTo: BitEqMatcherP_gmock_Impl::<f64, *const f64>::testing_DescribeNegationTo_ostream_ptr_const_a5c65, MatchAndExplain: BitEqMatcherP_gmock_Impl::<f64, *const f64>::testing_MatchAndExplain_f64_ref_MatchResultListener_ptr_const_e11c8, _of: std::marker::PhantomData } },
));

impl BitEqMatcherP_gmock_Impl<f64, *const f64> {
    #[inline]
    pub unsafe fn testing_DescribeNegationTo_ostream_ptr_const_a5c65(this: *const Self, gmock_os: *mut ostream) {
        // Creates a polymorphic matcher that matches anything whose bit representation
        // is equal to that of {x}.
        {
            rt::temp!(t_1, basic_string<i8>);
            Self::testing_FormatDescription_bool_const_64415(t_1.p(), this, true);
            op_shl_i8_char_traits_i8_allocator_i8(gmock_os, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn testing_DescribeTo_ostream_ptr_const_efd1d(this: *const Self, gmock_os: *mut ostream) {
        // Creates a polymorphic matcher that matches anything whose bit representation
        // is equal to that of {x}.
        {
            rt::temp!(t_1, basic_string<i8>);
            Self::testing_FormatDescription_bool_const_64415(t_1.p(), this, false);
            op_shl_i8_char_traits_i8_allocator_i8(gmock_os, t_1.live());
        }
    }

    pub unsafe fn testing_MatchAndExplain_f64_ref_MatchResultListener_ptr_const_e11c8(
        this: *const Self,
        arg: *const f64,
        result_listener: *mut MatchResultListener,
    ) -> bool {
        rt::memcmp(arg as *const rt::c_void, &raw const (*this).x as *const rt::c_void, size_of::<f64>()) == 0
    }

    #[inline]
    pub unsafe fn testing_new_f64_446e6(gmock_p0: f64) -> Self {
        let mut this = Self {
            base: MatcherInterface::<*const f64>::testing_new_0ac9b(),
            x: gmock_p0,
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const BitEqMatcherP_f64_gmock_Impl_f64_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_5112b(this: *mut Self) {
        MatcherInterface::<*const f64>::testing_dtor_5e4b7(this as *mut MatcherInterface<*const f64>);
    }
}

impl<arg_type: Copy> BitEqMatcherP_gmock_Impl<f64, arg_type> {
    #[inline]
    pub unsafe fn testing_FormatDescription_bool_const_64415(
        ret: *mut basic_string<i8>,
        this: *const Self,
        negation: bool,
    ) {
        // Creates a polymorphic matcher that matches anything whose bit representation
        // is equal to that of {x}.
        rt::local!(gmock_description, basic_string<i8>);
        <basic_string<i8>>::ctor(gmock_description);
        let _gmock_description = rt::guard(gmock_description);
        {
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                t_1.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                if negation { c"isn't".as_ptr() } else { c"is".as_ptr() },
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        c" bitwise equal to ".as_ptr(),
                    );
                    t_2.live()
                },
                {
                    PrintToString_f64(t_4.p(), &raw const (*this).x);
                    t_4.live()
                },
            );
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(gmock_description, t_1.live());
        }
        if !<basic_string<i8>>::__Cr_empty_const_672c8(gmock_description) {
            <basic_string<i8>>::__Cr_ctor_string_ref_c350e(ret, gmock_description);
            return;
        }
        {
            let mut t_7 = rt::room!([*const i8; 1]);
            rt::temp!(t_5, vector_const_i8_ptr);
            let mut t_8 = rt::room!(__Cr_tuple_39ed7<f64>);
            rt::temp!(t_6, vector_string);
            FormatMatcherDescription(
                ret,
                negation,
                c"BitEq".as_ptr(),
                {
                    vector_const_i8_ptr::__Cr_ctor_T_494ed(
                        t_5.p(),
                        initializer_list::<*const i8> {
                            __begin_: {
                                t_7 = [c"x".as_ptr()];
                                &raw const t_7
                            } as *const *const i8,
                            __size_: 1,
                        },
                    );
                    t_5.live()
                },
                {
                    UniversalTersePrintTupleFieldsToStrings_tuple_f64(t_6.p(), {
                        t_8 = __Cr_tuple_39ed7::<f64>::__Cr_new_T_596_c27a1((*this).x);
                        &raw const t_8
                    });
                    t_6.live()
                },
            );
        }
    }
}

pub static BitEqMatcherP_f64_gmock_Impl_f64_VTABLE: rt::Const<
    (rt::VTable<BitEqMatcherP_gmock_Impl_vtable<f64, f64>>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BitEqMatcherP_gmock_Impl_vtable::<f64, f64> {
        destroy: BitEqMatcherP_gmock_Impl::<f64, f64>::testing_dtor_a86e2,
        delete: |p0| unsafe {
            BitEqMatcherP_gmock_Impl::<f64, f64>::testing_dtor_a86e2(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: BitEqMatcherP_gmock_Impl::<f64, f64>::testing_DescribeTo_ostream_ptr_const_ec0d4,
        DescribeNegationTo: BitEqMatcherP_gmock_Impl::<f64, f64>::testing_DescribeNegationTo_ostream_ptr_const_f5e2f,
        MatchAndExplain:
            BitEqMatcherP_gmock_Impl::<f64, f64>::testing_MatchAndExplain_f64_ref_MatchResultListener_ptr_const_a7cc2,
        _of: std::marker::PhantomData,
    },
},));

impl BitEqMatcherP_gmock_Impl<f64, f64> {
    #[inline]
    pub unsafe fn testing_DescribeNegationTo_ostream_ptr_const_f5e2f(this: *const Self, gmock_os: *mut ostream) {
        // Creates a polymorphic matcher that matches anything whose bit representation
        // is equal to that of {x}.
        {
            rt::temp!(t_1, basic_string<i8>);
            Self::testing_FormatDescription_bool_const_64415(t_1.p(), this, true);
            op_shl_i8_char_traits_i8_allocator_i8(gmock_os, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn testing_DescribeTo_ostream_ptr_const_ec0d4(this: *const Self, gmock_os: *mut ostream) {
        // Creates a polymorphic matcher that matches anything whose bit representation
        // is equal to that of {x}.
        {
            rt::temp!(t_1, basic_string<i8>);
            Self::testing_FormatDescription_bool_const_64415(t_1.p(), this, false);
            op_shl_i8_char_traits_i8_allocator_i8(gmock_os, t_1.live());
        }
    }

    pub unsafe fn testing_MatchAndExplain_f64_ref_MatchResultListener_ptr_const_a7cc2(
        this: *const Self,
        arg: *const f64,
        result_listener: *mut MatchResultListener,
    ) -> bool {
        rt::memcmp(arg as *const rt::c_void, &raw const (*this).x as *const rt::c_void, size_of::<f64>()) == 0
    }

    #[inline]
    pub unsafe fn testing_new_f64_7306d(gmock_p0: f64) -> Self {
        let mut this = Self {
            base: MatcherInterface::<*const f64>::testing_new_0ac9b(),
            x: gmock_p0,
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const BitEqMatcherP_f64_gmock_Impl_f64_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_a86e2(this: *mut Self) {
        MatcherInterface::<*const f64>::testing_dtor_5e4b7(this as *mut MatcherInterface<*const f64>);
    }
}

pub static BitEqMatcherP_f32_gmock_Impl_f32_VTABLE: rt::Const<
    (rt::VTable<BitEqMatcherP_gmock_Impl_vtable<f32, f32>>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BitEqMatcherP_gmock_Impl_vtable::<f32, f32> {
        destroy: BitEqMatcherP_gmock_Impl::<f32, f32>::testing_dtor_5dcae,
        delete: |p0| unsafe {
            BitEqMatcherP_gmock_Impl::<f32, f32>::testing_dtor_5dcae(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: BitEqMatcherP_gmock_Impl::<f32, f32>::testing_DescribeTo_ostream_ptr_const_63236,
        DescribeNegationTo: BitEqMatcherP_gmock_Impl::<f32, f32>::testing_DescribeNegationTo_ostream_ptr_const_64580,
        MatchAndExplain: BitEqMatcherP_gmock_Impl::<f32, f32>::MatchAndExplain,
        _of: std::marker::PhantomData,
    },
},));

impl BitEqMatcherP_gmock_Impl<f32, f32> {
    #[inline]
    pub unsafe fn testing_DescribeNegationTo_ostream_ptr_const_64580(this: *const Self, gmock_os: *mut ostream) {
        // Creates a polymorphic matcher that matches anything whose bit representation
        // is equal to that of {x}.
        {
            rt::temp!(t_1, basic_string<i8>);
            Self::testing_FormatDescription_bool_const_ba636(t_1.p(), this, true);
            op_shl_i8_char_traits_i8_allocator_i8(gmock_os, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn testing_DescribeTo_ostream_ptr_const_63236(this: *const Self, gmock_os: *mut ostream) {
        // Creates a polymorphic matcher that matches anything whose bit representation
        // is equal to that of {x}.
        {
            rt::temp!(t_1, basic_string<i8>);
            Self::testing_FormatDescription_bool_const_ba636(t_1.p(), this, false);
            op_shl_i8_char_traits_i8_allocator_i8(gmock_os, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn testing_FormatDescription_bool_const_ba636(
        ret: *mut basic_string<i8>,
        this: *const Self,
        negation: bool,
    ) {
        // Creates a polymorphic matcher that matches anything whose bit representation
        // is equal to that of {x}.
        rt::local!(gmock_description, basic_string<i8>);
        <basic_string<i8>>::ctor(gmock_description);
        let _gmock_description = rt::guard(gmock_description);
        {
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                t_1.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                if negation { c"isn't".as_ptr() } else { c"is".as_ptr() },
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        c" bitwise equal to ".as_ptr(),
                    );
                    t_2.live()
                },
                {
                    PrintToString_f32(t_4.p(), &raw const (*this).x);
                    t_4.live()
                },
            );
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(gmock_description, t_1.live());
        }
        if !<basic_string<i8>>::__Cr_empty_const_672c8(gmock_description) {
            <basic_string<i8>>::__Cr_ctor_string_ref_c350e(ret, gmock_description);
            return;
        }
        {
            let mut t_7 = rt::room!([*const i8; 1]);
            rt::temp!(t_5, vector_const_i8_ptr);
            let mut t_8 = rt::room!(__Cr_tuple_39ed7<f32>);
            rt::temp!(t_6, vector_string);
            FormatMatcherDescription(
                ret,
                negation,
                c"BitEq".as_ptr(),
                {
                    vector_const_i8_ptr::__Cr_ctor_T_494ed(
                        t_5.p(),
                        initializer_list::<*const i8> {
                            __begin_: {
                                t_7 = [c"x".as_ptr()];
                                &raw const t_7
                            } as *const *const i8,
                            __size_: 1,
                        },
                    );
                    t_5.live()
                },
                {
                    UniversalTersePrintTupleFieldsToStrings_tuple_f32(t_6.p(), {
                        t_8 = __Cr_tuple_39ed7::<f32>::__Cr_new_T_596_c27a1((*this).x);
                        &raw const t_8
                    });
                    t_6.live()
                },
            );
        }
    }

    pub unsafe fn MatchAndExplain(
        this: *const Self,
        arg: *const f32,
        result_listener: *mut MatchResultListener,
    ) -> bool {
        rt::memcmp(arg as *const rt::c_void, &raw const (*this).x as *const rt::c_void, size_of::<f32>()) == 0
    }

    #[inline]
    pub unsafe fn new(gmock_p0: f32) -> Self {
        let mut this = Self {
            base: MatcherInterface::<*const f32>::testing_new_bea70(),
            x: gmock_p0,
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const BitEqMatcherP_f32_gmock_Impl_f32_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_5dcae(this: *mut Self) {
        MatcherInterface::<*const f32>::testing_dtor_c0260(this as *mut MatcherInterface<*const f32>);
    }
}

/// Creates a polymorphic matcher that matches JSValue to Int32.
#[inline]
pub unsafe fn IsInt32_i32(gmock_p0: i32) -> IsInt32MatcherP_i32 {
    // Creates a polymorphic matcher that matches JSValue to Int32.
    IsInt32MatcherP_i32::new(gmock_p0)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsInt32MatcherP_i32 {
    pub base: internal_MatcherBaseImpl_30369<IsInt32MatcherP_i32, i32>,
}

impl IsInt32MatcherP_i32 {
    #[inline]
    pub unsafe fn new(p1: i32) -> Self { Self { base: internal_MatcherBaseImpl_30369::<Self, i32>::new(p1) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsInt32MatcherP_i32_gmock_Impl_Local_Value_ref {
    pub base: MatcherInterface<*const Local<Value>>,
    /// Creates a polymorphic matcher that matches JSValue to Int32.
    pub expected: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsInt32MatcherP_i32_gmock_Impl_Local_Value_ref_vtable {
    pub destroy: unsafe fn(*mut IsInt32MatcherP_i32_gmock_Impl_Local_Value_ref),
    pub delete: unsafe fn(*mut IsInt32MatcherP_i32_gmock_Impl_Local_Value_ref),
    pub DescribeTo: unsafe fn(*const IsInt32MatcherP_i32_gmock_Impl_Local_Value_ref, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const IsInt32MatcherP_i32_gmock_Impl_Local_Value_ref, *mut ostream),
    pub MatchAndExplain: unsafe fn(
        *const IsInt32MatcherP_i32_gmock_Impl_Local_Value_ref,
        *const Local<Value>,
        *mut MatchResultListener,
    ) -> bool,
}

pub static IsInt32MatcherP_i32_gmock_Impl_Local_Value_ref_VTABLE: rt::Const<(
    rt::VTable<IsInt32MatcherP_i32_gmock_Impl_Local_Value_ref_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IsInt32MatcherP_i32_gmock_Impl_Local_Value_ref_vtable {
        destroy: IsInt32MatcherP_i32_gmock_Impl_Local_Value_ref::dtor,
        delete: |p0| unsafe {
            IsInt32MatcherP_i32_gmock_Impl_Local_Value_ref::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: IsInt32MatcherP_i32_gmock_Impl_Local_Value_ref::DescribeTo,
        DescribeNegationTo: IsInt32MatcherP_i32_gmock_Impl_Local_Value_ref::DescribeNegationTo,
        MatchAndExplain: IsInt32MatcherP_i32_gmock_Impl_Local_Value_ref::MatchAndExplain,
    },
},));

impl IsInt32MatcherP_i32_gmock_Impl_Local_Value_ref {
    #[inline]
    pub unsafe fn DescribeNegationTo(this: *const Self, gmock_os: *mut ostream) {
        // Creates a polymorphic matcher that matches JSValue to Int32.
        {
            rt::temp!(t_1, basic_string<i8>);
            Self::FormatDescription(t_1.p(), this, true);
            op_shl_i8_char_traits_i8_allocator_i8(gmock_os, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, gmock_os: *mut ostream) {
        // Creates a polymorphic matcher that matches JSValue to Int32.
        {
            rt::temp!(t_1, basic_string<i8>);
            Self::FormatDescription(t_1.p(), this, false);
            op_shl_i8_char_traits_i8_allocator_i8(gmock_os, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn FormatDescription(ret: *mut basic_string<i8>, this: *const Self, negation: bool) {
        // Creates a polymorphic matcher that matches JSValue to Int32.
        rt::local!(gmock_description, basic_string<i8>);
        <basic_string<i8>>::ctor(gmock_description);
        let _gmock_description = rt::guard(gmock_description);
        {
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                t_1.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                if negation { c"isn't".as_ptr() } else { c"is".as_ptr() },
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        c" Int32 ".as_ptr(),
                    );
                    t_2.live()
                },
                {
                    testing_PrintToString_T_1230_49503(t_4.p(), &raw const (*this).expected);
                    t_4.live()
                },
            );
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(gmock_description, t_1.live());
        }
        if !<basic_string<i8>>::__Cr_empty_const_672c8(gmock_description) {
            <basic_string<i8>>::__Cr_ctor_string_ref_c350e(ret, gmock_description);
            return;
        }
        {
            let mut t_7 = rt::room!([*const i8; 1]);
            rt::temp!(t_5, vector_const_i8_ptr);
            let mut t_8 = rt::room!(__Cr_tuple_39ed7<i32>);
            rt::temp!(t_6, vector_string);
            FormatMatcherDescription(
                ret,
                negation,
                c"IsInt32".as_ptr(),
                {
                    vector_const_i8_ptr::__Cr_ctor_T_494ed(
                        t_5.p(),
                        initializer_list::<*const i8> {
                            __begin_: {
                                t_7 = [c"expected".as_ptr()];
                                &raw const t_7
                            } as *const *const i8,
                            __size_: 1,
                        },
                    );
                    t_5.live()
                },
                {
                    UniversalTersePrintTupleFieldsToStrings_tuple_i32(t_6.p(), {
                        t_8 = __Cr_tuple_39ed7::<i32>::__Cr_new_T_596_c27a1((*this).expected);
                        &raw const t_8
                    });
                    t_6.live()
                },
            );
        }
    }

    pub unsafe fn MatchAndExplain(
        this: *const Self,
        arg: *const Local<Value>,
        result_listener: *mut MatchResultListener,
    ) -> bool {
        Value::IsInt32(Local::<Value>::op_arrow(arg))
            && Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(arg),
                Isolate::GetCurrentContext(Isolate::GetCurrent()),
            )) == (*this).expected
    }

    #[inline]
    pub unsafe fn new(gmock_p0: i32) -> Self {
        let mut this = Self { base: MatcherInterface::<*const Local<Value>>::testing_new_944bc(), expected: gmock_p0 };
        this.base.base.vptr =
            &raw const IsInt32MatcherP_i32_gmock_Impl_Local_Value_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        MatcherInterface::<*const Local<Value>>::testing_dtor_00b98(this as *mut MatcherInterface<*const Local<Value>>);
    }
}

/// Creates a polymorphic matcher that matches JSValue to String.
#[inline]
pub unsafe fn IsString_const_i8_ptr(gmock_p0: *const i8) -> IsStringMatcherP_const_i8_ptr {
    // Creates a polymorphic matcher that matches JSValue to String.
    IsStringMatcherP_const_i8_ptr::new(gmock_p0)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsStringMatcherP_const_i8_ptr {
    pub base: internal_MatcherBaseImpl_30369<IsStringMatcherP_const_i8_ptr>,
}

impl IsStringMatcherP_const_i8_ptr {
    #[inline]
    pub unsafe fn new(p1: *const i8) -> Self { Self { base: <internal_MatcherBaseImpl_30369<Self>>::new(p1) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsStringMatcherP_const_i8_ptr_gmock_Impl_Local_Value_ref {
    pub base: MatcherInterface<*const Local<Value>>,
    /// Creates a polymorphic matcher that matches JSValue to String.
    pub expected: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsStringMatcherP_const_i8_ptr_gmock_Impl_Local_Value_ref_vtable {
    pub destroy: unsafe fn(*mut IsStringMatcherP_const_i8_ptr_gmock_Impl_Local_Value_ref),
    pub delete: unsafe fn(*mut IsStringMatcherP_const_i8_ptr_gmock_Impl_Local_Value_ref),
    pub DescribeTo: unsafe fn(*const IsStringMatcherP_const_i8_ptr_gmock_Impl_Local_Value_ref, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const IsStringMatcherP_const_i8_ptr_gmock_Impl_Local_Value_ref, *mut ostream),
    pub MatchAndExplain: unsafe fn(
        *const IsStringMatcherP_const_i8_ptr_gmock_Impl_Local_Value_ref,
        *const Local<Value>,
        *mut MatchResultListener,
    ) -> bool,
}

pub static IsStringMatcherP_const_i8_ptr_gmock_Impl_Local_Value_ref_VTABLE: rt::Const<(
    rt::VTable<IsStringMatcherP_const_i8_ptr_gmock_Impl_Local_Value_ref_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IsStringMatcherP_const_i8_ptr_gmock_Impl_Local_Value_ref_vtable {
        destroy: IsStringMatcherP_const_i8_ptr_gmock_Impl_Local_Value_ref::dtor,
        delete: |p0| unsafe {
            IsStringMatcherP_const_i8_ptr_gmock_Impl_Local_Value_ref::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: IsStringMatcherP_const_i8_ptr_gmock_Impl_Local_Value_ref::DescribeTo,
        DescribeNegationTo: IsStringMatcherP_const_i8_ptr_gmock_Impl_Local_Value_ref::DescribeNegationTo,
        MatchAndExplain: IsStringMatcherP_const_i8_ptr_gmock_Impl_Local_Value_ref::MatchAndExplain,
    },
},));

impl IsStringMatcherP_const_i8_ptr_gmock_Impl_Local_Value_ref {
    #[inline]
    pub unsafe fn DescribeNegationTo(this: *const Self, gmock_os: *mut ostream) {
        // Creates a polymorphic matcher that matches JSValue to String.
        {
            rt::temp!(t_1, basic_string<i8>);
            Self::FormatDescription(t_1.p(), this, true);
            op_shl_i8_char_traits_i8_allocator_i8(gmock_os, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, gmock_os: *mut ostream) {
        // Creates a polymorphic matcher that matches JSValue to String.
        {
            rt::temp!(t_1, basic_string<i8>);
            Self::FormatDescription(t_1.p(), this, false);
            op_shl_i8_char_traits_i8_allocator_i8(gmock_os, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn FormatDescription(ret: *mut basic_string<i8>, this: *const Self, negation: bool) {
        // Creates a polymorphic matcher that matches JSValue to String.
        rt::local!(gmock_description, basic_string<i8>);
        <basic_string<i8>>::ctor(gmock_description);
        let _gmock_description = rt::guard(gmock_description);
        {
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                t_1.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                if negation { c"isn't".as_ptr() } else { c"is".as_ptr() },
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        c" String ".as_ptr(),
                    );
                    t_2.live()
                },
                {
                    PrintToString_const_i8_ptr(t_4.p(), &raw const (*this).expected);
                    t_4.live()
                },
            );
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(gmock_description, t_1.live());
        }
        if !<basic_string<i8>>::__Cr_empty_const_672c8(gmock_description) {
            <basic_string<i8>>::__Cr_ctor_string_ref_c350e(ret, gmock_description);
            return;
        }
        {
            let mut t_7 = rt::room!([*const i8; 1]);
            rt::temp!(t_5, vector_const_i8_ptr);
            let mut t_8 = rt::room!(__Cr_tuple_39ed7<*const i8>);
            rt::temp!(t_6, vector_string);
            FormatMatcherDescription(
                ret,
                negation,
                c"IsString".as_ptr(),
                {
                    vector_const_i8_ptr::__Cr_ctor_T_494ed(
                        t_5.p(),
                        initializer_list::<*const i8> {
                            __begin_: {
                                t_7 = [c"expected".as_ptr()];
                                &raw const t_7
                            } as *const *const i8,
                            __size_: 1,
                        },
                    );
                    t_5.live()
                },
                {
                    UniversalTersePrintTupleFieldsToStrings_tuple_const_i8_ptr(t_6.p(), {
                        t_8 = __Cr_tuple_39ed7::<*const i8>::__Cr_new_T_596_c27a1((*this).expected);
                        &raw const t_8
                    });
                    t_6.live()
                },
            );
        }
    }

    pub unsafe fn MatchAndExplain(
        this: *const Self,
        arg: *const Local<Value>,
        result_listener: *mut MatchResultListener,
    ) -> bool {
        if !Value::IsString(Local::<Value>::op_arrow(arg)) {
            return false;
        }
        rt::local!(utf8, String__Utf8Value);
        String__Utf8Value::ctor(utf8, Isolate::GetCurrent(), *arg);
        let _utf8 = rt::guard(utf8);
        strcmp((*this).expected, String__Utf8Value::op_deref(utf8)) == 0
    }

    #[inline]
    pub unsafe fn new(gmock_p0: *const i8) -> Self {
        let mut this = Self { base: MatcherInterface::<*const Local<Value>>::testing_new_944bc(), expected: gmock_p0 };
        this.base.base.vptr =
            &raw const IsStringMatcherP_const_i8_ptr_gmock_Impl_Local_Value_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        MatcherInterface::<*const Local<Value>>::testing_dtor_00b98(this as *mut MatcherInterface<*const Local<Value>>);
    }
}

/// Creates a polymorphic matcher that matches JSValue to Undefined.
#[inline]
pub unsafe fn IsUndefined() -> IsUndefinedMatcher {
    // Creates a polymorphic matcher that matches JSValue to Undefined.
    IsUndefinedMatcher { _empty: 0 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsUndefinedMatcher {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsUndefinedMatcher_gmock_Impl_Local_Value_ref {
    pub base: MatcherInterface<*const Local<Value>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsUndefinedMatcher_gmock_Impl_Local_Value_ref_vtable {
    pub destroy: unsafe fn(*mut IsUndefinedMatcher_gmock_Impl_Local_Value_ref),
    pub delete: unsafe fn(*mut IsUndefinedMatcher_gmock_Impl_Local_Value_ref),
    pub DescribeTo: unsafe fn(*const IsUndefinedMatcher_gmock_Impl_Local_Value_ref, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const IsUndefinedMatcher_gmock_Impl_Local_Value_ref, *mut ostream),
    pub MatchAndExplain: unsafe fn(
        *const IsUndefinedMatcher_gmock_Impl_Local_Value_ref,
        *const Local<Value>,
        *mut MatchResultListener,
    ) -> bool,
}

pub static IsUndefinedMatcher_gmock_Impl_Local_Value_ref_VTABLE: rt::Const<(
    rt::VTable<IsUndefinedMatcher_gmock_Impl_Local_Value_ref_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IsUndefinedMatcher_gmock_Impl_Local_Value_ref_vtable {
        destroy: IsUndefinedMatcher_gmock_Impl_Local_Value_ref::dtor,
        delete: |p0| unsafe {
            IsUndefinedMatcher_gmock_Impl_Local_Value_ref::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: IsUndefinedMatcher_gmock_Impl_Local_Value_ref::DescribeTo,
        DescribeNegationTo: IsUndefinedMatcher_gmock_Impl_Local_Value_ref::DescribeNegationTo,
        MatchAndExplain: IsUndefinedMatcher_gmock_Impl_Local_Value_ref::MatchAndExplain,
    },
},));

impl IsUndefinedMatcher_gmock_Impl_Local_Value_ref {
    #[inline]
    pub unsafe fn DescribeNegationTo(this: *const Self, gmock_os: *mut ostream) {
        // Creates a polymorphic matcher that matches JSValue to Undefined.
        {
            rt::temp!(t_1, basic_string<i8>);
            Self::FormatDescription(t_1.p(), this, true);
            op_shl_i8_char_traits_i8_allocator_i8(gmock_os, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, gmock_os: *mut ostream) {
        // Creates a polymorphic matcher that matches JSValue to Undefined.
        {
            rt::temp!(t_1, basic_string<i8>);
            Self::FormatDescription(t_1.p(), this, false);
            op_shl_i8_char_traits_i8_allocator_i8(gmock_os, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn FormatDescription(ret: *mut basic_string<i8>, this: *const Self, negation: bool) {
        // Creates a polymorphic matcher that matches JSValue to Undefined.
        let mut gmock_description = rt::room!(basic_string<i8>);
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(
                t_1.p(),
                if negation { c"isn't".as_ptr() } else { c"is".as_ptr() },
                rt::zeroed!(allocator<i8>),
            );
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                &raw mut gmock_description,
                t_1.live(),
                c" Undefined".as_ptr(),
            );
        }
        let _gmock_description = rt::guard(&raw mut gmock_description);
        if !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const gmock_description) {
            <basic_string<i8>>::__Cr_ctor_string_ref_c350e(ret, &raw mut gmock_description);
            return;
        }
        FormatMatcherDescription(
            ret,
            negation,
            c"IsUndefined".as_ptr(),
            &rt::scoped(vector_const_i8_ptr::new()).0,
            &rt::scoped(vector_string::new()).0,
        );
    }

    pub unsafe fn MatchAndExplain(
        this: *const Self,
        arg: *const Local<Value>,
        result_listener: *mut MatchResultListener,
    ) -> bool {
        Value::IsUndefined(Local::<Value>::op_arrow(arg))
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatcherInterface::<*const Local<Value>>::testing_new_944bc() };
        this.base.base.vptr =
            &raw const IsUndefinedMatcher_gmock_Impl_Local_Value_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        MatcherInterface::<*const Local<Value>>::testing_dtor_00b98(this as *mut MatcherInterface<*const Local<Value>>);
    }
}

/// CaptureEq(capture) captures the value passed in during matching as long as it
/// is unset, and once set, compares the value for equality with the argument.
#[inline]
pub unsafe fn CaptureEq_Node_ptr(ret: *mut Matcher<*mut Node>, capture: *mut Capture_Node_ptr) {
    MakeMatcher_Node_ptr(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<CaptureEqMatcher_Node_ptr>()) as *mut CaptureEqMatcher_Node_ptr,
            CaptureEqMatcher_Node_ptr::new(capture),
        ) as *const MatcherInterface<*mut Node>,
    );
}

/// Creates a polymorphic matcher that matches any floating point NaN value.
#[inline]
pub unsafe fn IsNaN() -> IsNaNMatcher {
    // Creates a polymorphic matcher that matches any floating point NaN value.
    IsNaNMatcher { _empty: 0 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsNaNMatcher {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsNaNMatcher_gmock_Impl<arg_type> {
    pub base: MatcherInterface<*const f64>,
    pub _of: std::marker::PhantomData<arg_type>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsNaNMatcher_gmock_Impl_vtable<arg_type> {
    pub destroy: unsafe fn(*mut IsNaNMatcher_gmock_Impl<arg_type>),
    pub delete: unsafe fn(*mut IsNaNMatcher_gmock_Impl<arg_type>),
    pub DescribeTo: unsafe fn(*const IsNaNMatcher_gmock_Impl<arg_type>, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const IsNaNMatcher_gmock_Impl<arg_type>, *mut ostream),
    pub MatchAndExplain:
        unsafe fn(*const IsNaNMatcher_gmock_Impl<arg_type>, *const f64, *mut MatchResultListener) -> bool,
    pub _of: std::marker::PhantomData<arg_type>,
}

pub static IsNaNMatcher_gmock_Impl_f64_ref_VTABLE: rt::Const<
    (rt::VTable<IsNaNMatcher_gmock_Impl_vtable<*const f64>>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IsNaNMatcher_gmock_Impl_vtable::<*const f64> {
        destroy: IsNaNMatcher_gmock_Impl::<*const f64>::testing_dtor_08f5c,
        delete: |p0| unsafe {
            IsNaNMatcher_gmock_Impl::<*const f64>::testing_dtor_08f5c(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: IsNaNMatcher_gmock_Impl::<*const f64>::testing_DescribeTo_ostream_ptr_const_cf616,
        DescribeNegationTo: IsNaNMatcher_gmock_Impl::<*const f64>::testing_DescribeNegationTo_ostream_ptr_const_1fdf3,
        MatchAndExplain:
            IsNaNMatcher_gmock_Impl::<*const f64>::testing_MatchAndExplain_f64_ref_MatchResultListener_ptr_const_7948f,
        _of: std::marker::PhantomData,
    },
},));

impl IsNaNMatcher_gmock_Impl<*const f64> {
    #[inline]
    pub unsafe fn testing_DescribeNegationTo_ostream_ptr_const_1fdf3(this: *const Self, gmock_os: *mut ostream) {
        // Creates a polymorphic matcher that matches any floating point NaN value.
        {
            rt::temp!(t_1, basic_string<i8>);
            Self::FormatDescription(t_1.p(), this, true);
            op_shl_i8_char_traits_i8_allocator_i8(gmock_os, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn testing_DescribeTo_ostream_ptr_const_cf616(this: *const Self, gmock_os: *mut ostream) {
        // Creates a polymorphic matcher that matches any floating point NaN value.
        {
            rt::temp!(t_1, basic_string<i8>);
            Self::FormatDescription(t_1.p(), this, false);
            op_shl_i8_char_traits_i8_allocator_i8(gmock_os, t_1.live());
        }
    }

    pub unsafe fn testing_MatchAndExplain_f64_ref_MatchResultListener_ptr_const_7948f(
        this: *const Self,
        arg: *const f64,
        result_listener: *mut MatchResultListener,
    ) -> bool {
        isnan_f64(*arg)
    }

    #[inline]
    pub unsafe fn testing_new_45ddc() -> Self {
        let mut this =
            Self { base: MatcherInterface::<*const f64>::testing_new_0ac9b(), _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const IsNaNMatcher_gmock_Impl_f64_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_08f5c(this: *mut Self) {
        MatcherInterface::<*const f64>::testing_dtor_5e4b7(this as *mut MatcherInterface<*const f64>);
    }
}

impl<arg_type: Copy> IsNaNMatcher_gmock_Impl<arg_type> {
    #[inline]
    pub unsafe fn FormatDescription(ret: *mut basic_string<i8>, this: *const Self, negation: bool) {
        // Creates a polymorphic matcher that matches any floating point NaN value.
        let mut gmock_description = rt::room!(basic_string<i8>);
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(
                t_1.p(),
                if negation { c"isn't".as_ptr() } else { c"is".as_ptr() },
                rt::zeroed!(allocator<i8>),
            );
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                &raw mut gmock_description,
                t_1.live(),
                c" not a number".as_ptr(),
            );
        }
        let _gmock_description = rt::guard(&raw mut gmock_description);
        if !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const gmock_description) {
            <basic_string<i8>>::__Cr_ctor_string_ref_c350e(ret, &raw mut gmock_description);
            return;
        }
        FormatMatcherDescription(
            ret,
            negation,
            c"IsNaN".as_ptr(),
            &rt::scoped(vector_const_i8_ptr::new()).0,
            &rt::scoped(vector_string::new()).0,
        );
    }
}

pub static IsNaNMatcher_gmock_Impl_f64_VTABLE: rt::Const<(rt::VTable<IsNaNMatcher_gmock_Impl_vtable<f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsNaNMatcher_gmock_Impl_vtable::<f64> {
            destroy: IsNaNMatcher_gmock_Impl::<f64>::testing_dtor_ecc75,
            delete: |p0| unsafe {
                IsNaNMatcher_gmock_Impl::<f64>::testing_dtor_ecc75(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: IsNaNMatcher_gmock_Impl::<f64>::testing_DescribeTo_ostream_ptr_const_6b537,
            DescribeNegationTo: IsNaNMatcher_gmock_Impl::<f64>::testing_DescribeNegationTo_ostream_ptr_const_e467e,
            MatchAndExplain:
                IsNaNMatcher_gmock_Impl::<f64>::testing_MatchAndExplain_f64_ref_MatchResultListener_ptr_const_72efa,
            _of: std::marker::PhantomData,
        },
    },));

impl IsNaNMatcher_gmock_Impl<f64> {
    #[inline]
    pub unsafe fn testing_DescribeNegationTo_ostream_ptr_const_e467e(this: *const Self, gmock_os: *mut ostream) {
        // Creates a polymorphic matcher that matches any floating point NaN value.
        {
            rt::temp!(t_1, basic_string<i8>);
            Self::FormatDescription(t_1.p(), this, true);
            op_shl_i8_char_traits_i8_allocator_i8(gmock_os, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn testing_DescribeTo_ostream_ptr_const_6b537(this: *const Self, gmock_os: *mut ostream) {
        // Creates a polymorphic matcher that matches any floating point NaN value.
        {
            rt::temp!(t_1, basic_string<i8>);
            Self::FormatDescription(t_1.p(), this, false);
            op_shl_i8_char_traits_i8_allocator_i8(gmock_os, t_1.live());
        }
    }

    pub unsafe fn testing_MatchAndExplain_f64_ref_MatchResultListener_ptr_const_72efa(
        this: *const Self,
        arg: *const f64,
        result_listener: *mut MatchResultListener,
    ) -> bool {
        isnan_f64(*arg)
    }

    #[inline]
    pub unsafe fn testing_new_27184() -> Self {
        let mut this =
            Self { base: MatcherInterface::<*const f64>::testing_new_0ac9b(), _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const IsNaNMatcher_gmock_Impl_f64_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_ecc75(this: *mut Self) {
        MatcherInterface::<*const f64>::testing_dtor_5e4b7(this as *mut MatcherInterface<*const f64>);
    }
}
