// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/intl-unittest.cc

use std::ptr;
use crate::include::v8_maybe::just;
use crate::lib::array::to_array;
use crate::lib::ctype::isprint;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrIntlTestFlattenRegionsToPartsTest, UniquePtrIntlTestGetAvailableLocalesTest,
    UniquePtrIntlTestGetBoolOptionTest, UniquePtrIntlTestGetStringOptionTest,
    UniquePtrIntlTestIntlMathematicalValueFromBigIntTest, UniquePtrIntlTestIntlMathematicalValueFromStringTest,
    UniquePtrIntlTestStringLocaleCompareFastPathTest, allocator, make_unique,
};
use crate::lib::optional::{NULLOPT, optional_3};
use crate::lib::set::SetStringString;
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tree::ne_tree_const_iterator;
use crate::lib::vector::{VectorStringHandle, vector};
use crate::src::base::logging::{check, check_4, check_eq, cmp_eq_impl_vector, v8_fatal};
use crate::src::common::globals::{AllocationType, ShouldThrow, StoreOrigin};
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::cast;
use crate::src::objects::intl_objects::{CompareStringsOptions, Intl, NumberFormatSpan};
use crate::src::objects::js_break_iterator::JSV8BreakIterator;
use crate::src::objects::js_collator::JSCollator;
use crate::src::objects::js_date_time_format::JSDateTimeFormat;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_list_format::JSListFormat;
use crate::src::objects::js_number_format::{IntlMathematicalValue, JSNumberFormat, flatten_regions_to_parts};
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::js_plural_rules::JSPluralRules;
use crate::src::objects::js_relative_time_format::JSRelativeTimeFormat;
use crate::src::objects::js_segmenter::JSSegmenter;
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration};
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::option_utils::{get_bool_option, get_string_option, get_string_option_2_string_views};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::test_::shared::copies::src::base::logging::cmp_eq_impl_string_view;
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_string_2;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

/// This operator overloading enables CHECK_EQ to be used with
/// std::vector<NumberFormatSpan>
pub unsafe fn eq(lhs: Ptr<NumberFormatSpan>, rhs: Ptr<NumberFormatSpan>) -> bool {
    rt::memcmp(lhs.cast::<rt::c_void>(), rhs.cast::<rt::c_void>(), size_of::<NumberFormatSpan>()) == 0
}

pub unsafe fn test_flatten_regions_to_parts(
    regions: Ptr<vector<NumberFormatSpan, allocator<NumberFormatSpan>>>,
    expected_parts: Ptr<vector<NumberFormatSpan, allocator<NumberFormatSpan>>>,
) {
    rt::scoped!(vector<NumberFormatSpan, allocator<NumberFormatSpan>>, mutable_regions = vector::new_copy(regions));
    rt::object!(vector<NumberFormatSpan, allocator<NumberFormatSpan>>, parts = flatten_regions_to_parts(mutable_regions.p()));
    let _cmp = cmp_eq_impl_vector(expected_parts, parts);
    rt::check!(_cmp, v8_fatal, c"expected_parts == parts");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntlTestFlattenRegionsToPartsTest {
    pub base: TestWithContext,
}

rt::derives!(IntlTestFlattenRegionsToPartsTest, base: TestWithContext);

impl IntlTestFlattenRegionsToPartsTest {
    pub unsafe fn test_body(&self) {
        test_flatten_regions_to_parts(
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                    NumberFormatSpan::new(-1, 0, 10),
                    NumberFormatSpan::new(1, 2, 8),
                    NumberFormatSpan::new(2, 2, 4),
                    NumberFormatSpan::new(3, 6, 8),
                ])))
                .0,
            ),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                    NumberFormatSpan::new(-1, 0, 2),
                    NumberFormatSpan::new(2, 2, 4),
                    NumberFormatSpan::new(1, 4, 6),
                    NumberFormatSpan::new(3, 6, 8),
                    NumberFormatSpan::new(-1, 8, 10),
                ])))
                .0,
            ),
        );
        test_flatten_regions_to_parts(
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[NumberFormatSpan::new(0, 0, 1)])))
                    .0,
            ),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[NumberFormatSpan::new(0, 0, 1)])))
                    .0,
            ),
        );
        test_flatten_regions_to_parts(
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                    NumberFormatSpan::new(-1, 0, 1),
                    NumberFormatSpan::new(0, 0, 1),
                ])))
                .0,
            ),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[NumberFormatSpan::new(0, 0, 1)])))
                    .0,
            ),
        );
        test_flatten_regions_to_parts(
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                    NumberFormatSpan::new(0, 0, 1),
                    NumberFormatSpan::new(-1, 0, 1),
                ])))
                .0,
            ),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[NumberFormatSpan::new(0, 0, 1)])))
                    .0,
            ),
        );
        test_flatten_regions_to_parts(
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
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
                ])))
                .0,
            ),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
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
                ])))
                .0,
            ),
        );
        //              :          4
        //              :      22 33    3
        //              :      11111   22
        // input regions:     0000000  111
        //              :     ------------
        // output parts:      0221340--231
        test_flatten_regions_to_parts(
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                    NumberFormatSpan::new(-1, 0, 12),
                    NumberFormatSpan::new(0, 0, 7),
                    NumberFormatSpan::new(1, 9, 12),
                    NumberFormatSpan::new(1, 1, 6),
                    NumberFormatSpan::new(2, 9, 11),
                    NumberFormatSpan::new(2, 1, 3),
                    NumberFormatSpan::new(3, 10, 11),
                    NumberFormatSpan::new(3, 4, 6),
                    NumberFormatSpan::new(4, 5, 6),
                ])))
                .0,
            ),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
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
                ])))
                .0,
            ),
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"IntlTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"FlattenRegionsToParts".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/objects/intl-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    48,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/intl-unittest.cc".p(),
                48,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/intl-unittest.cc".p(),
                48,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIntlTestFlattenRegionsToPartsTest>(
                    TestFactoryImpl::<IntlTestFlattenRegionsToPartsTest>::new_intl_test_flatten_regions_to_parts_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl IntlTestFlattenRegionsToPartsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(INTL_TEST_FLATTEN_REGIONS_TO_PARTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: IntlTestFlattenRegionsToPartsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntlTestGetStringOptionTest {
    pub base: TestWithContext,
}

rt::derives!(IntlTestGetStringOptionTest, base: TestWithContext);

impl IntlTestGetStringOptionTest {
    pub unsafe fn test_body(&self) {
        let options = <DirectHandle<JSObject>>::from_handle(
            TestWithIsolate::i_isolate(self).factory().new_js_object_with_null_proto(),
        );
        let key = <DirectHandle<String>>::from_handle(
            TestWithIsolate::i_isolate(self).factory().new_string_from_ascii_checked(c"foo".p(), AllocationType::Young),
        );
        // No value found
        let mut result = <DirectHandle<String>>::new();
        let found = get_string_option(
            TestWithIsolate::i_isolate(self),
            DirectHandle::from_direct_handle_js_object(options),
            key,
            c"service".p(),
            result.p(),
        );
        check!(!found.from_just(), c"!found.FromJust()");
        check!(result.is_null(), c"result.is_null()");
        rt::local!(
            it = LookupIterator::construct(
                TestWithIsolate::i_isolate(self),
                DirectHandle::from_direct_handle_js_object(options),
                DirectHandle::from_direct_handle(key),
                LookupIteratorConfiguration::DEFAULT
            )
        );
        check!(Ptr::to(&mut Object::set_property(it, DirectHandle::from_direct_handle_smi(DirectHandle::<Smi, Handle<Smi>>::with_object_smi(Smi::from_int(42), TestWithIsolate::i_isolate(self))), StoreOrigin::MaybeKeyed, just(ShouldThrow::ThrowOnError))).from_just_move(), c"Object::SetProperty( &it, DirectHandle<Smi>(Smi::FromInt(42), i_isolate()), StoreOrigin::kMaybeKeyed, Just(ShouldThrow::kThrowOnError)) .FromJust()");
        {
            // Value found
            let mut result = <DirectHandle<String>>::new();
            let found = get_string_option(
                TestWithIsolate::i_isolate(self),
                DirectHandle::from_direct_handle_js_object(options),
                key,
                c"service".p(),
                result.p(),
            );
            check!(found.from_just(), c"found.FromJust()");
            rt::object!(string, s = result.to_std_string());
            let _cmp = cmp_eq_impl_string_2(s, c"42".p());
            rt::check!(_cmp, v8_fatal, c"s == \"42\"");
        }
        // No expected value in values array
        let mut values = to_array::<string_view>(Ptr::to(&mut [string_view::of(c"bar")]));
        let found = get_string_option_2_string_views(
            TestWithIsolate::i_isolate(self),
            DirectHandle::from_direct_handle_js_object(options),
            key,
            c"service".p(),
            span::from_array_mut(values.p()),
            span::from_array_mut(values.p()),
            optional_3::from_nullopt_t(NULLOPT),
        );
        check!(TestWithIsolate::i_isolate(self).has_exception(), c"i_isolate()->has_exception()");
        check!(found.is_nothing_2(), c"found.IsNothing()");
        TestWithIsolate::i_isolate(self).clear_exception();
        // Expected value in values array
        let mut values = to_array::<string_view>(Ptr::to(&mut [string_view::of(c"42")]));
        let found = get_string_option_2_string_views(
            TestWithIsolate::i_isolate(self),
            DirectHandle::from_direct_handle_js_object(options),
            key,
            c"service".p(),
            span::from_array_mut(values.p()),
            span::from_array_mut(values.p()),
            optional_3::from_nullopt_t(NULLOPT),
        );
        check!(found.is_just_2(), c"found.IsJust()");
        let _cmp = cmp_eq_impl_string_view(found.from_just_2(), c"42".p());
        rt::check!(_cmp, v8_fatal, c"found.FromJust() == \"42\"");
    }
}

pub static INTL_TEST_GET_STRING_OPTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_intl_test_get_string_option_test_test_info() {
    *INTL_TEST_GET_STRING_OPTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"IntlTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"GetStringOption".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/objects/intl-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    145,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/intl-unittest.cc".p(),
                145,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/intl-unittest.cc".p(),
                145,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIntlTestGetStringOptionTest>(
                    TestFactoryImpl::<IntlTestGetStringOptionTest>::new_intl_test_get_string_option_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl IntlTestGetStringOptionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(INTL_TEST_GET_STRING_OPTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
        type_info: ptr::null(),
        slots: IntlTestGetStringOptionTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntlTestGetBoolOptionTest {
    pub base: TestWithContext,
}

rt::derives!(IntlTestGetBoolOptionTest, base: TestWithContext);

impl IntlTestGetBoolOptionTest {
    pub unsafe fn test_body(&self) {
        let options = <DirectHandle<JSObject>>::from_handle(
            TestWithIsolate::i_isolate(self).factory().new_js_object_with_null_proto(),
        );
        let key = <DirectHandle<String>>::from_handle(
            TestWithIsolate::i_isolate(self).factory().new_string_from_ascii_checked(c"foo".p(), AllocationType::Young),
        );
        let mut result = false;
        let found = get_bool_option(
            TestWithIsolate::i_isolate(self),
            DirectHandle::from_direct_handle_js_object(options),
            key,
            c"service".p(),
            result.p(),
        );
        check!(!found.from_just(), c"!found.FromJust()");
        check!(!result, c"!result");
        {
            rt::local!(
                it = LookupIterator::construct(
                    TestWithIsolate::i_isolate(self),
                    DirectHandle::from_direct_handle_js_object(options),
                    DirectHandle::from_direct_handle(key),
                    LookupIteratorConfiguration::DEFAULT
                )
            );
            let false_value = DirectHandle::<Object, Handle<Object>>::with_object_object(
                TaggedObject::from_tagged_impl(
                    ReadOnlyRoots::from_isolate(TestWithIsolate::i_isolate(self)).false_value().base.base.base,
                ),
                TestWithIsolate::i_isolate(self),
            );
            Object::set_property_isolate(
                TestWithIsolate::i_isolate(self),
                DirectHandle::from_direct_handle_js_object(options),
                DirectHandle::from_direct_handle(key),
                false_value,
                StoreOrigin::MaybeKeyed,
                just(ShouldThrow::ThrowOnError),
            )
            .assert();
            let mut result = false;
            let found = get_bool_option(
                TestWithIsolate::i_isolate(self),
                DirectHandle::from_direct_handle_js_object(options),
                key,
                c"service".p(),
                result.p(),
            );
            check!(found.from_just(), c"found.FromJust()");
            check!(!result, c"!result");
        }
        rt::local!(
            it = LookupIterator::construct(
                TestWithIsolate::i_isolate(self),
                DirectHandle::from_direct_handle_js_object(options),
                DirectHandle::from_direct_handle(key),
                LookupIteratorConfiguration::DEFAULT
            )
        );
        let true_value = DirectHandle::<Object, Handle<Object>>::with_object_object(
            TaggedObject::from_tagged_impl(
                ReadOnlyRoots::from_isolate(TestWithIsolate::i_isolate(self)).true_value().base.base.base,
            ),
            TestWithIsolate::i_isolate(self),
        );
        Object::set_property_isolate(
            TestWithIsolate::i_isolate(self),
            DirectHandle::from_direct_handle_js_object(options),
            DirectHandle::from_direct_handle(key),
            true_value,
            StoreOrigin::MaybeKeyed,
            just(ShouldThrow::ThrowOnError),
        )
        .assert();
        let mut result = false;
        let found = get_bool_option(
            TestWithIsolate::i_isolate(self),
            DirectHandle::from_direct_handle_js_object(options),
            key,
            c"service".p(),
            result.p(),
        );
        check!(found.from_just(), c"found.FromJust()");
        check!(result, c"result");
    }
}

pub static INTL_TEST_GET_BOOL_OPTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_intl_test_get_bool_option_test_test_info() {
    *INTL_TEST_GET_BOOL_OPTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"IntlTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"GetBoolOption".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/objects/intl-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    199,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/intl-unittest.cc".p(),
                199,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/intl-unittest.cc".p(),
                199,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIntlTestGetBoolOptionTest>(
                    TestFactoryImpl::<IntlTestGetBoolOptionTest>::new_intl_test_get_bool_option_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl IntlTestGetBoolOptionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(INTL_TEST_GET_BOOL_OPTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
        type_info: ptr::null(),
        slots: IntlTestGetBoolOptionTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntlTestGetAvailableLocalesTest {
    pub base: TestWithContext,
}

rt::derives!(IntlTestGetAvailableLocalesTest, base: TestWithContext);

impl IntlTestGetAvailableLocalesTest {
    pub unsafe fn test_body(&self) {
        rt::object!(locales = SetStringString::construct());
        locales.assign(JSV8BreakIterator::get_available_locales());
        check_4!(
            locales
                .count_string(Ptr::to(&mut rt::scoped(string::with_value(c"en-US".p(), rt::zeroed!(allocator<i8>))).0)),
            c"locales.count(\"en-US\")"
        );
        check!(
            locales.count_string(Ptr::to(
                &mut rt::scoped(string::with_value(c"abcdefg".p(), rt::zeroed!(allocator<i8>))).0
            )) == 0,
            c"!locales.count(\"abcdefg\")"
        );
        locales.assign(JSCollator::get_available_locales());
        check_4!(
            locales
                .count_string(Ptr::to(&mut rt::scoped(string::with_value(c"en-US".p(), rt::zeroed!(allocator<i8>))).0)),
            c"locales.count(\"en-US\")"
        );
        locales.assign(JSDateTimeFormat::get_available_locales());
        check_4!(
            locales
                .count_string(Ptr::to(&mut rt::scoped(string::with_value(c"en-US".p(), rt::zeroed!(allocator<i8>))).0)),
            c"locales.count(\"en-US\")"
        );
        locales.assign(JSListFormat::get_available_locales());
        check_4!(
            locales
                .count_string(Ptr::to(&mut rt::scoped(string::with_value(c"en-US".p(), rt::zeroed!(allocator<i8>))).0)),
            c"locales.count(\"en-US\")"
        );
        locales.assign(JSNumberFormat::get_available_locales());
        check_4!(
            locales
                .count_string(Ptr::to(&mut rt::scoped(string::with_value(c"en-US".p(), rt::zeroed!(allocator<i8>))).0)),
            c"locales.count(\"en-US\")"
        );
        locales.assign(JSPluralRules::get_available_locales());
        check_4!(
            locales.count_string(Ptr::to(&mut rt::scoped(string::with_value(c"en".p(), rt::zeroed!(allocator<i8>))).0)),
            c"locales.count(\"en\")"
        );
        locales.assign(JSRelativeTimeFormat::get_available_locales());
        check_4!(
            locales
                .count_string(Ptr::to(&mut rt::scoped(string::with_value(c"en-US".p(), rt::zeroed!(allocator<i8>))).0)),
            c"locales.count(\"en-US\")"
        );
        locales.assign(JSSegmenter::get_available_locales());
        check_4!(
            locales
                .count_string(Ptr::to(&mut rt::scoped(string::with_value(c"en-US".p(), rt::zeroed!(allocator<i8>))).0)),
            c"locales.count(\"en-US\")"
        );
        check!(
            locales.count_string(Ptr::to(
                &mut rt::scoped(string::with_value(c"abcdefg".p(), rt::zeroed!(allocator<i8>))).0
            )) == 0,
            c"!locales.count(\"abcdefg\")"
        );
    }
}

pub static INTL_TEST_GET_AVAILABLE_LOCALES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_intl_test_get_available_locales_test_test_info() {
    *INTL_TEST_GET_AVAILABLE_LOCALES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"IntlTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"GetAvailableLocales".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/objects/intl-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    244,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/intl-unittest.cc".p(),
                244,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/intl-unittest.cc".p(),
                244,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIntlTestGetAvailableLocalesTest>(
                    TestFactoryImpl::<IntlTestGetAvailableLocalesTest>::new_intl_test_get_available_locales_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl IntlTestGetAvailableLocalesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(INTL_TEST_GET_AVAILABLE_LOCALES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: IntlTestGetAvailableLocalesTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

/// Tests that the LocaleCompare fast path and generic path return the same
/// comparison results for all ASCII strings.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntlTestStringLocaleCompareFastPathTest {
    pub base: TestWithContext,
}

rt::derives!(IntlTestStringLocaleCompareFastPathTest, base: TestWithContext);

impl IntlTestStringLocaleCompareFastPathTest {
    pub unsafe fn test_body(&self) {
        // We compare all single-char strings of printable ASCII characters.
        rt::scoped!(VectorStringHandle, ascii_strings = VectorStringHandle::new());
        let mut c: i32 = 0;
        while c <= 0x7F {
            'next: {
                if isprint(c) == 0 {
                    break 'next;
                }
                ascii_strings.push_back_move(
                    TestWithIsolate::i_isolate(self).factory().lookup_single_character_string_from_code(c as u16),
                );
            }
            c += 1;
        }
        let collator_constructor = <DirectHandle<JSFunction>>::with_object(
            cast::<JSFunction, JSFunction, _, Tagged<JSFunction>>(
                TestWithIsolate::i_isolate(self).context().native_context().intl_collator_function(),
            ),
            TestWithIsolate::i_isolate(self),
        );
        let constructor_map = <DirectHandle<Map>>::from_handle(
            JSFunction::get_derived_map(
                TestWithIsolate::i_isolate(self),
                collator_constructor,
                DirectHandle::from_direct_handle_js_function(collator_constructor),
            )
            .to_handle_checked(),
        );
        let options = DirectHandle::<Object, Handle<Object>>::with_object_object(
            TaggedObject::from_tagged_impl(
                ReadOnlyRoots::from_isolate(TestWithIsolate::i_isolate(self)).undefined_value().base.base.base,
            ),
            TestWithIsolate::i_isolate(self),
        );
        // For all fast locales, exhaustively compare within the printable ASCII
        // range.
        let locales = JSCollator::get_available_locales();
        let begin = locales.begin();
        let end = locales.end();
        while ne_tree_const_iterator(begin, end) {
            'next: {
                let locale = begin.deref();
                let locale_string = <DirectHandle<String>>::from_handle(
                    TestWithIsolate::i_isolate(self)
                        .factory()
                        .new_string_from_ascii_checked(locale.c_str(), AllocationType::Young),
                );
                if !matches!(
                    Intl::compare_strings_options_for_local_isolate(
                        TestWithIsolate::i_isolate(self).as_local_isolate(),
                        DirectHandle::from_direct_handle(locale_string),
                        options
                    ),
                    CompareStringsOptions::TryFastPath
                ) {
                    break 'next;
                }
                let collator = <DirectHandle<JSCollator>>::from_handle(
                    JSCollator::make(
                        TestWithIsolate::i_isolate(self),
                        constructor_map,
                        DirectHandle::from_direct_handle(locale_string),
                        options,
                        *METHOD_NAME.p(),
                    )
                    .to_handle_checked(),
                );
                let mut i: usize = 0;
                while i < ascii_strings.size() {
                    let lhs = <DirectHandle<String>>::from_handle(*ascii_strings.index_mut(i));
                    let mut j = i + 1;
                    while j < ascii_strings.size() {
                        let rhs = <DirectHandle<String>>::from_handle(*ascii_strings.index_mut(j));
                        check_eq!(Intl::compare_strings(TestWithIsolate::i_isolate(self), (*Ptr::to(&mut rt::scoped(collator.icu_collator().ptr_collator()).0)).deref(), lhs, rhs, CompareStringsOptions::None), Intl::compare_strings(TestWithIsolate::i_isolate(self), (*Ptr::to(&mut rt::scoped(collator.icu_collator().ptr_collator()).0)).deref(), lhs, rhs, CompareStringsOptions::TryFastPath), c"Intl::CompareStrings(i_isolate(), *collator->icu_collator()->ptr(), lhs, rhs, Intl::CompareStringsOptions::kNone) == Intl::CompareStrings(i_isolate(), *collator->icu_collator()->ptr(), lhs, rhs, Intl::CompareStringsOptions::kTryFastPath)");
                        j += 1;
                    }
                    i += 1;
                }
            }
            begin.inc();
        }
    }
}

pub static INTL_TEST_STRING_LOCALE_COMPARE_FAST_PATH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_intl_test_string_locale_compare_fast_path_test_test_info() {
    *INTL_TEST_STRING_LOCALE_COMPARE_FAST_PATH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"IntlTest".p(), rt::zeroed!(allocator<i8>))).0), c"StringLocaleCompareFastPath".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/intl-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 276)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/intl-unittest.cc".p(), 276), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/intl-unittest.cc".p(), 276), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrIntlTestStringLocaleCompareFastPathTest>(TestFactoryImpl::<IntlTestStringLocaleCompareFastPathTest>::new_intl_test_string_locale_compare_fast_path_test())).0).release().cast())
    };
}

pub static METHOD_NAME: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"StringLocaleCompareFastPath".as_ptr()));

impl IntlTestStringLocaleCompareFastPathTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTL_TEST_STRING_LOCALE_COMPARE_FAST_PATH_TEST_VTABLE));
        // Tests that the LocaleCompare fast path and generic path return the same
        // comparison results for all ASCII strings.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: IntlTestStringLocaleCompareFastPathTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntlTestIntlMathematicalValueFromStringTest {
    pub base: TestWithContext,
}

rt::derives!(IntlTestIntlMathematicalValueFromStringTest, base: TestWithContext);

impl IntlTestIntlMathematicalValueFromStringTest {
    pub unsafe fn test_body(&self) {
        let mut cases: [IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase; 50] = [
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"+1".p(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"+1234567890123456789012345678901234567890".p(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: true,
                is_mathematical_value: false,
                string: c"+1234567890123456789012345678901234567890e987654321".p(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: true,
                is_mathematical_value: false,
                string: c"    +1234567890123456789012345678901234567890e987654321  ".p(),
            },
            /* space between digit is invalid */
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: true,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c"    +12   345 67  ".p(),
            },
            /* space between digit is invalid */
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: true,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c"    -12   345 67  ".p(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"1234567890123456789012345678901234567890".p(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"+.1234567890123456789012345678901234567890".p(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c".1234567890123456789012345678901234567890".p(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c".1234567890123456789e123".p(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c".1234567890123456789E123".p(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c".1234567890123456789e+123".p(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c".1234567890123456789E+123".p(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c".1234567890123456789e-0123".p(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c".1234567890123456789E-0123".p(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"1234567890123456789012345678901234567.890".p(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"1234567890123456789012345678901234567890.".p(),
            },
            /* two '.' */
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: true,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c"1234567.90123456789012345678901234567.890".p(),
            },
            /* two '.' */
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: true,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c".1234567890123456789e12.3".p(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: true,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"-1".p(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: true,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"-1e33  ".p(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: true,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"  -0.21e33".p(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"  0.21e33".p(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: true,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c"-0".p(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"1".p(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: true,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"  -1234.567e-20  ".p(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: true,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c"  -1234.567e-9876  ".p(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: true,
                is_mathematical_value: false,
                string: c"  Infinity ".p(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: true,
                is_negative_infinity: true,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c"        -Infinity ".p(),
            },
            /* not digits */
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: true,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c"yz".p(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: true,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"  -12345678901234567890122345.6778901234567890e234 ".p(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"  12345678901234567890122345.6778901234567890e-234 ".p(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"  0b01010001 ".p(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"  0B01010001 ".p(),
            },
            /* invalid binary becaues of - */
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: true,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c"  -0b01010001 ".p(),
            },
            /* invalid binary becaues of - */
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: true,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c"  -0B01010001 ".p(),
            },
            /* invalid binary becaues of 2 */
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: true,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c"  0b01010002 ".p(),
            },
            /* invalid binary becaues of 3 */
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: true,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c"  0B01010003 ".p(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"  0o01234567 ".p(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"  0O76543210 ".p(),
            },
            /* invalid oct becaues of - */
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: true,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c"  -0o01234567 ".p(),
            },
            /* invalid oct becaues of - */
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: true,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c"  -0O76543210 ".p(),
            },
            /* invalid oct becaues of 8 */
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: true,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c"  0o012345678 ".p(),
            },
            /* invalid oct becaues of 8 */
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: true,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c"  0O765432108 ".p(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"  0x123456789aBcDeF ".p(),
            },
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: false,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: true,
                string: c"  0X123456789AbCdEf ".p(),
            },
            /* invalid hex because of - */
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: true,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c"  -0x123456789aBcDeF ".p(),
            },
            /* invalid hex because of - */
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: true,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c"  -0X123456789AbCdEf ".p(),
            },
            /* invalid hex because xyz */
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: true,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c"  0x012345678xyz ".p(),
            },
            /* invalid hex because xyz */
            IntlTestIntlMathematicalValueFromStringTestTestBodyTestCase {
                is_nan: true,
                is_minus_zero: false,
                is_negative: false,
                is_negative_infinity: false,
                is_positive_infinity: false,
                is_mathematical_value: false,
                string: c"  0X765432108xyz ".p(),
            },
        ];
        for cas in rt::each_in(cases.p()) {
            let x = IntlMathematicalValue::from(
                TestWithIsolate::i_isolate(self),
                Handle::from_handle(
                    TestWithIsolate::i_isolate(self)
                        .factory()
                        .new_string_from_ascii_checked(cas.string, AllocationType::Young),
                ),
            )
            .to_checked_intl_mathematical_value();
            check_eq!(x.is_nan(), cas.is_nan, c"x.IsNaN() == cas.is_nan");
        }
    }
}

pub static INTL_TEST_INTL_MATHEMATICAL_VALUE_FROM_STRING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_intl_test_intl_mathematical_value_from_string_test_test_info() {
    *INTL_TEST_INTL_MATHEMATICAL_VALUE_FROM_STRING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"IntlTest".p(), rt::zeroed!(allocator<i8>))).0), c"IntlMathematicalValueFromString".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/intl-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 330)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/intl-unittest.cc".p(), 330), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/intl-unittest.cc".p(), 330), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrIntlTestIntlMathematicalValueFromStringTest>(TestFactoryImpl::<IntlTestIntlMathematicalValueFromStringTest>::new_intl_test_intl_mathematical_value_from_string_test())).0).release().cast())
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
    pub string: Ptr<i8>,
}

impl IntlTestIntlMathematicalValueFromStringTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTL_TEST_INTL_MATHEMATICAL_VALUE_FROM_STRING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: IntlTestIntlMathematicalValueFromStringTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntlTestIntlMathematicalValueFromBigIntTest {
    pub base: TestWithContext,
}

rt::derives!(IntlTestIntlMathematicalValueFromBigIntTest, base: TestWithContext);

impl IntlTestIntlMathematicalValueFromBigIntTest {
    pub unsafe fn test_body(&self) {
        let mut cases: [IntlTestIntlMathematicalValueFromBigIntTestTestBodyTestCase; 5] = [
            IntlTestIntlMathematicalValueFromBigIntTestTestBodyTestCase {
                is_negative: false,
                bigint_string: c"12".p(),
            },
            IntlTestIntlMathematicalValueFromBigIntTestTestBodyTestCase {
                is_negative: false,
                bigint_string: c"12345678901234567890123456789012345678901234567890".p(),
            },
            IntlTestIntlMathematicalValueFromBigIntTestTestBodyTestCase {
                is_negative: true,
                bigint_string: c"-12345678901234567890123456789012345678901234567890".p(),
            },
            IntlTestIntlMathematicalValueFromBigIntTestTestBodyTestCase { is_negative: false, bigint_string: c"0".p() },
            IntlTestIntlMathematicalValueFromBigIntTestTestBodyTestCase {
                is_negative: true,
                bigint_string: c"-20".p(),
            },
        ];
        for cas in rt::each_in(cases.p()) {
            rt::printf(c"%s\n".p(), rt::va!(cas.bigint_string));
            let str_ = Handle::<Object>::from_handle(
                TestWithIsolate::i_isolate(self)
                    .factory()
                    .new_string_from_ascii_checked(cas.bigint_string, AllocationType::Young),
            );
            let x = IntlMathematicalValue::from(
                TestWithIsolate::i_isolate(self),
                Handle::from_handle(
                    BigInt::from_object_handle(TestWithIsolate::i_isolate(self), str_).to_handle_checked(),
                ),
            )
            .to_checked_intl_mathematical_value();
            check_eq!(x.is_nan(), false, c"x.IsNaN() == false");
        }
    }
}

pub static INTL_TEST_INTL_MATHEMATICAL_VALUE_FROM_BIGINT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_intl_test_intl_mathematical_value_from_bigint_test_test_info() {
    *INTL_TEST_INTL_MATHEMATICAL_VALUE_FROM_BIGINT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"IntlTest".p(), rt::zeroed!(allocator<i8>))).0), c"IntlMathematicalValueFromBigInt".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/intl-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 427)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/intl-unittest.cc".p(), 427), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/intl-unittest.cc".p(), 427), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrIntlTestIntlMathematicalValueFromBigIntTest>(TestFactoryImpl::<IntlTestIntlMathematicalValueFromBigIntTest>::new_intl_test_intl_mathematical_value_from_bigint_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntlTestIntlMathematicalValueFromBigIntTestTestBodyTestCase {
    pub is_negative: bool,
    pub bigint_string: Ptr<i8>,
}

impl IntlTestIntlMathematicalValueFromBigIntTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTL_TEST_INTL_MATHEMATICAL_VALUE_FROM_BIGINT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: IntlTestIntlMathematicalValueFromBigIntTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
