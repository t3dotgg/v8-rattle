// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/constant-array-builder-unittest.cc

use crate::lib::memory::{
    UniquePtrConstantArrayBuilderTestAllocateAllEntriesTest,
    UniquePtrConstantArrayBuilderTestAllocateEntriesWithFixedReservationsTest,
    UniquePtrConstantArrayBuilderTestAllocateEntriesWithIdx8ReservationsTest,
    UniquePtrConstantArrayBuilderTestAllocateEntriesWithWideReservationsTest,
    UniquePtrConstantArrayBuilderTestGapFilledWhenLowReservationCommittedTest,
    UniquePtrConstantArrayBuilderTestGapNotFilledWhenLowReservationDiscardedTest,
    UniquePtrConstantArrayBuilderTestHolesWithUnusedReservationsTest,
    UniquePtrConstantArrayBuilderTestReservationsAtAllScalesTest, UniquePtrConstantArrayBuilderTestToFixedArrayTest,
    UniquePtrConstantArrayBuilderTestToLargeFixedArrayTest,
    UniquePtrConstantArrayBuilderTestToLargeFixedArrayWithReservationsTest, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::opaque::HeapObjectSizeTag;
use crate::src::ast::ast_value_factory::AstValueFactory;
use crate::src::base::logging::{
    check, check_eq, check_eq_2, check_eq_3, cmp_eq_impl_usize_2, cmp_ge_impl, cmp_le_impl_usize, cmp_ne_impl_object,
    v8_fatal,
};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::copies::base::logging::cmp_eq_impl_u32;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, handle};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::interpreter::bytecode_operands::OperandSize;
use crate::src::interpreter::constant_array_builder::ConstantArrayBuilder;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::casting::cast;
use crate::src::objects::fixed_array::{TaggedArrayBaseTrustedFixedArray, TrustedFixedArray};
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::hole::TheHole;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{TaggedObject, TaggedSmi};
use crate::test_::common::copies::src::base::logging::cmp_eq_impl_f64;
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_operand_size;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_constant_array_builder_test;
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixin, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable, WithZoneMixinTestWithIsolate,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilderTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl ConstantArrayBuilderTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) = &raw const CONSTANT_ARRAY_BUILDER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }

    pub const _8_BIT_CAPACITY: usize = ConstantArrayBuilder::_8_BIT_CAPACITY;

    pub const _16_BIT_CAPACITY: usize = ConstantArrayBuilder::_16_BIT_CAPACITY;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilderTestVtable {
    pub destroy: unsafe fn(*mut ConstantArrayBuilderTest),
    pub delete: unsafe fn(*mut ConstantArrayBuilderTest),
    pub set_up: unsafe fn(*mut ConstantArrayBuilderTest),
    pub tear_down: unsafe fn(*mut ConstantArrayBuilderTest),
    pub test_body: unsafe fn(*mut ConstantArrayBuilderTest),
    pub setup: unsafe fn(*mut ConstantArrayBuilderTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONSTANT_ARRAY_BUILDER_TEST_VTABLE: rt::Const<(rt::VTable<ConstantArrayBuilderTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConstantArrayBuilderTestVtable {
            destroy: ConstantArrayBuilderTest::destroy,
            delete: |p0| unsafe {
                ConstantArrayBuilderTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilderTestAllocateAllEntriesTest {
    pub base: ConstantArrayBuilderTest,
}

impl ConstantArrayBuilderTestAllocateAllEntriesTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            builder = ConstantArrayBuilder::construct(WithZoneMixinTestWithIsolate::zone(
                this as *mut WithZoneMixinTestWithIsolate
            ))
        );
        rt::object!(
            ast_factory = AstValueFactory::construct(
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
                Isolate::ast_string_constants(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )),
                HashSeed::from_isolate(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ))
            )
        );
        let mut i: usize = 0;
        while i < ConstantArrayBuilderTest::_16_BIT_CAPACITY {
            ConstantArrayBuilder::insert_f64(builder, i as f64 + 0.5);
            i += 1;
        }
        let _cmp = cmp_eq_impl_usize_2(ConstantArrayBuilder::size(builder), ConstantArrayBuilderTest::_16_BIT_CAPACITY);
        rt::check!(_cmp, v8_fatal, c"builder.size() == k16BitCapacity");
        AstValueFactory::internalize::<Isolate, Factory>(
            ast_factory,
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
        let mut i: usize = 0;
        while i < ConstantArrayBuilderTest::_16_BIT_CAPACITY {
            let _cmp = cmp_eq_impl_f64(
                HeapNumber::value(
                    cast::<Handle<Object>, Handle<HeapNumber>, HeapNumber, Object>(
                        ConstantArrayBuilder::at::<Isolate, Factory>(
                            builder,
                            i,
                            WithInternalIsolateMixin::<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >::isolate(
                                this as *const WithInternalIsolateMixin<
                                    WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >,
                                >,
                            ),
                        )
                        .to_handle_checked(),
                    )
                    .arrow()
                    .arrow(),
                ),
                i as f64 + 0.5,
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"Cast<HeapNumber>(builder.At(i, isolate()).ToHandleChecked())->value() == i + 0.5"
            );
            i += 1;
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConstantArrayBuilderTestAllocateAllEntriesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ConstantArrayBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AllocateAllEntries".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    35,
                );
                t_2.live()
            },
            get_type_id_constant_array_builder_test(),
            SuiteApiResolver::<ConstantArrayBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                35,
            ),
            SuiteApiResolver::<ConstantArrayBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                35,
            ),
            UniquePtrConstantArrayBuilderTestAllocateAllEntriesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ConstantArrayBuilderTestAllocateAllEntriesTest>>(TestFactoryImplVtable::<ConstantArrayBuilderTestAllocateAllEntriesTest>::new_constant_array_builder_test_allocate_all_entries_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConstantArrayBuilderTestAllocateAllEntriesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConstantArrayBuilderTest::construct(this as *mut ConstantArrayBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const CONSTANT_ARRAY_BUILDER_TEST_ALLOCATE_ALL_ENTRIES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConstantArrayBuilderTest::destroy(this as *mut ConstantArrayBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilderTestAllocateAllEntriesTestVtable {
    pub destroy: unsafe fn(*mut ConstantArrayBuilderTestAllocateAllEntriesTest),
    pub delete: unsafe fn(*mut ConstantArrayBuilderTestAllocateAllEntriesTest),
    pub set_up: unsafe fn(*mut ConstantArrayBuilderTestAllocateAllEntriesTest),
    pub tear_down: unsafe fn(*mut ConstantArrayBuilderTestAllocateAllEntriesTest),
    pub test_body: unsafe fn(*mut ConstantArrayBuilderTestAllocateAllEntriesTest),
    pub setup: unsafe fn(*mut ConstantArrayBuilderTestAllocateAllEntriesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONSTANT_ARRAY_BUILDER_TEST_ALLOCATE_ALL_ENTRIES_TEST_VTABLE: rt::Const<(
    rt::VTable<ConstantArrayBuilderTestAllocateAllEntriesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConstantArrayBuilderTestAllocateAllEntriesTestVtable {
        destroy: ConstantArrayBuilderTestAllocateAllEntriesTest::destroy,
        delete: |p0| unsafe {
            ConstantArrayBuilderTestAllocateAllEntriesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConstantArrayBuilderTestAllocateAllEntriesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilderTestToFixedArrayTest {
    pub base: ConstantArrayBuilderTest,
}

impl ConstantArrayBuilderTestToFixedArrayTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            builder = ConstantArrayBuilder::construct(WithZoneMixinTestWithIsolate::zone(
                this as *mut WithZoneMixinTestWithIsolate
            ))
        );
        for i in 0..NUMBER_OF_ELEMENTS {
            ConstantArrayBuilder::insert_f64(builder, i as f64 + 0.5);
        }
        let constant_array =
            DirectHandle::<TrustedFixedArray>::from_handle(ConstantArrayBuilder::to_fixed_array::<Isolate, Factory>(
                builder,
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
            ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"kNumberOfElements".as_ptr(),
                c"constant_array->length().value()".as_ptr(),
                NUMBER_OF_ELEMENTS_STATIC.p(),
                StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut TrustedFixedArrayBase::length(
                    constant_array.arrow().arrow().arrow() as *const TrustedFixedArrayBase,
                )),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                        59,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let mut i: u32 = 0;
        while i < NUMBER_OF_ELEMENTS {
            let actual = DirectHandle::<Object>::with_object_object(
                TaggedArrayBaseTrustedFixedArray::get(
                    constant_array.arrow().arrow().arrow() as *const TaggedArrayBaseTrustedFixedArray,
                    i,
                ),
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
            );
            let expected = DirectHandle::<Object>::from_handle(
                ConstantArrayBuilder::at::<Isolate, Factory>(
                    builder,
                    i as usize,
                    WithInternalIsolateMixin::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::isolate(
                        this as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    ),
                )
                .to_handle_checked(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<f64, f64>(
                    &raw mut gtest_ar,
                    c"Object::NumberValue(*expected)".as_ptr(),
                    c"Object::NumberValue(*actual)".as_ptr(),
                    &Object::number_value_object(expected.deref_object()),
                    &Object::number_value_object(actual.deref_object()),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = Message::shl::<u32>(
                            Message::shl_i8_array::<18>(t.live(), rt::literal(b"Failure at index \0")),
                            i,
                        ) as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                            63,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                    return;
                }
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static CONSTANT_ARRAY_BUILDER_TEST_TO_FIXED_ARRAY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_constant_array_builder_test_to_fixed_array_test_test_info() {
    *CONSTANT_ARRAY_BUILDER_TEST_TO_FIXED_ARRAY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConstantArrayBuilderTestToFixedArrayTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ConstantArrayBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ToFixedArray".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    51,
                );
                t_2.live()
            },
            get_type_id_constant_array_builder_test(),
            SuiteApiResolver::<ConstantArrayBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                51,
            ),
            SuiteApiResolver::<ConstantArrayBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                51,
            ),
            UniquePtrConstantArrayBuilderTestToFixedArrayTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ConstantArrayBuilderTestToFixedArrayTest>>(TestFactoryImplVtable::<ConstantArrayBuilderTestToFixedArrayTest>::new_constant_array_builder_test_to_fixed_array_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const NUMBER_OF_ELEMENTS: u32 = 37;

pub static NUMBER_OF_ELEMENTS_STATIC: rt::Const<u32> = rt::Const::new(NUMBER_OF_ELEMENTS);

impl ConstantArrayBuilderTestToFixedArrayTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConstantArrayBuilderTest::construct(this as *mut ConstantArrayBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const CONSTANT_ARRAY_BUILDER_TEST_TO_FIXED_ARRAY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConstantArrayBuilderTest::destroy(this as *mut ConstantArrayBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilderTestToFixedArrayTestVtable {
    pub destroy: unsafe fn(*mut ConstantArrayBuilderTestToFixedArrayTest),
    pub delete: unsafe fn(*mut ConstantArrayBuilderTestToFixedArrayTest),
    pub set_up: unsafe fn(*mut ConstantArrayBuilderTestToFixedArrayTest),
    pub tear_down: unsafe fn(*mut ConstantArrayBuilderTestToFixedArrayTest),
    pub test_body: unsafe fn(*mut ConstantArrayBuilderTestToFixedArrayTest),
    pub setup: unsafe fn(*mut ConstantArrayBuilderTestToFixedArrayTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONSTANT_ARRAY_BUILDER_TEST_TO_FIXED_ARRAY_TEST_VTABLE: rt::Const<(
    rt::VTable<ConstantArrayBuilderTestToFixedArrayTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConstantArrayBuilderTestToFixedArrayTestVtable {
        destroy: ConstantArrayBuilderTestToFixedArrayTest::destroy,
        delete: |p0| unsafe {
            ConstantArrayBuilderTestToFixedArrayTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConstantArrayBuilderTestToFixedArrayTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilderTestToLargeFixedArrayTest {
    pub base: ConstantArrayBuilderTest,
}

impl ConstantArrayBuilderTestToLargeFixedArrayTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            builder = ConstantArrayBuilder::construct(WithZoneMixinTestWithIsolate::zone(
                this as *mut WithZoneMixinTestWithIsolate
            ))
        );
        for i in 0..TEST_BODY_NUMBER_OF_ELEMENTS {
            ConstantArrayBuilder::insert_f64(builder, i as f64 + 0.5);
        }
        let constant_array =
            DirectHandle::<TrustedFixedArray>::from_handle(ConstantArrayBuilder::to_fixed_array::<Isolate, Factory>(
                builder,
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
            ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"kNumberOfElements".as_ptr(),
                c"constant_array->length().value()".as_ptr(),
                TEST_BODY_NUMBER_OF_ELEMENTS_STATIC.p(),
                StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut TrustedFixedArrayBase::length(
                    constant_array.arrow().arrow().arrow() as *const TrustedFixedArrayBase,
                )),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                        76,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let mut i: u32 = 0;
        while i < TEST_BODY_NUMBER_OF_ELEMENTS {
            let actual = DirectHandle::<Object>::with_object_object(
                TaggedArrayBaseTrustedFixedArray::get(
                    constant_array.arrow().arrow().arrow() as *const TaggedArrayBaseTrustedFixedArray,
                    i,
                ),
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
            );
            let expected = DirectHandle::<Object>::from_handle(
                ConstantArrayBuilder::at::<Isolate, Factory>(
                    builder,
                    i as usize,
                    WithInternalIsolateMixin::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::isolate(
                        this as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    ),
                )
                .to_handle_checked(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<f64, f64>(
                    &raw mut gtest_ar,
                    c"Object::NumberValue(*expected)".as_ptr(),
                    c"Object::NumberValue(*actual)".as_ptr(),
                    &Object::number_value_object(expected.deref_object()),
                    &Object::number_value_object(actual.deref_object()),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = Message::shl::<u32>(
                            Message::shl_i8_array::<18>(t.live(), rt::literal(b"Failure at index \0")),
                            i,
                        ) as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                            80,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                    return;
                }
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static CONSTANT_ARRAY_BUILDER_TEST_TO_LARGE_FIXED_ARRAY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_constant_array_builder_test_to_large_fixed_array_test_test_info() {
    *CONSTANT_ARRAY_BUILDER_TEST_TO_LARGE_FIXED_ARRAY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConstantArrayBuilderTestToLargeFixedArrayTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ConstantArrayBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ToLargeFixedArray".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    68,
                );
                t_2.live()
            },
            get_type_id_constant_array_builder_test(),
            SuiteApiResolver::<ConstantArrayBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                68,
            ),
            SuiteApiResolver::<ConstantArrayBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                68,
            ),
            UniquePtrConstantArrayBuilderTestToLargeFixedArrayTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ConstantArrayBuilderTestToLargeFixedArrayTest>>(TestFactoryImplVtable::<ConstantArrayBuilderTestToLargeFixedArrayTest>::new_constant_array_builder_test_to_large_fixed_array_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const TEST_BODY_NUMBER_OF_ELEMENTS: u32 = 37373;

pub static TEST_BODY_NUMBER_OF_ELEMENTS_STATIC: rt::Const<u32> = rt::Const::new(TEST_BODY_NUMBER_OF_ELEMENTS);

impl ConstantArrayBuilderTestToLargeFixedArrayTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConstantArrayBuilderTest::construct(this as *mut ConstantArrayBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const CONSTANT_ARRAY_BUILDER_TEST_TO_LARGE_FIXED_ARRAY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConstantArrayBuilderTest::destroy(this as *mut ConstantArrayBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilderTestToLargeFixedArrayTestVtable {
    pub destroy: unsafe fn(*mut ConstantArrayBuilderTestToLargeFixedArrayTest),
    pub delete: unsafe fn(*mut ConstantArrayBuilderTestToLargeFixedArrayTest),
    pub set_up: unsafe fn(*mut ConstantArrayBuilderTestToLargeFixedArrayTest),
    pub tear_down: unsafe fn(*mut ConstantArrayBuilderTestToLargeFixedArrayTest),
    pub test_body: unsafe fn(*mut ConstantArrayBuilderTestToLargeFixedArrayTest),
    pub setup: unsafe fn(*mut ConstantArrayBuilderTestToLargeFixedArrayTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONSTANT_ARRAY_BUILDER_TEST_TO_LARGE_FIXED_ARRAY_TEST_VTABLE: rt::Const<(
    rt::VTable<ConstantArrayBuilderTestToLargeFixedArrayTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConstantArrayBuilderTestToLargeFixedArrayTestVtable {
        destroy: ConstantArrayBuilderTestToLargeFixedArrayTest::destroy,
        delete: |p0| unsafe {
            ConstantArrayBuilderTestToLargeFixedArrayTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConstantArrayBuilderTestToLargeFixedArrayTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilderTestToLargeFixedArrayWithReservationsTest {
    pub base: ConstantArrayBuilderTest,
}

impl ConstantArrayBuilderTestToLargeFixedArrayWithReservationsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            builder = ConstantArrayBuilder::construct(WithZoneMixinTestWithIsolate::zone(
                this as *mut WithZoneMixinTestWithIsolate
            ))
        );
        rt::object!(
            ast_factory = AstValueFactory::construct(
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
                Isolate::ast_string_constants(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )),
                HashSeed::from_isolate(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ))
            )
        );
        for i in 0..CONSTANT_ARRAY_BUILDER_TEST_TO_LARGE_FIXED_ARRAY_WITH_RESERVATIONS_TEST_TEST_BODY_NUMBER_OF_ELEMENTS
        {
            ConstantArrayBuilder::commit_reserved_entry(
                builder,
                ConstantArrayBuilder::create_reserved_entry(builder, OperandSize::None),
                Smi::from_int(i as i32),
            );
        }
        AstValueFactory::internalize::<Isolate, Factory>(
            ast_factory,
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
        let constant_array =
            DirectHandle::<TrustedFixedArray>::from_handle(ConstantArrayBuilder::to_fixed_array::<Isolate, Factory>(
                builder,
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
            ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(&raw mut gtest_ar, c"kNumberOfElements".as_ptr(), c"constant_array->length().value()".as_ptr(), CONSTANT_ARRAY_BUILDER_TEST_TO_LARGE_FIXED_ARRAY_WITH_RESERVATIONS_TEST_TEST_BODY_NUMBER_OF_ELEMENTS_STATIC.p(), StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut TrustedFixedArrayBase::length(constant_array.arrow().arrow().arrow() as *const TrustedFixedArrayBase)));
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                        96,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let mut i: u32 = 0;
        while i < CONSTANT_ARRAY_BUILDER_TEST_TO_LARGE_FIXED_ARRAY_WITH_RESERVATIONS_TEST_TEST_BODY_NUMBER_OF_ELEMENTS {
            let actual = DirectHandle::<Object>::with_object_object(
                TaggedArrayBaseTrustedFixedArray::get(
                    constant_array.arrow().arrow().arrow() as *const TaggedArrayBaseTrustedFixedArray,
                    i,
                ),
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
            );
            let expected = DirectHandle::<Object>::from_handle(
                ConstantArrayBuilder::at::<Isolate, Factory>(
                    builder,
                    i as usize,
                    WithInternalIsolateMixin::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::isolate(
                        this as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    ),
                )
                .to_handle_checked(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<f64, f64>(
                    &raw mut gtest_ar,
                    c"Object::NumberValue(*expected)".as_ptr(),
                    c"Object::NumberValue(*actual)".as_ptr(),
                    &Object::number_value_object(expected.deref_object()),
                    &Object::number_value_object(actual.deref_object()),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = Message::shl::<u32>(
                            Message::shl_i8_array::<18>(t.live(), rt::literal(b"Failure at index \0")),
                            i,
                        ) as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                            100,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                    return;
                }
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static CONSTANT_ARRAY_BUILDER_TEST_TO_LARGE_FIXED_ARRAY_WITH_RESERVATIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_constant_array_builder_test_to_large_fixed_array_with_reservations_test_test_info() {
    *CONSTANT_ARRAY_BUILDER_TEST_TO_LARGE_FIXED_ARRAY_WITH_RESERVATIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConstantArrayBuilderTestToLargeFixedArrayWithReservationsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ConstantArrayBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ToLargeFixedArrayWithReservations".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    85,
                );
                t_2.live()
            },
            get_type_id_constant_array_builder_test(),
            SuiteApiResolver::<ConstantArrayBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                85,
            ),
            SuiteApiResolver::<ConstantArrayBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                85,
            ),
            UniquePtrConstantArrayBuilderTestToLargeFixedArrayWithReservationsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ConstantArrayBuilderTestToLargeFixedArrayWithReservationsTest>>(TestFactoryImplVtable::<ConstantArrayBuilderTestToLargeFixedArrayWithReservationsTest>::new_constant_array_builder_test_to_large_fixed_array_with_reservations_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const CONSTANT_ARRAY_BUILDER_TEST_TO_LARGE_FIXED_ARRAY_WITH_RESERVATIONS_TEST_TEST_BODY_NUMBER_OF_ELEMENTS: u32 =
    37373;

pub static CONSTANT_ARRAY_BUILDER_TEST_TO_LARGE_FIXED_ARRAY_WITH_RESERVATIONS_TEST_TEST_BODY_NUMBER_OF_ELEMENTS_STATIC: rt::Const<u32> = rt::Const::new(CONSTANT_ARRAY_BUILDER_TEST_TO_LARGE_FIXED_ARRAY_WITH_RESERVATIONS_TEST_TEST_BODY_NUMBER_OF_ELEMENTS);

impl ConstantArrayBuilderTestToLargeFixedArrayWithReservationsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConstantArrayBuilderTest::construct(this as *mut ConstantArrayBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const CONSTANT_ARRAY_BUILDER_TEST_TO_LARGE_FIXED_ARRAY_WITH_RESERVATIONS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConstantArrayBuilderTest::destroy(this as *mut ConstantArrayBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilderTestToLargeFixedArrayWithReservationsTestVtable {
    pub destroy: unsafe fn(*mut ConstantArrayBuilderTestToLargeFixedArrayWithReservationsTest),
    pub delete: unsafe fn(*mut ConstantArrayBuilderTestToLargeFixedArrayWithReservationsTest),
    pub set_up: unsafe fn(*mut ConstantArrayBuilderTestToLargeFixedArrayWithReservationsTest),
    pub tear_down: unsafe fn(*mut ConstantArrayBuilderTestToLargeFixedArrayWithReservationsTest),
    pub test_body: unsafe fn(*mut ConstantArrayBuilderTestToLargeFixedArrayWithReservationsTest),
    pub setup: unsafe fn(
        *mut ConstantArrayBuilderTestToLargeFixedArrayWithReservationsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONSTANT_ARRAY_BUILDER_TEST_TO_LARGE_FIXED_ARRAY_WITH_RESERVATIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<ConstantArrayBuilderTestToLargeFixedArrayWithReservationsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConstantArrayBuilderTestToLargeFixedArrayWithReservationsTestVtable {
        destroy: ConstantArrayBuilderTestToLargeFixedArrayWithReservationsTest::destroy,
        delete: |p0| unsafe {
            ConstantArrayBuilderTestToLargeFixedArrayWithReservationsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConstantArrayBuilderTestToLargeFixedArrayWithReservationsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilderTestAllocateEntriesWithIdx8ReservationsTest {
    pub base: ConstantArrayBuilderTest,
}

impl ConstantArrayBuilderTestAllocateEntriesWithIdx8ReservationsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut reserved: usize = 1;
        while reserved < ConstantArrayBuilderTest::_8_BIT_CAPACITY {
            {
                rt::object!(
                    builder = ConstantArrayBuilder::construct(WithZoneMixinTestWithIsolate::zone(
                        this as *mut WithZoneMixinTestWithIsolate
                    ))
                );
                rt::object!(
                    ast_factory = AstValueFactory::construct(
                        WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
                        Isolate::ast_string_constants(WithInternalIsolateMixin::<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >::isolate(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >
                        )),
                        HashSeed::from_isolate(WithInternalIsolateMixin::<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >::isolate(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >
                        ))
                    )
                );
                for _ in 0..reserved {
                    let operand_size = ConstantArrayBuilder::create_reserved_entry(builder, OperandSize::None);
                    let _cmp = cmp_eq_impl_operand_size(operand_size, OperandSize::Byte);
                    rt::check!(_cmp, v8_fatal, c"operand_size == OperandSize::kByte");
                }
                let mut i: usize = 0;
                while i < 2 * ConstantArrayBuilderTest::_8_BIT_CAPACITY {
                    ConstantArrayBuilder::commit_reserved_entry(
                        builder,
                        ConstantArrayBuilder::create_reserved_entry(builder, OperandSize::None),
                        Smi::from_int(i as i32),
                    );
                    if i.wrapping_add(reserved) < ConstantArrayBuilderTest::_8_BIT_CAPACITY {
                        let _cmp = cmp_le_impl_usize(
                            ConstantArrayBuilder::size(builder),
                            ConstantArrayBuilderTest::_8_BIT_CAPACITY,
                        );
                        rt::check!(_cmp, v8_fatal, c"builder.size() <= k8BitCapacity");
                        check_eq_3!(ConstantArrayBuilder::size(builder), i + 1, c"builder.size() == i + 1");
                    } else {
                        let _cmp =
                            cmp_ge_impl(ConstantArrayBuilder::size(builder), ConstantArrayBuilderTest::_8_BIT_CAPACITY);
                        rt::check!(_cmp, v8_fatal, c"builder.size() >= k8BitCapacity");
                        check_eq_3!(
                            ConstantArrayBuilder::size(builder),
                            i.wrapping_add(reserved).wrapping_add(1),
                            c"builder.size() == i + reserved + 1"
                        );
                    }
                    i += 1;
                }
                check_eq_3!(
                    ConstantArrayBuilder::size(builder),
                    (2 * ConstantArrayBuilderTest::_8_BIT_CAPACITY).wrapping_add(reserved),
                    c"builder.size() == 2 * k8BitCapacity + reserved"
                );
                // Commit reserved entries with duplicates and check size does not change.
                let duplicates_in_idx8_space =
                    reserved.min(ConstantArrayBuilderTest::_8_BIT_CAPACITY.wrapping_sub(reserved));
                for i in 0..duplicates_in_idx8_space {
                    ConstantArrayBuilder::commit_reserved_entry(builder, OperandSize::Byte, Smi::from_int(i as i32));
                }
                // Now make reservations, and commit them with unique entries.
                for _ in 0..duplicates_in_idx8_space {
                    let operand_size = ConstantArrayBuilder::create_reserved_entry(builder, OperandSize::None);
                    let _cmp = cmp_eq_impl_operand_size(operand_size, OperandSize::Byte);
                    rt::check!(_cmp, v8_fatal, c"operand_size == OperandSize::kByte");
                }
                for i in 0..duplicates_in_idx8_space {
                    let value = Smi::from_int((2 * ConstantArrayBuilderTest::_8_BIT_CAPACITY).wrapping_add(i) as i32);
                    let index = ConstantArrayBuilder::commit_reserved_entry(builder, OperandSize::Byte, value);
                    check_eq_3!(
                        index,
                        ConstantArrayBuilderTest::_8_BIT_CAPACITY.wrapping_sub(reserved).wrapping_add(i),
                        c"index == k8BitCapacity - reserved + i"
                    );
                }
                // Clear any remaining uncommited reservations.
                for _ in 0..reserved.wrapping_sub(duplicates_in_idx8_space) {
                    ConstantArrayBuilder::discard_reserved_entry(builder, OperandSize::Byte);
                }
                AstValueFactory::internalize::<Isolate, Factory>(
                    ast_factory,
                    WithInternalIsolateMixin::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::isolate(
                        this as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    ),
                );
                let constant_array =
                    DirectHandle::<TrustedFixedArray>::from_handle(ConstantArrayBuilder::to_fixed_array::<
                        Isolate,
                        Factory,
                    >(
                        builder,
                        WithInternalIsolateMixin::<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >::isolate(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >,
                        ),
                    ));
                check_eq_2!(
                    *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut TrustedFixedArrayBase::length(
                        constant_array.arrow().arrow().arrow() as *const TrustedFixedArrayBase
                    )),
                    (2 * ConstantArrayBuilderTest::_8_BIT_CAPACITY).wrapping_add(reserved) as u32,
                    c"constant_array->length().value() == static_cast<uint32_t>(2 * k8BitCapacity + reserved)"
                );
                // Check all committed values match expected
                let mut i: usize = 0;
                while i < ConstantArrayBuilderTest::_8_BIT_CAPACITY.wrapping_sub(reserved) {
                    let value = TaggedArrayBaseTrustedFixedArray::get(
                        constant_array.arrow().arrow().arrow() as *const TaggedArrayBaseTrustedFixedArray,
                        i as u32,
                    );
                    let smi = Smi::from_int(i as i32);
                    check!(
                        Object::same_value(value, TaggedObject::from_tagged_impl(smi.base)),
                        c"Object::SameValue(value, smi)"
                    );
                    i += 1;
                }
                let mut i = ConstantArrayBuilderTest::_8_BIT_CAPACITY;
                while i < (2 * ConstantArrayBuilderTest::_8_BIT_CAPACITY).wrapping_add(reserved) {
                    let value = TaggedArrayBaseTrustedFixedArray::get(
                        constant_array.arrow().arrow().arrow() as *const TaggedArrayBaseTrustedFixedArray,
                        i as u32,
                    );
                    let smi = Smi::from_int(i.wrapping_sub(reserved) as i32);
                    check!(
                        Object::same_value(value, TaggedObject::from_tagged_impl(smi.base)),
                        c"Object::SameValue(value, smi)"
                    );
                    i += 1;
                }
            }
            reserved = reserved.wrapping_mul(3);
        }
    }
}

pub static CONSTANT_ARRAY_BUILDER_TEST_ALLOCATE_ENTRIES_WITH_IDX8_RESERVATIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_constant_array_builder_test_allocate_entries_with_idx8_reservations_test_test_info() {
    *CONSTANT_ARRAY_BUILDER_TEST_ALLOCATE_ENTRIES_WITH_IDX8_RESERVATIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConstantArrayBuilderTestAllocateEntriesWithIdx8ReservationsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ConstantArrayBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AllocateEntriesWithIdx8Reservations".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    105,
                );
                t_2.live()
            },
            get_type_id_constant_array_builder_test(),
            SuiteApiResolver::<ConstantArrayBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                105,
            ),
            SuiteApiResolver::<ConstantArrayBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                105,
            ),
            UniquePtrConstantArrayBuilderTestAllocateEntriesWithIdx8ReservationsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ConstantArrayBuilderTestAllocateEntriesWithIdx8ReservationsTest>>(TestFactoryImplVtable::<ConstantArrayBuilderTestAllocateEntriesWithIdx8ReservationsTest>::new_constant_array_builder_test_allocate_entries_with_idx8_reservations_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConstantArrayBuilderTestAllocateEntriesWithIdx8ReservationsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConstantArrayBuilderTest::construct(this as *mut ConstantArrayBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const CONSTANT_ARRAY_BUILDER_TEST_ALLOCATE_ENTRIES_WITH_IDX8_RESERVATIONS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConstantArrayBuilderTest::destroy(this as *mut ConstantArrayBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilderTestAllocateEntriesWithIdx8ReservationsTestVtable {
    pub destroy: unsafe fn(*mut ConstantArrayBuilderTestAllocateEntriesWithIdx8ReservationsTest),
    pub delete: unsafe fn(*mut ConstantArrayBuilderTestAllocateEntriesWithIdx8ReservationsTest),
    pub set_up: unsafe fn(*mut ConstantArrayBuilderTestAllocateEntriesWithIdx8ReservationsTest),
    pub tear_down: unsafe fn(*mut ConstantArrayBuilderTestAllocateEntriesWithIdx8ReservationsTest),
    pub test_body: unsafe fn(*mut ConstantArrayBuilderTestAllocateEntriesWithIdx8ReservationsTest),
    pub setup: unsafe fn(
        *mut ConstantArrayBuilderTestAllocateEntriesWithIdx8ReservationsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONSTANT_ARRAY_BUILDER_TEST_ALLOCATE_ENTRIES_WITH_IDX8_RESERVATIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<ConstantArrayBuilderTestAllocateEntriesWithIdx8ReservationsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConstantArrayBuilderTestAllocateEntriesWithIdx8ReservationsTestVtable {
        destroy: ConstantArrayBuilderTestAllocateEntriesWithIdx8ReservationsTest::destroy,
        delete: |p0| unsafe {
            ConstantArrayBuilderTestAllocateEntriesWithIdx8ReservationsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConstantArrayBuilderTestAllocateEntriesWithIdx8ReservationsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilderTestAllocateEntriesWithWideReservationsTest {
    pub base: ConstantArrayBuilderTest,
}

impl ConstantArrayBuilderTestAllocateEntriesWithWideReservationsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut reserved: usize = 1;
        while reserved < ConstantArrayBuilderTest::_8_BIT_CAPACITY {
            {
                rt::object!(
                    builder = ConstantArrayBuilder::construct(WithZoneMixinTestWithIsolate::zone(
                        this as *mut WithZoneMixinTestWithIsolate
                    ))
                );
                rt::object!(
                    ast_factory = AstValueFactory::construct(
                        WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
                        Isolate::ast_string_constants(WithInternalIsolateMixin::<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >::isolate(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >
                        )),
                        HashSeed::from_isolate(WithInternalIsolateMixin::<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >::isolate(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >
                        ))
                    )
                );
                let mut i: usize = 0;
                while i < ConstantArrayBuilderTest::_8_BIT_CAPACITY {
                    ConstantArrayBuilder::commit_reserved_entry(
                        builder,
                        ConstantArrayBuilder::create_reserved_entry(builder, OperandSize::None),
                        Smi::from_int(i as i32),
                    );
                    check_eq_3!(ConstantArrayBuilder::size(builder), i + 1, c"builder.size() == i + 1");
                    i += 1;
                }
                for _ in 0..reserved {
                    let operand_size = ConstantArrayBuilder::create_reserved_entry(builder, OperandSize::None);
                    let _cmp = cmp_eq_impl_operand_size(operand_size, OperandSize::Short);
                    rt::check!(_cmp, v8_fatal, c"operand_size == OperandSize::kShort");
                    let _cmp = cmp_eq_impl_usize_2(
                        ConstantArrayBuilder::size(builder),
                        ConstantArrayBuilderTest::_8_BIT_CAPACITY,
                    );
                    rt::check!(_cmp, v8_fatal, c"builder.size() == k8BitCapacity");
                }
                for _ in 0..reserved {
                    ConstantArrayBuilder::discard_reserved_entry(builder, OperandSize::Short);
                    let _cmp = cmp_eq_impl_usize_2(
                        ConstantArrayBuilder::size(builder),
                        ConstantArrayBuilderTest::_8_BIT_CAPACITY,
                    );
                    rt::check!(_cmp, v8_fatal, c"builder.size() == k8BitCapacity");
                }
                for i in 0..reserved {
                    let operand_size = ConstantArrayBuilder::create_reserved_entry(builder, OperandSize::None);
                    let _cmp = cmp_eq_impl_operand_size(operand_size, OperandSize::Short);
                    rt::check!(_cmp, v8_fatal, c"operand_size == OperandSize::kShort");
                    ConstantArrayBuilder::commit_reserved_entry(builder, operand_size, Smi::from_int(i as i32));
                    let _cmp = cmp_eq_impl_usize_2(
                        ConstantArrayBuilder::size(builder),
                        ConstantArrayBuilderTest::_8_BIT_CAPACITY,
                    );
                    rt::check!(_cmp, v8_fatal, c"builder.size() == k8BitCapacity");
                }
                let mut i = ConstantArrayBuilderTest::_8_BIT_CAPACITY;
                while i < ConstantArrayBuilderTest::_8_BIT_CAPACITY + reserved {
                    let operand_size = ConstantArrayBuilder::create_reserved_entry(builder, OperandSize::None);
                    let _cmp = cmp_eq_impl_operand_size(operand_size, OperandSize::Short);
                    rt::check!(_cmp, v8_fatal, c"operand_size == OperandSize::kShort");
                    ConstantArrayBuilder::commit_reserved_entry(builder, operand_size, Smi::from_int(i as i32));
                    check_eq_3!(ConstantArrayBuilder::size(builder), i + 1, c"builder.size() == i + 1");
                    i += 1;
                }
                AstValueFactory::internalize::<Isolate, Factory>(
                    ast_factory,
                    WithInternalIsolateMixin::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::isolate(
                        this as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    ),
                );
                let constant_array =
                    DirectHandle::<TrustedFixedArray>::from_handle(ConstantArrayBuilder::to_fixed_array::<
                        Isolate,
                        Factory,
                    >(
                        builder,
                        WithInternalIsolateMixin::<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >::isolate(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >,
                        ),
                    ));
                check_eq_2!(
                    *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut TrustedFixedArrayBase::length(
                        constant_array.arrow().arrow().arrow() as *const TrustedFixedArrayBase
                    )),
                    (ConstantArrayBuilderTest::_8_BIT_CAPACITY + reserved) as u32,
                    c"constant_array->length().value() == static_cast<uint32_t>(k8BitCapacity + reserved)"
                );
                let mut i: usize = 0;
                while i < ConstantArrayBuilderTest::_8_BIT_CAPACITY + reserved {
                    let value = TaggedArrayBaseTrustedFixedArray::get(
                        constant_array.arrow().arrow().arrow() as *const TaggedArrayBaseTrustedFixedArray,
                        i as u32,
                    );
                    check!(
                        Object::same_value(
                            value,
                            FactoryBase::<Factory>::new_number_from_size(
                                Isolate::factory(WithInternalIsolateMixin::<
                                    WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >,
                                >::isolate(
                                    this as *const WithInternalIsolateMixin<
                                        WithIsolateScopeMixinVtable<
                                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                        >,
                                    >
                                )) as *mut FactoryBase<Factory>,
                                i
                            )
                            .deref_3()
                            .base
                        ),
                        c"Object::SameValue(value, *isolate()->factory()->NewNumberFromSize(i))"
                    );
                    i += 1;
                }
            }
            reserved *= 3;
        }
    }
}

pub static CONSTANT_ARRAY_BUILDER_TEST_ALLOCATE_ENTRIES_WITH_WIDE_RESERVATIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_constant_array_builder_test_allocate_entries_with_wide_reservations_test_test_info() {
    *CONSTANT_ARRAY_BUILDER_TEST_ALLOCATE_ENTRIES_WITH_WIDE_RESERVATIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConstantArrayBuilderTestAllocateEntriesWithWideReservationsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ConstantArrayBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AllocateEntriesWithWideReservations".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    173,
                );
                t_2.live()
            },
            get_type_id_constant_array_builder_test(),
            SuiteApiResolver::<ConstantArrayBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                173,
            ),
            SuiteApiResolver::<ConstantArrayBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                173,
            ),
            UniquePtrConstantArrayBuilderTestAllocateEntriesWithWideReservationsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ConstantArrayBuilderTestAllocateEntriesWithWideReservationsTest>>(TestFactoryImplVtable::<ConstantArrayBuilderTestAllocateEntriesWithWideReservationsTest>::new_constant_array_builder_test_allocate_entries_with_wide_reservations_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConstantArrayBuilderTestAllocateEntriesWithWideReservationsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConstantArrayBuilderTest::construct(this as *mut ConstantArrayBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const CONSTANT_ARRAY_BUILDER_TEST_ALLOCATE_ENTRIES_WITH_WIDE_RESERVATIONS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConstantArrayBuilderTest::destroy(this as *mut ConstantArrayBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilderTestAllocateEntriesWithWideReservationsTestVtable {
    pub destroy: unsafe fn(*mut ConstantArrayBuilderTestAllocateEntriesWithWideReservationsTest),
    pub delete: unsafe fn(*mut ConstantArrayBuilderTestAllocateEntriesWithWideReservationsTest),
    pub set_up: unsafe fn(*mut ConstantArrayBuilderTestAllocateEntriesWithWideReservationsTest),
    pub tear_down: unsafe fn(*mut ConstantArrayBuilderTestAllocateEntriesWithWideReservationsTest),
    pub test_body: unsafe fn(*mut ConstantArrayBuilderTestAllocateEntriesWithWideReservationsTest),
    pub setup: unsafe fn(
        *mut ConstantArrayBuilderTestAllocateEntriesWithWideReservationsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONSTANT_ARRAY_BUILDER_TEST_ALLOCATE_ENTRIES_WITH_WIDE_RESERVATIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<ConstantArrayBuilderTestAllocateEntriesWithWideReservationsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConstantArrayBuilderTestAllocateEntriesWithWideReservationsTestVtable {
        destroy: ConstantArrayBuilderTestAllocateEntriesWithWideReservationsTest::destroy,
        delete: |p0| unsafe {
            ConstantArrayBuilderTestAllocateEntriesWithWideReservationsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConstantArrayBuilderTestAllocateEntriesWithWideReservationsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilderTestGapFilledWhenLowReservationCommittedTest {
    pub base: ConstantArrayBuilderTest,
}

impl ConstantArrayBuilderTestGapFilledWhenLowReservationCommittedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            builder = ConstantArrayBuilder::construct(WithZoneMixinTestWithIsolate::zone(
                this as *mut WithZoneMixinTestWithIsolate
            ))
        );
        rt::object!(
            ast_factory = AstValueFactory::construct(
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
                Isolate::ast_string_constants(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )),
                HashSeed::from_isolate(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ))
            )
        );
        let mut i: usize = 0;
        while i < ConstantArrayBuilderTest::_8_BIT_CAPACITY {
            let operand_size = ConstantArrayBuilder::create_reserved_entry(builder, OperandSize::None);
            let _cmp = cmp_eq_impl_operand_size(OperandSize::Byte, operand_size);
            rt::check!(_cmp, v8_fatal, c"OperandSize::kByte == operand_size");
            let _cmp = cmp_eq_impl_u32(ConstantArrayBuilder::size(builder), 0);
            rt::check!(_cmp, v8_fatal, c"builder.size() == 0u");
            i += 1;
        }
        let mut i: usize = 0;
        while i < ConstantArrayBuilderTest::_8_BIT_CAPACITY {
            ConstantArrayBuilder::commit_reserved_entry(
                builder,
                ConstantArrayBuilder::create_reserved_entry(builder, OperandSize::None),
                Smi::from_int(i as i32),
            );
            check_eq_3!(
                ConstantArrayBuilder::size(builder),
                i + ConstantArrayBuilderTest::_8_BIT_CAPACITY + 1,
                c"builder.size() == i + k8BitCapacity + 1"
            );
            i += 1;
        }
        let mut i: usize = 0;
        while i < ConstantArrayBuilderTest::_8_BIT_CAPACITY {
            ConstantArrayBuilder::commit_reserved_entry(builder, OperandSize::Byte, Smi::from_int(i as i32));
            check_eq_3!(
                ConstantArrayBuilder::size(builder),
                2 * ConstantArrayBuilderTest::_8_BIT_CAPACITY,
                c"builder.size() == 2 * k8BitCapacity"
            );
            i += 1;
        }
        AstValueFactory::internalize::<Isolate, Factory>(
            ast_factory,
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
        let constant_array =
            DirectHandle::<TrustedFixedArray>::from_handle(ConstantArrayBuilder::to_fixed_array::<Isolate, Factory>(
                builder,
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
            ));
        check_eq_2!(
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut TrustedFixedArrayBase::length(
                constant_array.arrow().arrow().arrow() as *const TrustedFixedArrayBase
            )),
            (2 * ConstantArrayBuilderTest::_8_BIT_CAPACITY) as u32,
            c"constant_array->length().value() == static_cast<uint32_t>(2 * k8BitCapacity)"
        );
        let mut i: usize = 0;
        while i < ConstantArrayBuilderTest::_8_BIT_CAPACITY {
            let original = TaggedArrayBaseTrustedFixedArray::get(
                constant_array.arrow().arrow().arrow() as *const TaggedArrayBaseTrustedFixedArray,
                (ConstantArrayBuilderTest::_8_BIT_CAPACITY + i) as u32,
            );
            let duplicate = TaggedArrayBaseTrustedFixedArray::get(
                constant_array.arrow().arrow().arrow() as *const TaggedArrayBaseTrustedFixedArray,
                i as u32,
            );
            check!(Object::same_value(original, duplicate), c"Object::SameValue(original, duplicate)");
            let reference =
                DirectHandle::<Object>::from_direct_handle_number(FactoryBase::<Factory>::new_number_from_size(
                    Isolate::factory(WithInternalIsolateMixin::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::isolate(
                        this as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    )) as *mut FactoryBase<Factory>,
                    i,
                ));
            check!(Object::same_value(original, reference.deref_object()), c"Object::SameValue(original, *reference)");
            i += 1;
        }
    }
}

pub static CONSTANT_ARRAY_BUILDER_TEST_GAP_FILLED_WHEN_LOW_RESERVATION_COMMITTED_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_constant_array_builder_test_gap_filled_when_low_reservation_committed_test_test_info() {
    *CONSTANT_ARRAY_BUILDER_TEST_GAP_FILLED_WHEN_LOW_RESERVATION_COMMITTED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConstantArrayBuilderTestGapFilledWhenLowReservationCommittedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ConstantArrayBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GapFilledWhenLowReservationCommitted".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    220,
                );
                t_2.live()
            },
            get_type_id_constant_array_builder_test(),
            SuiteApiResolver::<ConstantArrayBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                220,
            ),
            SuiteApiResolver::<ConstantArrayBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                220,
            ),
            UniquePtrConstantArrayBuilderTestGapFilledWhenLowReservationCommittedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ConstantArrayBuilderTestGapFilledWhenLowReservationCommittedTest>>(TestFactoryImplVtable::<ConstantArrayBuilderTestGapFilledWhenLowReservationCommittedTest>::new_constant_array_builder_test_gap_filled_when_low_reservation_committed_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConstantArrayBuilderTestGapFilledWhenLowReservationCommittedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConstantArrayBuilderTest::construct(this as *mut ConstantArrayBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const CONSTANT_ARRAY_BUILDER_TEST_GAP_FILLED_WHEN_LOW_RESERVATION_COMMITTED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConstantArrayBuilderTest::destroy(this as *mut ConstantArrayBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilderTestGapFilledWhenLowReservationCommittedTestVtable {
    pub destroy: unsafe fn(*mut ConstantArrayBuilderTestGapFilledWhenLowReservationCommittedTest),
    pub delete: unsafe fn(*mut ConstantArrayBuilderTestGapFilledWhenLowReservationCommittedTest),
    pub set_up: unsafe fn(*mut ConstantArrayBuilderTestGapFilledWhenLowReservationCommittedTest),
    pub tear_down: unsafe fn(*mut ConstantArrayBuilderTestGapFilledWhenLowReservationCommittedTest),
    pub test_body: unsafe fn(*mut ConstantArrayBuilderTestGapFilledWhenLowReservationCommittedTest),
    pub setup: unsafe fn(
        *mut ConstantArrayBuilderTestGapFilledWhenLowReservationCommittedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONSTANT_ARRAY_BUILDER_TEST_GAP_FILLED_WHEN_LOW_RESERVATION_COMMITTED_TEST_VTABLE: rt::Const<(
    rt::VTable<ConstantArrayBuilderTestGapFilledWhenLowReservationCommittedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConstantArrayBuilderTestGapFilledWhenLowReservationCommittedTestVtable {
        destroy: ConstantArrayBuilderTestGapFilledWhenLowReservationCommittedTest::destroy,
        delete: |p0| unsafe {
            ConstantArrayBuilderTestGapFilledWhenLowReservationCommittedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConstantArrayBuilderTestGapFilledWhenLowReservationCommittedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilderTestGapNotFilledWhenLowReservationDiscardedTest {
    pub base: ConstantArrayBuilderTest,
}

impl ConstantArrayBuilderTestGapNotFilledWhenLowReservationDiscardedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            builder = ConstantArrayBuilder::construct(WithZoneMixinTestWithIsolate::zone(
                this as *mut WithZoneMixinTestWithIsolate
            ))
        );
        let mut i: usize = 0;
        while i < ConstantArrayBuilderTest::_8_BIT_CAPACITY {
            let operand_size = ConstantArrayBuilder::create_reserved_entry(builder, OperandSize::None);
            let _cmp = cmp_eq_impl_operand_size(OperandSize::Byte, operand_size);
            rt::check!(_cmp, v8_fatal, c"OperandSize::kByte == operand_size");
            let _cmp = cmp_eq_impl_u32(ConstantArrayBuilder::size(builder), 0);
            rt::check!(_cmp, v8_fatal, c"builder.size() == 0u");
            i += 1;
        }
        rt::local!(values, [f64; ConstantArrayBuilderTest::_8_BIT_CAPACITY]);
        for i in 0..ConstantArrayBuilderTest::_8_BIT_CAPACITY {
            *(values as *mut f64).add(i) = i as f64 + 0.5;
        }
        let mut i: usize = 0;
        while i < ConstantArrayBuilderTest::_8_BIT_CAPACITY {
            ConstantArrayBuilder::insert_f64(builder, *(values as *mut f64).add(i));
            check_eq_3!(
                ConstantArrayBuilder::size(builder),
                i + ConstantArrayBuilderTest::_8_BIT_CAPACITY + 1,
                c"builder.size() == i + k8BitCapacity + 1"
            );
            i += 1;
        }
        let mut i: usize = 0;
        while i < ConstantArrayBuilderTest::_8_BIT_CAPACITY {
            ConstantArrayBuilder::discard_reserved_entry(builder, OperandSize::Byte);
            ConstantArrayBuilder::insert_f64(builder, *(values as *mut f64).add(i));
            check_eq_3!(
                ConstantArrayBuilder::size(builder),
                2 * ConstantArrayBuilderTest::_8_BIT_CAPACITY,
                c"builder.size() == 2 * k8BitCapacity"
            );
            i += 1;
        }
        let mut i: usize = 0;
        while i < ConstantArrayBuilderTest::_8_BIT_CAPACITY {
            let reference = DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                Isolate::factory(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                )) as *mut FactoryBase<Factory>,
                i as f64 + 0.5,
            ));
            let original = DirectHandle::<Object>::from_handle(
                ConstantArrayBuilder::at::<Isolate, Factory>(
                    builder,
                    ConstantArrayBuilderTest::_8_BIT_CAPACITY + i,
                    WithInternalIsolateMixin::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::isolate(
                        this as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    ),
                )
                .to_handle_checked(),
            );
            check!(
                Object::same_value(original.deref_object(), reference.deref_object()),
                c"Object::SameValue(*original, *reference)"
            );
            let duplicate =
                MaybeDirectHandle::<Object>::from_maybe_handle(ConstantArrayBuilder::at::<Isolate, Factory>(
                    builder,
                    i,
                    WithInternalIsolateMixin::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::isolate(
                        this as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    ),
                ));
            check!(duplicate.is_null(), c"duplicate.is_null()");
            i += 1;
        }
    }
}

pub static CONSTANT_ARRAY_BUILDER_TEST_GAP_NOT_FILLED_WHEN_LOW_RESERVATION_DISCARDED_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_constant_array_builder_test_gap_not_filled_when_low_reservation_discarded_test_test_info() {
    *CONSTANT_ARRAY_BUILDER_TEST_GAP_NOT_FILLED_WHEN_LOW_RESERVATION_DISCARDED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConstantArrayBuilderTestGapNotFilledWhenLowReservationDiscardedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ConstantArrayBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GapNotFilledWhenLowReservationDiscarded".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    254,
                );
                t_2.live()
            },
            get_type_id_constant_array_builder_test(),
            SuiteApiResolver::<ConstantArrayBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                254,
            ),
            SuiteApiResolver::<ConstantArrayBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                254,
            ),
            UniquePtrConstantArrayBuilderTestGapNotFilledWhenLowReservationDiscardedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ConstantArrayBuilderTestGapNotFilledWhenLowReservationDiscardedTest>>(TestFactoryImplVtable::<ConstantArrayBuilderTestGapNotFilledWhenLowReservationDiscardedTest>::new_constant_array_builder_test_gap_not_filled_when_low_reservation_discarded_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConstantArrayBuilderTestGapNotFilledWhenLowReservationDiscardedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConstantArrayBuilderTest::construct(this as *mut ConstantArrayBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const CONSTANT_ARRAY_BUILDER_TEST_GAP_NOT_FILLED_WHEN_LOW_RESERVATION_DISCARDED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConstantArrayBuilderTest::destroy(this as *mut ConstantArrayBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilderTestGapNotFilledWhenLowReservationDiscardedTestVtable {
    pub destroy: unsafe fn(*mut ConstantArrayBuilderTestGapNotFilledWhenLowReservationDiscardedTest),
    pub delete: unsafe fn(*mut ConstantArrayBuilderTestGapNotFilledWhenLowReservationDiscardedTest),
    pub set_up: unsafe fn(*mut ConstantArrayBuilderTestGapNotFilledWhenLowReservationDiscardedTest),
    pub tear_down: unsafe fn(*mut ConstantArrayBuilderTestGapNotFilledWhenLowReservationDiscardedTest),
    pub test_body: unsafe fn(*mut ConstantArrayBuilderTestGapNotFilledWhenLowReservationDiscardedTest),
    pub setup: unsafe fn(
        *mut ConstantArrayBuilderTestGapNotFilledWhenLowReservationDiscardedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONSTANT_ARRAY_BUILDER_TEST_GAP_NOT_FILLED_WHEN_LOW_RESERVATION_DISCARDED_TEST_VTABLE: rt::Const<(
    rt::VTable<ConstantArrayBuilderTestGapNotFilledWhenLowReservationDiscardedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConstantArrayBuilderTestGapNotFilledWhenLowReservationDiscardedTestVtable {
        destroy: ConstantArrayBuilderTestGapNotFilledWhenLowReservationDiscardedTest::destroy,
        delete: |p0| unsafe {
            ConstantArrayBuilderTestGapNotFilledWhenLowReservationDiscardedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConstantArrayBuilderTestGapNotFilledWhenLowReservationDiscardedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilderTestHolesWithUnusedReservationsTest {
    pub base: ConstantArrayBuilderTest,
}

impl ConstantArrayBuilderTestHolesWithUnusedReservationsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            builder = ConstantArrayBuilder::construct(WithZoneMixinTestWithIsolate::zone(
                this as *mut WithZoneMixinTestWithIsolate
            ))
        );
        rt::object!(
            ast_factory = AstValueFactory::construct(
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
                Isolate::ast_string_constants(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )),
                HashSeed::from_isolate(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ))
            )
        );
        let mut i: u32 = 0;
        while i < *NUMBER_OF_HOLES.p() {
            let _cmp = cmp_eq_impl_operand_size(
                ConstantArrayBuilder::create_reserved_entry(builder, OperandSize::None),
                OperandSize::Byte,
            );
            rt::check!(_cmp, v8_fatal, c"builder.CreateReservedEntry() == OperandSize::kByte");
            i += 1;
        }
        // Values are placed before the reserved entries in the same slice.
        let mut i: u32 = 0;
        while i < (*_8_BIT_CAPACITY.p()).wrapping_sub(*NUMBER_OF_HOLES.p()) {
            check_eq_3!(
                ConstantArrayBuilder::insert_f64(builder, i as f64 + 0.5),
                i as usize,
                c"builder.Insert(i + 0.5) == static_cast<size_t>(i)"
            );
            i += 1;
        }
        // The next value is pushed into the next slice.
        let _cmp = cmp_eq_impl_u32(
            ConstantArrayBuilder::insert_f64(builder, *_8_BIT_CAPACITY.p() as f64 + 0.5),
            *_8_BIT_CAPACITY.p(),
        );
        rt::check!(_cmp, v8_fatal, c"builder.Insert(k8BitCapacity + 0.5) == k8BitCapacity");
        // Discard the reserved entries.
        let mut i: u32 = 0;
        while i < *NUMBER_OF_HOLES.p() {
            ConstantArrayBuilder::discard_reserved_entry(builder, OperandSize::Byte);
            i += 1;
        }
        AstValueFactory::internalize::<Isolate, Factory>(
            ast_factory,
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
        let constant_array =
            DirectHandle::<TrustedFixedArray>::from_handle(ConstantArrayBuilder::to_fixed_array::<Isolate, Factory>(
                builder,
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
            ));
        check_eq_2!(
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut TrustedFixedArrayBase::length(
                constant_array.arrow().arrow().arrow() as *const TrustedFixedArrayBase
            )),
            (*_8_BIT_CAPACITY.p()).wrapping_add(1),
            c"constant_array->length().value() == k8BitCapacity + 1"
        );
        let mut i = *NUMBER_OF_HOLES.p();
        while i < *_8_BIT_CAPACITY.p() {
            check!(
                Object::same_value(
                    TaggedArrayBaseTrustedFixedArray::get(
                        constant_array.arrow().arrow().arrow() as *const TaggedArrayBaseTrustedFixedArray,
                        i
                    ),
                    TaggedObject::from_tagged_impl(
                        FactoryBase::<Factory>::the_hole_value(Isolate::factory(WithInternalIsolateMixin::<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >::isolate(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >
                        )) as *mut FactoryBase<Factory>)
                        .deref()
                        .base
                        .base
                    )
                ),
                c"Object::SameValue(constant_array->get(i), *isolate()->factory()->the_hole_value())"
            );
            i += 1;
        }
        let _cmp = cmp_ne_impl_object::<TheHole>(
            TaggedArrayBaseTrustedFixedArray::get(
                constant_array.arrow().arrow().arrow() as *const TaggedArrayBaseTrustedFixedArray,
                (*NUMBER_OF_HOLES.p()).wrapping_sub(1),
            ),
            FactoryBase::<Factory>::the_hole_value(Isolate::factory(WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            )) as *mut FactoryBase<Factory>)
            .deref(),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"constant_array->get(kNumberOfHoles - 1) != *isolate()->factory()->the_hole_value()"
        );
        let _cmp = cmp_ne_impl_object::<TheHole>(
            TaggedArrayBaseTrustedFixedArray::get(
                constant_array.arrow().arrow().arrow() as *const TaggedArrayBaseTrustedFixedArray,
                *_8_BIT_CAPACITY.p(),
            ),
            FactoryBase::<Factory>::the_hole_value(Isolate::factory(WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            )) as *mut FactoryBase<Factory>)
            .deref(),
        );
        rt::check!(_cmp, v8_fatal, c"constant_array->get(k8BitCapacity) != *isolate()->factory()->the_hole_value()");
    }
}

pub static CONSTANT_ARRAY_BUILDER_TEST_HOLES_WITH_UNUSED_RESERVATIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_constant_array_builder_test_holes_with_unused_reservations_test_test_info() {
    *CONSTANT_ARRAY_BUILDER_TEST_HOLES_WITH_UNUSED_RESERVATIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConstantArrayBuilderTestHolesWithUnusedReservationsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ConstantArrayBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"HolesWithUnusedReservations".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    285,
                );
                t_2.live()
            },
            get_type_id_constant_array_builder_test(),
            SuiteApiResolver::<ConstantArrayBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                285,
            ),
            SuiteApiResolver::<ConstantArrayBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                285,
            ),
            UniquePtrConstantArrayBuilderTestHolesWithUnusedReservationsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ConstantArrayBuilderTestHolesWithUnusedReservationsTest>>(TestFactoryImplVtable::<ConstantArrayBuilderTestHolesWithUnusedReservationsTest>::new_constant_array_builder_test_holes_with_unused_reservations_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static NUMBER_OF_HOLES: rt::Global<u32> = rt::Global::new(128);

pub static _8_BIT_CAPACITY: rt::Global<u32> = rt::Global::new(ConstantArrayBuilder::_8_BIT_CAPACITY as u32);

impl ConstantArrayBuilderTestHolesWithUnusedReservationsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConstantArrayBuilderTest::construct(this as *mut ConstantArrayBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const CONSTANT_ARRAY_BUILDER_TEST_HOLES_WITH_UNUSED_RESERVATIONS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConstantArrayBuilderTest::destroy(this as *mut ConstantArrayBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilderTestHolesWithUnusedReservationsTestVtable {
    pub destroy: unsafe fn(*mut ConstantArrayBuilderTestHolesWithUnusedReservationsTest),
    pub delete: unsafe fn(*mut ConstantArrayBuilderTestHolesWithUnusedReservationsTest),
    pub set_up: unsafe fn(*mut ConstantArrayBuilderTestHolesWithUnusedReservationsTest),
    pub tear_down: unsafe fn(*mut ConstantArrayBuilderTestHolesWithUnusedReservationsTest),
    pub test_body: unsafe fn(*mut ConstantArrayBuilderTestHolesWithUnusedReservationsTest),
    pub setup:
        unsafe fn(*mut ConstantArrayBuilderTestHolesWithUnusedReservationsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONSTANT_ARRAY_BUILDER_TEST_HOLES_WITH_UNUSED_RESERVATIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<ConstantArrayBuilderTestHolesWithUnusedReservationsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConstantArrayBuilderTestHolesWithUnusedReservationsTestVtable {
        destroy: ConstantArrayBuilderTestHolesWithUnusedReservationsTest::destroy,
        delete: |p0| unsafe {
            ConstantArrayBuilderTestHolesWithUnusedReservationsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConstantArrayBuilderTestHolesWithUnusedReservationsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilderTestReservationsAtAllScalesTest {
    pub base: ConstantArrayBuilderTest,
}

impl ConstantArrayBuilderTestReservationsAtAllScalesTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            builder = ConstantArrayBuilder::construct(WithZoneMixinTestWithIsolate::zone(
                this as *mut WithZoneMixinTestWithIsolate
            ))
        );
        rt::object!(
            ast_factory = AstValueFactory::construct(
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
                Isolate::ast_string_constants(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )),
                HashSeed::from_isolate(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ))
            )
        );
        for _ in 0..256i32 {
            let _cmp = cmp_eq_impl_operand_size(
                ConstantArrayBuilder::create_reserved_entry(builder, OperandSize::None),
                OperandSize::Byte,
            );
            rt::check!(_cmp, v8_fatal, c"builder.CreateReservedEntry() == OperandSize::kByte");
        }
        for _ in 256..65536i32 {
            let _cmp = cmp_eq_impl_operand_size(
                ConstantArrayBuilder::create_reserved_entry(builder, OperandSize::None),
                OperandSize::Short,
            );
            rt::check!(_cmp, v8_fatal, c"builder.CreateReservedEntry() == OperandSize::kShort");
        }
        for _ in 65536..131072i32 {
            let _cmp = cmp_eq_impl_operand_size(
                ConstantArrayBuilder::create_reserved_entry(builder, OperandSize::None),
                OperandSize::Quad,
            );
            rt::check!(_cmp, v8_fatal, c"builder.CreateReservedEntry() == OperandSize::kQuad");
        }
        let _cmp = cmp_eq_impl_u32(
            ConstantArrayBuilder::commit_reserved_entry(builder, OperandSize::Byte, Smi::from_int(1)),
            0,
        );
        rt::check!(_cmp, v8_fatal, c"builder.CommitReservedEntry(OperandSize::kByte, Smi::FromInt(1)) == 0u");
        let _cmp = cmp_eq_impl_u32(
            ConstantArrayBuilder::commit_reserved_entry(builder, OperandSize::Short, Smi::from_int(2)),
            256,
        );
        rt::check!(_cmp, v8_fatal, c"builder.CommitReservedEntry(OperandSize::kShort, Smi::FromInt(2)) == 256u");
        let _cmp = cmp_eq_impl_u32(
            ConstantArrayBuilder::commit_reserved_entry(builder, OperandSize::Quad, Smi::from_int(3)),
            65536,
        );
        rt::check!(_cmp, v8_fatal, c"builder.CommitReservedEntry(OperandSize::kQuad, Smi::FromInt(3)) == 65536u");
        for _ in 1..256i32 {
            ConstantArrayBuilder::discard_reserved_entry(builder, OperandSize::Byte);
        }
        for _ in 257..65536i32 {
            ConstantArrayBuilder::discard_reserved_entry(builder, OperandSize::Short);
        }
        for _ in 65537..131072i32 {
            ConstantArrayBuilder::discard_reserved_entry(builder, OperandSize::Quad);
        }
        AstValueFactory::internalize::<Isolate, Factory>(
            ast_factory,
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
        let constant_array =
            DirectHandle::<TrustedFixedArray>::from_handle(ConstantArrayBuilder::to_fixed_array::<Isolate, Factory>(
                builder,
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
            ));
        let constant_array_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut TrustedFixedArrayBase::length(
            constant_array.arrow().arrow().arrow() as *const TrustedFixedArrayBase,
        ));
        check_eq_2!(constant_array_len, 65537, c"constant_array_len == 65537u");
        let mut count: i32 = 1;
        for i in 0..constant_array_len {
            let expected: DirectHandle<Object>;
            if i == 0 || i == 256 || i == 65536 {
                expected = DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                    Isolate::factory(WithInternalIsolateMixin::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::isolate(
                        this as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    )) as *mut FactoryBase<Factory>,
                    count as f64,
                ));
                count = count.wrapping_add(1);
            } else {
                expected = DirectHandle::<Object>::from_handle_the_hole(FactoryBase::<Factory>::the_hole_value(
                    Isolate::factory(WithInternalIsolateMixin::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::isolate(
                        this as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    )) as *mut FactoryBase<Factory>,
                ));
            }
            check!(
                Object::same_value(
                    TaggedArrayBaseTrustedFixedArray::get(
                        constant_array.arrow().arrow().arrow() as *const TaggedArrayBaseTrustedFixedArray,
                        i
                    ),
                    expected.deref_object()
                ),
                c"Object::SameValue(constant_array->get(i), *expected)"
            );
        }
    }
}

pub static CONSTANT_ARRAY_BUILDER_TEST_RESERVATIONS_AT_ALL_SCALES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_constant_array_builder_test_reservations_at_all_scales_test_test_info() {
    *CONSTANT_ARRAY_BUILDER_TEST_RESERVATIONS_AT_ALL_SCALES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConstantArrayBuilderTestReservationsAtAllScalesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ConstantArrayBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReservationsAtAllScales".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    320,
                );
                t_2.live()
            },
            get_type_id_constant_array_builder_test(),
            SuiteApiResolver::<ConstantArrayBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                320,
            ),
            SuiteApiResolver::<ConstantArrayBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                320,
            ),
            UniquePtrConstantArrayBuilderTestReservationsAtAllScalesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ConstantArrayBuilderTestReservationsAtAllScalesTest>>(TestFactoryImplVtable::<ConstantArrayBuilderTestReservationsAtAllScalesTest>::new_constant_array_builder_test_reservations_at_all_scales_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConstantArrayBuilderTestReservationsAtAllScalesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConstantArrayBuilderTest::construct(this as *mut ConstantArrayBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const CONSTANT_ARRAY_BUILDER_TEST_RESERVATIONS_AT_ALL_SCALES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConstantArrayBuilderTest::destroy(this as *mut ConstantArrayBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilderTestReservationsAtAllScalesTestVtable {
    pub destroy: unsafe fn(*mut ConstantArrayBuilderTestReservationsAtAllScalesTest),
    pub delete: unsafe fn(*mut ConstantArrayBuilderTestReservationsAtAllScalesTest),
    pub set_up: unsafe fn(*mut ConstantArrayBuilderTestReservationsAtAllScalesTest),
    pub tear_down: unsafe fn(*mut ConstantArrayBuilderTestReservationsAtAllScalesTest),
    pub test_body: unsafe fn(*mut ConstantArrayBuilderTestReservationsAtAllScalesTest),
    pub setup:
        unsafe fn(*mut ConstantArrayBuilderTestReservationsAtAllScalesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONSTANT_ARRAY_BUILDER_TEST_RESERVATIONS_AT_ALL_SCALES_TEST_VTABLE: rt::Const<(
    rt::VTable<ConstantArrayBuilderTestReservationsAtAllScalesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConstantArrayBuilderTestReservationsAtAllScalesTestVtable {
        destroy: ConstantArrayBuilderTestReservationsAtAllScalesTest::destroy,
        delete: |p0| unsafe {
            ConstantArrayBuilderTestReservationsAtAllScalesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConstantArrayBuilderTestReservationsAtAllScalesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilderTestAllocateEntriesWithFixedReservationsTest {
    pub base: ConstantArrayBuilderTest,
}

impl ConstantArrayBuilderTestAllocateEntriesWithFixedReservationsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            builder = ConstantArrayBuilder::construct(WithZoneMixinTestWithIsolate::zone(
                this as *mut WithZoneMixinTestWithIsolate
            ))
        );
        let mut i: usize = 0;
        while i < ConstantArrayBuilderTest::_16_BIT_CAPACITY {
            if i % 2 == 0 {
                check_eq_3!(i, ConstantArrayBuilder::insert_deferred(builder), c"i == builder.InsertDeferred()");
            } else {
                ConstantArrayBuilder::insert(builder, Smi::from_int(i as i32));
            }
            i += 1;
        }
        let _cmp = cmp_eq_impl_usize_2(ConstantArrayBuilder::size(builder), ConstantArrayBuilderTest::_16_BIT_CAPACITY);
        rt::check!(_cmp, v8_fatal, c"builder.size() == k16BitCapacity");
        // Check values before reserved entries are inserted.
        let mut i: usize = 0;
        while i < ConstantArrayBuilderTest::_16_BIT_CAPACITY {
            if i % 2 == 0 {
                // Check reserved values are null.
                let empty =
                    MaybeDirectHandle::<Object>::from_maybe_handle(ConstantArrayBuilder::at::<Isolate, Factory>(
                        builder,
                        i,
                        WithInternalIsolateMixin::<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >::isolate(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >,
                        ),
                    ));
                check!(empty.is_null(), c"empty.is_null()");
            } else {
                check_eq!(
                    cast::<TaggedObject, TaggedSmi, Smi, Object>(
                        ConstantArrayBuilder::at::<Isolate, Factory>(
                            builder,
                            i,
                            WithInternalIsolateMixin::<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >::isolate(
                                this as *const WithInternalIsolateMixin<
                                    WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >,
                                >
                            )
                        )
                        .to_handle_checked()
                        .deref_object()
                    )
                    .value(),
                    i as i32,
                    c"Cast<Smi>(*builder.At(i, isolate()).ToHandleChecked()).value() == static_cast<int>(i)"
                );
            }
            i += 1;
        }
        // Insert reserved entries.
        let mut i: usize = 0;
        while i < ConstantArrayBuilderTest::_16_BIT_CAPACITY {
            ConstantArrayBuilder::set_deferred_at(
                builder,
                i,
                Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(
                    Smi::from_int(i as i32),
                    WithInternalIsolateMixin::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::isolate(
                        this as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    ),
                )),
            );
            i += 2;
        }
        // Check values after reserved entries are inserted.
        let mut i: usize = 0;
        while i < ConstantArrayBuilderTest::_16_BIT_CAPACITY {
            check_eq!(
                cast::<TaggedObject, TaggedSmi, Smi, Object>(
                    ConstantArrayBuilder::at::<Isolate, Factory>(
                        builder,
                        i,
                        WithInternalIsolateMixin::<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >::isolate(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >
                        )
                    )
                    .to_handle_checked()
                    .deref_object()
                )
                .value(),
                i as i32,
                c"Cast<Smi>(*builder.At(i, isolate()).ToHandleChecked()).value() == static_cast<int>(i)"
            );
            i += 1;
        }
    }
}

pub static CONSTANT_ARRAY_BUILDER_TEST_ALLOCATE_ENTRIES_WITH_FIXED_RESERVATIONS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_constant_array_builder_test_allocate_entries_with_fixed_reservations_test_test_info() {
    *CONSTANT_ARRAY_BUILDER_TEST_ALLOCATE_ENTRIES_WITH_FIXED_RESERVATIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConstantArrayBuilderTestAllocateEntriesWithFixedReservationsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ConstantArrayBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AllocateEntriesWithFixedReservations".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    366,
                );
                t_2.live()
            },
            get_type_id_constant_array_builder_test(),
            SuiteApiResolver::<ConstantArrayBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                366,
            ),
            SuiteApiResolver::<ConstantArrayBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/constant-array-builder-unittest.cc".as_ptr(),
                366,
            ),
            UniquePtrConstantArrayBuilderTestAllocateEntriesWithFixedReservationsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ConstantArrayBuilderTestAllocateEntriesWithFixedReservationsTest>>(TestFactoryImplVtable::<ConstantArrayBuilderTestAllocateEntriesWithFixedReservationsTest>::new_constant_array_builder_test_allocate_entries_with_fixed_reservations_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConstantArrayBuilderTestAllocateEntriesWithFixedReservationsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConstantArrayBuilderTest::construct(this as *mut ConstantArrayBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const CONSTANT_ARRAY_BUILDER_TEST_ALLOCATE_ENTRIES_WITH_FIXED_RESERVATIONS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConstantArrayBuilderTest::destroy(this as *mut ConstantArrayBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilderTestAllocateEntriesWithFixedReservationsTestVtable {
    pub destroy: unsafe fn(*mut ConstantArrayBuilderTestAllocateEntriesWithFixedReservationsTest),
    pub delete: unsafe fn(*mut ConstantArrayBuilderTestAllocateEntriesWithFixedReservationsTest),
    pub set_up: unsafe fn(*mut ConstantArrayBuilderTestAllocateEntriesWithFixedReservationsTest),
    pub tear_down: unsafe fn(*mut ConstantArrayBuilderTestAllocateEntriesWithFixedReservationsTest),
    pub test_body: unsafe fn(*mut ConstantArrayBuilderTestAllocateEntriesWithFixedReservationsTest),
    pub setup: unsafe fn(
        *mut ConstantArrayBuilderTestAllocateEntriesWithFixedReservationsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONSTANT_ARRAY_BUILDER_TEST_ALLOCATE_ENTRIES_WITH_FIXED_RESERVATIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<ConstantArrayBuilderTestAllocateEntriesWithFixedReservationsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConstantArrayBuilderTestAllocateEntriesWithFixedReservationsTestVtable {
        destroy: ConstantArrayBuilderTestAllocateEntriesWithFixedReservationsTest::destroy,
        delete: |p0| unsafe {
            ConstantArrayBuilderTestAllocateEntriesWithFixedReservationsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConstantArrayBuilderTestAllocateEntriesWithFixedReservationsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
