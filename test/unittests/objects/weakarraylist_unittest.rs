// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/weakarraylist-unittest.cc

use crate::lib::memory::{
    UniquePtrWeakArrayListTestCastMaybeObjectToUnionTest, UniquePtrWeakArrayListTestCompactTest,
    UniquePtrWeakArrayListTestOutOfPlaceCompactTest, allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::AllocationType;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::cast;
use crate::src::objects::fixed_array::{FixedArray, WeakArrayList};
use crate::src::objects::maybe_object::CLEARED_WEAK_VALUE;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{TaggedMaybeObject, TaggedSmiUnionFixedArrayWeak, make_weak};
use crate::src::objects::union::{UnionFixedArrayWeakSmi, UnionHeapObject};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_internal_isolate_mixin;
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixin, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolverTestWithIsolate, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakArrayListTestCastMaybeObjectToUnionTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl WeakArrayListTestCastMaybeObjectToUnionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let weak = TaggedMaybeObject::from_tagged_weak::<FixedArray>(make_weak::<FixedArray>(
            FactoryBase::<Factory>::empty_fixed_array(Isolate::factory(WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            )) as *mut FactoryBase<Factory>)
            .deref(),
        ));
        let smi = TaggedMaybeObject::from_tagged_smi(Smi::from_int(1));
        let cleared = TaggedMaybeObject::from_tagged_cleared_weak_value(CLEARED_WEAK_VALUE);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result:
                        AssertionResult::from_bool(
                            cast::<
                                TaggedMaybeObject,
                                TaggedSmiUnionFixedArrayWeak,
                                UnionFixedArrayWeakSmi,
                                UnionHeapObject,
                            >(weak)
                            .base
                            .is_weak()
                        ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/weakarraylist-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        21,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Cast<Target>(weak).IsWeak()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result:
                        AssertionResult::from_bool(
                            cast::<
                                TaggedMaybeObject,
                                TaggedSmiUnionFixedArrayWeak,
                                UnionFixedArrayWeakSmi,
                                UnionHeapObject,
                            >(smi)
                            .base
                            .is_smi()
                        ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/weakarraylist-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        22,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Cast<Target>(smi).IsSmi()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result:
                        AssertionResult::from_bool(
                            cast::<
                                TaggedMaybeObject,
                                TaggedSmiUnionFixedArrayWeak,
                                UnionFixedArrayWeakSmi,
                                UnionHeapObject,
                            >(cleared)
                            .base
                            .is_cleared()
                        ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/weakarraylist-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        23,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Cast<Target>(cleared).IsCleared()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWeakArrayListTestCastMaybeObjectToUnionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WeakArrayListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CastMaybeObjectToUnion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/weakarraylist-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    14,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/objects/weakarraylist-unittest.cc".as_ptr(),
                14,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/weakarraylist-unittest.cc".as_ptr(),
                14,
            ),
            UniquePtrWeakArrayListTestCastMaybeObjectToUnionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WeakArrayListTestCastMaybeObjectToUnionTest>>(TestFactoryImplVtable::<WeakArrayListTestCastMaybeObjectToUnionTest>::new_weak_array_list_test_cast_maybe_object_to_union_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WeakArrayListTestCastMaybeObjectToUnionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const WEAK_ARRAY_LIST_TEST_CAST_MAYBE_OBJECT_TO_UNION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakArrayListTestCastMaybeObjectToUnionTestVtable {
    pub destroy: unsafe fn(*mut WeakArrayListTestCastMaybeObjectToUnionTest),
    pub delete: unsafe fn(*mut WeakArrayListTestCastMaybeObjectToUnionTest),
    pub set_up: unsafe fn(*mut WeakArrayListTestCastMaybeObjectToUnionTest),
    pub tear_down: unsafe fn(*mut WeakArrayListTestCastMaybeObjectToUnionTest),
    pub test_body: unsafe fn(*mut WeakArrayListTestCastMaybeObjectToUnionTest),
    pub setup: unsafe fn(*mut WeakArrayListTestCastMaybeObjectToUnionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WEAK_ARRAY_LIST_TEST_CAST_MAYBE_OBJECT_TO_UNION_TEST_VTABLE: rt::Const<(
    rt::VTable<WeakArrayListTestCastMaybeObjectToUnionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakArrayListTestCastMaybeObjectToUnionTestVtable {
        destroy: WeakArrayListTestCastMaybeObjectToUnionTest::destroy,
        delete: |p0| unsafe {
            WeakArrayListTestCastMaybeObjectToUnionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WeakArrayListTestCastMaybeObjectToUnionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakArrayListTestCompactTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl WeakArrayListTestCompactTest {
    pub unsafe fn test_body(this: *mut Self) {
        let list = Factory::new_weak_array_list(
            Isolate::factory(WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            )),
            10,
            AllocationType::Young,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"list->length().value()".as_ptr(),
                c"0u".as_ptr(),
                StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::length(
                    list.arrow().arrow().arrow(),
                )),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/weakarraylist-unittest.cc".as_ptr(),
                        28,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"list->capacity().value()".as_ptr(),
                c"10u".as_ptr(),
                StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::capacity(
                    list.arrow().arrow().arrow(),
                )),
                &10,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/weakarraylist-unittest.cc".as_ptr(),
                        29,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let some_object = FactoryBase::<Factory>::empty_fixed_array(Isolate::factory(WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::isolate(
            this as *const WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        )) as *mut FactoryBase<Factory>)
        .deref();
        let weak_ref = TaggedMaybeObject::from_tagged_weak::<FixedArray>(make_weak::<FixedArray>(some_object));
        let smi = TaggedMaybeObject::from_tagged_smi(Smi::from_int(0));
        let cleared_ref = TaggedMaybeObject::from_tagged_cleared_weak_value(CLEARED_WEAK_VALUE);
        WeakArrayList::set_maybe_object(
            list.arrow().arrow().arrow(),
            0,
            weak_ref,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        WeakArrayList::set_maybe_object(list.arrow().arrow().arrow(), 1, smi, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        WeakArrayList::set_maybe_object(
            list.arrow().arrow().arrow(),
            2,
            cleared_ref,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        WeakArrayList::set_maybe_object(
            list.arrow().arrow().arrow(),
            3,
            cleared_ref,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        WeakArrayList::set_length(list.arrow().arrow().arrow(), 5);
        WeakArrayList::compact(
            list.arrow().arrow().arrow(),
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"list->length().value()".as_ptr(),
                c"3u".as_ptr(),
                StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::length(
                    list.arrow().arrow().arrow(),
                )),
                &3,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/weakarraylist-unittest.cc".as_ptr(),
                        42,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"list->capacity().value()".as_ptr(),
                c"10u".as_ptr(),
                StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::capacity(
                    list.arrow().arrow().arrow(),
                )),
                &10,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/weakarraylist-unittest.cc".as_ptr(),
                        43,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static WEAK_ARRAY_LIST_TEST_COMPACT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_weak_array_list_test_compact_test_test_info() {
    *WEAK_ARRAY_LIST_TEST_COMPACT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWeakArrayListTestCompactTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WeakArrayListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Compact".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/weakarraylist-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    26,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/objects/weakarraylist-unittest.cc".as_ptr(),
                26,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/weakarraylist-unittest.cc".as_ptr(),
                26,
            ),
            UniquePtrWeakArrayListTestCompactTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WeakArrayListTestCompactTest>>(
                    TestFactoryImplVtable::<WeakArrayListTestCompactTest>::new_weak_array_list_test_compact_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WeakArrayListTestCompactTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const WEAK_ARRAY_LIST_TEST_COMPACT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakArrayListTestCompactTestVtable {
    pub destroy: unsafe fn(*mut WeakArrayListTestCompactTest),
    pub delete: unsafe fn(*mut WeakArrayListTestCompactTest),
    pub set_up: unsafe fn(*mut WeakArrayListTestCompactTest),
    pub tear_down: unsafe fn(*mut WeakArrayListTestCompactTest),
    pub test_body: unsafe fn(*mut WeakArrayListTestCompactTest),
    pub setup: unsafe fn(*mut WeakArrayListTestCompactTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WEAK_ARRAY_LIST_TEST_COMPACT_TEST_VTABLE: rt::Const<(rt::VTable<WeakArrayListTestCompactTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WeakArrayListTestCompactTestVtable {
            destroy: WeakArrayListTestCompactTest::destroy,
            delete: |p0| unsafe {
                WeakArrayListTestCompactTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: WeakArrayListTestCompactTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakArrayListTestOutOfPlaceCompactTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl WeakArrayListTestOutOfPlaceCompactTest {
    pub unsafe fn test_body(this: *mut Self) {
        let list = Factory::new_weak_array_list(
            Isolate::factory(WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            )),
            20,
            AllocationType::Young,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"list->length().value()".as_ptr(),
                c"0u".as_ptr(),
                StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::length(
                    list.arrow().arrow().arrow(),
                )),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/weakarraylist-unittest.cc".as_ptr(),
                        48,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"list->capacity().value()".as_ptr(),
                c"20u".as_ptr(),
                StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::capacity(
                    list.arrow().arrow().arrow(),
                )),
                &20,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/weakarraylist-unittest.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let some_object = FactoryBase::<Factory>::empty_fixed_array(Isolate::factory(WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::isolate(
            this as *const WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        )) as *mut FactoryBase<Factory>)
        .deref();
        let weak_ref = TaggedMaybeObject::from_tagged_weak::<FixedArray>(make_weak::<FixedArray>(some_object));
        let smi = TaggedMaybeObject::from_tagged_smi(Smi::from_int(0));
        let cleared_ref = TaggedMaybeObject::from_tagged_cleared_weak_value(CLEARED_WEAK_VALUE);
        WeakArrayList::set_maybe_object(
            list.arrow().arrow().arrow(),
            0,
            weak_ref,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        WeakArrayList::set_maybe_object(list.arrow().arrow().arrow(), 1, smi, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        WeakArrayList::set_maybe_object(
            list.arrow().arrow().arrow(),
            2,
            cleared_ref,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        WeakArrayList::set_maybe_object(list.arrow().arrow().arrow(), 3, smi, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        WeakArrayList::set_maybe_object(
            list.arrow().arrow().arrow(),
            4,
            cleared_ref,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        WeakArrayList::set_length(list.arrow().arrow().arrow(), 6);
        let compacted = Factory::compact_weak_array_list(
            Isolate::factory(WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            )),
            list,
            4,
            AllocationType::Young,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"list->length().value()".as_ptr(),
                c"6u".as_ptr(),
                StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::length(
                    list.arrow().arrow().arrow(),
                )),
                &6,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/weakarraylist-unittest.cc".as_ptr(),
                        64,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"compacted->length().value()".as_ptr(),
                c"4u".as_ptr(),
                StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::length(
                    compacted.arrow().arrow().arrow(),
                )),
                &4,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/weakarraylist-unittest.cc".as_ptr(),
                        65,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"compacted->capacity().value()".as_ptr(),
                c"4u".as_ptr(),
                StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::capacity(
                    compacted.arrow().arrow().arrow(),
                )),
                &4,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/weakarraylist-unittest.cc".as_ptr(),
                        66,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static WEAK_ARRAY_LIST_TEST_OUT_OF_PLACE_COMPACT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_weak_array_list_test_out_of_place_compact_test_test_info() {
    *WEAK_ARRAY_LIST_TEST_OUT_OF_PLACE_COMPACT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWeakArrayListTestOutOfPlaceCompactTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WeakArrayListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OutOfPlaceCompact".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/weakarraylist-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    46,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/objects/weakarraylist-unittest.cc".as_ptr(),
                46,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/weakarraylist-unittest.cc".as_ptr(),
                46,
            ),
            UniquePtrWeakArrayListTestOutOfPlaceCompactTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WeakArrayListTestOutOfPlaceCompactTest>>(TestFactoryImplVtable::<WeakArrayListTestOutOfPlaceCompactTest>::new_weak_array_list_test_out_of_place_compact_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WeakArrayListTestOutOfPlaceCompactTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const WEAK_ARRAY_LIST_TEST_OUT_OF_PLACE_COMPACT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakArrayListTestOutOfPlaceCompactTestVtable {
    pub destroy: unsafe fn(*mut WeakArrayListTestOutOfPlaceCompactTest),
    pub delete: unsafe fn(*mut WeakArrayListTestOutOfPlaceCompactTest),
    pub set_up: unsafe fn(*mut WeakArrayListTestOutOfPlaceCompactTest),
    pub tear_down: unsafe fn(*mut WeakArrayListTestOutOfPlaceCompactTest),
    pub test_body: unsafe fn(*mut WeakArrayListTestOutOfPlaceCompactTest),
    pub setup: unsafe fn(*mut WeakArrayListTestOutOfPlaceCompactTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WEAK_ARRAY_LIST_TEST_OUT_OF_PLACE_COMPACT_TEST_VTABLE: rt::Const<(
    rt::VTable<WeakArrayListTestOutOfPlaceCompactTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakArrayListTestOutOfPlaceCompactTestVtable {
        destroy: WeakArrayListTestOutOfPlaceCompactTest::destroy,
        delete: |p0| unsafe {
            WeakArrayListTestOutOfPlaceCompactTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WeakArrayListTestOutOfPlaceCompactTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
