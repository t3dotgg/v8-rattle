// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/weakarraylist-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrWeakArrayListTestCastMaybeObjectToUnionTest, UniquePtrWeakArrayListTestCompactTest,
    UniquePtrWeakArrayListTestOutOfPlaceCompactTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::common::globals::{AllocationType, HeapObjectReferenceType};
use crate::src::objects::casting::cast;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::maybe_object::CLEARED_WEAK_VALUE;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{TaggedUnion, TaggedUnionFixedArrayWeakSmi, Weak, make_weak};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::{MaybeObject, Union};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_internal_isolate_mixin;
use crate::test_::unittests::test_utils::InternalTestWithIsolate;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq_3, expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakArrayListTestCastMaybeObjectToUnionTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(WeakArrayListTestCastMaybeObjectToUnionTest, base: InternalTestWithIsolate);

impl WeakArrayListTestCastMaybeObjectToUnionTest {
    pub unsafe fn test_body(&self) {
        let weak =
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_weak(
                make_weak(self.isolate().factory().empty_fixed_array().deref()),
            );
        let smi =
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_smi(
                Smi::from_int(1),
            );
        let cleared = TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_cleared_weak_value(CLEARED_WEAK_VALUE);
        expect_true!(
            cast::<Union<Smi, Weak<FixedArray>>, MaybeObject, _, TaggedUnionFixedArrayWeakSmi>(weak)
                .base
                .is_weak_weak(),
            c"../../test/unittests/objects/weakarraylist-unittest.cc",
            c"Cast<Target>(weak).IsWeak()",
            21
        );
        expect_true!(
            cast::<Union<Smi, Weak<FixedArray>>, MaybeObject, _, TaggedUnionFixedArrayWeakSmi>(smi).base.is_smi(),
            c"../../test/unittests/objects/weakarraylist-unittest.cc",
            c"Cast<Target>(smi).IsSmi()",
            22
        );
        expect_true_2!(
            cast::<Union<Smi, Weak<FixedArray>>, MaybeObject, _, TaggedUnionFixedArrayWeakSmi>(cleared)
                .base
                .is_cleared_weak(),
            c"../../test/unittests/objects/weakarraylist-unittest.cc",
            c"Cast<Target>(cleared).IsCleared()",
            23
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WeakArrayListTest".p(), rt::zeroed!(allocator<i8>))).0), c"CastMaybeObjectToUnion".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/weakarraylist-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 14)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/objects/weakarraylist-unittest.cc".p(), 14), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/objects/weakarraylist-unittest.cc".p(), 14), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWeakArrayListTestCastMaybeObjectToUnionTest>(TestFactoryImpl::<WeakArrayListTestCastMaybeObjectToUnionTest>::new_weak_array_list_test_cast_maybe_object_to_union_test())).0).release().cast())
    };
}

impl WeakArrayListTestCastMaybeObjectToUnionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WEAK_ARRAY_LIST_TEST_CAST_MAYBE_OBJECT_TO_UNION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: WeakArrayListTestCastMaybeObjectToUnionTestVtable {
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
pub struct WeakArrayListTestCompactTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(WeakArrayListTestCompactTest, base: InternalTestWithIsolate);

impl WeakArrayListTestCompactTest {
    pub unsafe fn test_body(&self) {
        let list = self.isolate().factory().new_weak_array_list(10, AllocationType::Young);
        expect_eq_3!(
            Ptr::to(&mut list.length()).value_move(),
            Ptr::to(&mut 0),
            c"list->length().value()",
            c"0u",
            c"../../test/unittests/objects/weakarraylist-unittest.cc",
            28
        );
        expect_eq_3!(
            Ptr::to(&mut list.capacity()).value_move(),
            Ptr::to(&mut 10),
            c"list->capacity().value()",
            c"10u",
            c"../../test/unittests/objects/weakarraylist-unittest.cc",
            29
        );
        let some_object = self.isolate().factory().empty_fixed_array().deref();
        let weak_ref =
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_weak(
                make_weak(some_object),
            );
        let smi =
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_smi(
                Smi::from_int(0),
            );
        let cleared_ref = TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_cleared_weak_value(CLEARED_WEAK_VALUE);
        list.set_maybe_object(0, weak_ref, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        list.set_maybe_object(1, smi, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        list.set_maybe_object(2, cleared_ref, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        list.set_maybe_object(3, cleared_ref, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        list.set_length(5);
        list.compact(self.isolate());
        expect_eq_3!(
            Ptr::to(&mut list.length()).value_move(),
            Ptr::to(&mut 3),
            c"list->length().value()",
            c"3u",
            c"../../test/unittests/objects/weakarraylist-unittest.cc",
            42
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"list->capacity().value()".p(), c"10u".p(), Ptr::to(&mut list.capacity()).value_move(), Ptr::to(&mut 10)));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/objects/weakarraylist-unittest.cc".p(),
                    43,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static WEAK_ARRAY_LIST_TEST_COMPACT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_weak_array_list_test_compact_test_test_info() {
    *WEAK_ARRAY_LIST_TEST_COMPACT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"WeakArrayListTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Compact".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/objects/weakarraylist-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    26,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/weakarraylist-unittest.cc".p(),
                26,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/weakarraylist-unittest.cc".p(),
                26,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrWeakArrayListTestCompactTest>(
                    TestFactoryImpl::<WeakArrayListTestCompactTest>::new_weak_array_list_test_compact_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl WeakArrayListTestCompactTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WEAK_ARRAY_LIST_TEST_COMPACT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
        type_info: ptr::null(),
        slots: WeakArrayListTestCompactTestVtable {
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
pub struct WeakArrayListTestOutOfPlaceCompactTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(WeakArrayListTestOutOfPlaceCompactTest, base: InternalTestWithIsolate);

impl WeakArrayListTestOutOfPlaceCompactTest {
    pub unsafe fn test_body(&self) {
        let list = self.isolate().factory().new_weak_array_list(20, AllocationType::Young);
        expect_eq_3!(
            Ptr::to(&mut list.length()).value_move(),
            Ptr::to(&mut 0),
            c"list->length().value()",
            c"0u",
            c"../../test/unittests/objects/weakarraylist-unittest.cc",
            48
        );
        expect_eq_3!(
            Ptr::to(&mut list.capacity()).value_move(),
            Ptr::to(&mut 20),
            c"list->capacity().value()",
            c"20u",
            c"../../test/unittests/objects/weakarraylist-unittest.cc",
            49
        );
        let some_object = self.isolate().factory().empty_fixed_array().deref();
        let weak_ref =
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_weak(
                make_weak(some_object),
            );
        let smi =
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_smi(
                Smi::from_int(0),
            );
        let cleared_ref = TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_cleared_weak_value(CLEARED_WEAK_VALUE);
        list.set_maybe_object(0, weak_ref, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        list.set_maybe_object(1, smi, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        list.set_maybe_object(2, cleared_ref, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        list.set_maybe_object(3, smi, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        list.set_maybe_object(4, cleared_ref, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        list.set_length(6);
        let compacted = self.isolate().factory().compact_weak_array_list(list, 4, AllocationType::Young);
        expect_eq_3!(
            Ptr::to(&mut list.length()).value_move(),
            Ptr::to(&mut 6),
            c"list->length().value()",
            c"6u",
            c"../../test/unittests/objects/weakarraylist-unittest.cc",
            64
        );
        expect_eq_3!(
            Ptr::to(&mut compacted.length()).value_move(),
            Ptr::to(&mut 4),
            c"compacted->length().value()",
            c"4u",
            c"../../test/unittests/objects/weakarraylist-unittest.cc",
            65
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"compacted->capacity().value()".p(), c"4u".p(), Ptr::to(&mut compacted.capacity()).value_move(), Ptr::to(&mut 4)));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/objects/weakarraylist-unittest.cc".p(),
                    66,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static WEAK_ARRAY_LIST_TEST_OUT_OF_PLACE_COMPACT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_weak_array_list_test_out_of_place_compact_test_test_info() {
    *WEAK_ARRAY_LIST_TEST_OUT_OF_PLACE_COMPACT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WeakArrayListTest".p(), rt::zeroed!(allocator<i8>))).0), c"OutOfPlaceCompact".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/weakarraylist-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 46)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/objects/weakarraylist-unittest.cc".p(), 46), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/objects/weakarraylist-unittest.cc".p(), 46), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWeakArrayListTestOutOfPlaceCompactTest>(TestFactoryImpl::<WeakArrayListTestOutOfPlaceCompactTest>::new_weak_array_list_test_out_of_place_compact_test())).0).release().cast())
    };
}

impl WeakArrayListTestOutOfPlaceCompactTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WEAK_ARRAY_LIST_TEST_OUT_OF_PLACE_COMPACT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: WeakArrayListTestOutOfPlaceCompactTestVtable {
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
