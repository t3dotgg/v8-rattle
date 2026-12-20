// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/intl-unittest.cc

use crate::include::v8_internal::kIcuCollatorTag;
use crate::include::v8_maybe::{Maybe, Maybe_string_view, v8_Just_T_148_b0ff5};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_1227_91227, make_unique_T_712, unique_ptr_185d, unique_ptr_2bc7, unique_ptr_640c, unique_ptr_665d,
    unique_ptr_75ba, unique_ptr_7d95,
};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::optional_string_view;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{__Cr___tree_node_c55ed, __Cr_op_ne_T_T_76893, __tree_const_iterator_string_3d7e};
use crate::lib::__vector::vector::{vector_Handle_String_, vector_NumberFormatSpan};
use crate::lib::ctype::isprint;
use crate::lib::initializer_list::initializer_list;
use crate::lib::set::set_string;
use crate::lib::span::span_const_string_view;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::icu::source::i18n::unicode::coll::Collator;
use crate::src::base::logging::{CmpEQImpl_bool_bool, V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::common::globals::{ShouldThrow, allocation_type, kThrowOnError, store_origin};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::internal_Cast_T_SourceLocation_520_d1ea1;
use crate::src::objects::contexts::Context;
use crate::src::objects::intl_objects::{Intl, NumberFormatSpan, intl_compare_strings_options};
use crate::src::objects::js_break_iterator::JSV8BreakIterator;
use crate::src::objects::js_collator::JSCollator;
use crate::src::objects::js_date_time_format::JSDateTimeFormat;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_list_format::JSListFormat;
use crate::src::objects::js_number_format::{FlattenRegionsToParts, IntlMathematicalValue, JSNumberFormat};
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_plural_rules::JSPluralRules;
use crate::src::objects::js_relative_time_format::JSRelativeTimeFormat;
use crate::src::objects::js_segmenter::JSSegmenter;
use crate::src::objects::lookup::LookupIterator;
use crate::src::objects::managed::{Managed, Managed_Ptr};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::option_utils::{GetBoolOption, GetStringOption, GetStringOption_string_view};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::objects::union::JSAny;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::test_::shared::copies::src::base::logging::CmpEQImpl_string_view_ref_const_i8_ptr;
use crate::test_::unittests::copies::lib::array::to_array_const_string_view_1;
use crate::test_::unittests::copies::src::base::logging::{CmpEQImpl_e517, CmpEQImpl_string_ref_const_i8_ptr};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithContext;
use crate::test_::unittests::test_utils::{WithContextMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_TestWithContext, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

/// This operator overloading enables CHECK_EQ to be used with
/// std::vector<NumberFormatSpan>
pub unsafe fn op_eq(lhs: *const NumberFormatSpan, rhs: *const NumberFormatSpan) -> bool {
    rt::memcmp(lhs as *const rt::c_void, rhs as *const rt::c_void, size_of::<NumberFormatSpan>()) == 0
}

pub unsafe fn test_flatten_regions_to_parts(
    regions: *const vector_NumberFormatSpan,
    expected_parts: *const vector_NumberFormatSpan,
) {
    rt::local!(mutable_regions, vector_NumberFormatSpan);
    vector_NumberFormatSpan::__Cr_ctor_T_b7b0f(mutable_regions, regions);
    let _mutable_regions = rt::guard(mutable_regions);
    rt::local!(parts, vector_NumberFormatSpan);
    FlattenRegionsToParts(parts, mutable_regions);
    let _parts = rt::guard(parts);
    let _cmp = CmpEQImpl_e517(expected_parts, parts);
    rt::check!(_cmp, V8_Fatal, c"expected_parts == parts");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntlTest_FlattenRegionsToParts_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntlTest_FlattenRegionsToParts_Test_vtable {
    pub destroy: unsafe fn(*mut IntlTest_FlattenRegionsToParts_Test),
    pub delete: unsafe fn(*mut IntlTest_FlattenRegionsToParts_Test),
    pub SetUp: unsafe fn(*mut IntlTest_FlattenRegionsToParts_Test),
    pub TearDown: unsafe fn(*mut IntlTest_FlattenRegionsToParts_Test),
    pub TestBody: unsafe fn(*mut IntlTest_FlattenRegionsToParts_Test),
    pub Setup: unsafe fn(*mut IntlTest_FlattenRegionsToParts_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IntlTest_FlattenRegionsToParts_Test_VTABLE: rt::Const<(
    rt::VTable<IntlTest_FlattenRegionsToParts_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IntlTest_FlattenRegionsToParts_Test_vtable {
        destroy: IntlTest_FlattenRegionsToParts_Test::dtor,
        delete: |p0| unsafe {
            IntlTest_FlattenRegionsToParts_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IntlTest_FlattenRegionsToParts_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IntlTest_FlattenRegionsToParts_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const IntlTest_FlattenRegionsToParts_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut t_3 = rt::room!([NumberFormatSpan; 4]);
            rt::temp!(t_1, vector_NumberFormatSpan);
            let mut t_4 = rt::room!([NumberFormatSpan; 5]);
            rt::temp!(t_2, vector_NumberFormatSpan);
            vector_NumberFormatSpan::__Cr_ctor_T_494ed(
                t_1.p(),
                initializer_list::<NumberFormatSpan> {
                    __begin_: {
                        t_3 = [
                            NumberFormatSpan::new(-1, 0, 10),
                            NumberFormatSpan::new(1, 2, 8),
                            NumberFormatSpan::new(2, 2, 4),
                            NumberFormatSpan::new(3, 6, 8),
                        ];
                        &raw const t_3
                    } as *const NumberFormatSpan,
                    __size_: 4,
                },
            );
            test_flatten_regions_to_parts(t_1.live(), {
                vector_NumberFormatSpan::__Cr_ctor_T_494ed(
                    t_2.p(),
                    initializer_list::<NumberFormatSpan> {
                        __begin_: {
                            t_4 = [
                                NumberFormatSpan::new(-1, 0, 2),
                                NumberFormatSpan::new(2, 2, 4),
                                NumberFormatSpan::new(1, 4, 6),
                                NumberFormatSpan::new(3, 6, 8),
                                NumberFormatSpan::new(-1, 8, 10),
                            ];
                            &raw const t_4
                        } as *const NumberFormatSpan,
                        __size_: 5,
                    },
                );
                t_2.live()
            });
        }
        {
            let mut t_7 = rt::room!([NumberFormatSpan; 1]);
            rt::temp!(t_5, vector_NumberFormatSpan);
            let mut t_8 = rt::room!([NumberFormatSpan; 1]);
            rt::temp!(t_6, vector_NumberFormatSpan);
            vector_NumberFormatSpan::__Cr_ctor_T_494ed(
                t_5.p(),
                initializer_list::<NumberFormatSpan> {
                    __begin_: {
                        t_7 = [NumberFormatSpan::new(0, 0, 1)];
                        &raw const t_7
                    } as *const NumberFormatSpan,
                    __size_: 1,
                },
            );
            test_flatten_regions_to_parts(t_5.live(), {
                vector_NumberFormatSpan::__Cr_ctor_T_494ed(
                    t_6.p(),
                    initializer_list::<NumberFormatSpan> {
                        __begin_: {
                            t_8 = [NumberFormatSpan::new(0, 0, 1)];
                            &raw const t_8
                        } as *const NumberFormatSpan,
                        __size_: 1,
                    },
                );
                t_6.live()
            });
        }
        {
            let mut t_11 = rt::room!([NumberFormatSpan; 2]);
            rt::temp!(t_9, vector_NumberFormatSpan);
            let mut t_12 = rt::room!([NumberFormatSpan; 1]);
            rt::temp!(t_10, vector_NumberFormatSpan);
            vector_NumberFormatSpan::__Cr_ctor_T_494ed(
                t_9.p(),
                initializer_list::<NumberFormatSpan> {
                    __begin_: {
                        t_11 = [NumberFormatSpan::new(-1, 0, 1), NumberFormatSpan::new(0, 0, 1)];
                        &raw const t_11
                    } as *const NumberFormatSpan,
                    __size_: 2,
                },
            );
            test_flatten_regions_to_parts(t_9.live(), {
                vector_NumberFormatSpan::__Cr_ctor_T_494ed(
                    t_10.p(),
                    initializer_list::<NumberFormatSpan> {
                        __begin_: {
                            t_12 = [NumberFormatSpan::new(0, 0, 1)];
                            &raw const t_12
                        } as *const NumberFormatSpan,
                        __size_: 1,
                    },
                );
                t_10.live()
            });
        }
        {
            let mut t_15 = rt::room!([NumberFormatSpan; 2]);
            rt::temp!(t_13, vector_NumberFormatSpan);
            let mut t_16 = rt::room!([NumberFormatSpan; 1]);
            rt::temp!(t_14, vector_NumberFormatSpan);
            vector_NumberFormatSpan::__Cr_ctor_T_494ed(
                t_13.p(),
                initializer_list::<NumberFormatSpan> {
                    __begin_: {
                        t_15 = [NumberFormatSpan::new(0, 0, 1), NumberFormatSpan::new(-1, 0, 1)];
                        &raw const t_15
                    } as *const NumberFormatSpan,
                    __size_: 2,
                },
            );
            test_flatten_regions_to_parts(t_13.live(), {
                vector_NumberFormatSpan::__Cr_ctor_T_494ed(
                    t_14.p(),
                    initializer_list::<NumberFormatSpan> {
                        __begin_: {
                            t_16 = [NumberFormatSpan::new(0, 0, 1)];
                            &raw const t_16
                        } as *const NumberFormatSpan,
                        __size_: 1,
                    },
                );
                t_14.live()
            });
        }
        {
            let mut t_19 = rt::room!([NumberFormatSpan; 11]);
            rt::temp!(t_17, vector_NumberFormatSpan);
            let mut t_20 = rt::room!([NumberFormatSpan; 10]);
            rt::temp!(t_18, vector_NumberFormatSpan);
            vector_NumberFormatSpan::__Cr_ctor_T_494ed(
                t_17.p(),
                initializer_list::<NumberFormatSpan> {
                    __begin_: {
                        t_19 = [
                            NumberFormatSpan::new(-1, 0, 10),
                            NumberFormatSpan::new(1, 0, 1),
                            NumberFormatSpan::new(2, 0, 2),
                            NumberFormatSpan::new(3, 0, 3),
                            NumberFormatSpan::new(4, 0, 4),
                            NumberFormatSpan::new(5, 0, 5),
                            NumberFormatSpan::new(15, 5, 10),
                            NumberFormatSpan::new(16, 6, 10),
                            NumberFormatSpan::new(17, 7, 10),
                            NumberFormatSpan::new(18, 8, 10),
                            NumberFormatSpan::new(19, 9, 10),
                        ];
                        &raw const t_19
                    } as *const NumberFormatSpan,
                    __size_: 11,
                },
            );
            test_flatten_regions_to_parts(t_17.live(), {
                vector_NumberFormatSpan::__Cr_ctor_T_494ed(
                    t_18.p(),
                    initializer_list::<NumberFormatSpan> {
                        __begin_: {
                            t_20 = [
                                NumberFormatSpan::new(1, 0, 1),
                                NumberFormatSpan::new(2, 1, 2),
                                NumberFormatSpan::new(3, 2, 3),
                                NumberFormatSpan::new(4, 3, 4),
                                NumberFormatSpan::new(5, 4, 5),
                                NumberFormatSpan::new(15, 5, 6),
                                NumberFormatSpan::new(16, 6, 7),
                                NumberFormatSpan::new(17, 7, 8),
                                NumberFormatSpan::new(18, 8, 9),
                                NumberFormatSpan::new(19, 9, 10),
                            ];
                            &raw const t_20
                        } as *const NumberFormatSpan,
                        __size_: 10,
                    },
                );
                t_18.live()
            });
        }
        //              :          4
        //              :      22 33    3
        //              :      11111   22
        // input regions:     0000000  111
        //              :     ------------
        // output parts:      0221340--231
        {
            let mut t_23 = rt::room!([NumberFormatSpan; 9]);
            rt::temp!(t_21, vector_NumberFormatSpan);
            let mut t_24 = rt::room!([NumberFormatSpan; 10]);
            rt::temp!(t_22, vector_NumberFormatSpan);
            vector_NumberFormatSpan::__Cr_ctor_T_494ed(
                t_21.p(),
                initializer_list::<NumberFormatSpan> {
                    __begin_: {
                        t_23 = [
                            NumberFormatSpan::new(-1, 0, 12),
                            NumberFormatSpan::new(0, 0, 7),
                            NumberFormatSpan::new(1, 9, 12),
                            NumberFormatSpan::new(1, 1, 6),
                            NumberFormatSpan::new(2, 9, 11),
                            NumberFormatSpan::new(2, 1, 3),
                            NumberFormatSpan::new(3, 10, 11),
                            NumberFormatSpan::new(3, 4, 6),
                            NumberFormatSpan::new(4, 5, 6),
                        ];
                        &raw const t_23
                    } as *const NumberFormatSpan,
                    __size_: 9,
                },
            );
            test_flatten_regions_to_parts(t_21.live(), {
                vector_NumberFormatSpan::__Cr_ctor_T_494ed(
                    t_22.p(),
                    initializer_list::<NumberFormatSpan> {
                        __begin_: {
                            t_24 = [
                                NumberFormatSpan::new(0, 0, 1),
                                NumberFormatSpan::new(2, 1, 3),
                                NumberFormatSpan::new(1, 3, 4),
                                NumberFormatSpan::new(3, 4, 5),
                                NumberFormatSpan::new(4, 5, 6),
                                NumberFormatSpan::new(0, 6, 7),
                                NumberFormatSpan::new(-1, 7, 9),
                                NumberFormatSpan::new(2, 9, 10),
                                NumberFormatSpan::new(3, 10, 11),
                                NumberFormatSpan::new(1, 11, 12),
                            ];
                            &raw const t_24
                        } as *const NumberFormatSpan,
                        __size_: 10,
                    },
                );
                t_22.live()
            });
        }
    }
}

pub static IntlTest_FlattenRegionsToParts_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IntlTest_FlattenRegionsToParts_Test_test_info_() {
    *IntlTest_FlattenRegionsToParts_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2bc7);
        string::ctor_0(t_1.p(), c"IntlTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FlattenRegionsToParts".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/intl-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    48,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/intl-unittest.cc".as_ptr(),
                48,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/intl-unittest.cc".as_ptr(),
                48,
            ),
            unique_ptr_2bc7::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<IntlTest_FlattenRegionsToParts_Test>>(TestFactoryImpl::<
                        IntlTest_FlattenRegionsToParts_Test,
                    >::internal_new_7d63d(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IntlTest_FlattenRegionsToParts_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntlTest_GetStringOption_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntlTest_GetStringOption_Test_vtable {
    pub destroy: unsafe fn(*mut IntlTest_GetStringOption_Test),
    pub delete: unsafe fn(*mut IntlTest_GetStringOption_Test),
    pub SetUp: unsafe fn(*mut IntlTest_GetStringOption_Test),
    pub TearDown: unsafe fn(*mut IntlTest_GetStringOption_Test),
    pub TestBody: unsafe fn(*mut IntlTest_GetStringOption_Test),
    pub Setup: unsafe fn(*mut IntlTest_GetStringOption_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IntlTest_GetStringOption_Test_VTABLE: rt::Const<(rt::VTable<IntlTest_GetStringOption_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IntlTest_GetStringOption_Test_vtable {
            destroy: IntlTest_GetStringOption_Test::dtor,
            delete: |p0| unsafe {
                IntlTest_GetStringOption_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: IntlTest_GetStringOption_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl IntlTest_GetStringOption_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const IntlTest_GetStringOption_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let options = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObjectWithNullProto(
            Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
        ));
        let key = DirectHandle::<String_>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                )) as *mut FactoryBase<Factory>,
                c"foo".as_ptr(),
                allocation_type::kYoung,
            ),
        );
        // No value found
        let mut result = DirectHandle::<String_>::new();
        let found = GetStringOption(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options),
            key,
            c"service".as_ptr(),
            &raw mut result,
        );
        rt::check!(!Maybe::<bool>::v8_FromJust_const_fc48b(&raw const found), V8_Fatal, c"!found.FromJust()");
        rt::check!(result.is_null(), V8_Fatal, c"result.is_null()");
        rt::local!(it, LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
            it,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<JSAny>::new_T_669::<JSObject>(options),
            DirectHandle::<Name>::new_T_669::<String_>(key),
            LookupIterator::DEFAULT,
        );
        rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut Object::SetProperty(it, DirectHandle::<Object>::new_T_669::<Smi>(DirectHandle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(42), WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>))), store_origin::kMaybeKeyed, v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError))), V8_Fatal, c"Object::SetProperty( &it, DirectHandle<Smi>(Smi::FromInt(42), i_isolate()), StoreOrigin::kMaybeKeyed, Just(ShouldThrow::kThrowOnError)) .FromJust()");
        {
            // Value found
            let mut result = DirectHandle::<String_>::new();
            let found = GetStringOption(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options),
                key,
                c"service".as_ptr(),
                &raw mut result,
            );
            rt::check!(Maybe::<bool>::v8_FromJust_const_fc48b(&raw const found), V8_Fatal, c"found.FromJust()");
            rt::local!(s, string);
            String_::ToStdString(s, result.op_arrow().internal_op_arrow_const_e867b().op_arrow());
            let _s = rt::guard(s);
            let _cmp = CmpEQImpl_string_ref_const_i8_ptr(s, c"42".as_ptr());
            rt::check!(_cmp, V8_Fatal, c"s == \"42\"");
        }
        // No expected value in values array
        let mut values = to_array_const_string_view_1(&[basic_string_view::<i8, char_traits_i8> {
            __data_: c"bar".as_ptr(),
            __size_: 3,
            _of: std::marker::PhantomData,
        }]);
        let found = GetStringOption_string_view(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options),
            key,
            c"service".as_ptr(),
            span_const_string_view::__Cr_new_T_456_96da9::<1>(&raw mut values),
            span_const_string_view::__Cr_new_T_456_96da9::<1>(&raw mut values),
            optional_string_view::__Cr_new_nullopt_t_7c9c5(nullopt),
        );
        rt::check!(
            Isolate::has_exception(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
            )),
            V8_Fatal,
            c"i_isolate()->has_exception()"
        );
        rt::check!(Maybe_string_view::v8_IsNothing_const_6c7a1(&raw const found), V8_Fatal, c"found.IsNothing()");
        Isolate::clear_exception(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        // Expected value in values array
        let mut values = to_array_const_string_view_1(&[basic_string_view::<i8, char_traits_i8> {
            __data_: c"42".as_ptr(),
            __size_: 2,
            _of: std::marker::PhantomData,
        }]);
        let found = GetStringOption_string_view(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options),
            key,
            c"service".as_ptr(),
            span_const_string_view::__Cr_new_T_456_96da9::<1>(&raw mut values),
            span_const_string_view::__Cr_new_T_456_96da9::<1>(&raw mut values),
            optional_string_view::__Cr_new_nullopt_t_7c9c5(nullopt),
        );
        rt::check!(Maybe_string_view::v8_IsJust_const_781cf(&raw const found), V8_Fatal, c"found.IsJust()");
        let _cmp = CmpEQImpl_string_view_ref_const_i8_ptr(
            Maybe_string_view::v8_FromJust_const_4ae7b(&raw const found),
            c"42".as_ptr(),
        );
        rt::check!(_cmp, V8_Fatal, c"found.FromJust() == \"42\"");
    }
}

pub static IntlTest_GetStringOption_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IntlTest_GetStringOption_Test_test_info_() {
    *IntlTest_GetStringOption_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_185d);
        string::ctor_0(t_1.p(), c"IntlTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GetStringOption".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/intl-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    145,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/intl-unittest.cc".as_ptr(),
                145,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/intl-unittest.cc".as_ptr(),
                145,
            ),
            unique_ptr_185d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<IntlTest_GetStringOption_Test>>(TestFactoryImpl::<
                    IntlTest_GetStringOption_Test,
                >::internal_new_6ec43(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IntlTest_GetStringOption_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntlTest_GetBoolOption_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntlTest_GetBoolOption_Test_vtable {
    pub destroy: unsafe fn(*mut IntlTest_GetBoolOption_Test),
    pub delete: unsafe fn(*mut IntlTest_GetBoolOption_Test),
    pub SetUp: unsafe fn(*mut IntlTest_GetBoolOption_Test),
    pub TearDown: unsafe fn(*mut IntlTest_GetBoolOption_Test),
    pub TestBody: unsafe fn(*mut IntlTest_GetBoolOption_Test),
    pub Setup: unsafe fn(*mut IntlTest_GetBoolOption_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IntlTest_GetBoolOption_Test_VTABLE: rt::Const<(rt::VTable<IntlTest_GetBoolOption_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IntlTest_GetBoolOption_Test_vtable {
            destroy: IntlTest_GetBoolOption_Test::dtor,
            delete: |p0| unsafe {
                IntlTest_GetBoolOption_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: IntlTest_GetBoolOption_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl IntlTest_GetBoolOption_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) = &raw const IntlTest_GetBoolOption_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let options = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObjectWithNullProto(
            Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
        ));
        let key = DirectHandle::<String_>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                )) as *mut FactoryBase<Factory>,
                c"foo".as_ptr(),
                allocation_type::kYoung,
            ),
        );
        let mut result = false;
        let found = GetBoolOption(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options),
            key,
            c"service".as_ptr(),
            &raw mut result,
        );
        rt::check!(!Maybe::<bool>::v8_FromJust_const_fc48b(&raw const found), V8_Fatal, c"!found.FromJust()");
        rt::check!(!result, V8_Fatal, c"!result");
        {
            rt::local!(it, LookupIterator);
            LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
                it,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                DirectHandle::<JSAny>::new_T_669::<JSObject>(options),
                DirectHandle::<Name>::new_T_669::<String_>(key),
                LookupIterator::DEFAULT,
            );
            let false_value = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        ),
                    )
                    .false_value()
                    .base
                    .base
                    .base,
                ),
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            Object::SetProperty_Isolate_ptr(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                DirectHandle::<JSAny>::new_T_669::<JSObject>(options),
                DirectHandle::<Name>::new_T_669::<String_>(key),
                false_value,
                store_origin::kMaybeKeyed,
                v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError),
            )
            .Assert();
            let mut result = false;
            let found = GetBoolOption(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options),
                key,
                c"service".as_ptr(),
                &raw mut result,
            );
            rt::check!(Maybe::<bool>::v8_FromJust_const_fc48b(&raw const found), V8_Fatal, c"found.FromJust()");
            rt::check!(!result, V8_Fatal, c"!result");
        }
        {
            rt::local!(it, LookupIterator);
            LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
                it,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                DirectHandle::<JSAny>::new_T_669::<JSObject>(options),
                DirectHandle::<Name>::new_T_669::<String_>(key),
                LookupIterator::DEFAULT,
            );
            let true_value = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        ),
                    )
                    .true_value()
                    .base
                    .base
                    .base,
                ),
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            Object::SetProperty_Isolate_ptr(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                DirectHandle::<JSAny>::new_T_669::<JSObject>(options),
                DirectHandle::<Name>::new_T_669::<String_>(key),
                true_value,
                store_origin::kMaybeKeyed,
                v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError),
            )
            .Assert();
            let mut result = false;
            let found = GetBoolOption(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options),
                key,
                c"service".as_ptr(),
                &raw mut result,
            );
            rt::check!(Maybe::<bool>::v8_FromJust_const_fc48b(&raw const found), V8_Fatal, c"found.FromJust()");
            rt::check!(result, V8_Fatal, c"result");
        }
    }
}

pub static IntlTest_GetBoolOption_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IntlTest_GetBoolOption_Test_test_info_() {
    *IntlTest_GetBoolOption_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_1227_91227);
        string::ctor_0(t_1.p(), c"IntlTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GetBoolOption".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/intl-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    199,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/intl-unittest.cc".as_ptr(),
                199,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/intl-unittest.cc".as_ptr(),
                199,
            ),
            __Cr_unique_ptr_1227_91227::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<IntlTest_GetBoolOption_Test>>(TestFactoryImpl::<
                    IntlTest_GetBoolOption_Test,
                >::internal_new_05dd2(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IntlTest_GetBoolOption_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntlTest_GetAvailableLocales_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntlTest_GetAvailableLocales_Test_vtable {
    pub destroy: unsafe fn(*mut IntlTest_GetAvailableLocales_Test),
    pub delete: unsafe fn(*mut IntlTest_GetAvailableLocales_Test),
    pub SetUp: unsafe fn(*mut IntlTest_GetAvailableLocales_Test),
    pub TearDown: unsafe fn(*mut IntlTest_GetAvailableLocales_Test),
    pub TestBody: unsafe fn(*mut IntlTest_GetAvailableLocales_Test),
    pub Setup: unsafe fn(*mut IntlTest_GetAvailableLocales_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IntlTest_GetAvailableLocales_Test_VTABLE: rt::Const<
    (rt::VTable<IntlTest_GetAvailableLocales_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IntlTest_GetAvailableLocales_Test_vtable {
        destroy: IntlTest_GetAvailableLocales_Test::dtor,
        delete: |p0| unsafe {
            IntlTest_GetAvailableLocales_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IntlTest_GetAvailableLocales_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IntlTest_GetAvailableLocales_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const IntlTest_GetAvailableLocales_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(locales, set_string);
        set_string::ctor(locales);
        let _locales = rt::guard(locales);
        set_string::__Cr_op_assign_set_string_ref_636cc(locales, JSV8BreakIterator::GetAvailableLocales());
        rt::check!(
            !{
                rt::temp!(t_1, string);
                string::ctor_0(t_1.p(), c"en-US".as_ptr(), rt::zeroed!(allocator<i8>));
                set_string::count_string_ref(locales, t_1.live()) == 0
            },
            V8_Fatal,
            c"locales.count(\"en-US\")"
        );
        rt::check!(
            !{
                rt::temp!(t_2, string);
                string::ctor_0(t_2.p(), c"abcdefg".as_ptr(), rt::zeroed!(allocator<i8>));
                set_string::count_string_ref(locales, t_2.live()) != 0
            },
            V8_Fatal,
            c"!locales.count(\"abcdefg\")"
        );
        set_string::__Cr_op_assign_set_string_ref_636cc(locales, JSCollator::GetAvailableLocales());
        rt::check!(
            !{
                rt::temp!(t_3, string);
                string::ctor_0(t_3.p(), c"en-US".as_ptr(), rt::zeroed!(allocator<i8>));
                set_string::count_string_ref(locales, t_3.live()) == 0
            },
            V8_Fatal,
            c"locales.count(\"en-US\")"
        );
        set_string::__Cr_op_assign_set_string_ref_636cc(locales, JSDateTimeFormat::GetAvailableLocales());
        rt::check!(
            !{
                rt::temp!(t_4, string);
                string::ctor_0(t_4.p(), c"en-US".as_ptr(), rt::zeroed!(allocator<i8>));
                set_string::count_string_ref(locales, t_4.live()) == 0
            },
            V8_Fatal,
            c"locales.count(\"en-US\")"
        );
        set_string::__Cr_op_assign_set_string_ref_636cc(locales, JSListFormat::GetAvailableLocales());
        rt::check!(
            !{
                rt::temp!(t_5, string);
                string::ctor_0(t_5.p(), c"en-US".as_ptr(), rt::zeroed!(allocator<i8>));
                set_string::count_string_ref(locales, t_5.live()) == 0
            },
            V8_Fatal,
            c"locales.count(\"en-US\")"
        );
        set_string::__Cr_op_assign_set_string_ref_636cc(locales, JSNumberFormat::GetAvailableLocales());
        rt::check!(
            !{
                rt::temp!(t_6, string);
                string::ctor_0(t_6.p(), c"en-US".as_ptr(), rt::zeroed!(allocator<i8>));
                set_string::count_string_ref(locales, t_6.live()) == 0
            },
            V8_Fatal,
            c"locales.count(\"en-US\")"
        );
        set_string::__Cr_op_assign_set_string_ref_636cc(locales, JSPluralRules::GetAvailableLocales());
        rt::check!(
            !{
                rt::temp!(t_7, string);
                string::ctor_0(t_7.p(), c"en".as_ptr(), rt::zeroed!(allocator<i8>));
                set_string::count_string_ref(locales, t_7.live()) == 0
            },
            V8_Fatal,
            c"locales.count(\"en\")"
        );
        set_string::__Cr_op_assign_set_string_ref_636cc(locales, JSRelativeTimeFormat::GetAvailableLocales());
        rt::check!(
            !{
                rt::temp!(t_8, string);
                string::ctor_0(t_8.p(), c"en-US".as_ptr(), rt::zeroed!(allocator<i8>));
                set_string::count_string_ref(locales, t_8.live()) == 0
            },
            V8_Fatal,
            c"locales.count(\"en-US\")"
        );
        set_string::__Cr_op_assign_set_string_ref_636cc(locales, JSSegmenter::GetAvailableLocales());
        rt::check!(
            !{
                rt::temp!(t_9, string);
                string::ctor_0(t_9.p(), c"en-US".as_ptr(), rt::zeroed!(allocator<i8>));
                set_string::count_string_ref(locales, t_9.live()) == 0
            },
            V8_Fatal,
            c"locales.count(\"en-US\")"
        );
        rt::check!(
            !{
                rt::temp!(t_10, string);
                string::ctor_0(t_10.p(), c"abcdefg".as_ptr(), rt::zeroed!(allocator<i8>));
                set_string::count_string_ref(locales, t_10.live()) != 0
            },
            V8_Fatal,
            c"!locales.count(\"abcdefg\")"
        );
    }
}

pub static IntlTest_GetAvailableLocales_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IntlTest_GetAvailableLocales_Test_test_info_() {
    *IntlTest_GetAvailableLocales_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_665d);
        string::ctor_0(t_1.p(), c"IntlTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GetAvailableLocales".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/intl-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    244,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/intl-unittest.cc".as_ptr(),
                244,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/intl-unittest.cc".as_ptr(),
                244,
            ),
            unique_ptr_665d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<IntlTest_GetAvailableLocales_Test>>(TestFactoryImpl::<
                    IntlTest_GetAvailableLocales_Test,
                >::internal_new_4dd3a(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IntlTest_GetAvailableLocales_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

/// Tests that the LocaleCompare fast path and generic path return the same
/// comparison results for all ASCII strings.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntlTest_StringLocaleCompareFastPath_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntlTest_StringLocaleCompareFastPath_Test_vtable {
    pub destroy: unsafe fn(*mut IntlTest_StringLocaleCompareFastPath_Test),
    pub delete: unsafe fn(*mut IntlTest_StringLocaleCompareFastPath_Test),
    pub SetUp: unsafe fn(*mut IntlTest_StringLocaleCompareFastPath_Test),
    pub TearDown: unsafe fn(*mut IntlTest_StringLocaleCompareFastPath_Test),
    pub TestBody: unsafe fn(*mut IntlTest_StringLocaleCompareFastPath_Test),
    pub Setup: unsafe fn(*mut IntlTest_StringLocaleCompareFastPath_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IntlTest_StringLocaleCompareFastPath_Test_VTABLE: rt::Const<(
    rt::VTable<IntlTest_StringLocaleCompareFastPath_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IntlTest_StringLocaleCompareFastPath_Test_vtable {
        destroy: IntlTest_StringLocaleCompareFastPath_Test::dtor,
        delete: |p0| unsafe {
            IntlTest_StringLocaleCompareFastPath_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IntlTest_StringLocaleCompareFastPath_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IntlTest_StringLocaleCompareFastPath_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const IntlTest_StringLocaleCompareFastPath_Test_VTABLE.0.0.slots as *const rt::Table;
        // Tests that the LocaleCompare fast path and generic path return the same
        // comparison results for all ASCII strings.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // We compare all single-char strings of printable ASCII characters.
        let mut ascii_strings = vector_Handle_String_::new();
        let _ascii_strings = rt::guard(&raw mut ascii_strings);
        let mut c: i32 = 0;
        while c <= 0x7F {
            'next: {
                if isprint(c) == 0 {
                    break 'next;
                }
                vector_Handle_String_::__Cr_push_back_T_780bf(
                    &raw mut ascii_strings,
                    FactoryBase::<Factory>::internal_LookupSingleCharacterStringFromCode_u16_1a98a(
                        Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        )) as *mut FactoryBase<Factory>,
                        c as u16,
                    ),
                );
            }
            c = c.wrapping_add(1);
        }
        let collator_constructor = DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSFunction, JSFunction>(
                Context::intl_collator_function(
                    Context::native_context(
                        Isolate::context(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        ))
                        .op_arrow(),
                    )
                    .op_arrow() as *const Context,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let constructor_map = DirectHandle::<Map>::internal_new_T_674_f08ef(
            JSFunction::GetDerivedMap(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                collator_constructor,
                DirectHandle::<JSReceiver>::new_T_669::<JSFunction>(collator_constructor),
            )
            .ToHandleChecked(),
        );
        let options = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ))
                .undefined_value()
                .base
                .base
                .base,
            ),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        // For all fast locales, exhaustively compare within the printable ASCII
        // range.
        let locales = JSCollator::GetAvailableLocales();
        let mut begin_1 = set_string::__Cr_begin_const_c3da7::<__Cr___tree_node_c55ed<string, string>>(locales);
        let end_1 = set_string::__Cr_end_const_3a711::<__Cr___tree_node_c55ed<string, string>>(locales);
        while __Cr_op_ne_T_T_76893::<string, __Cr___tree_node_c55ed<string, string>>(begin_1, end_1) {
            'next: {
                let locale = __tree_const_iterator_string_3d7e::__Cr_op_deref_const_5e1ef(&raw const begin_1);
                let locale_string = DirectHandle::<String_>::internal_new_T_674_f08ef(
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        )) as *mut FactoryBase<Factory>,
                        string::__Cr_c_str_const_e0295(locale),
                        allocation_type::kYoung,
                    ),
                );
                if Intl::CompareStringsOptionsFor_LocalIsolate(
                    Isolate::AsLocalIsolate(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    )),
                    DirectHandle::<Object>::new_T_669::<String_>(locale_string),
                    options,
                ) != intl_compare_strings_options::kTryFastPath
                {
                    break 'next;
                }
                let collator = DirectHandle::<JSCollator>::internal_new_T_674_f08ef(
                    JSCollator::New(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        ),
                        constructor_map,
                        DirectHandle::<Object>::new_T_669::<String_>(locale_string),
                        options,
                        *IntlTest_StringLocaleCompareFastPath_Test_TestBody_kMethodName.p(),
                    )
                    .ToHandleChecked(),
                );
                let mut i: usize = 0;
                while i < vector_Handle_String_::size(&raw const ascii_strings) {
                    let lhs = DirectHandle::<String_>::internal_new_T_674_f08ef(*vector_Handle_String_::op_index(
                        &raw mut ascii_strings,
                        i,
                    ));
                    let mut j = i.wrapping_add(1);
                    while j < vector_Handle_String_::size(&raw const ascii_strings) {
                        let rhs = DirectHandle::<String_>::internal_new_T_674_f08ef(*vector_Handle_String_::op_index(
                            &raw mut ascii_strings,
                            j,
                        ));
                        let _cmp = base_CmpEQImpl_T_T_424_52daf(
                            Intl::CompareStrings(
                                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                                ),
                                Managed_Ptr::<Collator>::op_deref(
                                    &mut rt::scoped(Managed::<Collator>::ptr::<{ kIcuCollatorTag }>(
                                        JSCollator::icu_collator(
                                            collator.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                        )
                                        .op_arrow(),
                                    ))
                                    .0,
                                ),
                                lhs,
                                rhs,
                                intl_compare_strings_options::kNone,
                            ),
                            Intl::CompareStrings(
                                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                                ),
                                Managed_Ptr::<Collator>::op_deref(
                                    &mut rt::scoped(Managed::<Collator>::ptr::<{ kIcuCollatorTag }>(
                                        JSCollator::icu_collator(
                                            collator.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                        )
                                        .op_arrow(),
                                    ))
                                    .0,
                                ),
                                lhs,
                                rhs,
                                intl_compare_strings_options::kTryFastPath,
                            ),
                        );
                        rt::check!(_cmp, V8_Fatal, c"Intl::CompareStrings(i_isolate(), *collator->icu_collator()->ptr(), lhs, rhs, Intl::CompareStringsOptions::kNone) == Intl::CompareStrings(i_isolate(), *collator->icu_collator()->ptr(), lhs, rhs, Intl::CompareStringsOptions::kTryFastPath)");
                        j = j.wrapping_add(1);
                    }
                    i = i.wrapping_add(1);
                }
            }
            __tree_const_iterator_string_3d7e::op_inc(&raw mut begin_1);
        }
    }
}

pub static IntlTest_StringLocaleCompareFastPath_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IntlTest_StringLocaleCompareFastPath_Test_test_info_() {
    *IntlTest_StringLocaleCompareFastPath_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_7d95);
            string::ctor_0(t_1.p(), c"IntlTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"StringLocaleCompareFastPath".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/objects/intl-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        276,
                    );
                    t_2.live()
                },
                GetTypeId_TestWithContext(),
                SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/objects/intl-unittest.cc".as_ptr(),
                    276,
                ),
                SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/objects/intl-unittest.cc".as_ptr(),
                    276,
                ),
                unique_ptr_7d95::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<IntlTest_StringLocaleCompareFastPath_Test>>(
                        TestFactoryImpl::<IntlTest_StringLocaleCompareFastPath_Test>::internal_new_828f3(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl IntlTest_StringLocaleCompareFastPath_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub static IntlTest_StringLocaleCompareFastPath_Test_TestBody_kMethodName: rt::Const<*const i8> =
    rt::Const::new(c"StringLocaleCompareFastPath".as_ptr());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntlTest_IntlMathematicalValueFromString_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntlTest_IntlMathematicalValueFromString_Test_vtable {
    pub destroy: unsafe fn(*mut IntlTest_IntlMathematicalValueFromString_Test),
    pub delete: unsafe fn(*mut IntlTest_IntlMathematicalValueFromString_Test),
    pub SetUp: unsafe fn(*mut IntlTest_IntlMathematicalValueFromString_Test),
    pub TearDown: unsafe fn(*mut IntlTest_IntlMathematicalValueFromString_Test),
    pub TestBody: unsafe fn(*mut IntlTest_IntlMathematicalValueFromString_Test),
    pub Setup: unsafe fn(*mut IntlTest_IntlMathematicalValueFromString_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IntlTest_IntlMathematicalValueFromString_Test_VTABLE: rt::Const<(
    rt::VTable<IntlTest_IntlMathematicalValueFromString_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IntlTest_IntlMathematicalValueFromString_Test_vtable {
        destroy: IntlTest_IntlMathematicalValueFromString_Test::dtor,
        delete: |p0| unsafe {
            IntlTest_IntlMathematicalValueFromString_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IntlTest_IntlMathematicalValueFromString_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IntlTest_IntlMathematicalValueFromString_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const IntlTest_IntlMathematicalValueFromString_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut cases: [IntlTest_IntlMathematicalValueFromString_Test_TestBody_TestCase; 50] = [
            IntlTest_IntlMathematicalValueFromString_Test_TestBody_TestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"+1".as_ptr(),
            },
            IntlTest_IntlMathematicalValueFromString_Test_TestBody_TestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"+1234567890123456789012345678901234567890".as_ptr(),
            },
            IntlTest_IntlMathematicalValueFromString_Test_TestBody_TestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: true,
                is_mathematical_value: false,
                string: c"+1234567890123456789012345678901234567890e987654321".as_ptr(),
            },
            IntlTest_IntlMathematicalValueFromString_Test_TestBody_TestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: true,
                is_mathematical_value: false,
                string: c"    +1234567890123456789012345678901234567890e987654321  ".as_ptr(),
            },
            /* space between digit is invalid */
            IntlTest_IntlMathematicalValueFromString_Test_TestBody_TestCase {
                is_nan: true,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c"    +12   345 67  ".as_ptr(),
            },
            /* space between digit is invalid */
            IntlTest_IntlMathematicalValueFromString_Test_TestBody_TestCase {
                is_nan: true,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c"    -12   345 67  ".as_ptr(),
            },
            IntlTest_IntlMathematicalValueFromString_Test_TestBody_TestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"1234567890123456789012345678901234567890".as_ptr(),
            },
            IntlTest_IntlMathematicalValueFromString_Test_TestBody_TestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"+.1234567890123456789012345678901234567890".as_ptr(),
            },
            IntlTest_IntlMathematicalValueFromString_Test_TestBody_TestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c".1234567890123456789012345678901234567890".as_ptr(),
            },
            IntlTest_IntlMathematicalValueFromString_Test_TestBody_TestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c".1234567890123456789e123".as_ptr(),
            },
            IntlTest_IntlMathematicalValueFromString_Test_TestBody_TestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c".1234567890123456789E123".as_ptr(),
            },
            IntlTest_IntlMathematicalValueFromString_Test_TestBody_TestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c".1234567890123456789e+123".as_ptr(),
            },
            IntlTest_IntlMathematicalValueFromString_Test_TestBody_TestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c".1234567890123456789E+123".as_ptr(),
            },
            IntlTest_IntlMathematicalValueFromString_Test_TestBody_TestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c".1234567890123456789e-0123".as_ptr(),
            },
            IntlTest_IntlMathematicalValueFromString_Test_TestBody_TestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c".1234567890123456789E-0123".as_ptr(),
            },
            IntlTest_IntlMathematicalValueFromString_Test_TestBody_TestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"1234567890123456789012345678901234567.890".as_ptr(),
            },
            IntlTest_IntlMathematicalValueFromString_Test_TestBody_TestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"1234567890123456789012345678901234567890.".as_ptr(),
            },
            /* two '.' */
            IntlTest_IntlMathematicalValueFromString_Test_TestBody_TestCase {
                is_nan: true,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c"1234567.90123456789012345678901234567.890".as_ptr(),
            },
            /* two '.' */
            IntlTest_IntlMathematicalValueFromString_Test_TestBody_TestCase {
                is_nan: true,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c".1234567890123456789e12.3".as_ptr(),
            },
            IntlTest_IntlMathematicalValueFromString_Test_TestBody_TestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: true,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"-1".as_ptr(),
            },
            IntlTest_IntlMathematicalValueFromString_Test_TestBody_TestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: true,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"-1e33  ".as_ptr(),
            },
            IntlTest_IntlMathematicalValueFromString_Test_TestBody_TestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: true,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"  -0.21e33".as_ptr(),
            },
            IntlTest_IntlMathematicalValueFromString_Test_TestBody_TestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"  0.21e33".as_ptr(),
            },
            IntlTest_IntlMathematicalValueFromString_Test_TestBody_TestCase {
                is_nan: false,
                is_minus_zero: true,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c"-0".as_ptr(),
            },
            IntlTest_IntlMathematicalValueFromString_Test_TestBody_TestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"1".as_ptr(),
            },
            IntlTest_IntlMathematicalValueFromString_Test_TestBody_TestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: true,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"  -1234.567e-20  ".as_ptr(),
            },
            IntlTest_IntlMathematicalValueFromString_Test_TestBody_TestCase {
                is_nan: false,
                is_minus_zero: true,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c"  -1234.567e-9876  ".as_ptr(),
            },
            IntlTest_IntlMathematicalValueFromString_Test_TestBody_TestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: true,
                is_mathematical_value: false,
                string: c"  Infinity ".as_ptr(),
            },
            IntlTest_IntlMathematicalValueFromString_Test_TestBody_TestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: true,
                is_negative_infinity: true,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c"        -Infinity ".as_ptr(),
            },
            /* not digits */
            IntlTest_IntlMathematicalValueFromString_Test_TestBody_TestCase {
                is_nan: true,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c"yz".as_ptr(),
            },
            IntlTest_IntlMathematicalValueFromString_Test_TestBody_TestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: true,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"  -12345678901234567890122345.6778901234567890e234 ".as_ptr(),
            },
            IntlTest_IntlMathematicalValueFromString_Test_TestBody_TestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"  12345678901234567890122345.6778901234567890e-234 ".as_ptr(),
            },
            IntlTest_IntlMathematicalValueFromString_Test_TestBody_TestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"  0b01010001 ".as_ptr(),
            },
            IntlTest_IntlMathematicalValueFromString_Test_TestBody_TestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"  0B01010001 ".as_ptr(),
            },
            /* invalid binary becaues of - */
            IntlTest_IntlMathematicalValueFromString_Test_TestBody_TestCase {
                is_nan: true,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c"  -0b01010001 ".as_ptr(),
            },
            /* invalid binary becaues of - */
            IntlTest_IntlMathematicalValueFromString_Test_TestBody_TestCase {
                is_nan: true,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c"  -0B01010001 ".as_ptr(),
            },
            /* invalid binary becaues of 2 */
            IntlTest_IntlMathematicalValueFromString_Test_TestBody_TestCase {
                is_nan: true,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c"  0b01010002 ".as_ptr(),
            },
            /* invalid binary becaues of 3 */
            IntlTest_IntlMathematicalValueFromString_Test_TestBody_TestCase {
                is_nan: true,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c"  0B01010003 ".as_ptr(),
            },
            IntlTest_IntlMathematicalValueFromString_Test_TestBody_TestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"  0o01234567 ".as_ptr(),
            },
            IntlTest_IntlMathematicalValueFromString_Test_TestBody_TestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"  0O76543210 ".as_ptr(),
            },
            /* invalid oct becaues of - */
            IntlTest_IntlMathematicalValueFromString_Test_TestBody_TestCase {
                is_nan: true,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c"  -0o01234567 ".as_ptr(),
            },
            /* invalid oct becaues of - */
            IntlTest_IntlMathematicalValueFromString_Test_TestBody_TestCase {
                is_nan: true,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c"  -0O76543210 ".as_ptr(),
            },
            /* invalid oct becaues of 8 */
            IntlTest_IntlMathematicalValueFromString_Test_TestBody_TestCase {
                is_nan: true,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c"  0o012345678 ".as_ptr(),
            },
            /* invalid oct becaues of 8 */
            IntlTest_IntlMathematicalValueFromString_Test_TestBody_TestCase {
                is_nan: true,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c"  0O765432108 ".as_ptr(),
            },
            IntlTest_IntlMathematicalValueFromString_Test_TestBody_TestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"  0x123456789aBcDeF ".as_ptr(),
            },
            IntlTest_IntlMathematicalValueFromString_Test_TestBody_TestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"  0X123456789AbCdEf ".as_ptr(),
            },
            /* invalid hex because of - */
            IntlTest_IntlMathematicalValueFromString_Test_TestBody_TestCase {
                is_nan: true,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c"  -0x123456789aBcDeF ".as_ptr(),
            },
            /* invalid hex because of - */
            IntlTest_IntlMathematicalValueFromString_Test_TestBody_TestCase {
                is_nan: true,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c"  -0X123456789AbCdEf ".as_ptr(),
            },
            /* invalid hex because xyz */
            IntlTest_IntlMathematicalValueFromString_Test_TestBody_TestCase {
                is_nan: true,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c"  0x012345678xyz ".as_ptr(),
            },
            /* invalid hex because xyz */
            IntlTest_IntlMathematicalValueFromString_Test_TestBody_TestCase {
                is_nan: true,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c"  0X765432108xyz ".as_ptr(),
            },
        ];
        for cas in rt::each_in(&raw mut cases) {
            let x = Maybe::<IntlMathematicalValue>::v8_ToChecked_const_e66b7(&IntlMathematicalValue::From(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                Handle::<Object>::new_T_172::<String_>(
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        )) as *mut FactoryBase<Factory>,
                        (*cas).string,
                        allocation_type::kYoung,
                    ),
                ),
            ));
            let _cmp = CmpEQImpl_bool_bool(IntlMathematicalValue::IsNaN(&raw const x), (*cas).is_nan);
            rt::check!(_cmp, V8_Fatal, c"x.IsNaN() == cas.is_nan");
        }
    }
}

pub static IntlTest_IntlMathematicalValueFromString_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IntlTest_IntlMathematicalValueFromString_Test_test_info_() {
    *IntlTest_IntlMathematicalValueFromString_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_640c);
        string::ctor_0(t_1.p(), c"IntlTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IntlMathematicalValueFromString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/intl-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    330,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/intl-unittest.cc".as_ptr(),
                330,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/intl-unittest.cc".as_ptr(),
                330,
            ),
            unique_ptr_640c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<IntlTest_IntlMathematicalValueFromString_Test>>(
                    TestFactoryImpl::<IntlTest_IntlMathematicalValueFromString_Test>::internal_new_994fa(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IntlTest_IntlMathematicalValueFromString_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntlTest_IntlMathematicalValueFromString_Test_TestBody_TestCase {
    pub is_nan: bool,
    pub is_minus_zero: bool,
    pub is_negative: bool,
    pub is_negative_infinity: bool,
    pub is_positive_infinity: bool,
    pub is_mathematical_value: bool,
    pub string: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntlTest_IntlMathematicalValueFromBigInt_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntlTest_IntlMathematicalValueFromBigInt_Test_vtable {
    pub destroy: unsafe fn(*mut IntlTest_IntlMathematicalValueFromBigInt_Test),
    pub delete: unsafe fn(*mut IntlTest_IntlMathematicalValueFromBigInt_Test),
    pub SetUp: unsafe fn(*mut IntlTest_IntlMathematicalValueFromBigInt_Test),
    pub TearDown: unsafe fn(*mut IntlTest_IntlMathematicalValueFromBigInt_Test),
    pub TestBody: unsafe fn(*mut IntlTest_IntlMathematicalValueFromBigInt_Test),
    pub Setup: unsafe fn(*mut IntlTest_IntlMathematicalValueFromBigInt_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IntlTest_IntlMathematicalValueFromBigInt_Test_VTABLE: rt::Const<(
    rt::VTable<IntlTest_IntlMathematicalValueFromBigInt_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IntlTest_IntlMathematicalValueFromBigInt_Test_vtable {
        destroy: IntlTest_IntlMathematicalValueFromBigInt_Test::dtor,
        delete: |p0| unsafe {
            IntlTest_IntlMathematicalValueFromBigInt_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IntlTest_IntlMathematicalValueFromBigInt_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IntlTest_IntlMathematicalValueFromBigInt_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const IntlTest_IntlMathematicalValueFromBigInt_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut cases: [IntlTest_IntlMathematicalValueFromBigInt_Test_TestBody_TestCase; 5] = [
            IntlTest_IntlMathematicalValueFromBigInt_Test_TestBody_TestCase {
                is_negative: false,
                bigint_string: c"12".as_ptr(),
            },
            IntlTest_IntlMathematicalValueFromBigInt_Test_TestBody_TestCase {
                is_negative: false,
                bigint_string: c"12345678901234567890123456789012345678901234567890".as_ptr(),
            },
            IntlTest_IntlMathematicalValueFromBigInt_Test_TestBody_TestCase {
                is_negative: true,
                bigint_string: c"-12345678901234567890123456789012345678901234567890".as_ptr(),
            },
            IntlTest_IntlMathematicalValueFromBigInt_Test_TestBody_TestCase {
                is_negative: false,
                bigint_string: c"0".as_ptr(),
            },
            IntlTest_IntlMathematicalValueFromBigInt_Test_TestBody_TestCase {
                is_negative: true,
                bigint_string: c"-20".as_ptr(),
            },
        ];
        for cas in rt::each_in(&raw mut cases) {
            rt::printf(c"%s\n".as_ptr(), rt::va!((*cas).bigint_string));
            let str_ = Handle::<Object>::new_T_172::<String_>(
                FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                    Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    )) as *mut FactoryBase<Factory>,
                    (*cas).bigint_string,
                    allocation_type::kYoung,
                ),
            );
            let x = Maybe::<IntlMathematicalValue>::v8_ToChecked_const_e66b7(&IntlMathematicalValue::From(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                Handle::<Object>::new_T_172::<BigInt>(
                    BigInt::FromObject_Handle(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        ),
                        str_,
                    )
                    .ToHandleChecked(),
                ),
            ));
            let _cmp = CmpEQImpl_bool_bool(IntlMathematicalValue::IsNaN(&raw const x), false);
            rt::check!(_cmp, V8_Fatal, c"x.IsNaN() == false");
        }
    }
}

pub static IntlTest_IntlMathematicalValueFromBigInt_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IntlTest_IntlMathematicalValueFromBigInt_Test_test_info_() {
    *IntlTest_IntlMathematicalValueFromBigInt_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_75ba);
        string::ctor_0(t_1.p(), c"IntlTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IntlMathematicalValueFromBigInt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/intl-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    427,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/intl-unittest.cc".as_ptr(),
                427,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/intl-unittest.cc".as_ptr(),
                427,
            ),
            unique_ptr_75ba::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<IntlTest_IntlMathematicalValueFromBigInt_Test>>(
                    TestFactoryImpl::<IntlTest_IntlMathematicalValueFromBigInt_Test>::internal_new_8bbc0(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IntlTest_IntlMathematicalValueFromBigInt_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntlTest_IntlMathematicalValueFromBigInt_Test_TestBody_TestCase {
    pub is_negative: bool,
    pub bigint_string: *const i8,
}
