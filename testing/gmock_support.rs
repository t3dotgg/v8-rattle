// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From testing/gmock-support.h

use crate::imports::strcmp;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local_Value;
use crate::include::v8_maybe::Maybe_i32;
use crate::include::v8_primitive::String__Utf8Value;
use crate::include::v8_value::Value;
use crate::lib::__math::traits::isnan_f64;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream};
use crate::lib::__vector::vector::vector_string;
use crate::lib::initializer_list::initializer_list_const_i8_ptr;
use crate::lib::string::{
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734, string,
};
use crate::src::compiler::node::Node;
use crate::src::copies::lib::__vector::vector::vector_const_i8_ptr;
use crate::src::copies::lib::tuple::{tuple_const_i8_ptr, tuple_i32};
use crate::test_::unittests::copies::lib::tuple::{tuple_f32, tuple_f64};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    MatcherBaseImpl_BitEqMatcherP_f32, MatcherBaseImpl_BitEqMatcherP_f64, MatcherBaseImpl_IsInt32MatcherP_i32,
    MatcherBaseImpl_IsStringMatcherP_const_i8_ptr,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    MakeMatcher_Node_ptr, MatcherInterface_Local_Value_ref, MatcherInterface_Node_ptr, MatcherInterface_f32_ref,
    MatcherInterface_f64_ref, Matcher_Node_ptr,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    UniversalTersePrintTupleFieldsToStrings_tuple_const_i8_ptr, UniversalTersePrintTupleFieldsToStrings_tuple_f32,
    UniversalTersePrintTupleFieldsToStrings_tuple_f64, UniversalTersePrintTupleFieldsToStrings_tuple_i32,
};
use crate::third_party::googletest::src::googlemock::src::gmock_matchers::FormatMatcherDescription;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    MatchResultListener, MatcherDescriberInterface,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    PrintToString_const_i8_ptr, PrintToString_f32, PrintToString_f64, PrintToString_i32,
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
    pub base: MatcherInterface_Node_ptr,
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
    pub unsafe fn dtor(this: *mut Self) { MatcherInterface_Node_ptr::dtor(this as *mut MatcherInterface_Node_ptr); }

    #[inline]
    pub unsafe fn new(capture: *mut Capture_Node_ptr) -> Self {
        let mut this = Self { base: MatcherInterface_Node_ptr::new(), capture_: capture };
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
                MatchResultListener::testing_op_shl_i8_array_i8_array_ref_84_8529f(
                    listener,
                    c"which is not equal to ".as_ptr() as *const [i8; 23],
                ),
                Capture_Node_ptr::value((*this).capture_),
            );
            return false;
        }
        true
    }
}

#[inline]
pub unsafe fn BitEq_f64(gmock_p0: f64) -> BitEqMatcherP_f64 { BitEqMatcherP_f64::new(gmock_p0) }

#[inline]
pub unsafe fn BitEq_f32(gmock_p0: f32) -> BitEqMatcherP_f32 { BitEqMatcherP_f32::new(gmock_p0) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitEqMatcherP_f64 {
    pub base: MatcherBaseImpl_BitEqMatcherP_f64,
}

impl BitEqMatcherP_f64 {
    #[inline]
    pub unsafe fn new(p1: f64) -> Self { Self { base: MatcherBaseImpl_BitEqMatcherP_f64::new_enable_if_1(p1) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitEqMatcherP_f64_gmock_Impl_f64_ref {
    pub base: MatcherInterface_f64_ref,
    pub x: f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitEqMatcherP_f64_gmock_Impl_f64_ref_vtable {
    pub destroy: unsafe fn(*mut BitEqMatcherP_f64_gmock_Impl_f64_ref),
    pub delete: unsafe fn(*mut BitEqMatcherP_f64_gmock_Impl_f64_ref),
    pub DescribeTo: unsafe fn(*const BitEqMatcherP_f64_gmock_Impl_f64_ref, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const BitEqMatcherP_f64_gmock_Impl_f64_ref, *mut ostream),
    pub MatchAndExplain:
        unsafe fn(*const BitEqMatcherP_f64_gmock_Impl_f64_ref, *const f64, *mut MatchResultListener) -> bool,
}

pub static BitEqMatcherP_f64_gmock_Impl_f64_ref_VTABLE: rt::Const<(
    rt::VTable<BitEqMatcherP_f64_gmock_Impl_f64_ref_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BitEqMatcherP_f64_gmock_Impl_f64_ref_vtable {
        destroy: BitEqMatcherP_f64_gmock_Impl_f64_ref::dtor,
        delete: |p0| unsafe {
            BitEqMatcherP_f64_gmock_Impl_f64_ref::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: BitEqMatcherP_f64_gmock_Impl_f64_ref::DescribeTo,
        DescribeNegationTo: BitEqMatcherP_f64_gmock_Impl_f64_ref::DescribeNegationTo,
        MatchAndExplain: BitEqMatcherP_f64_gmock_Impl_f64_ref::MatchAndExplain,
    },
},));

impl BitEqMatcherP_f64_gmock_Impl_f64_ref {
    #[inline]
    pub unsafe fn DescribeNegationTo(this: *const Self, gmock_os: *mut ostream) {
        {
            rt::temp!(t_1, string);
            Self::FormatDescription(t_1.p(), this, true);
            op_shl_i8_char_traits_i8_allocator_i8(gmock_os, t_1.live())
        };
    }

    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, gmock_os: *mut ostream) {
        {
            rt::temp!(t_1, string);
            Self::FormatDescription(t_1.p(), this, false);
            op_shl_i8_char_traits_i8_allocator_i8(gmock_os, t_1.live())
        };
    }

    #[inline]
    pub unsafe fn FormatDescription(ret: *mut string, this: *const Self, negation: bool) {
        let mut gmock_description = rt::room!(string);
        string::ctor(&raw mut gmock_description);
        let _gmock_description = rt::guard(&raw mut gmock_description);
        {
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_4, string);
            rt::temp!(t_1, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                t_1.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                if negation { c"isn't".as_ptr() } else { c"is".as_ptr() },
                                rt::zeroed!(allocator_i8),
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
            string::__Cr_op_assign_string_ref_7549b(&raw mut gmock_description, t_1.live())
        };
        if !string::empty(&raw const gmock_description) {
            string::__Cr_ctor_string_ref_c350e(ret, &raw mut gmock_description);
            return;
        }
        {
            let mut t_7 = rt::room!([*const i8; 1]);
            rt::temp!(t_5, vector_const_i8_ptr);
            let mut t_8 = rt::room!(tuple_f64);
            rt::temp!(t_6, vector_string);
            FormatMatcherDescription(
                ret,
                negation,
                c"BitEq".as_ptr(),
                {
                    vector_const_i8_ptr::ctor_initializer_list_const_i8_ptr(
                        t_5.p(),
                        initializer_list_const_i8_ptr {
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
                        t_8 = tuple_f64::new__And_0((*this).x);
                        &raw const t_8
                    });
                    t_6.live()
                },
            );
        }
    }

    pub unsafe fn MatchAndExplain(
        this: *const Self,
        arg: *const f64,
        result_listener: *mut MatchResultListener,
    ) -> bool {
        rt::memcmp(arg as *const rt::c_void, &raw const (*this).x as *const rt::c_void, size_of::<f64>()) == 0
    }

    #[inline]
    pub unsafe fn new(gmock_p0: f64) -> Self {
        let mut this = Self { base: MatcherInterface_f64_ref::new(), x: gmock_p0 };
        this.base.base.vptr = &raw const BitEqMatcherP_f64_gmock_Impl_f64_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MatcherInterface_f64_ref::dtor(this as *mut MatcherInterface_f64_ref); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitEqMatcherP_f64_gmock_Impl_f64 {
    pub base: MatcherInterface_f64_ref,
    pub x: f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitEqMatcherP_f64_gmock_Impl_f64_vtable {
    pub destroy: unsafe fn(*mut BitEqMatcherP_f64_gmock_Impl_f64),
    pub delete: unsafe fn(*mut BitEqMatcherP_f64_gmock_Impl_f64),
    pub DescribeTo: unsafe fn(*const BitEqMatcherP_f64_gmock_Impl_f64, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const BitEqMatcherP_f64_gmock_Impl_f64, *mut ostream),
    pub MatchAndExplain:
        unsafe fn(*const BitEqMatcherP_f64_gmock_Impl_f64, *const f64, *mut MatchResultListener) -> bool,
}

pub static BitEqMatcherP_f64_gmock_Impl_f64_VTABLE: rt::Const<(rt::VTable<BitEqMatcherP_f64_gmock_Impl_f64_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BitEqMatcherP_f64_gmock_Impl_f64_vtable {
            destroy: BitEqMatcherP_f64_gmock_Impl_f64::dtor,
            delete: |p0| unsafe {
                BitEqMatcherP_f64_gmock_Impl_f64::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: BitEqMatcherP_f64_gmock_Impl_f64::DescribeTo,
            DescribeNegationTo: BitEqMatcherP_f64_gmock_Impl_f64::DescribeNegationTo,
            MatchAndExplain: BitEqMatcherP_f64_gmock_Impl_f64::MatchAndExplain,
        },
    },));

impl BitEqMatcherP_f64_gmock_Impl_f64 {
    #[inline]
    pub unsafe fn DescribeNegationTo(this: *const Self, gmock_os: *mut ostream) {
        {
            rt::temp!(t_1, string);
            Self::FormatDescription(t_1.p(), this, true);
            op_shl_i8_char_traits_i8_allocator_i8(gmock_os, t_1.live())
        };
    }

    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, gmock_os: *mut ostream) {
        {
            rt::temp!(t_1, string);
            Self::FormatDescription(t_1.p(), this, false);
            op_shl_i8_char_traits_i8_allocator_i8(gmock_os, t_1.live())
        };
    }

    #[inline]
    pub unsafe fn FormatDescription(ret: *mut string, this: *const Self, negation: bool) {
        let mut gmock_description = rt::room!(string);
        string::ctor(&raw mut gmock_description);
        let _gmock_description = rt::guard(&raw mut gmock_description);
        {
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_4, string);
            rt::temp!(t_1, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                t_1.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                if negation { c"isn't".as_ptr() } else { c"is".as_ptr() },
                                rt::zeroed!(allocator_i8),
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
            string::__Cr_op_assign_string_ref_7549b(&raw mut gmock_description, t_1.live())
        };
        if !string::empty(&raw const gmock_description) {
            string::__Cr_ctor_string_ref_c350e(ret, &raw mut gmock_description);
            return;
        }
        {
            let mut t_7 = rt::room!([*const i8; 1]);
            rt::temp!(t_5, vector_const_i8_ptr);
            let mut t_8 = rt::room!(tuple_f64);
            rt::temp!(t_6, vector_string);
            FormatMatcherDescription(
                ret,
                negation,
                c"BitEq".as_ptr(),
                {
                    vector_const_i8_ptr::ctor_initializer_list_const_i8_ptr(
                        t_5.p(),
                        initializer_list_const_i8_ptr {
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
                        t_8 = tuple_f64::new__And_0((*this).x);
                        &raw const t_8
                    });
                    t_6.live()
                },
            );
        }
    }

    pub unsafe fn MatchAndExplain(
        this: *const Self,
        arg: *const f64,
        result_listener: *mut MatchResultListener,
    ) -> bool {
        rt::memcmp(arg as *const rt::c_void, &raw const (*this).x as *const rt::c_void, size_of::<f64>()) == 0
    }

    #[inline]
    pub unsafe fn new(gmock_p0: f64) -> Self {
        let mut this = Self { base: MatcherInterface_f64_ref::new(), x: gmock_p0 };
        this.base.base.vptr = &raw const BitEqMatcherP_f64_gmock_Impl_f64_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MatcherInterface_f64_ref::dtor(this as *mut MatcherInterface_f64_ref); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitEqMatcherP_f32 {
    pub base: MatcherBaseImpl_BitEqMatcherP_f32,
}

impl BitEqMatcherP_f32 {
    #[inline]
    pub unsafe fn new(p1: f32) -> Self { Self { base: MatcherBaseImpl_BitEqMatcherP_f32::new_enable_if_1(p1) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitEqMatcherP_f32_gmock_Impl_f32 {
    pub base: MatcherInterface_f32_ref,
    pub x: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitEqMatcherP_f32_gmock_Impl_f32_vtable {
    pub destroy: unsafe fn(*mut BitEqMatcherP_f32_gmock_Impl_f32),
    pub delete: unsafe fn(*mut BitEqMatcherP_f32_gmock_Impl_f32),
    pub DescribeTo: unsafe fn(*const BitEqMatcherP_f32_gmock_Impl_f32, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const BitEqMatcherP_f32_gmock_Impl_f32, *mut ostream),
    pub MatchAndExplain:
        unsafe fn(*const BitEqMatcherP_f32_gmock_Impl_f32, *const f32, *mut MatchResultListener) -> bool,
}

pub static BitEqMatcherP_f32_gmock_Impl_f32_VTABLE: rt::Const<(rt::VTable<BitEqMatcherP_f32_gmock_Impl_f32_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BitEqMatcherP_f32_gmock_Impl_f32_vtable {
            destroy: BitEqMatcherP_f32_gmock_Impl_f32::dtor,
            delete: |p0| unsafe {
                BitEqMatcherP_f32_gmock_Impl_f32::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: BitEqMatcherP_f32_gmock_Impl_f32::DescribeTo,
            DescribeNegationTo: BitEqMatcherP_f32_gmock_Impl_f32::DescribeNegationTo,
            MatchAndExplain: BitEqMatcherP_f32_gmock_Impl_f32::MatchAndExplain,
        },
    },));

impl BitEqMatcherP_f32_gmock_Impl_f32 {
    #[inline]
    pub unsafe fn DescribeNegationTo(this: *const Self, gmock_os: *mut ostream) {
        {
            rt::temp!(t_1, string);
            Self::FormatDescription(t_1.p(), this, true);
            op_shl_i8_char_traits_i8_allocator_i8(gmock_os, t_1.live())
        };
    }

    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, gmock_os: *mut ostream) {
        {
            rt::temp!(t_1, string);
            Self::FormatDescription(t_1.p(), this, false);
            op_shl_i8_char_traits_i8_allocator_i8(gmock_os, t_1.live())
        };
    }

    #[inline]
    pub unsafe fn FormatDescription(ret: *mut string, this: *const Self, negation: bool) {
        let mut gmock_description = rt::room!(string);
        string::ctor(&raw mut gmock_description);
        let _gmock_description = rt::guard(&raw mut gmock_description);
        {
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_4, string);
            rt::temp!(t_1, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                t_1.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                if negation { c"isn't".as_ptr() } else { c"is".as_ptr() },
                                rt::zeroed!(allocator_i8),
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
            string::__Cr_op_assign_string_ref_7549b(&raw mut gmock_description, t_1.live())
        };
        if !string::empty(&raw const gmock_description) {
            string::__Cr_ctor_string_ref_c350e(ret, &raw mut gmock_description);
            return;
        }
        {
            let mut t_7 = rt::room!([*const i8; 1]);
            rt::temp!(t_5, vector_const_i8_ptr);
            let mut t_8 = rt::room!(tuple_f32);
            rt::temp!(t_6, vector_string);
            FormatMatcherDescription(
                ret,
                negation,
                c"BitEq".as_ptr(),
                {
                    vector_const_i8_ptr::ctor_initializer_list_const_i8_ptr(
                        t_5.p(),
                        initializer_list_const_i8_ptr {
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
                        t_8 = tuple_f32::new__And_0((*this).x);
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
        let mut this = Self { base: MatcherInterface_f32_ref::new(), x: gmock_p0 };
        this.base.base.vptr = &raw const BitEqMatcherP_f32_gmock_Impl_f32_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MatcherInterface_f32_ref::dtor(this as *mut MatcherInterface_f32_ref); }
}

#[inline]
pub unsafe fn IsInt32_i32(gmock_p0: i32) -> IsInt32MatcherP_i32 { IsInt32MatcherP_i32::new(gmock_p0) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsInt32MatcherP_i32 {
    pub base: MatcherBaseImpl_IsInt32MatcherP_i32,
}

impl IsInt32MatcherP_i32 {
    #[inline]
    pub unsafe fn new(p1: i32) -> Self { Self { base: MatcherBaseImpl_IsInt32MatcherP_i32::new_enable_if_1(p1) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsInt32MatcherP_i32_gmock_Impl_Local_Value_ref {
    pub base: MatcherInterface_Local_Value_ref,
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
        *const Local_Value,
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
        {
            rt::temp!(t_1, string);
            Self::FormatDescription(t_1.p(), this, true);
            op_shl_i8_char_traits_i8_allocator_i8(gmock_os, t_1.live())
        };
    }

    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, gmock_os: *mut ostream) {
        {
            rt::temp!(t_1, string);
            Self::FormatDescription(t_1.p(), this, false);
            op_shl_i8_char_traits_i8_allocator_i8(gmock_os, t_1.live())
        };
    }

    #[inline]
    pub unsafe fn FormatDescription(ret: *mut string, this: *const Self, negation: bool) {
        let mut gmock_description = rt::room!(string);
        string::ctor(&raw mut gmock_description);
        let _gmock_description = rt::guard(&raw mut gmock_description);
        {
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_4, string);
            rt::temp!(t_1, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                t_1.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                if negation { c"isn't".as_ptr() } else { c"is".as_ptr() },
                                rt::zeroed!(allocator_i8),
                            );
                            t_3.live()
                        },
                        c" Int32 ".as_ptr(),
                    );
                    t_2.live()
                },
                {
                    PrintToString_i32(t_4.p(), &raw const (*this).expected);
                    t_4.live()
                },
            );
            string::__Cr_op_assign_string_ref_7549b(&raw mut gmock_description, t_1.live())
        };
        if !string::empty(&raw const gmock_description) {
            string::__Cr_ctor_string_ref_c350e(ret, &raw mut gmock_description);
            return;
        }
        {
            let mut t_7 = rt::room!([*const i8; 1]);
            rt::temp!(t_5, vector_const_i8_ptr);
            let mut t_8 = rt::room!(tuple_i32);
            rt::temp!(t_6, vector_string);
            FormatMatcherDescription(
                ret,
                negation,
                c"IsInt32".as_ptr(),
                {
                    vector_const_i8_ptr::ctor_initializer_list_const_i8_ptr(
                        t_5.p(),
                        initializer_list_const_i8_ptr {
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
                        t_8 = tuple_i32::new__And_0((*this).expected);
                        &raw const t_8
                    });
                    t_6.live()
                },
            );
        }
    }

    pub unsafe fn MatchAndExplain(
        this: *const Self,
        arg: *const Local_Value,
        result_listener: *mut MatchResultListener,
    ) -> bool {
        Value::IsInt32(Local_Value::op_arrow(arg))
            && Maybe_i32::FromJust(&mut Value::Int32Value(
                Local_Value::op_arrow(arg),
                Isolate::GetCurrentContext(Isolate::GetCurrent()),
            )) == (*this).expected
    }

    #[inline]
    pub unsafe fn new(gmock_p0: i32) -> Self {
        let mut this = Self { base: MatcherInterface_Local_Value_ref::new(), expected: gmock_p0 };
        this.base.base.vptr =
            &raw const IsInt32MatcherP_i32_gmock_Impl_Local_Value_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        MatcherInterface_Local_Value_ref::dtor(this as *mut MatcherInterface_Local_Value_ref);
    }
}

#[inline]
pub unsafe fn IsString_const_i8_ptr(gmock_p0: *const i8) -> IsStringMatcherP_const_i8_ptr {
    IsStringMatcherP_const_i8_ptr::new(gmock_p0)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsStringMatcherP_const_i8_ptr {
    pub base: MatcherBaseImpl_IsStringMatcherP_const_i8_ptr,
}

impl IsStringMatcherP_const_i8_ptr {
    #[inline]
    pub unsafe fn new(p1: *const i8) -> Self {
        Self { base: MatcherBaseImpl_IsStringMatcherP_const_i8_ptr::new_enable_if_1(p1) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsStringMatcherP_const_i8_ptr_gmock_Impl_Local_Value_ref {
    pub base: MatcherInterface_Local_Value_ref,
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
        *const Local_Value,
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
        {
            rt::temp!(t_1, string);
            Self::FormatDescription(t_1.p(), this, true);
            op_shl_i8_char_traits_i8_allocator_i8(gmock_os, t_1.live())
        };
    }

    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, gmock_os: *mut ostream) {
        {
            rt::temp!(t_1, string);
            Self::FormatDescription(t_1.p(), this, false);
            op_shl_i8_char_traits_i8_allocator_i8(gmock_os, t_1.live())
        };
    }

    #[inline]
    pub unsafe fn FormatDescription(ret: *mut string, this: *const Self, negation: bool) {
        let mut gmock_description = rt::room!(string);
        string::ctor(&raw mut gmock_description);
        let _gmock_description = rt::guard(&raw mut gmock_description);
        {
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_4, string);
            rt::temp!(t_1, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                t_1.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                if negation { c"isn't".as_ptr() } else { c"is".as_ptr() },
                                rt::zeroed!(allocator_i8),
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
            string::__Cr_op_assign_string_ref_7549b(&raw mut gmock_description, t_1.live())
        };
        if !string::empty(&raw const gmock_description) {
            string::__Cr_ctor_string_ref_c350e(ret, &raw mut gmock_description);
            return;
        }
        {
            let mut t_7 = rt::room!([*const i8; 1]);
            rt::temp!(t_5, vector_const_i8_ptr);
            let mut t_8 = rt::room!(tuple_const_i8_ptr);
            rt::temp!(t_6, vector_string);
            FormatMatcherDescription(
                ret,
                negation,
                c"IsString".as_ptr(),
                {
                    vector_const_i8_ptr::ctor_initializer_list_const_i8_ptr(
                        t_5.p(),
                        initializer_list_const_i8_ptr {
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
                        t_8 = tuple_const_i8_ptr::new__And_0((*this).expected);
                        &raw const t_8
                    });
                    t_6.live()
                },
            );
        }
    }

    pub unsafe fn MatchAndExplain(
        this: *const Self,
        arg: *const Local_Value,
        result_listener: *mut MatchResultListener,
    ) -> bool {
        if !Value::IsString(Local_Value::op_arrow(arg)) {
            return false;
        }
        let mut utf8 = rt::room!(String__Utf8Value);
        String__Utf8Value::ctor(&raw mut utf8, Isolate::GetCurrent(), *arg);
        let _utf8 = rt::guard(&raw mut utf8);
        strcmp((*this).expected, String__Utf8Value::op_deref(&raw mut utf8)) == 0
    }

    #[inline]
    pub unsafe fn new(gmock_p0: *const i8) -> Self {
        let mut this = Self { base: MatcherInterface_Local_Value_ref::new(), expected: gmock_p0 };
        this.base.base.vptr =
            &raw const IsStringMatcherP_const_i8_ptr_gmock_Impl_Local_Value_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        MatcherInterface_Local_Value_ref::dtor(this as *mut MatcherInterface_Local_Value_ref);
    }
}

#[inline]
pub unsafe fn IsUndefined() -> IsUndefinedMatcher { IsUndefinedMatcher { _empty: 0 } }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsUndefinedMatcher {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsUndefinedMatcher_gmock_Impl_Local_Value_ref {
    pub base: MatcherInterface_Local_Value_ref,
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
        *const Local_Value,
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
        {
            rt::temp!(t_1, string);
            Self::FormatDescription(t_1.p(), this, true);
            op_shl_i8_char_traits_i8_allocator_i8(gmock_os, t_1.live())
        };
    }

    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, gmock_os: *mut ostream) {
        {
            rt::temp!(t_1, string);
            Self::FormatDescription(t_1.p(), this, false);
            op_shl_i8_char_traits_i8_allocator_i8(gmock_os, t_1.live())
        };
    }

    #[inline]
    pub unsafe fn FormatDescription(ret: *mut string, this: *const Self, negation: bool) {
        let mut gmock_description = rt::room!(string);
        {
            rt::temp!(t_1, string);
            string::ctor_0(
                t_1.p(),
                if negation { c"isn't".as_ptr() } else { c"is".as_ptr() },
                rt::zeroed!(allocator_i8),
            );
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                &raw mut gmock_description,
                t_1.live(),
                c" Undefined".as_ptr(),
            );
        }
        let _gmock_description = rt::guard(&raw mut gmock_description);
        if !string::empty(&raw const gmock_description) {
            string::__Cr_ctor_string_ref_c350e(ret, &raw mut gmock_description);
            return;
        }
        FormatMatcherDescription(
            ret,
            negation,
            c"IsUndefined".as_ptr(),
            &rt::scoped(vector_const_i8_ptr::new()).0,
            &rt::scoped(vector_string::__Cr_new_5aa64()).0,
        );
    }

    pub unsafe fn MatchAndExplain(
        this: *const Self,
        arg: *const Local_Value,
        result_listener: *mut MatchResultListener,
    ) -> bool {
        Value::IsUndefined(Local_Value::op_arrow(arg))
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatcherInterface_Local_Value_ref::new() };
        this.base.base.vptr =
            &raw const IsUndefinedMatcher_gmock_Impl_Local_Value_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        MatcherInterface_Local_Value_ref::dtor(this as *mut MatcherInterface_Local_Value_ref);
    }
}

// CaptureEq(capture) captures the value passed in during matching as long as it
// is unset, and once set, compares the value for equality with the argument.
#[inline]
pub unsafe fn CaptureEq_Node_ptr(ret: *mut Matcher_Node_ptr, capture: *mut Capture_Node_ptr) {
    MakeMatcher_Node_ptr(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<CaptureEqMatcher_Node_ptr>()) as *mut CaptureEqMatcher_Node_ptr,
            CaptureEqMatcher_Node_ptr::new(capture),
        ) as *const MatcherInterface_Node_ptr,
    );
}

#[inline]
pub unsafe fn IsNaN() -> IsNaNMatcher { IsNaNMatcher { _empty: 0 } }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsNaNMatcher {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsNaNMatcher_gmock_Impl_f64_ref {
    pub base: MatcherInterface_f64_ref,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsNaNMatcher_gmock_Impl_f64_ref_vtable {
    pub destroy: unsafe fn(*mut IsNaNMatcher_gmock_Impl_f64_ref),
    pub delete: unsafe fn(*mut IsNaNMatcher_gmock_Impl_f64_ref),
    pub DescribeTo: unsafe fn(*const IsNaNMatcher_gmock_Impl_f64_ref, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const IsNaNMatcher_gmock_Impl_f64_ref, *mut ostream),
    pub MatchAndExplain:
        unsafe fn(*const IsNaNMatcher_gmock_Impl_f64_ref, *const f64, *mut MatchResultListener) -> bool,
}

pub static IsNaNMatcher_gmock_Impl_f64_ref_VTABLE: rt::Const<(rt::VTable<IsNaNMatcher_gmock_Impl_f64_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsNaNMatcher_gmock_Impl_f64_ref_vtable {
            destroy: IsNaNMatcher_gmock_Impl_f64_ref::dtor,
            delete: |p0| unsafe {
                IsNaNMatcher_gmock_Impl_f64_ref::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: IsNaNMatcher_gmock_Impl_f64_ref::DescribeTo,
            DescribeNegationTo: IsNaNMatcher_gmock_Impl_f64_ref::DescribeNegationTo,
            MatchAndExplain: IsNaNMatcher_gmock_Impl_f64_ref::MatchAndExplain,
        },
    },));

impl IsNaNMatcher_gmock_Impl_f64_ref {
    #[inline]
    pub unsafe fn DescribeNegationTo(this: *const Self, gmock_os: *mut ostream) {
        {
            rt::temp!(t_1, string);
            Self::FormatDescription(t_1.p(), this, true);
            op_shl_i8_char_traits_i8_allocator_i8(gmock_os, t_1.live())
        };
    }

    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, gmock_os: *mut ostream) {
        {
            rt::temp!(t_1, string);
            Self::FormatDescription(t_1.p(), this, false);
            op_shl_i8_char_traits_i8_allocator_i8(gmock_os, t_1.live())
        };
    }

    #[inline]
    pub unsafe fn FormatDescription(ret: *mut string, this: *const Self, negation: bool) {
        let mut gmock_description = rt::room!(string);
        {
            rt::temp!(t_1, string);
            string::ctor_0(
                t_1.p(),
                if negation { c"isn't".as_ptr() } else { c"is".as_ptr() },
                rt::zeroed!(allocator_i8),
            );
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                &raw mut gmock_description,
                t_1.live(),
                c" not a number".as_ptr(),
            );
        }
        let _gmock_description = rt::guard(&raw mut gmock_description);
        if !string::empty(&raw const gmock_description) {
            string::__Cr_ctor_string_ref_c350e(ret, &raw mut gmock_description);
            return;
        }
        FormatMatcherDescription(
            ret,
            negation,
            c"IsNaN".as_ptr(),
            &rt::scoped(vector_const_i8_ptr::new()).0,
            &rt::scoped(vector_string::__Cr_new_5aa64()).0,
        );
    }

    pub unsafe fn MatchAndExplain(
        this: *const Self,
        arg: *const f64,
        result_listener: *mut MatchResultListener,
    ) -> bool {
        isnan_f64(*arg)
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatcherInterface_f64_ref::new() };
        this.base.base.vptr = &raw const IsNaNMatcher_gmock_Impl_f64_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MatcherInterface_f64_ref::dtor(this as *mut MatcherInterface_f64_ref); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsNaNMatcher_gmock_Impl_f64 {
    pub base: MatcherInterface_f64_ref,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsNaNMatcher_gmock_Impl_f64_vtable {
    pub destroy: unsafe fn(*mut IsNaNMatcher_gmock_Impl_f64),
    pub delete: unsafe fn(*mut IsNaNMatcher_gmock_Impl_f64),
    pub DescribeTo: unsafe fn(*const IsNaNMatcher_gmock_Impl_f64, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const IsNaNMatcher_gmock_Impl_f64, *mut ostream),
    pub MatchAndExplain: unsafe fn(*const IsNaNMatcher_gmock_Impl_f64, *const f64, *mut MatchResultListener) -> bool,
}

pub static IsNaNMatcher_gmock_Impl_f64_VTABLE: rt::Const<(rt::VTable<IsNaNMatcher_gmock_Impl_f64_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsNaNMatcher_gmock_Impl_f64_vtable {
            destroy: IsNaNMatcher_gmock_Impl_f64::dtor,
            delete: |p0| unsafe {
                IsNaNMatcher_gmock_Impl_f64::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: IsNaNMatcher_gmock_Impl_f64::DescribeTo,
            DescribeNegationTo: IsNaNMatcher_gmock_Impl_f64::DescribeNegationTo,
            MatchAndExplain: IsNaNMatcher_gmock_Impl_f64::MatchAndExplain,
        },
    },));

impl IsNaNMatcher_gmock_Impl_f64 {
    #[inline]
    pub unsafe fn DescribeNegationTo(this: *const Self, gmock_os: *mut ostream) {
        {
            rt::temp!(t_1, string);
            Self::FormatDescription(t_1.p(), this, true);
            op_shl_i8_char_traits_i8_allocator_i8(gmock_os, t_1.live())
        };
    }

    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, gmock_os: *mut ostream) {
        {
            rt::temp!(t_1, string);
            Self::FormatDescription(t_1.p(), this, false);
            op_shl_i8_char_traits_i8_allocator_i8(gmock_os, t_1.live())
        };
    }

    #[inline]
    pub unsafe fn FormatDescription(ret: *mut string, this: *const Self, negation: bool) {
        let mut gmock_description = rt::room!(string);
        {
            rt::temp!(t_1, string);
            string::ctor_0(
                t_1.p(),
                if negation { c"isn't".as_ptr() } else { c"is".as_ptr() },
                rt::zeroed!(allocator_i8),
            );
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                &raw mut gmock_description,
                t_1.live(),
                c" not a number".as_ptr(),
            );
        }
        let _gmock_description = rt::guard(&raw mut gmock_description);
        if !string::empty(&raw const gmock_description) {
            string::__Cr_ctor_string_ref_c350e(ret, &raw mut gmock_description);
            return;
        }
        FormatMatcherDescription(
            ret,
            negation,
            c"IsNaN".as_ptr(),
            &rt::scoped(vector_const_i8_ptr::new()).0,
            &rt::scoped(vector_string::__Cr_new_5aa64()).0,
        );
    }

    pub unsafe fn MatchAndExplain(
        this: *const Self,
        arg: *const f64,
        result_listener: *mut MatchResultListener,
    ) -> bool {
        isnan_f64(*arg)
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatcherInterface_f64_ref::new() };
        this.base.base.vptr = &raw const IsNaNMatcher_gmock_Impl_f64_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MatcherInterface_f64_ref::dtor(this as *mut MatcherInterface_f64_ref); }
}
