// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/intl-unittest.cc

use crate::include::v8_internal::ICU_COLLATOR_TAG;
use crate::include::v8_maybe::{Maybe, MaybeStringView, just_move};
use crate::lib::array::to_array;
use crate::lib::ctype::isprint;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrIntlTestFlattenRegionsToPartsTest, UniquePtrIntlTestGetAvailableLocalesTest,
    UniquePtrIntlTestGetBoolOptionTest, UniquePtrIntlTestGetStringOptionTest,
    UniquePtrIntlTestIntlMathematicalValueFromBigIntTest, UniquePtrIntlTestIntlMathematicalValueFromStringTest,
    UniquePtrIntlTestStringLocaleCompareFastPathTest, allocator, make_unique,
};
use crate::lib::optional::{NULLOPT, OptionalStringView};
use crate::lib::set::SetStringString;
use crate::lib::span::SpanStringViewBasicStringViewConst;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::icu::source::i18n::unicode::coll::Collator;
use crate::lib::tree::{TreeConstIteratorStringBasicString, TreeNodeI8CharTraitsString, ne_tree_const_iterator};
use crate::lib::vector::{VectorNumberFormatSpan, VectorStringHandleAllocator};
use crate::src::base::logging::{check, check_eq, check_eq_4, cmp_eq_impl_vector, v8_fatal};
use crate::src::common::globals::{AllocationType, ShouldThrow, StoreOrigin};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::Context;
use crate::src::objects::intl_objects::{CompareStringsOptions, Intl, NumberFormatSpan};
use crate::src::objects::js_break_iterator::JSV8BreakIterator;
use crate::src::objects::js_collator::JSCollator;
use crate::src::objects::js_date_time_format::JSDateTimeFormat;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_list_format::JSListFormat;
use crate::src::objects::js_number_format::{IntlMathematicalValue, JSNumberFormat, flatten_regions_to_parts};
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_plural_rules::JSPluralRules;
use crate::src::objects::js_relative_time_format::JSRelativeTimeFormat;
use crate::src::objects::js_segmenter::JSSegmenter;
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration};
use crate::src::objects::managed::{Managed, ManagedPtr};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::option_utils::{get_bool_option, get_string_option, get_string_option_string_view_string_view};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::union::UnionHeapNumberBigInt;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::test_::shared::copies::src::base::logging::cmp_eq_impl_string_view;
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_string_2;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{
    WithContextMixinVtable, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolverTestWithContext, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

/// This operator overloading enables CHECK_EQ to be used with
/// std::vector<NumberFormatSpan>
pub unsafe fn eq(lhs: *const NumberFormatSpan, rhs: *const NumberFormatSpan) -> bool {
    rt::memcmp(lhs as *const rt::c_void, rhs as *const rt::c_void, size_of::<NumberFormatSpan>()) == 0
}

pub unsafe fn test_flatten_regions_to_parts(
    regions: *const VectorNumberFormatSpan,
    expected_parts: *const VectorNumberFormatSpan,
) {
    rt::object!(mutable_regions = VectorNumberFormatSpan::construct_copy(regions));
    rt::object!(VectorNumberFormatSpan, parts = flatten_regions_to_parts(mutable_regions));
    let _cmp = cmp_eq_impl_vector::<NumberFormatSpan>(expected_parts, parts);
    rt::check!(_cmp, v8_fatal, c"expected_parts == parts");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntlTestFlattenRegionsToPartsTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl IntlTestFlattenRegionsToPartsTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut t = rt::room!([NumberFormatSpan; 4]);
            rt::temp!(t_3, VectorNumberFormatSpan);
            let mut t_4 = rt::room!([NumberFormatSpan; 5]);
            rt::temp!(t_2, VectorNumberFormatSpan);
            VectorNumberFormatSpan::construct_from_initializer_list(
                t_3.p(),
                initializer_list::<NumberFormatSpan> {
                    __begin: {
                        t = [
                            NumberFormatSpan::new(-1, 0, 10),
                            NumberFormatSpan::new(1, 2, 8),
                            NumberFormatSpan::new(2, 2, 4),
                            NumberFormatSpan::new(3, 6, 8),
                        ];
                        &raw const t
                    } as *const NumberFormatSpan,
                    __size: 4,
                },
            );
            test_flatten_regions_to_parts(t_3.live(), {
                VectorNumberFormatSpan::construct_from_initializer_list(
                    t_2.p(),
                    initializer_list::<NumberFormatSpan> {
                        __begin: {
                            t_4 = [
                                NumberFormatSpan::new(-1, 0, 2),
                                NumberFormatSpan::new(2, 2, 4),
                                NumberFormatSpan::new(1, 4, 6),
                                NumberFormatSpan::new(3, 6, 8),
                                NumberFormatSpan::new(-1, 8, 10),
                            ];
                            &raw const t_4
                        } as *const NumberFormatSpan,
                        __size: 5,
                    },
                );
                t_2.live()
            });
        }
        {
            let mut t = rt::room!([NumberFormatSpan; 1]);
            rt::temp!(t_2, VectorNumberFormatSpan);
            let mut t_3 = rt::room!([NumberFormatSpan; 1]);
            rt::temp!(t_4, VectorNumberFormatSpan);
            VectorNumberFormatSpan::construct_from_initializer_list(
                t_2.p(),
                initializer_list::<NumberFormatSpan> {
                    __begin: {
                        t = [NumberFormatSpan::new(0, 0, 1)];
                        &raw const t
                    } as *const NumberFormatSpan,
                    __size: 1,
                },
            );
            test_flatten_regions_to_parts(t_2.live(), {
                VectorNumberFormatSpan::construct_from_initializer_list(
                    t_4.p(),
                    initializer_list::<NumberFormatSpan> {
                        __begin: {
                            t_3 = [NumberFormatSpan::new(0, 0, 1)];
                            &raw const t_3
                        } as *const NumberFormatSpan,
                        __size: 1,
                    },
                );
                t_4.live()
            });
        }
        {
            let mut t = rt::room!([NumberFormatSpan; 2]);
            rt::temp!(t_2, VectorNumberFormatSpan);
            let mut t_3 = rt::room!([NumberFormatSpan; 1]);
            rt::temp!(t_4, VectorNumberFormatSpan);
            VectorNumberFormatSpan::construct_from_initializer_list(
                t_2.p(),
                initializer_list::<NumberFormatSpan> {
                    __begin: {
                        t = [NumberFormatSpan::new(-1, 0, 1), NumberFormatSpan::new(0, 0, 1)];
                        &raw const t
                    } as *const NumberFormatSpan,
                    __size: 2,
                },
            );
            test_flatten_regions_to_parts(t_2.live(), {
                VectorNumberFormatSpan::construct_from_initializer_list(
                    t_4.p(),
                    initializer_list::<NumberFormatSpan> {
                        __begin: {
                            t_3 = [NumberFormatSpan::new(0, 0, 1)];
                            &raw const t_3
                        } as *const NumberFormatSpan,
                        __size: 1,
                    },
                );
                t_4.live()
            });
        }
        {
            let mut t = rt::room!([NumberFormatSpan; 2]);
            rt::temp!(t_2, VectorNumberFormatSpan);
            let mut t_3 = rt::room!([NumberFormatSpan; 1]);
            rt::temp!(t_4, VectorNumberFormatSpan);
            VectorNumberFormatSpan::construct_from_initializer_list(
                t_2.p(),
                initializer_list::<NumberFormatSpan> {
                    __begin: {
                        t = [NumberFormatSpan::new(0, 0, 1), NumberFormatSpan::new(-1, 0, 1)];
                        &raw const t
                    } as *const NumberFormatSpan,
                    __size: 2,
                },
            );
            test_flatten_regions_to_parts(t_2.live(), {
                VectorNumberFormatSpan::construct_from_initializer_list(
                    t_4.p(),
                    initializer_list::<NumberFormatSpan> {
                        __begin: {
                            t_3 = [NumberFormatSpan::new(0, 0, 1)];
                            &raw const t_3
                        } as *const NumberFormatSpan,
                        __size: 1,
                    },
                );
                t_4.live()
            });
        }
        {
            let mut t = rt::room!([NumberFormatSpan; 11]);
            rt::temp!(t_2, VectorNumberFormatSpan);
            let mut t_3 = rt::room!([NumberFormatSpan; 10]);
            rt::temp!(t_4, VectorNumberFormatSpan);
            VectorNumberFormatSpan::construct_from_initializer_list(
                t_2.p(),
                initializer_list::<NumberFormatSpan> {
                    __begin: {
                        t = [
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
                        &raw const t
                    } as *const NumberFormatSpan,
                    __size: 11,
                },
            );
            test_flatten_regions_to_parts(t_2.live(), {
                VectorNumberFormatSpan::construct_from_initializer_list(
                    t_4.p(),
                    initializer_list::<NumberFormatSpan> {
                        __begin: {
                            t_3 = [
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
                            &raw const t_3
                        } as *const NumberFormatSpan,
                        __size: 10,
                    },
                );
                t_4.live()
            });
        }
        //              :          4
        //              :      22 33    3
        //              :      11111   22
        // input regions:     0000000  111
        //              :     ------------
        // output parts:      0221340--231
        {
            let mut t = rt::room!([NumberFormatSpan; 9]);
            rt::temp!(t_2, VectorNumberFormatSpan);
            let mut t_3 = rt::room!([NumberFormatSpan; 10]);
            rt::temp!(t_4, VectorNumberFormatSpan);
            VectorNumberFormatSpan::construct_from_initializer_list(
                t_2.p(),
                initializer_list::<NumberFormatSpan> {
                    __begin: {
                        t = [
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
                        &raw const t
                    } as *const NumberFormatSpan,
                    __size: 9,
                },
            );
            test_flatten_regions_to_parts(t_2.live(), {
                VectorNumberFormatSpan::construct_from_initializer_list(
                    t_4.p(),
                    initializer_list::<NumberFormatSpan> {
                        __begin: {
                            t_3 = [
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
                            &raw const t_3
                        } as *const NumberFormatSpan,
                        __size: 10,
                    },
                );
                t_4.live()
            });
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIntlTestFlattenRegionsToPartsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"IntlTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FlattenRegionsToParts".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/objects/intl-unittest.cc".as_ptr(),
                48,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/intl-unittest.cc".as_ptr(),
                48,
            ),
            UniquePtrIntlTestFlattenRegionsToPartsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IntlTestFlattenRegionsToPartsTest>>(TestFactoryImplVtable::<IntlTestFlattenRegionsToPartsTest>::new_intl_test_flatten_regions_to_parts_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IntlTestFlattenRegionsToPartsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const INTL_TEST_FLATTEN_REGIONS_TO_PARTS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntlTestFlattenRegionsToPartsTestVtable {
    pub destroy: unsafe fn(*mut IntlTestFlattenRegionsToPartsTest),
    pub delete: unsafe fn(*mut IntlTestFlattenRegionsToPartsTest),
    pub set_up: unsafe fn(*mut IntlTestFlattenRegionsToPartsTest),
    pub tear_down: unsafe fn(*mut IntlTestFlattenRegionsToPartsTest),
    pub test_body: unsafe fn(*mut IntlTestFlattenRegionsToPartsTest),
    pub setup: unsafe fn(*mut IntlTestFlattenRegionsToPartsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTL_TEST_FLATTEN_REGIONS_TO_PARTS_TEST_VTABLE: rt::Const<(
    rt::VTable<IntlTestFlattenRegionsToPartsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IntlTestFlattenRegionsToPartsTestVtable {
        destroy: IntlTestFlattenRegionsToPartsTest::destroy,
        delete: |p0| unsafe {
            IntlTestFlattenRegionsToPartsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IntlTestFlattenRegionsToPartsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntlTestGetStringOptionTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl IntlTestGetStringOptionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let options = DirectHandle::<JSObject>::from_handle(Factory::new_js_object_with_null_proto(
            Isolate::factory(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )),
        ));
        let key = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
            Isolate::factory(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )) as *mut FactoryBase<Factory>,
            c"foo".as_ptr(),
            AllocationType::Young,
        ));
        // No value found
        let mut result = DirectHandle::<String>::new();
        let found = get_string_option(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<JSReceiver>::from_direct_handle_js_object(options), key, c"service".as_ptr(), &raw mut result);
        check!(!Maybe::<bool>::from_just(&raw const found), c"!found.FromJust()");
        check!(result.is_null(), c"result.is_null()");
        rt::local!(it = LookupIterator::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(options), DirectHandle::<Name>::from_direct_handle(key), LookupIteratorConfiguration::DEFAULT));
        check!(Maybe::<bool>::from_just_mut(&mut Object::set_property(it, DirectHandle::<Object>::from_direct_handle_smi(DirectHandle::<Smi>::with_object_smi(Smi::from_int(42), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>))), StoreOrigin::MaybeKeyed, just_move::<ShouldThrow>(ShouldThrow::ThrowOnError))), c"Object::SetProperty( &it, DirectHandle<Smi>(Smi::FromInt(42), i_isolate()), StoreOrigin::kMaybeKeyed, Just(ShouldThrow::kThrowOnError)) .FromJust()");
        {
            // Value found
            let mut result = DirectHandle::<String>::new();
            let found = get_string_option(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<JSReceiver>::from_direct_handle_js_object(options), key, c"service".as_ptr(), &raw mut result);
            check!(Maybe::<bool>::from_just(&raw const found), c"found.FromJust()");
            rt::object!(basic_string<i8>, s = String::to_std_string(result.arrow().arrow().arrow()));
            let _cmp = cmp_eq_impl_string_2(s, c"42".as_ptr());
            rt::check!(_cmp, v8_fatal, c"s == \"42\"");
        }
        // No expected value in values array
        let mut values =
            to_array::<*const [basic_string_view<i8, CharTraitsI8>; 1], basic_string_view<i8, CharTraitsI8>>(&[
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"bar".as_ptr(),
                    __size: 3,
                    _of: std::marker::PhantomData,
                },
            ]);
        let found = get_string_option_string_view_string_view(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<JSReceiver>::from_direct_handle_js_object(options), key, c"service".as_ptr(), SpanStringViewBasicStringViewConst::from_array_2::<1>(&raw mut values), SpanStringViewBasicStringViewConst::from_array_2::<1>(&raw mut values), OptionalStringView::from_nullopt_t(NULLOPT));
        check!(
            Isolate::has_exception(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            )),
            c"i_isolate()->has_exception()"
        );
        check!(MaybeStringView::is_nothing_2(&raw const found), c"found.IsNothing()");
        Isolate::clear_exception(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        // Expected value in values array
        let mut values =
            to_array::<*const [basic_string_view<i8, CharTraitsI8>; 1], basic_string_view<i8, CharTraitsI8>>(&[
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"42".as_ptr(),
                    __size: 2,
                    _of: std::marker::PhantomData,
                },
            ]);
        let found = get_string_option_string_view_string_view(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<JSReceiver>::from_direct_handle_js_object(options), key, c"service".as_ptr(), SpanStringViewBasicStringViewConst::from_array_2::<1>(&raw mut values), SpanStringViewBasicStringViewConst::from_array_2::<1>(&raw mut values), OptionalStringView::from_nullopt_t(NULLOPT));
        check!(MaybeStringView::is_just_2(&raw const found), c"found.IsJust()");
        let _cmp = cmp_eq_impl_string_view(MaybeStringView::from_just_3(&raw const found), c"42".as_ptr());
        rt::check!(_cmp, v8_fatal, c"found.FromJust() == \"42\"");
    }
}

pub static INTL_TEST_GET_STRING_OPTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_intl_test_get_string_option_test_test_info() {
    *INTL_TEST_GET_STRING_OPTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIntlTestGetStringOptionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"IntlTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GetStringOption".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/objects/intl-unittest.cc".as_ptr(),
                145,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/intl-unittest.cc".as_ptr(),
                145,
            ),
            UniquePtrIntlTestGetStringOptionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IntlTestGetStringOptionTest>>(
                    TestFactoryImplVtable::<IntlTestGetStringOptionTest>::new_intl_test_get_string_option_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IntlTestGetStringOptionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const INTL_TEST_GET_STRING_OPTION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntlTestGetStringOptionTestVtable {
    pub destroy: unsafe fn(*mut IntlTestGetStringOptionTest),
    pub delete: unsafe fn(*mut IntlTestGetStringOptionTest),
    pub set_up: unsafe fn(*mut IntlTestGetStringOptionTest),
    pub tear_down: unsafe fn(*mut IntlTestGetStringOptionTest),
    pub test_body: unsafe fn(*mut IntlTestGetStringOptionTest),
    pub setup: unsafe fn(*mut IntlTestGetStringOptionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTL_TEST_GET_STRING_OPTION_TEST_VTABLE: rt::Const<(rt::VTable<IntlTestGetStringOptionTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IntlTestGetStringOptionTestVtable {
            destroy: IntlTestGetStringOptionTest::destroy,
            delete: |p0| unsafe {
                IntlTestGetStringOptionTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: IntlTestGetStringOptionTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntlTestGetBoolOptionTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl IntlTestGetBoolOptionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let options = DirectHandle::<JSObject>::from_handle(Factory::new_js_object_with_null_proto(
            Isolate::factory(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )),
        ));
        let key = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
            Isolate::factory(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )) as *mut FactoryBase<Factory>,
            c"foo".as_ptr(),
            AllocationType::Young,
        ));
        let mut result = false;
        let found = get_bool_option(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<JSReceiver>::from_direct_handle_js_object(options), key, c"service".as_ptr(), &raw mut result);
        check!(!Maybe::<bool>::from_just(&raw const found), c"!found.FromJust()");
        check!(!result, c"!result");
        {
            rt::local!(it = LookupIterator::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(options), DirectHandle::<Name>::from_direct_handle(key), LookupIteratorConfiguration::DEFAULT));
            let false_value = DirectHandle::<Object>::with_object_object(TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>)).false_value().base.base.base), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>));
            Object::set_property_isolate(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(options), DirectHandle::<Name>::from_direct_handle(key), false_value, StoreOrigin::MaybeKeyed, just_move::<ShouldThrow>(ShouldThrow::ThrowOnError)).assert();
            let mut result = false;
            let found = get_bool_option(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<JSReceiver>::from_direct_handle_js_object(options), key, c"service".as_ptr(), &raw mut result);
            check!(Maybe::<bool>::from_just(&raw const found), c"found.FromJust()");
            check!(!result, c"!result");
        }
        {
            rt::local!(it = LookupIterator::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(options), DirectHandle::<Name>::from_direct_handle(key), LookupIteratorConfiguration::DEFAULT));
            let true_value = DirectHandle::<Object>::with_object_object(TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>)).true_value().base.base.base), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>));
            Object::set_property_isolate(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(options), DirectHandle::<Name>::from_direct_handle(key), true_value, StoreOrigin::MaybeKeyed, just_move::<ShouldThrow>(ShouldThrow::ThrowOnError)).assert();
            let mut result = false;
            let found = get_bool_option(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<JSReceiver>::from_direct_handle_js_object(options), key, c"service".as_ptr(), &raw mut result);
            check!(Maybe::<bool>::from_just(&raw const found), c"found.FromJust()");
            check!(result, c"result");
        }
    }
}

pub static INTL_TEST_GET_BOOL_OPTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_intl_test_get_bool_option_test_test_info() {
    *INTL_TEST_GET_BOOL_OPTION_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrIntlTestGetBoolOptionTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"IntlTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"GetBoolOption".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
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
                get_type_id_test_with_context(),
                SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                    c"../../test/unittests/objects/intl-unittest.cc".as_ptr(),
                    199,
                ),
                SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                    c"../../test/unittests/objects/intl-unittest.cc".as_ptr(),
                    199,
                ),
                UniquePtrIntlTestGetBoolOptionTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<IntlTestGetBoolOptionTest>>(
                        TestFactoryImplVtable::<IntlTestGetBoolOptionTest>::new_intl_test_get_bool_option_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl IntlTestGetBoolOptionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const INTL_TEST_GET_BOOL_OPTION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntlTestGetBoolOptionTestVtable {
    pub destroy: unsafe fn(*mut IntlTestGetBoolOptionTest),
    pub delete: unsafe fn(*mut IntlTestGetBoolOptionTest),
    pub set_up: unsafe fn(*mut IntlTestGetBoolOptionTest),
    pub tear_down: unsafe fn(*mut IntlTestGetBoolOptionTest),
    pub test_body: unsafe fn(*mut IntlTestGetBoolOptionTest),
    pub setup: unsafe fn(*mut IntlTestGetBoolOptionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTL_TEST_GET_BOOL_OPTION_TEST_VTABLE: rt::Const<(rt::VTable<IntlTestGetBoolOptionTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IntlTestGetBoolOptionTestVtable {
            destroy: IntlTestGetBoolOptionTest::destroy,
            delete: |p0| unsafe {
                IntlTestGetBoolOptionTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: IntlTestGetBoolOptionTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntlTestGetAvailableLocalesTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl IntlTestGetAvailableLocalesTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(locales = SetStringString::construct());
        SetStringString::assign(locales, JSV8BreakIterator::get_available_locales());
        rt::check!(
            !{
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"en-US".as_ptr(), rt::zeroed!(allocator<i8>));
                SetStringString::count_string(locales, t.live()) == 0
            },
            v8_fatal,
            c"locales.count(\"en-US\")"
        );
        rt::check!(
            !{
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"abcdefg".as_ptr(), rt::zeroed!(allocator<i8>));
                !(SetStringString::count_string(locales, t.live()) == 0)
            },
            v8_fatal,
            c"!locales.count(\"abcdefg\")"
        );
        SetStringString::assign(locales, JSCollator::get_available_locales());
        rt::check!(
            !{
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"en-US".as_ptr(), rt::zeroed!(allocator<i8>));
                SetStringString::count_string(locales, t.live()) == 0
            },
            v8_fatal,
            c"locales.count(\"en-US\")"
        );
        SetStringString::assign(locales, JSDateTimeFormat::get_available_locales());
        rt::check!(
            !{
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"en-US".as_ptr(), rt::zeroed!(allocator<i8>));
                SetStringString::count_string(locales, t.live()) == 0
            },
            v8_fatal,
            c"locales.count(\"en-US\")"
        );
        SetStringString::assign(locales, JSListFormat::get_available_locales());
        rt::check!(
            !{
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"en-US".as_ptr(), rt::zeroed!(allocator<i8>));
                SetStringString::count_string(locales, t.live()) == 0
            },
            v8_fatal,
            c"locales.count(\"en-US\")"
        );
        SetStringString::assign(locales, JSNumberFormat::get_available_locales());
        rt::check!(
            !{
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"en-US".as_ptr(), rt::zeroed!(allocator<i8>));
                SetStringString::count_string(locales, t.live()) == 0
            },
            v8_fatal,
            c"locales.count(\"en-US\")"
        );
        SetStringString::assign(locales, JSPluralRules::get_available_locales());
        rt::check!(
            !{
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"en".as_ptr(), rt::zeroed!(allocator<i8>));
                SetStringString::count_string(locales, t.live()) == 0
            },
            v8_fatal,
            c"locales.count(\"en\")"
        );
        SetStringString::assign(locales, JSRelativeTimeFormat::get_available_locales());
        rt::check!(
            !{
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"en-US".as_ptr(), rt::zeroed!(allocator<i8>));
                SetStringString::count_string(locales, t.live()) == 0
            },
            v8_fatal,
            c"locales.count(\"en-US\")"
        );
        SetStringString::assign(locales, JSSegmenter::get_available_locales());
        rt::check!(
            !{
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"en-US".as_ptr(), rt::zeroed!(allocator<i8>));
                SetStringString::count_string(locales, t.live()) == 0
            },
            v8_fatal,
            c"locales.count(\"en-US\")"
        );
        rt::check!(
            !{
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"abcdefg".as_ptr(), rt::zeroed!(allocator<i8>));
                !(SetStringString::count_string(locales, t.live()) == 0)
            },
            v8_fatal,
            c"!locales.count(\"abcdefg\")"
        );
    }
}

pub static INTL_TEST_GET_AVAILABLE_LOCALES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_intl_test_get_available_locales_test_test_info() {
    *INTL_TEST_GET_AVAILABLE_LOCALES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIntlTestGetAvailableLocalesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"IntlTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GetAvailableLocales".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/objects/intl-unittest.cc".as_ptr(),
                244,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/intl-unittest.cc".as_ptr(),
                244,
            ),
            UniquePtrIntlTestGetAvailableLocalesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IntlTestGetAvailableLocalesTest>>(
                    TestFactoryImplVtable::<IntlTestGetAvailableLocalesTest>::new_intl_test_get_available_locales_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IntlTestGetAvailableLocalesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const INTL_TEST_GET_AVAILABLE_LOCALES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntlTestGetAvailableLocalesTestVtable {
    pub destroy: unsafe fn(*mut IntlTestGetAvailableLocalesTest),
    pub delete: unsafe fn(*mut IntlTestGetAvailableLocalesTest),
    pub set_up: unsafe fn(*mut IntlTestGetAvailableLocalesTest),
    pub tear_down: unsafe fn(*mut IntlTestGetAvailableLocalesTest),
    pub test_body: unsafe fn(*mut IntlTestGetAvailableLocalesTest),
    pub setup: unsafe fn(*mut IntlTestGetAvailableLocalesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTL_TEST_GET_AVAILABLE_LOCALES_TEST_VTABLE: rt::Const<
    (rt::VTable<IntlTestGetAvailableLocalesTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IntlTestGetAvailableLocalesTestVtable {
        destroy: IntlTestGetAvailableLocalesTest::destroy,
        delete: |p0| unsafe {
            IntlTestGetAvailableLocalesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IntlTestGetAvailableLocalesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Tests that the LocaleCompare fast path and generic path return the same
/// comparison results for all ASCII strings.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntlTestStringLocaleCompareFastPathTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl IntlTestStringLocaleCompareFastPathTest {
    pub unsafe fn test_body(this: *mut Self) {
        // We compare all single-char strings of printable ASCII characters.
        rt::scoped!(VectorStringHandleAllocator, ascii_strings = VectorStringHandleAllocator::new());
        let mut c: i32 = 0;
        while c <= 0x7F {
            'next: {
                if isprint(c) == 0 {
                    break 'next;
                }
                VectorStringHandleAllocator::push_back_move_move(
                    &raw mut ascii_strings,
                    FactoryBase::<Factory>::lookup_single_character_string_from_code(
                        Isolate::factory(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >::i_isolate(
                            this as *const WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        )) as *mut FactoryBase<Factory>,
                        c as u16,
                    ),
                );
            }
            c += 1;
        }
        let collator_constructor = DirectHandle::<JSFunction>::with_object(cast::<Tagged<JSFunction>, Tagged<JSFunction>, JSFunction, JSFunction>(Context::intl_collator_function(Context::native_context(Isolate::context(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>)).arrow()).arrow() as *const Context)), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>));
        let constructor_map = DirectHandle::<Map>::from_handle(JSFunction::get_derived_map(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), collator_constructor, DirectHandle::<JSReceiver>::from_direct_handle_js_function(collator_constructor)).to_handle_checked());
        let options = DirectHandle::<Object>::with_object_object(TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>)).undefined_value().base.base.base), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>));
        // For all fast locales, exhaustively compare within the printable ASCII
        // range.
        let locales = JSCollator::get_available_locales();
        let mut begin = SetStringString::begin_const(locales);
        let end = SetStringString::end_const(locales);
        while ne_tree_const_iterator::<basic_string<i8>, TreeNodeI8CharTraitsString>(begin, end) {
            'next: {
                let locale = TreeConstIteratorStringBasicString::deref::<basic_string<i8>>(&raw const begin);
                let locale_string =
                    DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
                        Isolate::factory(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >::i_isolate(
                            this as *const WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        )) as *mut FactoryBase<Factory>,
                        <basic_string<i8>>::c_str(locale),
                        AllocationType::Young,
                    ));
                if !matches!(
                    Intl::compare_strings_options_for::<LocalIsolate>(
                        Isolate::as_local_isolate(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >::i_isolate(
                            this as *const WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >
                        )),
                        DirectHandle::<Object>::from_direct_handle(locale_string),
                        options
                    ),
                    CompareStringsOptions::TryFastPath
                ) {
                    break 'next;
                }
                let collator =
                    DirectHandle::<JSCollator>::from_handle(
                        JSCollator::make(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            ),
                            constructor_map,
                            DirectHandle::<Object>::from_direct_handle(locale_string),
                            options,
                            *METHOD_NAME.p(),
                        )
                        .to_handle_checked(),
                    );
                let mut i: usize = 0;
                while i < VectorStringHandleAllocator::size(&raw const ascii_strings) {
                    let lhs = DirectHandle::<String>::from_handle(*VectorStringHandleAllocator::index(
                        &raw mut ascii_strings,
                        i,
                    ));
                    let mut j = i + 1;
                    while j < VectorStringHandleAllocator::size(&raw const ascii_strings) {
                        let rhs = DirectHandle::<String>::from_handle(*VectorStringHandleAllocator::index(
                            &raw mut ascii_strings,
                            j,
                        ));
                        check_eq!(Intl::compare_strings(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), ManagedPtr::<Collator>::deref(&mut rt::scoped(Managed::<Collator>::ptr::<{ ICU_COLLATOR_TAG }>(JSCollator::icu_collator(collator.arrow().arrow().arrow()).arrow())).0), lhs, rhs, CompareStringsOptions::None), Intl::compare_strings(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), ManagedPtr::<Collator>::deref(&mut rt::scoped(Managed::<Collator>::ptr::<{ ICU_COLLATOR_TAG }>(JSCollator::icu_collator(collator.arrow().arrow().arrow()).arrow())).0), lhs, rhs, CompareStringsOptions::TryFastPath), c"Intl::CompareStrings(i_isolate(), *collator->icu_collator()->ptr(), lhs, rhs, Intl::CompareStringsOptions::kNone) == Intl::CompareStrings(i_isolate(), *collator->icu_collator()->ptr(), lhs, rhs, Intl::CompareStringsOptions::kTryFastPath)");
                        j += 1;
                    }
                    i += 1;
                }
            }
            TreeConstIteratorStringBasicString::inc(&raw mut begin);
        }
    }
}

pub static INTL_TEST_STRING_LOCALE_COMPARE_FAST_PATH_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_intl_test_string_locale_compare_fast_path_test_test_info() {
    *INTL_TEST_STRING_LOCALE_COMPARE_FAST_PATH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIntlTestStringLocaleCompareFastPathTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"IntlTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StringLocaleCompareFastPath".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/objects/intl-unittest.cc".as_ptr(),
                276,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/intl-unittest.cc".as_ptr(),
                276,
            ),
            UniquePtrIntlTestStringLocaleCompareFastPathTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IntlTestStringLocaleCompareFastPathTest>>(TestFactoryImplVtable::<IntlTestStringLocaleCompareFastPathTest>::new_intl_test_string_locale_compare_fast_path_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static METHOD_NAME: rt::Const<*const i8> = rt::Const::new(c"StringLocaleCompareFastPath".as_ptr());

impl IntlTestStringLocaleCompareFastPathTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const INTL_TEST_STRING_LOCALE_COMPARE_FAST_PATH_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Tests that the LocaleCompare fast path and generic path return the same
        // comparison results for all ASCII strings.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntlTestStringLocaleCompareFastPathTestVtable {
    pub destroy: unsafe fn(*mut IntlTestStringLocaleCompareFastPathTest),
    pub delete: unsafe fn(*mut IntlTestStringLocaleCompareFastPathTest),
    pub set_up: unsafe fn(*mut IntlTestStringLocaleCompareFastPathTest),
    pub tear_down: unsafe fn(*mut IntlTestStringLocaleCompareFastPathTest),
    pub test_body: unsafe fn(*mut IntlTestStringLocaleCompareFastPathTest),
    pub setup: unsafe fn(*mut IntlTestStringLocaleCompareFastPathTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTL_TEST_STRING_LOCALE_COMPARE_FAST_PATH_TEST_VTABLE: rt::Const<(
    rt::VTable<IntlTestStringLocaleCompareFastPathTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IntlTestStringLocaleCompareFastPathTestVtable {
        destroy: IntlTestStringLocaleCompareFastPathTest::destroy,
        delete: |p0| unsafe {
            IntlTestStringLocaleCompareFastPathTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IntlTestStringLocaleCompareFastPathTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntlTestIntlMathematicalValueFromStringTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl IntlTestIntlMathematicalValueFromStringTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut cases: [IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase; 50] = [
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"+1".as_ptr(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"+1234567890123456789012345678901234567890".as_ptr(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: true,
                is_mathematical_value: false,
                string: c"+1234567890123456789012345678901234567890e987654321".as_ptr(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: true,
                is_mathematical_value: false,
                string: c"    +1234567890123456789012345678901234567890e987654321  ".as_ptr(),
            },
            /* space between digit is invalid */
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: true,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c"    +12   345 67  ".as_ptr(),
            },
            /* space between digit is invalid */
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: true,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c"    -12   345 67  ".as_ptr(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"1234567890123456789012345678901234567890".as_ptr(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"+.1234567890123456789012345678901234567890".as_ptr(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c".1234567890123456789012345678901234567890".as_ptr(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c".1234567890123456789e123".as_ptr(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c".1234567890123456789E123".as_ptr(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c".1234567890123456789e+123".as_ptr(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c".1234567890123456789E+123".as_ptr(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c".1234567890123456789e-0123".as_ptr(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c".1234567890123456789E-0123".as_ptr(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"1234567890123456789012345678901234567.890".as_ptr(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"1234567890123456789012345678901234567890.".as_ptr(),
            },
            /* two '.' */
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: true,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c"1234567.90123456789012345678901234567.890".as_ptr(),
            },
            /* two '.' */
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: true,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c".1234567890123456789e12.3".as_ptr(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: true,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"-1".as_ptr(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: true,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"-1e33  ".as_ptr(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: true,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"  -0.21e33".as_ptr(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"  0.21e33".as_ptr(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: true,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c"-0".as_ptr(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"1".as_ptr(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: true,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"  -1234.567e-20  ".as_ptr(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: true,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c"  -1234.567e-9876  ".as_ptr(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: true,
                is_mathematical_value: false,
                string: c"  Infinity ".as_ptr(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: true,
                is_negative_infinity: true,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c"        -Infinity ".as_ptr(),
            },
            /* not digits */
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: true,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c"yz".as_ptr(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: true,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"  -12345678901234567890122345.6778901234567890e234 ".as_ptr(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"  12345678901234567890122345.6778901234567890e-234 ".as_ptr(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"  0b01010001 ".as_ptr(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"  0B01010001 ".as_ptr(),
            },
            /* invalid binary becaues of - */
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: true,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c"  -0b01010001 ".as_ptr(),
            },
            /* invalid binary becaues of - */
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: true,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c"  -0B01010001 ".as_ptr(),
            },
            /* invalid binary becaues of 2 */
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: true,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c"  0b01010002 ".as_ptr(),
            },
            /* invalid binary becaues of 3 */
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: true,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c"  0B01010003 ".as_ptr(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"  0o01234567 ".as_ptr(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"  0O76543210 ".as_ptr(),
            },
            /* invalid oct becaues of - */
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: true,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c"  -0o01234567 ".as_ptr(),
            },
            /* invalid oct becaues of - */
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: true,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c"  -0O76543210 ".as_ptr(),
            },
            /* invalid oct becaues of 8 */
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: true,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c"  0o012345678 ".as_ptr(),
            },
            /* invalid oct becaues of 8 */
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: true,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c"  0O765432108 ".as_ptr(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"  0x123456789aBcDeF ".as_ptr(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"  0X123456789AbCdEf ".as_ptr(),
            },
            /* invalid hex because of - */
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: true,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c"  -0x123456789aBcDeF ".as_ptr(),
            },
            /* invalid hex because of - */
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: true,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c"  -0X123456789AbCdEf ".as_ptr(),
            },
            /* invalid hex because xyz */
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: true,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c"  0x012345678xyz ".as_ptr(),
            },
            /* invalid hex because xyz */
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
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
            let x = Maybe::<IntlMathematicalValue>::to_checked_intl_mathematical_value(&IntlMathematicalValue::from(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), Handle::<Object>::from_handle::<String>(FactoryBase::<Factory>::new_string_from_ascii_checked(Isolate::factory(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>)) as *mut FactoryBase<Factory>, (*cas).string, AllocationType::Young))));
            check_eq_4!(IntlMathematicalValue::is_nan(&raw const x), (*cas).is_nan, c"x.IsNaN() == cas.is_nan");
        }
    }
}

pub static INTL_TEST_INTL_MATHEMATICAL_VALUE_FROM_STRING_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_intl_test_intl_mathematical_value_from_string_test_test_info() {
    *INTL_TEST_INTL_MATHEMATICAL_VALUE_FROM_STRING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIntlTestIntlMathematicalValueFromStringTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"IntlTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IntlMathematicalValueFromString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/objects/intl-unittest.cc".as_ptr(),
                330,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/intl-unittest.cc".as_ptr(),
                330,
            ),
            UniquePtrIntlTestIntlMathematicalValueFromStringTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IntlTestIntlMathematicalValueFromStringTest>>(TestFactoryImplVtable::<IntlTestIntlMathematicalValueFromStringTest>::new_intl_test_intl_mathematical_value_from_string_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
    pub is_nan: bool,
    pub is_minus_zero: bool,
    pub is_negative: bool,
    pub is_negative_infinity: bool,
    pub is_positive_infinity: bool,
    pub is_mathematical_value: bool,
    pub string: *const i8,
}

impl IntlTestIntlMathematicalValueFromStringTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const INTL_TEST_INTL_MATHEMATICAL_VALUE_FROM_STRING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntlTestIntlMathematicalValueFromStringTestVtable {
    pub destroy: unsafe fn(*mut IntlTestIntlMathematicalValueFromStringTest),
    pub delete: unsafe fn(*mut IntlTestIntlMathematicalValueFromStringTest),
    pub set_up: unsafe fn(*mut IntlTestIntlMathematicalValueFromStringTest),
    pub tear_down: unsafe fn(*mut IntlTestIntlMathematicalValueFromStringTest),
    pub test_body: unsafe fn(*mut IntlTestIntlMathematicalValueFromStringTest),
    pub setup: unsafe fn(*mut IntlTestIntlMathematicalValueFromStringTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTL_TEST_INTL_MATHEMATICAL_VALUE_FROM_STRING_TEST_VTABLE: rt::Const<(
    rt::VTable<IntlTestIntlMathematicalValueFromStringTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IntlTestIntlMathematicalValueFromStringTestVtable {
        destroy: IntlTestIntlMathematicalValueFromStringTest::destroy,
        delete: |p0| unsafe {
            IntlTestIntlMathematicalValueFromStringTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IntlTestIntlMathematicalValueFromStringTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntlTestIntlMathematicalValueFromBigIntTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl IntlTestIntlMathematicalValueFromBigIntTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut cases: [IntlTestIntlMathematicalValueFromBigIntTestTestBodyTestCase; 5] = [
            IntlTestIntlMathematicalValueFromBigIntTestTestBodyTestCase {
                is_negative: false,
                bigint_string: c"12".as_ptr(),
            },
            IntlTestIntlMathematicalValueFromBigIntTestTestBodyTestCase {
                is_negative: false,
                bigint_string: c"12345678901234567890123456789012345678901234567890".as_ptr(),
            },
            IntlTestIntlMathematicalValueFromBigIntTestTestBodyTestCase {
                is_negative: true,
                bigint_string: c"-12345678901234567890123456789012345678901234567890".as_ptr(),
            },
            IntlTestIntlMathematicalValueFromBigIntTestTestBodyTestCase {
                is_negative: false,
                bigint_string: c"0".as_ptr(),
            },
            IntlTestIntlMathematicalValueFromBigIntTestTestBodyTestCase {
                is_negative: true,
                bigint_string: c"-20".as_ptr(),
            },
        ];
        for cas in rt::each_in(&raw mut cases) {
            rt::printf(c"%s\n".as_ptr(), rt::va!((*cas).bigint_string));
            let str_ = Handle::<Object>::from_handle::<String>(FactoryBase::<Factory>::new_string_from_ascii_checked(
                Isolate::factory(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                )) as *mut FactoryBase<Factory>,
                (*cas).bigint_string,
                AllocationType::Young,
            ));
            let x = Maybe::<IntlMathematicalValue>::to_checked_intl_mathematical_value(&IntlMathematicalValue::from(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), Handle::<Object>::from_handle::<BigInt>(BigInt::from_object_handle(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), str_).to_handle_checked())));
            check_eq_4!(IntlMathematicalValue::is_nan(&raw const x), false, c"x.IsNaN() == false");
        }
    }
}

pub static INTL_TEST_INTL_MATHEMATICAL_VALUE_FROM_BIGINT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_intl_test_intl_mathematical_value_from_bigint_test_test_info() {
    *INTL_TEST_INTL_MATHEMATICAL_VALUE_FROM_BIGINT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIntlTestIntlMathematicalValueFromBigIntTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"IntlTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IntlMathematicalValueFromBigInt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/objects/intl-unittest.cc".as_ptr(),
                427,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/intl-unittest.cc".as_ptr(),
                427,
            ),
            UniquePtrIntlTestIntlMathematicalValueFromBigIntTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IntlTestIntlMathematicalValueFromBigIntTest>>(TestFactoryImplVtable::<IntlTestIntlMathematicalValueFromBigIntTest>::new_intl_test_intl_mathematical_value_from_bigint_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntlTestIntlMathematicalValueFromBigIntTestTestBodyTestCase {
    pub is_negative: bool,
    pub bigint_string: *const i8,
}

impl IntlTestIntlMathematicalValueFromBigIntTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const INTL_TEST_INTL_MATHEMATICAL_VALUE_FROM_BIGINT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntlTestIntlMathematicalValueFromBigIntTestVtable {
    pub destroy: unsafe fn(*mut IntlTestIntlMathematicalValueFromBigIntTest),
    pub delete: unsafe fn(*mut IntlTestIntlMathematicalValueFromBigIntTest),
    pub set_up: unsafe fn(*mut IntlTestIntlMathematicalValueFromBigIntTest),
    pub tear_down: unsafe fn(*mut IntlTestIntlMathematicalValueFromBigIntTest),
    pub test_body: unsafe fn(*mut IntlTestIntlMathematicalValueFromBigIntTest),
    pub setup: unsafe fn(*mut IntlTestIntlMathematicalValueFromBigIntTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTL_TEST_INTL_MATHEMATICAL_VALUE_FROM_BIGINT_TEST_VTABLE: rt::Const<(
    rt::VTable<IntlTestIntlMathematicalValueFromBigIntTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IntlTestIntlMathematicalValueFromBigIntTestVtable {
        destroy: IntlTestIntlMathematicalValueFromBigIntTest::destroy,
        delete: |p0| unsafe {
            IntlTestIntlMathematicalValueFromBigIntTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IntlTestIntlMathematicalValueFromBigIntTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
