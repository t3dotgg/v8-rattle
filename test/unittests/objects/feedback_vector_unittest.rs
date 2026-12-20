// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/feedback-vector-unittest.cc

use crate::include::v8_context::Context;
use crate::include::v8_data::Data;
use crate::include::v8_internal::WrappedIterator;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_object::Object;
use crate::include::v8_value::Value;
use crate::lib::memory::{
    UniquePtrFeedbackVectorTestDefineNamedOwnICTest, UniquePtrFeedbackVectorTestDefineNamedOwnInLiteralICTest,
    UniquePtrFeedbackVectorTestMaxLengthAndSizeForTest,
    UniquePtrFeedbackVectorTestReferenceContextAllocatesNoSlotsTest, UniquePtrFeedbackVectorTestVectorCallCountsTest,
    UniquePtrFeedbackVectorTestVectorCallFeedbackForArrayTest, UniquePtrFeedbackVectorTestVectorCallFeedbackTest,
    UniquePtrFeedbackVectorTestVectorCallICStateApplyTest, UniquePtrFeedbackVectorTestVectorCallICStatesTest,
    UniquePtrFeedbackVectorTestVectorCallSpeculationModeAndFeedbackContentTest,
    UniquePtrFeedbackVectorTestVectorConstructCountsTest, UniquePtrFeedbackVectorTestVectorICMetadataTest,
    UniquePtrFeedbackVectorTestVectorLoadGlobalICSlotSharingTest, UniquePtrFeedbackVectorTestVectorLoadICOnSmiTest,
    UniquePtrFeedbackVectorTestVectorLoadICStatesTest, UniquePtrFeedbackVectorTestVectorPolymorphicCallFeedbackTest,
    UniquePtrFeedbackVectorTestVectorSpeculationModeTest, UniquePtrFeedbackVectorTestVectorStoreICBasicTest,
    UniquePtrFeedbackVectorTestVectorStructureTest, allocator, default_delete, make_unique, unique_ptr,
};
use crate::lib::string::string;
use crate::src::api::api::Utils;
use crate::src::base::logging::{
    check, check_eq, cmp_eq_impl_heap_object, cmp_eq_impl_i32, cmp_eq_impl_i32_2, cmp_eq_impl_i32_usize,
    cmp_eq_impl_tagged, cmp_eq_impl_tagged_heap_object, cmp_eq_impl_union, v8_fatal,
};
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::common::globals::{
    CallFeedbackContent, HeapObjectReferenceType, InlineCacheState, SpeculationMode, TAGGED_SIZE,
};
use crate::src::copies::base::logging::cmp_eq_impl_inline_cache_state;
use crate::src::copies::base::small_vector::INLINE_SIZE_4;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, DirectHandleUnchecked, Handle, MapHandles, handle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::objects;
use crate::src::objects::casting::cast;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::{
    ClosureFeedbackCellArray, FeedbackMetadata, FeedbackNexus, FeedbackSlotKind, FeedbackVector, FeedbackVectorSpec,
    HEADER_SIZE_STATIC,
};
use crate::src::objects::heap_object::{HeapObject, is_feedback_cell_heap_object};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedUnion};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::{MaybeObject, Union3};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::utils::utils::FeedbackSlot;
use crate::src::zone::zone::Zone;
use crate::test_::shared::copies::src::base::logging::cmp_eq_impl_feedback_slot_kind;
use crate::test_::unittests::copies::src::base::logging::{
    cmp_eq_impl_call_feedback_content, cmp_eq_impl_feedback_slot, cmp_eq_impl_speculation_mode,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_feedback_vector_test;
use crate::test_::unittests::test_utils::{
    CountersMode, FeedbackVectorHelper, TestWithContext, TestWithIsolate, TestWithPlatform, WithIsolateMixin,
    new_feedback_vector,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatcherString;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTestAbortReason, ReturnSentinel, TestRole, make_death_test_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{always_true, make_and_register_test_info};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ForkingDeathTest, exited_unsuccessfully,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTest {
    pub base: TestWithContext,
}

impl FeedbackVectorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(FEEDBACK_VECTOR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }

    #[inline]
    pub unsafe fn get_function(this: *mut Self, name: *const i8) -> DirectHandle<JSFunction> {
        let mut v8_f = Object::get(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&TestWithContext::v8_context(
                this as *const TestWithContext,
            )))),
            TestWithContext::v8_context(this as *const TestWithContext),
            Local::<Value>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, name)),
        );
        let f = DirectHandle::<JSFunction>::from_handle(cast::<
            Handle<objects::Object>,
            Handle<JSFunction>,
            JSFunction,
            objects::Object,
        >(Utils::open_handle_data(Local::<Value>::deref(
            &MaybeLocal::<Value>::to_local_checked(&raw mut v8_f),
        ) as *const Data)));
        f
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTestVtable {
    pub destroy: unsafe fn(*mut FeedbackVectorTest),
    pub delete: unsafe fn(*mut FeedbackVectorTest),
    pub set_up: unsafe fn(*mut FeedbackVectorTest),
    pub tear_down: unsafe fn(*mut FeedbackVectorTest),
    pub test_body: unsafe fn(*mut FeedbackVectorTest),
    pub setup: unsafe fn(*mut FeedbackVectorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FEEDBACK_VECTOR_TEST_VTABLE: rt::Const<(rt::VTable<FeedbackVectorTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FeedbackVectorTestVtable {
            destroy: FeedbackVectorTest::destroy,
            delete: |p0| unsafe {
                FeedbackVectorTest::destroy(p0);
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
pub struct FeedbackVectorTestVectorStructureTest {
    pub base: FeedbackVectorTest,
}

impl FeedbackVectorTestVectorStructureTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<TestWithPlatform, { CountersMode::NoCounters as u32 }>,
        )));
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let factory = Isolate::factory(isolate);
        rt::object!(zone = Zone::construct(Isolate::allocator(isolate), c"TestBody".as_ptr()));
        let mut vector: Handle<FeedbackVector>;
        {
            rt::local!(one_slot = FeedbackVectorSpec::construct(zone));
            FeedbackVectorSpec::add_for_in_slot(one_slot);
            vector = new_feedback_vector(isolate, one_slot);
            rt::scoped!(FeedbackVectorHelper, helper = FeedbackVectorHelper::new(vector));
            check_eq!(1, FeedbackVectorHelper::slot_count(&raw const helper), c"1 == helper.slot_count()");
        }
        {
            rt::local!(one_icslot = FeedbackVectorSpec::construct(zone));
            FeedbackVectorSpec::add_call_ic_slot(one_icslot);
            vector = new_feedback_vector(isolate, one_icslot);
            rt::scoped!(FeedbackVectorHelper, helper = FeedbackVectorHelper::new(vector));
            check_eq!(1, FeedbackVectorHelper::slot_count(&raw const helper), c"1 == helper.slot_count()");
        }
        {
            rt::local!(spec_ = FeedbackVectorSpec::construct(zone));
            for _ in 0..3i32 {
                FeedbackVectorSpec::add_for_in_slot(spec_);
            }
            for _ in 0..5i32 {
                FeedbackVectorSpec::add_call_ic_slot(spec_);
            }
            vector = new_feedback_vector(isolate, spec_);
            rt::scoped!(FeedbackVectorHelper, helper = FeedbackVectorHelper::new(vector));
            check_eq!(8, FeedbackVectorHelper::slot_count(&raw const helper), c"8 == helper.slot_count()");
            let mut index = FeedbackVector::get_index(FeedbackVectorHelper::slot(&raw const helper, 0));
            let _cmp = cmp_eq_impl_feedback_slot(
                FeedbackVectorHelper::slot(&raw const helper, 0),
                FeedbackVector::to_slot(index as isize),
            );
            rt::check!(_cmp, v8_fatal, c"helper.slot(0) == vector->ToSlot(index)");
            index = FeedbackVector::get_index(FeedbackVectorHelper::slot(&raw const helper, 3));
            let _cmp = cmp_eq_impl_feedback_slot(
                FeedbackVectorHelper::slot(&raw const helper, 3),
                FeedbackVector::to_slot(index as isize),
            );
            rt::check!(_cmp, v8_fatal, c"helper.slot(3) == vector->ToSlot(index)");
            index = FeedbackVector::get_index(FeedbackVectorHelper::slot(&raw const helper, 7));
            check_eq!(
                3i32.wrapping_add(4i32.wrapping_mul(FeedbackMetadata::get_slot_size(FeedbackSlotKind::Call))),
                index,
                c"3 + 4 * FeedbackMetadata::GetSlotSize(FeedbackSlotKind::kCall) == index"
            );
            let _cmp = cmp_eq_impl_feedback_slot(
                FeedbackVectorHelper::slot(&raw const helper, 7),
                FeedbackVector::to_slot(index as isize),
            );
            rt::check!(_cmp, v8_fatal, c"helper.slot(7) == vector->ToSlot(index)");
            let _cmp = cmp_eq_impl_i32_2(
                3i32.wrapping_add(5i32.wrapping_mul(FeedbackMetadata::get_slot_size(FeedbackSlotKind::Call))),
                *SafeHeapObjectSize::value_move(&mut FeedbackVector::length(vector.arrow().arrow())),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"3 + 5 * FeedbackMetadata::GetSlotSize(FeedbackSlotKind::kCall) == vector->length().value()"
            );
        }
        {
            rt::local!(spec_ = FeedbackVectorSpec::construct(zone));
            FeedbackVectorSpec::add_for_in_slot(spec_);
            FeedbackVectorSpec::add_create_closure_parameter_count(spec_, 0);
            FeedbackVectorSpec::add_for_in_slot(spec_);
            vector = new_feedback_vector(isolate, spec_);
            let _helper = rt::scoped(FeedbackVectorHelper::new(vector));
            let cell = FeedbackVector::closure_feedback_cell(vector.arrow().arrow(), 0);
            let _cmp = cmp_eq_impl_union::<Union3<Undefined, FeedbackVector, ClosureFeedbackCellArray>, Undefined>(
                FeedbackCell::value(cell.arrow()),
                FactoryBase::<Factory>::undefined_value(factory as *mut FactoryBase<Factory>).deref(),
            );
            rt::check!(_cmp, v8_fatal, c"cell->value() == *factory->undefined_value()");
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"FeedbackVectorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"VectorStructure".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 29)).0, get_type_id_feedback_vector_test(), SuiteApiResolver::<FeedbackVectorTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(), 29), SuiteApiResolver::<FeedbackVectorTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(), 29), UniquePtrFeedbackVectorTestVectorStructureTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<FeedbackVectorTestVectorStructureTest>, UniquePtrFeedbackVectorTestVectorStructureTest>(TestFactoryImpl::<FeedbackVectorTestVectorStructureTest>::new_feedback_vector_test_vector_structure_test())).0) as *mut TestFactoryBase)
    };
}

impl FeedbackVectorTestVectorStructureTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FeedbackVectorTest::construct(this as *mut FeedbackVectorTest);
        *(this as *mut *const rt::Table) = rt::table!(FEEDBACK_VECTOR_TEST_VECTOR_STRUCTURE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FeedbackVectorTest::destroy(this as *mut FeedbackVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTestVectorStructureTestVtable {
    pub destroy: unsafe fn(*mut FeedbackVectorTestVectorStructureTest),
    pub delete: unsafe fn(*mut FeedbackVectorTestVectorStructureTest),
    pub set_up: unsafe fn(*mut FeedbackVectorTestVectorStructureTest),
    pub tear_down: unsafe fn(*mut FeedbackVectorTestVectorStructureTest),
    pub test_body: unsafe fn(*mut FeedbackVectorTestVectorStructureTest),
    pub setup: unsafe fn(*mut FeedbackVectorTestVectorStructureTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FEEDBACK_VECTOR_TEST_VECTOR_STRUCTURE_TEST_VTABLE: rt::Const<(
    rt::VTable<FeedbackVectorTestVectorStructureTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FeedbackVectorTestVectorStructureTestVtable {
        destroy: FeedbackVectorTestVectorStructureTest::destroy,
        delete: |p0| unsafe {
            FeedbackVectorTestVectorStructureTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FeedbackVectorTestVectorStructureTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// IC slots need an encoding to recognize what is in there.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTestVectorICMetadataTest {
    pub base: FeedbackVectorTest,
}

impl FeedbackVectorTestVectorICMetadataTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<TestWithPlatform, { CountersMode::NoCounters as u32 }>,
        )));
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        rt::object!(zone = Zone::construct(Isolate::allocator(isolate), c"TestBody".as_ptr()));
        rt::local!(spec_ = FeedbackVectorSpec::construct(zone));
        // Set metadata.
        for i in 0..40i32 {
            match i % 4 {
                0 => {
                    FeedbackVectorSpec::add_for_in_slot(spec_);
                }
                1 => {
                    FeedbackVectorSpec::add_call_ic_slot(spec_);
                }
                2 => {
                    FeedbackVectorSpec::add_load_ic_slot(spec_);
                }
                3 => {
                    FeedbackVectorSpec::add_keyed_load_ic_slot(spec_);
                }
                _ => {}
            }
        }
        let vector = new_feedback_vector(isolate, spec_);
        rt::scoped!(FeedbackVectorHelper, helper = FeedbackVectorHelper::new(vector));
        check_eq!(40, FeedbackVectorHelper::slot_count(&raw const helper), c"40 == helper.slot_count()");
        // Meanwhile set some feedback values and type feedback values to
        // verify the data structure remains intact.
        FeedbackVector::synchronized_set(
            vector.arrow().arrow(),
            FeedbackSlot::with_id(0),
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged::<
                FeedbackVector,
            >(vector.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // Verify the metadata is correctly set up from the spec.
        for i in 0..40i32 {
            let kind =
                FeedbackVector::get_kind(vector.arrow().arrow(), FeedbackVectorHelper::slot(&raw const helper, i));
            match i % 4 {
                0 => {
                    let _cmp = cmp_eq_impl_feedback_slot_kind(FeedbackSlotKind::ForIn, kind);
                    rt::check!(_cmp, v8_fatal, c"FeedbackSlotKind::kForIn == kind");
                }
                1 => {
                    let _cmp = cmp_eq_impl_feedback_slot_kind(FeedbackSlotKind::Call, kind);
                    rt::check!(_cmp, v8_fatal, c"FeedbackSlotKind::kCall == kind");
                }
                2 => {
                    let _cmp = cmp_eq_impl_feedback_slot_kind(FeedbackSlotKind::LoadProperty, kind);
                    rt::check!(_cmp, v8_fatal, c"FeedbackSlotKind::kLoadProperty == kind");
                }
                3 => {
                    let _cmp = cmp_eq_impl_feedback_slot_kind(FeedbackSlotKind::LoadKeyed, kind);
                    rt::check!(_cmp, v8_fatal, c"FeedbackSlotKind::kLoadKeyed == kind");
                }
                _ => {}
            }
        }
    }
}

pub static FEEDBACK_VECTOR_TEST_VECTOR_IC_METADATA_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_feedback_vector_test_vector_ic_metadata_test_test_info() {
    *FEEDBACK_VECTOR_TEST_VECTOR_IC_METADATA_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"FeedbackVectorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"VectorICMetadata".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 94)).0, get_type_id_feedback_vector_test(), SuiteApiResolver::<FeedbackVectorTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(), 94), SuiteApiResolver::<FeedbackVectorTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(), 94), UniquePtrFeedbackVectorTestVectorICMetadataTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<FeedbackVectorTestVectorICMetadataTest>, UniquePtrFeedbackVectorTestVectorICMetadataTest>(TestFactoryImpl::<FeedbackVectorTestVectorICMetadataTest>::new_feedback_vector_test_vector_ic_metadata_test())).0) as *mut TestFactoryBase)
    };
}

impl FeedbackVectorTestVectorICMetadataTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FeedbackVectorTest::construct(this as *mut FeedbackVectorTest);
        *(this as *mut *const rt::Table) = rt::table!(FEEDBACK_VECTOR_TEST_VECTOR_IC_METADATA_TEST_VTABLE);
        // IC slots need an encoding to recognize what is in there.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FeedbackVectorTest::destroy(this as *mut FeedbackVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTestVectorICMetadataTestVtable {
    pub destroy: unsafe fn(*mut FeedbackVectorTestVectorICMetadataTest),
    pub delete: unsafe fn(*mut FeedbackVectorTestVectorICMetadataTest),
    pub set_up: unsafe fn(*mut FeedbackVectorTestVectorICMetadataTest),
    pub tear_down: unsafe fn(*mut FeedbackVectorTestVectorICMetadataTest),
    pub test_body: unsafe fn(*mut FeedbackVectorTestVectorICMetadataTest),
    pub setup: unsafe fn(*mut FeedbackVectorTestVectorICMetadataTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FEEDBACK_VECTOR_TEST_VECTOR_IC_METADATA_TEST_VTABLE: rt::Const<(
    rt::VTable<FeedbackVectorTestVectorICMetadataTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FeedbackVectorTestVectorICMetadataTestVtable {
        destroy: FeedbackVectorTestVectorICMetadataTest::destroy,
        delete: |p0| unsafe {
            FeedbackVectorTestVectorICMetadataTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FeedbackVectorTestVectorICMetadataTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTestVectorCallICStatesTest {
    pub base: FeedbackVectorTest,
}

impl FeedbackVectorTestVectorCallICStatesTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !V8_FLAGS.use_ic.to_bool() {
            return;
        }
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<TestWithPlatform, { CountersMode::NoCounters as u32 }>,
        )));
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        // Make sure function f has a call that uses a type feedback slot.
        TestWithIsolate::try_run_js(
            this as *mut TestWithIsolate,
            c"function foo() { return 17; };%EnsureFeedbackVectorForFunction(f);function f(a) { a(); } f(foo);"
                .as_ptr(),
        );
        let f = FeedbackVectorTest::get_function(this as *mut FeedbackVectorTest, c"f".as_ptr());
        // There should be one IC.
        let feedback_vector =
            Handle::<FeedbackVector>::with_object(JSFunction::feedback_vector(f.arrow().arrow().arrow()), isolate);
        let slot = FeedbackSlot::with_id(0);
        rt::local!(nexus = FeedbackNexus::construct(isolate, feedback_vector, slot));
        let _cmp = cmp_eq_impl_inline_cache_state(InlineCacheState::MONOMORPHIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, v8_fatal, c"InlineCacheState::MONOMORPHIC == nexus.ic_state()");
        TestWithIsolate::try_run_js(this as *mut TestWithIsolate, c"f(function() { return 16; })".as_ptr());
        let _cmp = cmp_eq_impl_inline_cache_state(InlineCacheState::GENERIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, v8_fatal, c"InlineCacheState::GENERIC == nexus.ic_state()");
        // After a collection, state should remain GENERIC.
        TestWithIsolate::invoke_major_gc(this as *mut TestWithIsolate, std::ptr::null_mut::<Isolate>());
        let _cmp = cmp_eq_impl_inline_cache_state(InlineCacheState::GENERIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, v8_fatal, c"InlineCacheState::GENERIC == nexus.ic_state()");
    }
}

pub static FEEDBACK_VECTOR_TEST_VECTOR_CALL_IC_STATES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_feedback_vector_test_vector_call_ic_states_test_test_info() {
    *FEEDBACK_VECTOR_TEST_VECTOR_CALL_IC_STATES_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"FeedbackVectorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"VectorCallICStates".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 146)).0, get_type_id_feedback_vector_test(), SuiteApiResolver::<FeedbackVectorTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(), 146), SuiteApiResolver::<FeedbackVectorTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(), 146), UniquePtrFeedbackVectorTestVectorCallICStatesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<FeedbackVectorTestVectorCallICStatesTest>, UniquePtrFeedbackVectorTestVectorCallICStatesTest>(TestFactoryImpl::<FeedbackVectorTestVectorCallICStatesTest>::new_feedback_vector_test_vector_call_ic_states_test())).0) as *mut TestFactoryBase)
    };
}

impl FeedbackVectorTestVectorCallICStatesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FeedbackVectorTest::construct(this as *mut FeedbackVectorTest);
        *(this as *mut *const rt::Table) = rt::table!(FEEDBACK_VECTOR_TEST_VECTOR_CALL_IC_STATES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FeedbackVectorTest::destroy(this as *mut FeedbackVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTestVectorCallICStatesTestVtable {
    pub destroy: unsafe fn(*mut FeedbackVectorTestVectorCallICStatesTest),
    pub delete: unsafe fn(*mut FeedbackVectorTestVectorCallICStatesTest),
    pub set_up: unsafe fn(*mut FeedbackVectorTestVectorCallICStatesTest),
    pub tear_down: unsafe fn(*mut FeedbackVectorTestVectorCallICStatesTest),
    pub test_body: unsafe fn(*mut FeedbackVectorTestVectorCallICStatesTest),
    pub setup: unsafe fn(*mut FeedbackVectorTestVectorCallICStatesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FEEDBACK_VECTOR_TEST_VECTOR_CALL_IC_STATES_TEST_VTABLE: rt::Const<(
    rt::VTable<FeedbackVectorTestVectorCallICStatesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FeedbackVectorTestVectorCallICStatesTestVtable {
        destroy: FeedbackVectorTestVectorCallICStatesTest::destroy,
        delete: |p0| unsafe {
            FeedbackVectorTestVectorCallICStatesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FeedbackVectorTestVectorCallICStatesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Test the Call IC states transfer with Function.prototype.apply
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTestVectorCallICStateApplyTest {
    pub base: FeedbackVectorTest,
}

impl FeedbackVectorTestVectorCallICStateApplyTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !V8_FLAGS.use_ic.to_bool() {
            return;
        }
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<TestWithPlatform, { CountersMode::NoCounters as u32 }>,
        )));
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        // Make sure function f has a call that uses a type feedback slot.
        TestWithIsolate::try_run_js(this as *mut TestWithIsolate, c"var F;%EnsureFeedbackVectorForFunction(foo);function foo() { return F.apply(null, arguments); }F = Math.min;foo();".as_ptr());
        let foo = FeedbackVectorTest::get_function(this as *mut FeedbackVectorTest, c"foo".as_ptr());
        let f = FeedbackVectorTest::get_function(this as *mut FeedbackVectorTest, c"F".as_ptr());
        let feedback_vector =
            Handle::<FeedbackVector>::with_object(JSFunction::feedback_vector(foo.arrow().arrow().arrow()), isolate);
        let slot = FeedbackSlot::with_id(4);
        rt::local!(
            nexus = FeedbackNexus::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                feedback_vector,
                slot
            )
        );
        let _cmp = cmp_eq_impl_inline_cache_state(InlineCacheState::MONOMORPHIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, v8_fatal, c"InlineCacheState::MONOMORPHIC == nexus.ic_state()");
        let _cmp = cmp_eq_impl_call_feedback_content(
            CallFeedbackContent::Receiver,
            FeedbackNexus::get_call_feedback_content(nexus),
        );
        rt::check!(_cmp, v8_fatal, c"CallFeedbackContent::kReceiver == nexus.GetCallFeedbackContent()");
        let mut heap_object = TaggedHeapObject::new();
        check!(
            FeedbackNexus::get_feedback(nexus).base.get_heap_object_if_weak_weak(&raw mut heap_object),
            c"nexus.GetFeedback().GetHeapObjectIfWeak(&heap_object)"
        );
        let _cmp = cmp_eq_impl_tagged_heap_object::<JSFunction>(f.deref(), heap_object);
        rt::check!(_cmp, v8_fatal, c"*F == heap_object");
        TestWithIsolate::try_run_js(this as *mut TestWithIsolate, c"F = Math.max;foo();".as_ptr());
        let _cmp = cmp_eq_impl_inline_cache_state(InlineCacheState::MONOMORPHIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, v8_fatal, c"InlineCacheState::MONOMORPHIC == nexus.ic_state()");
        let _cmp = cmp_eq_impl_call_feedback_content(
            CallFeedbackContent::Target,
            FeedbackNexus::get_call_feedback_content(nexus),
        );
        rt::check!(_cmp, v8_fatal, c"CallFeedbackContent::kTarget == nexus.GetCallFeedbackContent()");
        check!(
            FeedbackNexus::get_feedback(nexus).base.get_heap_object_if_weak_weak(&raw mut heap_object),
            c"nexus.GetFeedback().GetHeapObjectIfWeak(&heap_object)"
        );
        let _cmp = cmp_eq_impl_tagged_heap_object::<JSFunction>(
            Isolate::function_prototype_apply(isolate).deref(),
            heap_object,
        );
        rt::check!(_cmp, v8_fatal, c"*isolate->function_prototype_apply() == heap_object");
        TestWithIsolate::try_run_js(
            this as *mut TestWithIsolate,
            c"F.apply = (function () { return; });foo();".as_ptr(),
        );
        let _cmp = cmp_eq_impl_inline_cache_state(InlineCacheState::GENERIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, v8_fatal, c"InlineCacheState::GENERIC == nexus.ic_state()");
    }
}

pub static FEEDBACK_VECTOR_TEST_VECTOR_CALL_IC_STATE_APPLY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_feedback_vector_test_vector_call_ic_state_apply_test_test_info() {
    *FEEDBACK_VECTOR_TEST_VECTOR_CALL_IC_STATE_APPLY_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"FeedbackVectorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"VectorCallICStateApply".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 174)).0, get_type_id_feedback_vector_test(), SuiteApiResolver::<FeedbackVectorTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(), 174), SuiteApiResolver::<FeedbackVectorTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(), 174), UniquePtrFeedbackVectorTestVectorCallICStateApplyTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<FeedbackVectorTestVectorCallICStateApplyTest>, UniquePtrFeedbackVectorTestVectorCallICStateApplyTest>(TestFactoryImpl::<FeedbackVectorTestVectorCallICStateApplyTest>::new_feedback_vector_test_vector_call_ic_state_apply_test())).0) as *mut TestFactoryBase)
    };
}

impl FeedbackVectorTestVectorCallICStateApplyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FeedbackVectorTest::construct(this as *mut FeedbackVectorTest);
        *(this as *mut *const rt::Table) = rt::table!(FEEDBACK_VECTOR_TEST_VECTOR_CALL_IC_STATE_APPLY_TEST_VTABLE);
        // Test the Call IC states transfer with Function.prototype.apply
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FeedbackVectorTest::destroy(this as *mut FeedbackVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTestVectorCallICStateApplyTestVtable {
    pub destroy: unsafe fn(*mut FeedbackVectorTestVectorCallICStateApplyTest),
    pub delete: unsafe fn(*mut FeedbackVectorTestVectorCallICStateApplyTest),
    pub set_up: unsafe fn(*mut FeedbackVectorTestVectorCallICStateApplyTest),
    pub tear_down: unsafe fn(*mut FeedbackVectorTestVectorCallICStateApplyTest),
    pub test_body: unsafe fn(*mut FeedbackVectorTestVectorCallICStateApplyTest),
    pub setup: unsafe fn(*mut FeedbackVectorTestVectorCallICStateApplyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FEEDBACK_VECTOR_TEST_VECTOR_CALL_IC_STATE_APPLY_TEST_VTABLE: rt::Const<(
    rt::VTable<FeedbackVectorTestVectorCallICStateApplyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FeedbackVectorTestVectorCallICStateApplyTestVtable {
        destroy: FeedbackVectorTestVectorCallICStateApplyTest::destroy,
        delete: |p0| unsafe {
            FeedbackVectorTestVectorCallICStateApplyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FeedbackVectorTestVectorCallICStateApplyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTestVectorCallFeedbackTest {
    pub base: FeedbackVectorTest,
}

impl FeedbackVectorTestVectorCallFeedbackTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !V8_FLAGS.use_ic.to_bool() {
            return;
        }
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<TestWithPlatform, { CountersMode::NoCounters as u32 }>,
        )));
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        // Make sure function f has a call that uses a type feedback slot.
        TestWithIsolate::try_run_js(
            this as *mut TestWithIsolate,
            c"function foo() { return 17; }%EnsureFeedbackVectorForFunction(f);function f(a) { a(); } f(foo);".as_ptr(),
        );
        let f = FeedbackVectorTest::get_function(this as *mut FeedbackVectorTest, c"f".as_ptr());
        let foo = FeedbackVectorTest::get_function(this as *mut FeedbackVectorTest, c"foo".as_ptr());
        // There should be one IC.
        let feedback_vector =
            Handle::<FeedbackVector>::with_object(JSFunction::feedback_vector(f.arrow().arrow().arrow()), isolate);
        let slot = FeedbackSlot::with_id(0);
        rt::local!(
            nexus = FeedbackNexus::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                feedback_vector,
                slot
            )
        );
        let _cmp = cmp_eq_impl_inline_cache_state(InlineCacheState::MONOMORPHIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, v8_fatal, c"InlineCacheState::MONOMORPHIC == nexus.ic_state()");
        let mut heap_object = TaggedHeapObject::new();
        check!(
            FeedbackNexus::get_feedback(nexus).base.get_heap_object_if_weak_weak(&raw mut heap_object),
            c"nexus.GetFeedback().GetHeapObjectIfWeak(&heap_object)"
        );
        let _cmp = cmp_eq_impl_tagged_heap_object::<JSFunction>(foo.deref(), heap_object);
        rt::check!(_cmp, v8_fatal, c"*foo == heap_object");
        TestWithIsolate::invoke_major_gc(this as *mut TestWithIsolate, std::ptr::null_mut::<Isolate>());
        // It should stay monomorphic even after a GC.
        let _cmp = cmp_eq_impl_inline_cache_state(InlineCacheState::MONOMORPHIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, v8_fatal, c"InlineCacheState::MONOMORPHIC == nexus.ic_state()");
    }
}

pub static FEEDBACK_VECTOR_TEST_VECTOR_CALL_FEEDBACK_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_feedback_vector_test_vector_call_feedback_test_test_info() {
    *FEEDBACK_VECTOR_TEST_VECTOR_CALL_FEEDBACK_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"FeedbackVectorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"VectorCallFeedback".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 213)).0, get_type_id_feedback_vector_test(), SuiteApiResolver::<FeedbackVectorTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(), 213), SuiteApiResolver::<FeedbackVectorTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(), 213), UniquePtrFeedbackVectorTestVectorCallFeedbackTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<FeedbackVectorTestVectorCallFeedbackTest>, UniquePtrFeedbackVectorTestVectorCallFeedbackTest>(TestFactoryImpl::<FeedbackVectorTestVectorCallFeedbackTest>::new_feedback_vector_test_vector_call_feedback_test())).0) as *mut TestFactoryBase)
    };
}

impl FeedbackVectorTestVectorCallFeedbackTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FeedbackVectorTest::construct(this as *mut FeedbackVectorTest);
        *(this as *mut *const rt::Table) = rt::table!(FEEDBACK_VECTOR_TEST_VECTOR_CALL_FEEDBACK_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FeedbackVectorTest::destroy(this as *mut FeedbackVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTestVectorCallFeedbackTestVtable {
    pub destroy: unsafe fn(*mut FeedbackVectorTestVectorCallFeedbackTest),
    pub delete: unsafe fn(*mut FeedbackVectorTestVectorCallFeedbackTest),
    pub set_up: unsafe fn(*mut FeedbackVectorTestVectorCallFeedbackTest),
    pub tear_down: unsafe fn(*mut FeedbackVectorTestVectorCallFeedbackTest),
    pub test_body: unsafe fn(*mut FeedbackVectorTestVectorCallFeedbackTest),
    pub setup: unsafe fn(*mut FeedbackVectorTestVectorCallFeedbackTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FEEDBACK_VECTOR_TEST_VECTOR_CALL_FEEDBACK_TEST_VTABLE: rt::Const<(
    rt::VTable<FeedbackVectorTestVectorCallFeedbackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FeedbackVectorTestVectorCallFeedbackTestVtable {
        destroy: FeedbackVectorTestVectorCallFeedbackTest::destroy,
        delete: |p0| unsafe {
            FeedbackVectorTestVectorCallFeedbackTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FeedbackVectorTestVectorCallFeedbackTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTestVectorPolymorphicCallFeedbackTest {
    pub base: FeedbackVectorTest,
}

impl FeedbackVectorTestVectorPolymorphicCallFeedbackTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !V8_FLAGS.use_ic.to_bool() {
            return;
        }
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).lazy_feedback_allocation, false);
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<TestWithPlatform, { CountersMode::NoCounters as u32 }>,
        )));
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        // Make sure the call feedback of a() in f() becomes polymorphic.
        TestWithIsolate::try_run_js(this as *mut TestWithIsolate, c"function foo_maker() { return () => { return 17; } }a_foo = foo_maker();function f(a) { a(); } f(foo_maker());f(foo_maker());".as_ptr());
        let f = FeedbackVectorTest::get_function(this as *mut FeedbackVectorTest, c"f".as_ptr());
        let a_foo = FeedbackVectorTest::get_function(this as *mut FeedbackVectorTest, c"a_foo".as_ptr());
        // There should be one IC.
        let feedback_vector =
            Handle::<FeedbackVector>::with_object(JSFunction::feedback_vector(f.arrow().arrow().arrow()), isolate);
        let slot = FeedbackSlot::with_id(0);
        rt::local!(
            nexus = FeedbackNexus::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                feedback_vector,
                slot
            )
        );
        let _cmp = cmp_eq_impl_inline_cache_state(InlineCacheState::POLYMORPHIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, v8_fatal, c"InlineCacheState::POLYMORPHIC == nexus.ic_state()");
        let mut heap_object = TaggedHeapObject::new();
        check!(
            FeedbackNexus::get_feedback(nexus).base.get_heap_object_if_weak_weak(&raw mut heap_object),
            c"nexus.GetFeedback().GetHeapObjectIfWeak(&heap_object)"
        );
        check!(is_feedback_cell_heap_object(heap_object), c"IsFeedbackCell(heap_object)");
        // Ensure this is the feedback cell for the closure returned by
        // foo_maker.
        let _cmp = cmp_eq_impl_heap_object::<FeedbackCell>(
            heap_object,
            JSFunction::raw_feedback_cell(a_foo.arrow().arrow().arrow()),
        );
        rt::check!(_cmp, v8_fatal, c"heap_object == a_foo->raw_feedback_cell()");
    }
}

pub static FEEDBACK_VECTOR_TEST_VECTOR_POLYMORPHIC_CALL_FEEDBACK_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_feedback_vector_test_vector_polymorphic_call_feedback_test_test_info() {
    *FEEDBACK_VECTOR_TEST_VECTOR_POLYMORPHIC_CALL_FEEDBACK_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"FeedbackVectorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"VectorPolymorphicCallFeedback".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                242,
            ))
            .0,
            get_type_id_feedback_vector_test(),
            SuiteApiResolver::<FeedbackVectorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                242,
            ),
            SuiteApiResolver::<FeedbackVectorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                242,
            ),
            UniquePtrFeedbackVectorTestVectorPolymorphicCallFeedbackTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<FeedbackVectorTestVectorPolymorphicCallFeedbackTest>,
                    UniquePtrFeedbackVectorTestVectorPolymorphicCallFeedbackTest,
                >(TestFactoryImpl::<
                    FeedbackVectorTestVectorPolymorphicCallFeedbackTest,
                >::new_feedback_vector_test_vector_polymorphic_call_feedback_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl FeedbackVectorTestVectorPolymorphicCallFeedbackTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FeedbackVectorTest::construct(this as *mut FeedbackVectorTest);
        *(this as *mut *const rt::Table) =
            rt::table!(FEEDBACK_VECTOR_TEST_VECTOR_POLYMORPHIC_CALL_FEEDBACK_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FeedbackVectorTest::destroy(this as *mut FeedbackVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTestVectorPolymorphicCallFeedbackTestVtable {
    pub destroy: unsafe fn(*mut FeedbackVectorTestVectorPolymorphicCallFeedbackTest),
    pub delete: unsafe fn(*mut FeedbackVectorTestVectorPolymorphicCallFeedbackTest),
    pub set_up: unsafe fn(*mut FeedbackVectorTestVectorPolymorphicCallFeedbackTest),
    pub tear_down: unsafe fn(*mut FeedbackVectorTestVectorPolymorphicCallFeedbackTest),
    pub test_body: unsafe fn(*mut FeedbackVectorTestVectorPolymorphicCallFeedbackTest),
    pub setup:
        unsafe fn(*mut FeedbackVectorTestVectorPolymorphicCallFeedbackTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FEEDBACK_VECTOR_TEST_VECTOR_POLYMORPHIC_CALL_FEEDBACK_TEST_VTABLE: rt::Const<(
    rt::VTable<FeedbackVectorTestVectorPolymorphicCallFeedbackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FeedbackVectorTestVectorPolymorphicCallFeedbackTestVtable {
        destroy: FeedbackVectorTestVectorPolymorphicCallFeedbackTest::destroy,
        delete: |p0| unsafe {
            FeedbackVectorTestVectorPolymorphicCallFeedbackTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FeedbackVectorTestVectorPolymorphicCallFeedbackTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTestVectorCallFeedbackForArrayTest {
    pub base: FeedbackVectorTest,
}

impl FeedbackVectorTestVectorCallFeedbackForArrayTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !V8_FLAGS.use_ic.to_bool() {
            return;
        }
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<TestWithPlatform, { CountersMode::NoCounters as u32 }>,
        )));
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        // Make sure function f has a call that uses a type feedback slot.
        TestWithIsolate::try_run_js(
            this as *mut TestWithIsolate,
            c"function f(a) { a(); };%EnsureFeedbackVectorForFunction(f);f(Array);".as_ptr(),
        );
        let f = FeedbackVectorTest::get_function(this as *mut FeedbackVectorTest, c"f".as_ptr());
        // There should be one IC.
        let feedback_vector =
            Handle::<FeedbackVector>::with_object(JSFunction::feedback_vector(f.arrow().arrow().arrow()), isolate);
        let slot = FeedbackSlot::with_id(0);
        rt::local!(
            nexus = FeedbackNexus::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                feedback_vector,
                slot
            )
        );
        let _cmp = cmp_eq_impl_inline_cache_state(InlineCacheState::MONOMORPHIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, v8_fatal, c"InlineCacheState::MONOMORPHIC == nexus.ic_state()");
        let mut heap_object = TaggedHeapObject::new();
        check!(
            FeedbackNexus::get_feedback(nexus).base.get_heap_object_if_weak_weak(&raw mut heap_object),
            c"nexus.GetFeedback().GetHeapObjectIfWeak(&heap_object)"
        );
        let _cmp = cmp_eq_impl_tagged_heap_object::<JSFunction>(Isolate::array_function(isolate).deref(), heap_object);
        rt::check!(_cmp, v8_fatal, c"*isolate->array_function() == heap_object");
        TestWithIsolate::invoke_major_gc(this as *mut TestWithIsolate, std::ptr::null_mut::<Isolate>());
        // It should stay monomorphic even after a GC.
        let _cmp = cmp_eq_impl_inline_cache_state(InlineCacheState::MONOMORPHIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, v8_fatal, c"InlineCacheState::MONOMORPHIC == nexus.ic_state()");
    }
}

pub static FEEDBACK_VECTOR_TEST_VECTOR_CALL_FEEDBACK_FOR_ARRAY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_feedback_vector_test_vector_call_feedback_for_array_test_test_info() {
    *FEEDBACK_VECTOR_TEST_VECTOR_CALL_FEEDBACK_FOR_ARRAY_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"FeedbackVectorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"VectorCallFeedbackForArray".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 272)).0, get_type_id_feedback_vector_test(), SuiteApiResolver::<FeedbackVectorTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(), 272), SuiteApiResolver::<FeedbackVectorTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(), 272), UniquePtrFeedbackVectorTestVectorCallFeedbackForArrayTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<FeedbackVectorTestVectorCallFeedbackForArrayTest>, UniquePtrFeedbackVectorTestVectorCallFeedbackForArrayTest>(TestFactoryImpl::<FeedbackVectorTestVectorCallFeedbackForArrayTest>::new_feedback_vector_test_vector_call_feedback_for_array_test())).0) as *mut TestFactoryBase)
    };
}

impl FeedbackVectorTestVectorCallFeedbackForArrayTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FeedbackVectorTest::construct(this as *mut FeedbackVectorTest);
        *(this as *mut *const rt::Table) = rt::table!(FEEDBACK_VECTOR_TEST_VECTOR_CALL_FEEDBACK_FOR_ARRAY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FeedbackVectorTest::destroy(this as *mut FeedbackVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTestVectorCallFeedbackForArrayTestVtable {
    pub destroy: unsafe fn(*mut FeedbackVectorTestVectorCallFeedbackForArrayTest),
    pub delete: unsafe fn(*mut FeedbackVectorTestVectorCallFeedbackForArrayTest),
    pub set_up: unsafe fn(*mut FeedbackVectorTestVectorCallFeedbackForArrayTest),
    pub tear_down: unsafe fn(*mut FeedbackVectorTestVectorCallFeedbackForArrayTest),
    pub test_body: unsafe fn(*mut FeedbackVectorTestVectorCallFeedbackForArrayTest),
    pub setup: unsafe fn(*mut FeedbackVectorTestVectorCallFeedbackForArrayTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FEEDBACK_VECTOR_TEST_VECTOR_CALL_FEEDBACK_FOR_ARRAY_TEST_VTABLE: rt::Const<(
    rt::VTable<FeedbackVectorTestVectorCallFeedbackForArrayTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FeedbackVectorTestVectorCallFeedbackForArrayTestVtable {
        destroy: FeedbackVectorTestVectorCallFeedbackForArrayTest::destroy,
        delete: |p0| unsafe {
            FeedbackVectorTestVectorCallFeedbackForArrayTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FeedbackVectorTestVectorCallFeedbackForArrayTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTestVectorCallCountsTest {
    pub base: FeedbackVectorTest,
}

impl FeedbackVectorTestVectorCallCountsTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !V8_FLAGS.use_ic.to_bool() {
            return;
        }
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<TestWithPlatform, { CountersMode::NoCounters as u32 }>,
        )));
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        // Make sure function f has a call that uses a type feedback slot.
        TestWithIsolate::try_run_js(
            this as *mut TestWithIsolate,
            c"function foo() { return 17; }%EnsureFeedbackVectorForFunction(f);function f(a) { a(); } f(foo);".as_ptr(),
        );
        let f = FeedbackVectorTest::get_function(this as *mut FeedbackVectorTest, c"f".as_ptr());
        // There should be one IC.
        let feedback_vector =
            Handle::<FeedbackVector>::with_object(JSFunction::feedback_vector(f.arrow().arrow().arrow()), isolate);
        let slot = FeedbackSlot::with_id(0);
        rt::local!(
            nexus = FeedbackNexus::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                feedback_vector,
                slot
            )
        );
        let _cmp = cmp_eq_impl_inline_cache_state(InlineCacheState::MONOMORPHIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, v8_fatal, c"InlineCacheState::MONOMORPHIC == nexus.ic_state()");
        TestWithIsolate::try_run_js(this as *mut TestWithIsolate, c"f(foo); f(foo);".as_ptr());
        let _cmp = cmp_eq_impl_inline_cache_state(InlineCacheState::MONOMORPHIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, v8_fatal, c"InlineCacheState::MONOMORPHIC == nexus.ic_state()");
        check_eq!(3, FeedbackNexus::get_call_count(nexus), c"3 == nexus.GetCallCount()");
        // Send the IC megamorphic, but we should still have incrementing counts.
        TestWithIsolate::try_run_js(this as *mut TestWithIsolate, c"f(function() { return 12; });".as_ptr());
        let _cmp = cmp_eq_impl_inline_cache_state(InlineCacheState::GENERIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, v8_fatal, c"InlineCacheState::GENERIC == nexus.ic_state()");
        check_eq!(4, FeedbackNexus::get_call_count(nexus), c"4 == nexus.GetCallCount()");
    }
}

pub static FEEDBACK_VECTOR_TEST_VECTOR_CALL_COUNTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_feedback_vector_test_vector_call_counts_test_test_info() {
    *FEEDBACK_VECTOR_TEST_VECTOR_CALL_COUNTS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"FeedbackVectorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"VectorCallCounts".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 300)).0, get_type_id_feedback_vector_test(), SuiteApiResolver::<FeedbackVectorTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(), 300), SuiteApiResolver::<FeedbackVectorTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(), 300), UniquePtrFeedbackVectorTestVectorCallCountsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<FeedbackVectorTestVectorCallCountsTest>, UniquePtrFeedbackVectorTestVectorCallCountsTest>(TestFactoryImpl::<FeedbackVectorTestVectorCallCountsTest>::new_feedback_vector_test_vector_call_counts_test())).0) as *mut TestFactoryBase)
    };
}

impl FeedbackVectorTestVectorCallCountsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FeedbackVectorTest::construct(this as *mut FeedbackVectorTest);
        *(this as *mut *const rt::Table) = rt::table!(FEEDBACK_VECTOR_TEST_VECTOR_CALL_COUNTS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FeedbackVectorTest::destroy(this as *mut FeedbackVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTestVectorCallCountsTestVtable {
    pub destroy: unsafe fn(*mut FeedbackVectorTestVectorCallCountsTest),
    pub delete: unsafe fn(*mut FeedbackVectorTestVectorCallCountsTest),
    pub set_up: unsafe fn(*mut FeedbackVectorTestVectorCallCountsTest),
    pub tear_down: unsafe fn(*mut FeedbackVectorTestVectorCallCountsTest),
    pub test_body: unsafe fn(*mut FeedbackVectorTestVectorCallCountsTest),
    pub setup: unsafe fn(*mut FeedbackVectorTestVectorCallCountsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FEEDBACK_VECTOR_TEST_VECTOR_CALL_COUNTS_TEST_VTABLE: rt::Const<(
    rt::VTable<FeedbackVectorTestVectorCallCountsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FeedbackVectorTestVectorCallCountsTestVtable {
        destroy: FeedbackVectorTestVectorCallCountsTest::destroy,
        delete: |p0| unsafe {
            FeedbackVectorTestVectorCallCountsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FeedbackVectorTestVectorCallCountsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTestVectorConstructCountsTest {
    pub base: FeedbackVectorTest,
}

impl FeedbackVectorTestVectorConstructCountsTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !V8_FLAGS.use_ic.to_bool() {
            return;
        }
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<TestWithPlatform, { CountersMode::NoCounters as u32 }>,
        )));
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        // Make sure function f has a call that uses a type feedback slot.
        TestWithIsolate::try_run_js(
            this as *mut TestWithIsolate,
            c"function Foo() {}%EnsureFeedbackVectorForFunction(f);function f(a) { new a(); } f(Foo);".as_ptr(),
        );
        let f = FeedbackVectorTest::get_function(this as *mut FeedbackVectorTest, c"f".as_ptr());
        let feedback_vector =
            Handle::<FeedbackVector>::with_object(JSFunction::feedback_vector(f.arrow().arrow().arrow()), isolate);
        let slot = FeedbackSlot::with_id(0);
        rt::local!(
            nexus = FeedbackNexus::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                feedback_vector,
                slot
            )
        );
        let _cmp = cmp_eq_impl_inline_cache_state(InlineCacheState::MONOMORPHIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, v8_fatal, c"InlineCacheState::MONOMORPHIC == nexus.ic_state()");
        check!(
            FeedbackVector::get(feedback_vector.arrow().arrow(), slot).base.is_weak_weak(),
            c"feedback_vector->Get(slot).IsWeak()"
        );
        TestWithIsolate::try_run_js(this as *mut TestWithIsolate, c"f(Foo); f(Foo);".as_ptr());
        let _cmp = cmp_eq_impl_inline_cache_state(InlineCacheState::MONOMORPHIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, v8_fatal, c"InlineCacheState::MONOMORPHIC == nexus.ic_state()");
        check_eq!(3, FeedbackNexus::get_call_count(nexus), c"3 == nexus.GetCallCount()");
        // Send the IC megamorphic, but we should still have incrementing counts.
        TestWithIsolate::try_run_js(this as *mut TestWithIsolate, c"f(function() {});".as_ptr());
        let _cmp = cmp_eq_impl_inline_cache_state(InlineCacheState::GENERIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, v8_fatal, c"InlineCacheState::GENERIC == nexus.ic_state()");
        check_eq!(4, FeedbackNexus::get_call_count(nexus), c"4 == nexus.GetCallCount()");
    }
}

pub static FEEDBACK_VECTOR_TEST_VECTOR_CONSTRUCT_COUNTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_feedback_vector_test_vector_construct_counts_test_test_info() {
    *FEEDBACK_VECTOR_TEST_VECTOR_CONSTRUCT_COUNTS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"FeedbackVectorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"VectorConstructCounts".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 330)).0, get_type_id_feedback_vector_test(), SuiteApiResolver::<FeedbackVectorTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(), 330), SuiteApiResolver::<FeedbackVectorTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(), 330), UniquePtrFeedbackVectorTestVectorConstructCountsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<FeedbackVectorTestVectorConstructCountsTest>, UniquePtrFeedbackVectorTestVectorConstructCountsTest>(TestFactoryImpl::<FeedbackVectorTestVectorConstructCountsTest>::new_feedback_vector_test_vector_construct_counts_test())).0) as *mut TestFactoryBase)
    };
}

impl FeedbackVectorTestVectorConstructCountsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FeedbackVectorTest::construct(this as *mut FeedbackVectorTest);
        *(this as *mut *const rt::Table) = rt::table!(FEEDBACK_VECTOR_TEST_VECTOR_CONSTRUCT_COUNTS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FeedbackVectorTest::destroy(this as *mut FeedbackVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTestVectorConstructCountsTestVtable {
    pub destroy: unsafe fn(*mut FeedbackVectorTestVectorConstructCountsTest),
    pub delete: unsafe fn(*mut FeedbackVectorTestVectorConstructCountsTest),
    pub set_up: unsafe fn(*mut FeedbackVectorTestVectorConstructCountsTest),
    pub tear_down: unsafe fn(*mut FeedbackVectorTestVectorConstructCountsTest),
    pub test_body: unsafe fn(*mut FeedbackVectorTestVectorConstructCountsTest),
    pub setup: unsafe fn(*mut FeedbackVectorTestVectorConstructCountsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FEEDBACK_VECTOR_TEST_VECTOR_CONSTRUCT_COUNTS_TEST_VTABLE: rt::Const<(
    rt::VTable<FeedbackVectorTestVectorConstructCountsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FeedbackVectorTestVectorConstructCountsTestVtable {
        destroy: FeedbackVectorTestVectorConstructCountsTest::destroy,
        delete: |p0| unsafe {
            FeedbackVectorTestVectorConstructCountsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FeedbackVectorTestVectorConstructCountsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTestVectorSpeculationModeTest {
    pub base: FeedbackVectorTest,
}

impl FeedbackVectorTestVectorSpeculationModeTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !V8_FLAGS.use_ic.to_bool() {
            return;
        }
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<TestWithPlatform, { CountersMode::NoCounters as u32 }>,
        )));
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        // Make sure function f has a call that uses a type feedback slot.
        TestWithIsolate::try_run_js(
            this as *mut TestWithIsolate,
            c"function Foo() {}%EnsureFeedbackVectorForFunction(f);function f(a) { new a(); } f(Foo);".as_ptr(),
        );
        let f = FeedbackVectorTest::get_function(this as *mut FeedbackVectorTest, c"f".as_ptr());
        let feedback_vector =
            Handle::<FeedbackVector>::with_object(JSFunction::feedback_vector(f.arrow().arrow().arrow()), isolate);
        let slot = FeedbackSlot::with_id(0);
        rt::local!(
            nexus = FeedbackNexus::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                feedback_vector,
                slot
            )
        );
        let _cmp =
            cmp_eq_impl_speculation_mode(SpeculationMode::AllowSpeculation, FeedbackNexus::get_speculation_mode(nexus));
        rt::check!(_cmp, v8_fatal, c"SpeculationMode::kAllowSpeculation == nexus.GetSpeculationMode()");
        TestWithIsolate::try_run_js(this as *mut TestWithIsolate, c"f(Foo); f(Foo);".as_ptr());
        check_eq!(3, FeedbackNexus::get_call_count(nexus), c"3 == nexus.GetCallCount()");
        let _cmp =
            cmp_eq_impl_speculation_mode(SpeculationMode::AllowSpeculation, FeedbackNexus::get_speculation_mode(nexus));
        rt::check!(_cmp, v8_fatal, c"SpeculationMode::kAllowSpeculation == nexus.GetSpeculationMode()");
        FeedbackNexus::set_speculation_mode(nexus, SpeculationMode::DisallowSpeculation);
        let _cmp = cmp_eq_impl_speculation_mode(
            SpeculationMode::DisallowSpeculation,
            FeedbackNexus::get_speculation_mode(nexus),
        );
        rt::check!(_cmp, v8_fatal, c"SpeculationMode::kDisallowSpeculation == nexus.GetSpeculationMode()");
        check_eq!(3, FeedbackNexus::get_call_count(nexus), c"3 == nexus.GetCallCount()");
        FeedbackNexus::set_speculation_mode(nexus, SpeculationMode::AllowSpeculation);
        let _cmp =
            cmp_eq_impl_speculation_mode(SpeculationMode::AllowSpeculation, FeedbackNexus::get_speculation_mode(nexus));
        rt::check!(_cmp, v8_fatal, c"SpeculationMode::kAllowSpeculation == nexus.GetSpeculationMode()");
        check_eq!(3, FeedbackNexus::get_call_count(nexus), c"3 == nexus.GetCallCount()");
    }
}

pub static FEEDBACK_VECTOR_TEST_VECTOR_SPECULATION_MODE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_feedback_vector_test_vector_speculation_mode_test_test_info() {
    *FEEDBACK_VECTOR_TEST_VECTOR_SPECULATION_MODE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"FeedbackVectorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"VectorSpeculationMode".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 362)).0, get_type_id_feedback_vector_test(), SuiteApiResolver::<FeedbackVectorTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(), 362), SuiteApiResolver::<FeedbackVectorTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(), 362), UniquePtrFeedbackVectorTestVectorSpeculationModeTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<FeedbackVectorTestVectorSpeculationModeTest>, UniquePtrFeedbackVectorTestVectorSpeculationModeTest>(TestFactoryImpl::<FeedbackVectorTestVectorSpeculationModeTest>::new_feedback_vector_test_vector_speculation_mode_test())).0) as *mut TestFactoryBase)
    };
}

impl FeedbackVectorTestVectorSpeculationModeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FeedbackVectorTest::construct(this as *mut FeedbackVectorTest);
        *(this as *mut *const rt::Table) = rt::table!(FEEDBACK_VECTOR_TEST_VECTOR_SPECULATION_MODE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FeedbackVectorTest::destroy(this as *mut FeedbackVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTestVectorSpeculationModeTestVtable {
    pub destroy: unsafe fn(*mut FeedbackVectorTestVectorSpeculationModeTest),
    pub delete: unsafe fn(*mut FeedbackVectorTestVectorSpeculationModeTest),
    pub set_up: unsafe fn(*mut FeedbackVectorTestVectorSpeculationModeTest),
    pub tear_down: unsafe fn(*mut FeedbackVectorTestVectorSpeculationModeTest),
    pub test_body: unsafe fn(*mut FeedbackVectorTestVectorSpeculationModeTest),
    pub setup: unsafe fn(*mut FeedbackVectorTestVectorSpeculationModeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FEEDBACK_VECTOR_TEST_VECTOR_SPECULATION_MODE_TEST_VTABLE: rt::Const<(
    rt::VTable<FeedbackVectorTestVectorSpeculationModeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FeedbackVectorTestVectorSpeculationModeTestVtable {
        destroy: FeedbackVectorTestVectorSpeculationModeTest::destroy,
        delete: |p0| unsafe {
            FeedbackVectorTestVectorSpeculationModeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FeedbackVectorTestVectorSpeculationModeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTestVectorCallSpeculationModeAndFeedbackContentTest {
    pub base: FeedbackVectorTest,
}

impl FeedbackVectorTestVectorCallSpeculationModeAndFeedbackContentTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !V8_FLAGS.use_ic.to_bool() {
            return;
        }
        if !V8_FLAGS.turbofan.to_bool() {
            return;
        }
        if V8_FLAGS.jitless.to_bool() {
            return;
        }
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<TestWithPlatform, { CountersMode::NoCounters as u32 }>,
        )));
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        TestWithIsolate::try_run_js(this as *mut TestWithIsolate, c"function min() { return Math.min.apply(null, arguments); }function f(x) { return min(x, 0); }%PrepareFunctionForOptimization(min);%PrepareFunctionForOptimization(f);f(1);".as_ptr());
        let min = FeedbackVectorTest::get_function(this as *mut FeedbackVectorTest, c"min".as_ptr());
        let feedback_vector =
            Handle::<FeedbackVector>::with_object(JSFunction::feedback_vector(min.arrow().arrow().arrow()), isolate);
        let slot = FeedbackSlot::with_id(6);
        rt::local!(
            nexus = FeedbackNexus::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                feedback_vector,
                slot
            )
        );
        let _cmp = cmp_eq_impl_inline_cache_state(InlineCacheState::MONOMORPHIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, v8_fatal, c"InlineCacheState::MONOMORPHIC == nexus.ic_state()");
        let _cmp =
            cmp_eq_impl_speculation_mode(SpeculationMode::AllowSpeculation, FeedbackNexus::get_speculation_mode(nexus));
        rt::check!(_cmp, v8_fatal, c"SpeculationMode::kAllowSpeculation == nexus.GetSpeculationMode()");
        let _cmp = cmp_eq_impl_call_feedback_content(
            CallFeedbackContent::Receiver,
            FeedbackNexus::get_call_feedback_content(nexus),
        );
        rt::check!(_cmp, v8_fatal, c"CallFeedbackContent::kReceiver == nexus.GetCallFeedbackContent()");
        TestWithIsolate::try_run_js(this as *mut TestWithIsolate, c"%OptimizeFunctionOnNextCall(f); f(1);".as_ptr());
        let _cmp = cmp_eq_impl_inline_cache_state(InlineCacheState::MONOMORPHIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, v8_fatal, c"InlineCacheState::MONOMORPHIC == nexus.ic_state()");
        let _cmp =
            cmp_eq_impl_speculation_mode(SpeculationMode::AllowSpeculation, FeedbackNexus::get_speculation_mode(nexus));
        rt::check!(_cmp, v8_fatal, c"SpeculationMode::kAllowSpeculation == nexus.GetSpeculationMode()");
        let _cmp = cmp_eq_impl_call_feedback_content(
            CallFeedbackContent::Receiver,
            FeedbackNexus::get_call_feedback_content(nexus),
        );
        rt::check!(_cmp, v8_fatal, c"CallFeedbackContent::kReceiver == nexus.GetCallFeedbackContent()");
        TestWithIsolate::try_run_js(this as *mut TestWithIsolate, c"f({});".as_ptr()); // Deoptimizes.
        let _cmp = cmp_eq_impl_inline_cache_state(InlineCacheState::MONOMORPHIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, v8_fatal, c"InlineCacheState::MONOMORPHIC == nexus.ic_state()");
        let _cmp = cmp_eq_impl_speculation_mode(
            SpeculationMode::DisallowSpeculation,
            FeedbackNexus::get_speculation_mode(nexus),
        );
        rt::check!(_cmp, v8_fatal, c"SpeculationMode::kDisallowSpeculation == nexus.GetSpeculationMode()");
        let _cmp = cmp_eq_impl_call_feedback_content(
            CallFeedbackContent::Receiver,
            FeedbackNexus::get_call_feedback_content(nexus),
        );
        rt::check!(_cmp, v8_fatal, c"CallFeedbackContent::kReceiver == nexus.GetCallFeedbackContent()");
    }
}

pub static FEEDBACK_VECTOR_TEST_VECTOR_CALL_SPECULATION_MODE_AND_FEEDBACK_CONTENT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_feedback_vector_test_vector_call_speculation_mode_and_feedback_content_test_test_info() {
    *FEEDBACK_VECTOR_TEST_VECTOR_CALL_SPECULATION_MODE_AND_FEEDBACK_CONTENT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"FeedbackVectorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"VectorCallSpeculationModeAndFeedbackContent".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 395)).0, get_type_id_feedback_vector_test(), SuiteApiResolver::<FeedbackVectorTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(), 395), SuiteApiResolver::<FeedbackVectorTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(), 395), UniquePtrFeedbackVectorTestVectorCallSpeculationModeAndFeedbackContentTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<FeedbackVectorTestVectorCallSpeculationModeAndFeedbackContentTest>, UniquePtrFeedbackVectorTestVectorCallSpeculationModeAndFeedbackContentTest>(TestFactoryImpl::<FeedbackVectorTestVectorCallSpeculationModeAndFeedbackContentTest>::new_feedback_vector_test_vector_call_speculation_mode_and_feedback_content_test())).0) as *mut TestFactoryBase)
    };
}

impl FeedbackVectorTestVectorCallSpeculationModeAndFeedbackContentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FeedbackVectorTest::construct(this as *mut FeedbackVectorTest);
        *(this as *mut *const rt::Table) =
            rt::table!(FEEDBACK_VECTOR_TEST_VECTOR_CALL_SPECULATION_MODE_AND_FEEDBACK_CONTENT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FeedbackVectorTest::destroy(this as *mut FeedbackVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTestVectorCallSpeculationModeAndFeedbackContentTestVtable {
    pub destroy: unsafe fn(*mut FeedbackVectorTestVectorCallSpeculationModeAndFeedbackContentTest),
    pub delete: unsafe fn(*mut FeedbackVectorTestVectorCallSpeculationModeAndFeedbackContentTest),
    pub set_up: unsafe fn(*mut FeedbackVectorTestVectorCallSpeculationModeAndFeedbackContentTest),
    pub tear_down: unsafe fn(*mut FeedbackVectorTestVectorCallSpeculationModeAndFeedbackContentTest),
    pub test_body: unsafe fn(*mut FeedbackVectorTestVectorCallSpeculationModeAndFeedbackContentTest),
    pub setup: unsafe fn(
        *mut FeedbackVectorTestVectorCallSpeculationModeAndFeedbackContentTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FEEDBACK_VECTOR_TEST_VECTOR_CALL_SPECULATION_MODE_AND_FEEDBACK_CONTENT_TEST_VTABLE: rt::Const<(
    rt::VTable<FeedbackVectorTestVectorCallSpeculationModeAndFeedbackContentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FeedbackVectorTestVectorCallSpeculationModeAndFeedbackContentTestVtable {
        destroy: FeedbackVectorTestVectorCallSpeculationModeAndFeedbackContentTest::destroy,
        delete: |p0| unsafe {
            FeedbackVectorTestVectorCallSpeculationModeAndFeedbackContentTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FeedbackVectorTestVectorCallSpeculationModeAndFeedbackContentTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTestVectorLoadICStatesTest {
    pub base: FeedbackVectorTest,
}

impl FeedbackVectorTestVectorLoadICStatesTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !V8_FLAGS.use_ic.to_bool() {
            return;
        }
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<TestWithPlatform, { CountersMode::NoCounters as u32 }>,
        )));
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        // Make sure function f has a call that uses a type feedback slot.
        TestWithIsolate::try_run_js(
            this as *mut TestWithIsolate,
            c"var o = { foo: 3 };%EnsureFeedbackVectorForFunction(f);function f(a) { return a.foo; } f(o);".as_ptr(),
        );
        let f = FeedbackVectorTest::get_function(this as *mut FeedbackVectorTest, c"f".as_ptr());
        // There should be one IC.
        let feedback_vector =
            Handle::<FeedbackVector>::with_object(JSFunction::feedback_vector(f.arrow().arrow().arrow()), isolate);
        let slot = FeedbackSlot::with_id(0);
        rt::local!(
            nexus = FeedbackNexus::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                feedback_vector,
                slot
            )
        );
        let _cmp = cmp_eq_impl_inline_cache_state(InlineCacheState::MONOMORPHIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, v8_fatal, c"InlineCacheState::MONOMORPHIC == nexus.ic_state()");
        // Verify that the monomorphic map is the one we expect.
        let mut v8_o = Object::get(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&TestWithContext::v8_context(
                this as *const TestWithContext,
            )))),
            TestWithContext::v8_context(this as *const TestWithContext),
            Local::<Value>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"o".as_ptr())),
        );
        let o = cast::<DirectHandle<objects::Object>, DirectHandle<JSObject>, JSObject, objects::Object>(
            Utils::open_direct_handle_data(
                Local::<Value>::deref(&MaybeLocal::<Value>::to_local_checked(&raw mut v8_o)) as *const Data,
            ),
        );
        let _cmp = cmp_eq_impl_tagged::<Map, Map>(
            HeapObject::map(o.arrow().arrow().arrow() as *const HeapObject),
            FeedbackNexus::get_first_map(nexus),
        );
        rt::check!(_cmp, v8_fatal, c"o->map() == nexus.GetFirstMap()");
        // Now go polymorphic.
        TestWithIsolate::try_run_js(this as *mut TestWithIsolate, c"f({ blarg: 3, foo: 2 })".as_ptr());
        let _cmp = cmp_eq_impl_inline_cache_state(InlineCacheState::POLYMORPHIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, v8_fatal, c"InlineCacheState::POLYMORPHIC == nexus.ic_state()");
        TestWithIsolate::try_run_js(this as *mut TestWithIsolate, c"delete o.foo;f(o)".as_ptr());
        let _cmp = cmp_eq_impl_inline_cache_state(InlineCacheState::POLYMORPHIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, v8_fatal, c"InlineCacheState::POLYMORPHIC == nexus.ic_state()");
        TestWithIsolate::try_run_js(this as *mut TestWithIsolate, c"f({ blarg: 3, torino: 10, foo: 2 })".as_ptr());
        let _cmp = cmp_eq_impl_inline_cache_state(InlineCacheState::POLYMORPHIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, v8_fatal, c"InlineCacheState::POLYMORPHIC == nexus.ic_state()");
        rt::object!(MapHandles, maps = MapHandles::construct::<Isolate, { INLINE_SIZE_4 }>(isolate));
        FeedbackNexus::extract_maps(nexus, maps);
        let _cmp = cmp_eq_impl_i32_usize(4, MapHandles::size(maps));
        rt::check!(_cmp, v8_fatal, c"4 == maps.size()");
        // Finally driven megamorphic.
        TestWithIsolate::try_run_js(
            this as *mut TestWithIsolate,
            c"f({ blarg: 3, gran: 3, torino: 10, foo: 2 })".as_ptr(),
        );
        let _cmp = cmp_eq_impl_inline_cache_state(InlineCacheState::MEGAMORPHIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, v8_fatal, c"InlineCacheState::MEGAMORPHIC == nexus.ic_state()");
        check!(FeedbackNexus::get_first_map(nexus).base.is_null(), c"nexus.GetFirstMap().is_null()");
        // After a collection, state should not be reset to PREMONOMORPHIC.
        TestWithIsolate::invoke_major_gc(this as *mut TestWithIsolate, std::ptr::null_mut::<Isolate>());
        let _cmp = cmp_eq_impl_inline_cache_state(InlineCacheState::MEGAMORPHIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, v8_fatal, c"InlineCacheState::MEGAMORPHIC == nexus.ic_state()");
    }
}

pub static FEEDBACK_VECTOR_TEST_VECTOR_LOAD_IC_STATES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_feedback_vector_test_vector_load_ic_states_test_test_info() {
    *FEEDBACK_VECTOR_TEST_VECTOR_LOAD_IC_STATES_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"FeedbackVectorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"VectorLoadICStates".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 429)).0, get_type_id_feedback_vector_test(), SuiteApiResolver::<FeedbackVectorTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(), 429), SuiteApiResolver::<FeedbackVectorTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(), 429), UniquePtrFeedbackVectorTestVectorLoadICStatesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<FeedbackVectorTestVectorLoadICStatesTest>, UniquePtrFeedbackVectorTestVectorLoadICStatesTest>(TestFactoryImpl::<FeedbackVectorTestVectorLoadICStatesTest>::new_feedback_vector_test_vector_load_ic_states_test())).0) as *mut TestFactoryBase)
    };
}

impl FeedbackVectorTestVectorLoadICStatesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FeedbackVectorTest::construct(this as *mut FeedbackVectorTest);
        *(this as *mut *const rt::Table) = rt::table!(FEEDBACK_VECTOR_TEST_VECTOR_LOAD_IC_STATES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FeedbackVectorTest::destroy(this as *mut FeedbackVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTestVectorLoadICStatesTestVtable {
    pub destroy: unsafe fn(*mut FeedbackVectorTestVectorLoadICStatesTest),
    pub delete: unsafe fn(*mut FeedbackVectorTestVectorLoadICStatesTest),
    pub set_up: unsafe fn(*mut FeedbackVectorTestVectorLoadICStatesTest),
    pub tear_down: unsafe fn(*mut FeedbackVectorTestVectorLoadICStatesTest),
    pub test_body: unsafe fn(*mut FeedbackVectorTestVectorLoadICStatesTest),
    pub setup: unsafe fn(*mut FeedbackVectorTestVectorLoadICStatesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FEEDBACK_VECTOR_TEST_VECTOR_LOAD_IC_STATES_TEST_VTABLE: rt::Const<(
    rt::VTable<FeedbackVectorTestVectorLoadICStatesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FeedbackVectorTestVectorLoadICStatesTestVtable {
        destroy: FeedbackVectorTestVectorLoadICStatesTest::destroy,
        delete: |p0| unsafe {
            FeedbackVectorTestVectorLoadICStatesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FeedbackVectorTestVectorLoadICStatesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTestVectorLoadGlobalICSlotSharingTest {
    pub base: FeedbackVectorTest,
}

impl FeedbackVectorTestVectorLoadGlobalICSlotSharingTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !V8_FLAGS.use_ic.to_bool() {
            return;
        }
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<TestWithPlatform, { CountersMode::NoCounters as u32 }>,
        )));
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        // Function f has 5 LoadGlobalICs: 3 for {o} references outside of "typeof"
        // operator and 2 for {o} references inside "typeof" operator.
        TestWithIsolate::try_run_js(this as *mut TestWithIsolate, c"o = 10;function f() {  var x = o || 10;  var y = typeof o;  return o , typeof o, x , y, o;}%EnsureFeedbackVectorForFunction(f);f();".as_ptr());
        let f = FeedbackVectorTest::get_function(this as *mut FeedbackVectorTest, c"f".as_ptr());
        // There should be two IC slots for {o} references outside and inside
        // typeof operator respectively.
        let feedback_vector =
            Handle::<FeedbackVector>::with_object(JSFunction::feedback_vector(f.arrow().arrow().arrow()), isolate);
        rt::scoped!(FeedbackVectorHelper, helper = FeedbackVectorHelper::new(feedback_vector));
        let _cmp = cmp_eq_impl_i32(4, FeedbackVectorHelper::slot_count(&raw const helper));
        rt::check!(_cmp, v8_fatal, c"4 == helper.slot_count()");
        let _cmp = cmp_eq_impl_feedback_slot_kind(
            FeedbackSlotKind::LoadGlobalNotInsideTypeof,
            FeedbackVector::get_kind(
                FeedbackVectorHelper::vector(&raw mut helper).arrow().arrow().arrow(),
                FeedbackVectorHelper::slot(&raw const helper, 0),
            ),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"FeedbackSlotKind::kLoadGlobalNotInsideTypeof == helper.vector()->GetKind(helper.slot(0))"
        );
        let _cmp = cmp_eq_impl_feedback_slot_kind(
            FeedbackSlotKind::LoadGlobalInsideTypeof,
            FeedbackVector::get_kind(
                FeedbackVectorHelper::vector(&raw mut helper).arrow().arrow().arrow(),
                FeedbackVectorHelper::slot(&raw const helper, 1),
            ),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"FeedbackSlotKind::kLoadGlobalInsideTypeof == helper.vector()->GetKind(helper.slot(1))"
        );
        let _cmp = cmp_eq_impl_feedback_slot_kind(
            FeedbackSlotKind::TypeOf,
            FeedbackVector::get_kind(
                FeedbackVectorHelper::vector(&raw mut helper).arrow().arrow().arrow(),
                FeedbackVectorHelper::slot(&raw const helper, 2),
            ),
        );
        rt::check!(_cmp, v8_fatal, c"FeedbackSlotKind::kTypeOf == helper.vector()->GetKind(helper.slot(2))");
        let _cmp = cmp_eq_impl_feedback_slot_kind(
            FeedbackSlotKind::TypeOf,
            FeedbackVector::get_kind(
                FeedbackVectorHelper::vector(&raw mut helper).arrow().arrow().arrow(),
                FeedbackVectorHelper::slot(&raw const helper, 3),
            ),
        );
        rt::check!(_cmp, v8_fatal, c"FeedbackSlotKind::kTypeOf == helper.vector()->GetKind(helper.slot(3))");
        let slot1 = FeedbackVectorHelper::slot(&raw const helper, 0);
        let slot2 = FeedbackVectorHelper::slot(&raw const helper, 1);
        let slot3 = FeedbackVectorHelper::slot(&raw const helper, 2);
        let slot4 = FeedbackVectorHelper::slot(&raw const helper, 3);
        let _cmp: bool = {
            rt::local!(t, FeedbackNexus);
            FeedbackNexus::construct(
                t,
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                feedback_vector,
                slot1,
            );
            cmp_eq_impl_inline_cache_state(InlineCacheState::MONOMORPHIC, FeedbackNexus::ic_state(t))
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"InlineCacheState::MONOMORPHIC == FeedbackNexus(i_isolate(), feedback_vector, slot1).ic_state()"
        );
        let _cmp: bool = {
            rt::local!(t, FeedbackNexus);
            FeedbackNexus::construct(
                t,
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                feedback_vector,
                slot2,
            );
            cmp_eq_impl_inline_cache_state(InlineCacheState::MONOMORPHIC, FeedbackNexus::ic_state(t))
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"InlineCacheState::MONOMORPHIC == FeedbackNexus(i_isolate(), feedback_vector, slot2).ic_state()"
        );
        let _cmp: bool = {
            rt::local!(t, FeedbackNexus);
            FeedbackNexus::construct(
                t,
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                feedback_vector,
                slot3,
            );
            cmp_eq_impl_inline_cache_state(InlineCacheState::MONOMORPHIC, FeedbackNexus::ic_state(t))
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"InlineCacheState::MONOMORPHIC == FeedbackNexus(i_isolate(), feedback_vector, slot3).ic_state()"
        );
        let _cmp: bool = {
            rt::local!(t, FeedbackNexus);
            FeedbackNexus::construct(
                t,
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                feedback_vector,
                slot4,
            );
            cmp_eq_impl_inline_cache_state(InlineCacheState::MONOMORPHIC, FeedbackNexus::ic_state(t))
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"InlineCacheState::MONOMORPHIC == FeedbackNexus(i_isolate(), feedback_vector, slot4).ic_state()"
        );
    }
}

pub static FEEDBACK_VECTOR_TEST_VECTOR_LOAD_GLOBAL_IC_SLOT_SHARING_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_feedback_vector_test_vector_load_global_ic_slot_sharing_test_test_info() {
    *FEEDBACK_VECTOR_TEST_VECTOR_LOAD_GLOBAL_IC_SLOT_SHARING_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"FeedbackVectorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"VectorLoadGlobalICSlotSharing".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                481,
            ))
            .0,
            get_type_id_feedback_vector_test(),
            SuiteApiResolver::<FeedbackVectorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver::<FeedbackVectorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                481,
            ),
            UniquePtrFeedbackVectorTestVectorLoadGlobalICSlotSharingTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<FeedbackVectorTestVectorLoadGlobalICSlotSharingTest>,
                    UniquePtrFeedbackVectorTestVectorLoadGlobalICSlotSharingTest,
                >(TestFactoryImpl::<
                    FeedbackVectorTestVectorLoadGlobalICSlotSharingTest,
                >::new_feedback_vector_test_vector_load_global_ic_slot_sharing_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl FeedbackVectorTestVectorLoadGlobalICSlotSharingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FeedbackVectorTest::construct(this as *mut FeedbackVectorTest);
        *(this as *mut *const rt::Table) =
            rt::table!(FEEDBACK_VECTOR_TEST_VECTOR_LOAD_GLOBAL_IC_SLOT_SHARING_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FeedbackVectorTest::destroy(this as *mut FeedbackVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTestVectorLoadGlobalICSlotSharingTestVtable {
    pub destroy: unsafe fn(*mut FeedbackVectorTestVectorLoadGlobalICSlotSharingTest),
    pub delete: unsafe fn(*mut FeedbackVectorTestVectorLoadGlobalICSlotSharingTest),
    pub set_up: unsafe fn(*mut FeedbackVectorTestVectorLoadGlobalICSlotSharingTest),
    pub tear_down: unsafe fn(*mut FeedbackVectorTestVectorLoadGlobalICSlotSharingTest),
    pub test_body: unsafe fn(*mut FeedbackVectorTestVectorLoadGlobalICSlotSharingTest),
    pub setup:
        unsafe fn(*mut FeedbackVectorTestVectorLoadGlobalICSlotSharingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FEEDBACK_VECTOR_TEST_VECTOR_LOAD_GLOBAL_IC_SLOT_SHARING_TEST_VTABLE: rt::Const<(
    rt::VTable<FeedbackVectorTestVectorLoadGlobalICSlotSharingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FeedbackVectorTestVectorLoadGlobalICSlotSharingTestVtable {
        destroy: FeedbackVectorTestVectorLoadGlobalICSlotSharingTest::destroy,
        delete: |p0| unsafe {
            FeedbackVectorTestVectorLoadGlobalICSlotSharingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FeedbackVectorTestVectorLoadGlobalICSlotSharingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTestVectorLoadICOnSmiTest {
    pub base: FeedbackVectorTest,
}

impl FeedbackVectorTestVectorLoadICOnSmiTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !V8_FLAGS.use_ic.to_bool() {
            return;
        }
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<TestWithPlatform, { CountersMode::NoCounters as u32 }>,
        )));
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let heap = Isolate::heap_mut(isolate);
        // Make sure function f has a call that uses a type feedback slot.
        TestWithIsolate::try_run_js(
            this as *mut TestWithIsolate,
            c"var o = { foo: 3 };%EnsureFeedbackVectorForFunction(f);function f(a) { return a.foo; } f(34);".as_ptr(),
        );
        let f = FeedbackVectorTest::get_function(this as *mut FeedbackVectorTest, c"f".as_ptr());
        // There should be one IC.
        let feedback_vector =
            Handle::<FeedbackVector>::with_object(JSFunction::feedback_vector(f.arrow().arrow().arrow()), isolate);
        let slot = FeedbackSlot::with_id(0);
        rt::local!(
            nexus = FeedbackNexus::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                feedback_vector,
                slot
            )
        );
        let _cmp = cmp_eq_impl_inline_cache_state(InlineCacheState::MONOMORPHIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, v8_fatal, c"InlineCacheState::MONOMORPHIC == nexus.ic_state()");
        // Verify that the monomorphic map is the one we expect.
        let number_map = <Tagged<Map>>::from_tagged_read_only(ReadOnlyRoots::from_heap(heap).heap_number_map());
        let _cmp = cmp_eq_impl_tagged::<Map, Map>(number_map, FeedbackNexus::get_first_map(nexus));
        rt::check!(_cmp, v8_fatal, c"number_map == nexus.GetFirstMap()");
        // Now go polymorphic on o.
        TestWithIsolate::try_run_js(this as *mut TestWithIsolate, c"f(o)".as_ptr());
        let _cmp = cmp_eq_impl_inline_cache_state(InlineCacheState::POLYMORPHIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, v8_fatal, c"InlineCacheState::POLYMORPHIC == nexus.ic_state()");
        rt::object!(MapHandles, maps = MapHandles::construct::<Isolate, { INLINE_SIZE_4 }>(isolate));
        FeedbackNexus::extract_maps(nexus, maps);
        let _cmp = cmp_eq_impl_i32_usize(2, MapHandles::size(maps));
        rt::check!(_cmp, v8_fatal, c"2 == maps.size()");
        // One of the maps should be the o map.
        let mut v8_o = Object::get(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&TestWithContext::v8_context(
                this as *const TestWithContext,
            )))),
            TestWithContext::v8_context(this as *const TestWithContext),
            Local::<Value>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, c"o".as_ptr())),
        );
        let o = cast::<DirectHandle<objects::Object>, DirectHandle<JSObject>, JSObject, objects::Object>(
            Utils::open_direct_handle_data(
                Local::<Value>::deref(&MaybeLocal::<Value>::to_local_checked(&raw mut v8_o)) as *const Data,
            ),
        );
        let mut number_map_found = false;
        let mut o_map_found = false;
        let mut begin = MapHandles::begin(maps);
        let end = MapHandles::end(maps);
        while !begin.eq(&raw const end) {
            let current = *begin.deref();
            if current.deref().base.base.eq(number_map.base.base) {
                number_map_found = true;
            } else if current
                .deref()
                .base
                .base
                .eq(HeapObject::map(o.arrow().arrow().arrow() as *const HeapObject).base.base)
            {
                o_map_found = true;
            }
            WrappedIterator::<*mut DirectHandleUnchecked<Map>, DirectHandle<Map>>::inc(&raw mut begin);
        }
        check!(number_map_found && o_map_found, c"number_map_found && o_map_found");
        // The degree of polymorphism doesn't change.
        TestWithIsolate::try_run_js(this as *mut TestWithIsolate, c"f(100)".as_ptr());
        let _cmp = cmp_eq_impl_inline_cache_state(InlineCacheState::POLYMORPHIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, v8_fatal, c"InlineCacheState::POLYMORPHIC == nexus.ic_state()");
        rt::object!(MapHandles, maps2 = MapHandles::construct::<Isolate, { INLINE_SIZE_4 }>(isolate));
        FeedbackNexus::extract_maps(nexus, maps2);
        let _cmp = cmp_eq_impl_i32_usize(2, MapHandles::size(maps2));
        rt::check!(_cmp, v8_fatal, c"2 == maps2.size()");
    }
}

pub static FEEDBACK_VECTOR_TEST_VECTOR_LOAD_IC_ON_SMI_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_feedback_vector_test_vector_load_ic_on_smi_test_test_info() {
    *FEEDBACK_VECTOR_TEST_VECTOR_LOAD_IC_ON_SMI_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"FeedbackVectorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"VectorLoadICOnSmi".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 524)).0, get_type_id_feedback_vector_test(), SuiteApiResolver::<FeedbackVectorTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(), 524), SuiteApiResolver::<FeedbackVectorTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(), 524), UniquePtrFeedbackVectorTestVectorLoadICOnSmiTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<FeedbackVectorTestVectorLoadICOnSmiTest>, UniquePtrFeedbackVectorTestVectorLoadICOnSmiTest>(TestFactoryImpl::<FeedbackVectorTestVectorLoadICOnSmiTest>::new_feedback_vector_test_vector_load_ic_on_smi_test())).0) as *mut TestFactoryBase)
    };
}

impl FeedbackVectorTestVectorLoadICOnSmiTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FeedbackVectorTest::construct(this as *mut FeedbackVectorTest);
        *(this as *mut *const rt::Table) = rt::table!(FEEDBACK_VECTOR_TEST_VECTOR_LOAD_IC_ON_SMI_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FeedbackVectorTest::destroy(this as *mut FeedbackVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTestVectorLoadICOnSmiTestVtable {
    pub destroy: unsafe fn(*mut FeedbackVectorTestVectorLoadICOnSmiTest),
    pub delete: unsafe fn(*mut FeedbackVectorTestVectorLoadICOnSmiTest),
    pub set_up: unsafe fn(*mut FeedbackVectorTestVectorLoadICOnSmiTest),
    pub tear_down: unsafe fn(*mut FeedbackVectorTestVectorLoadICOnSmiTest),
    pub test_body: unsafe fn(*mut FeedbackVectorTestVectorLoadICOnSmiTest),
    pub setup: unsafe fn(*mut FeedbackVectorTestVectorLoadICOnSmiTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FEEDBACK_VECTOR_TEST_VECTOR_LOAD_IC_ON_SMI_TEST_VTABLE: rt::Const<(
    rt::VTable<FeedbackVectorTestVectorLoadICOnSmiTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FeedbackVectorTestVectorLoadICOnSmiTestVtable {
        destroy: FeedbackVectorTestVectorLoadICOnSmiTest::destroy,
        delete: |p0| unsafe {
            FeedbackVectorTestVectorLoadICOnSmiTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FeedbackVectorTestVectorLoadICOnSmiTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTestReferenceContextAllocatesNoSlotsTest {
    pub base: FeedbackVectorTest,
}

impl FeedbackVectorTestReferenceContextAllocatesNoSlotsTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !V8_FLAGS.use_ic.to_bool() {
            return;
        }
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<TestWithPlatform, { CountersMode::NoCounters as u32 }>,
        )));
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        {
            TestWithIsolate::try_run_js(this as *mut TestWithIsolate, c"function testvar(x) {  y = x;  y = a;  return y;}%EnsureFeedbackVectorForFunction(testvar);a = 3;testvar({});".as_ptr());
            let f = FeedbackVectorTest::get_function(this as *mut FeedbackVectorTest, c"testvar".as_ptr());
            // There should be two LOAD_ICs, one for a and one for y at the end.
            let feedback_vector = handle::<Tagged<FeedbackVector>, FeedbackVector>(
                JSFunction::feedback_vector(f.arrow().arrow().arrow()),
                isolate,
            );
            rt::scoped!(FeedbackVectorHelper, helper = FeedbackVectorHelper::new(feedback_vector));
            let _cmp = cmp_eq_impl_i32(3, FeedbackVectorHelper::slot_count(&raw const helper));
            rt::check!(_cmp, v8_fatal, c"3 == helper.slot_count()");
            let _cmp = cmp_eq_impl_feedback_slot_kind(
                FeedbackSlotKind::StoreGlobalSloppy,
                FeedbackVector::get_kind(
                    FeedbackVectorHelper::vector(&raw mut helper).arrow().arrow().arrow(),
                    FeedbackVectorHelper::slot(&raw const helper, 0),
                ),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"FeedbackSlotKind::kStoreGlobalSloppy == helper.vector()->GetKind(helper.slot(0))"
            );
            let _cmp = cmp_eq_impl_feedback_slot_kind(
                FeedbackSlotKind::LoadGlobalNotInsideTypeof,
                FeedbackVector::get_kind(
                    FeedbackVectorHelper::vector(&raw mut helper).arrow().arrow().arrow(),
                    FeedbackVectorHelper::slot(&raw const helper, 1),
                ),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"FeedbackSlotKind::kLoadGlobalNotInsideTypeof == helper.vector()->GetKind(helper.slot(1))"
            );
            let _cmp = cmp_eq_impl_feedback_slot_kind(
                FeedbackSlotKind::LoadGlobalNotInsideTypeof,
                FeedbackVector::get_kind(
                    FeedbackVectorHelper::vector(&raw mut helper).arrow().arrow().arrow(),
                    FeedbackVectorHelper::slot(&raw const helper, 2),
                ),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"FeedbackSlotKind::kLoadGlobalNotInsideTypeof == helper.vector()->GetKind(helper.slot(2))"
            );
        }
        {
            TestWithIsolate::try_run_js(this as *mut TestWithIsolate, c"function testprop(x) {  'use strict';  x.blue = a;}%EnsureFeedbackVectorForFunction(testprop);testprop({ blue: 3 });".as_ptr());
            let f = FeedbackVectorTest::get_function(this as *mut FeedbackVectorTest, c"testprop".as_ptr());
            // There should be one LOAD_IC, for the load of a.
            let feedback_vector =
                Handle::<FeedbackVector>::with_object(JSFunction::feedback_vector(f.arrow().arrow().arrow()), isolate);
            rt::scoped!(FeedbackVectorHelper, helper = FeedbackVectorHelper::new(feedback_vector));
            let _cmp = cmp_eq_impl_i32(2, FeedbackVectorHelper::slot_count(&raw const helper));
            rt::check!(_cmp, v8_fatal, c"2 == helper.slot_count()");
            let _cmp = cmp_eq_impl_feedback_slot_kind(
                FeedbackSlotKind::LoadGlobalNotInsideTypeof,
                FeedbackVector::get_kind(
                    FeedbackVectorHelper::vector(&raw mut helper).arrow().arrow().arrow(),
                    FeedbackVectorHelper::slot(&raw const helper, 0),
                ),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"FeedbackSlotKind::kLoadGlobalNotInsideTypeof == helper.vector()->GetKind(helper.slot(0))"
            );
            let _cmp = cmp_eq_impl_feedback_slot_kind(
                FeedbackSlotKind::SetNamedStrict,
                FeedbackVector::get_kind(
                    FeedbackVectorHelper::vector(&raw mut helper).arrow().arrow().arrow(),
                    FeedbackVectorHelper::slot(&raw const helper, 1),
                ),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"FeedbackSlotKind::kSetNamedStrict == helper.vector()->GetKind(helper.slot(1))"
            );
        }
        {
            TestWithIsolate::try_run_js(this as *mut TestWithIsolate, c"function testpropfunc(x) {  x().blue = a;  return x().blue;}%EnsureFeedbackVectorForFunction(testpropfunc);function makeresult() { return { blue: 3 }; }testpropfunc(makeresult);".as_ptr());
            let f = FeedbackVectorTest::get_function(this as *mut FeedbackVectorTest, c"testpropfunc".as_ptr());
            // There should be 1 LOAD_GLOBAL_IC to load x (in both cases), 2 CALL_ICs
            // to call x and a LOAD_IC to load blue.
            let feedback_vector =
                Handle::<FeedbackVector>::with_object(JSFunction::feedback_vector(f.arrow().arrow().arrow()), isolate);
            rt::scoped!(FeedbackVectorHelper, helper = FeedbackVectorHelper::new(feedback_vector));
            let _cmp = cmp_eq_impl_i32(5, FeedbackVectorHelper::slot_count(&raw const helper));
            rt::check!(_cmp, v8_fatal, c"5 == helper.slot_count()");
            let _cmp = cmp_eq_impl_feedback_slot_kind(
                FeedbackSlotKind::Call,
                FeedbackVector::get_kind(
                    FeedbackVectorHelper::vector(&raw mut helper).arrow().arrow().arrow(),
                    FeedbackVectorHelper::slot(&raw const helper, 0),
                ),
            );
            rt::check!(_cmp, v8_fatal, c"FeedbackSlotKind::kCall == helper.vector()->GetKind(helper.slot(0))");
            let _cmp = cmp_eq_impl_feedback_slot_kind(
                FeedbackSlotKind::LoadGlobalNotInsideTypeof,
                FeedbackVector::get_kind(
                    FeedbackVectorHelper::vector(&raw mut helper).arrow().arrow().arrow(),
                    FeedbackVectorHelper::slot(&raw const helper, 1),
                ),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"FeedbackSlotKind::kLoadGlobalNotInsideTypeof == helper.vector()->GetKind(helper.slot(1))"
            );
            let _cmp = cmp_eq_impl_feedback_slot_kind(
                FeedbackSlotKind::SetNamedSloppy,
                FeedbackVector::get_kind(
                    FeedbackVectorHelper::vector(&raw mut helper).arrow().arrow().arrow(),
                    FeedbackVectorHelper::slot(&raw const helper, 2),
                ),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"FeedbackSlotKind::kSetNamedSloppy == helper.vector()->GetKind(helper.slot(2))"
            );
            let _cmp = cmp_eq_impl_feedback_slot_kind(
                FeedbackSlotKind::Call,
                FeedbackVector::get_kind(
                    FeedbackVectorHelper::vector(&raw mut helper).arrow().arrow().arrow(),
                    FeedbackVectorHelper::slot(&raw const helper, 3),
                ),
            );
            rt::check!(_cmp, v8_fatal, c"FeedbackSlotKind::kCall == helper.vector()->GetKind(helper.slot(3))");
            let _cmp = cmp_eq_impl_feedback_slot_kind(
                FeedbackSlotKind::LoadProperty,
                FeedbackVector::get_kind(
                    FeedbackVectorHelper::vector(&raw mut helper).arrow().arrow().arrow(),
                    FeedbackVectorHelper::slot(&raw const helper, 4),
                ),
            );
            rt::check!(_cmp, v8_fatal, c"FeedbackSlotKind::kLoadProperty == helper.vector()->GetKind(helper.slot(4))");
        }
        {
            TestWithIsolate::try_run_js(this as *mut TestWithIsolate, c"function testkeyedprop(x) {  x[0] = a;  return x[0];}%EnsureFeedbackVectorForFunction(testkeyedprop);testkeyedprop([0, 1, 2]);".as_ptr());
            let f = FeedbackVectorTest::get_function(this as *mut FeedbackVectorTest, c"testkeyedprop".as_ptr());
            // There should be 1 LOAD_GLOBAL_ICs for the load of a, and one
            // KEYED_LOAD_IC for the load of x[0] in the return statement.
            let feedback_vector =
                Handle::<FeedbackVector>::with_object(JSFunction::feedback_vector(f.arrow().arrow().arrow()), isolate);
            rt::scoped!(FeedbackVectorHelper, helper = FeedbackVectorHelper::new(feedback_vector));
            let _cmp = cmp_eq_impl_i32(3, FeedbackVectorHelper::slot_count(&raw const helper));
            rt::check!(_cmp, v8_fatal, c"3 == helper.slot_count()");
            let _cmp = cmp_eq_impl_feedback_slot_kind(
                FeedbackSlotKind::LoadGlobalNotInsideTypeof,
                FeedbackVector::get_kind(
                    FeedbackVectorHelper::vector(&raw mut helper).arrow().arrow().arrow(),
                    FeedbackVectorHelper::slot(&raw const helper, 0),
                ),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"FeedbackSlotKind::kLoadGlobalNotInsideTypeof == helper.vector()->GetKind(helper.slot(0))"
            );
            let _cmp = cmp_eq_impl_feedback_slot_kind(
                FeedbackSlotKind::SetKeyedSloppy,
                FeedbackVector::get_kind(
                    FeedbackVectorHelper::vector(&raw mut helper).arrow().arrow().arrow(),
                    FeedbackVectorHelper::slot(&raw const helper, 1),
                ),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"FeedbackSlotKind::kSetKeyedSloppy == helper.vector()->GetKind(helper.slot(1))"
            );
            let _cmp = cmp_eq_impl_feedback_slot_kind(
                FeedbackSlotKind::LoadKeyed,
                FeedbackVector::get_kind(
                    FeedbackVectorHelper::vector(&raw mut helper).arrow().arrow().arrow(),
                    FeedbackVectorHelper::slot(&raw const helper, 2),
                ),
            );
            rt::check!(_cmp, v8_fatal, c"FeedbackSlotKind::kLoadKeyed == helper.vector()->GetKind(helper.slot(2))");
        }
        {
            TestWithIsolate::try_run_js(this as *mut TestWithIsolate, c"function testkeyedprop(x) {  'use strict';  x[0] = a;  return x[0];}%EnsureFeedbackVectorForFunction(testkeyedprop);testkeyedprop([0, 1, 2]);".as_ptr());
            let f = FeedbackVectorTest::get_function(this as *mut FeedbackVectorTest, c"testkeyedprop".as_ptr());
            // There should be 1 LOAD_GLOBAL_ICs for the load of a, and one
            // KEYED_LOAD_IC for the load of x[0] in the return statement.
            let feedback_vector =
                Handle::<FeedbackVector>::with_object(JSFunction::feedback_vector(f.arrow().arrow().arrow()), isolate);
            rt::scoped!(FeedbackVectorHelper, helper = FeedbackVectorHelper::new(feedback_vector));
            let _cmp = cmp_eq_impl_i32(3, FeedbackVectorHelper::slot_count(&raw const helper));
            rt::check!(_cmp, v8_fatal, c"3 == helper.slot_count()");
            let _cmp = cmp_eq_impl_feedback_slot_kind(
                FeedbackSlotKind::LoadGlobalNotInsideTypeof,
                FeedbackVector::get_kind(
                    FeedbackVectorHelper::vector(&raw mut helper).arrow().arrow().arrow(),
                    FeedbackVectorHelper::slot(&raw const helper, 0),
                ),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"FeedbackSlotKind::kLoadGlobalNotInsideTypeof == helper.vector()->GetKind(helper.slot(0))"
            );
            let _cmp = cmp_eq_impl_feedback_slot_kind(
                FeedbackSlotKind::SetKeyedStrict,
                FeedbackVector::get_kind(
                    FeedbackVectorHelper::vector(&raw mut helper).arrow().arrow().arrow(),
                    FeedbackVectorHelper::slot(&raw const helper, 1),
                ),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"FeedbackSlotKind::kSetKeyedStrict == helper.vector()->GetKind(helper.slot(1))"
            );
            let _cmp = cmp_eq_impl_feedback_slot_kind(
                FeedbackSlotKind::LoadKeyed,
                FeedbackVector::get_kind(
                    FeedbackVectorHelper::vector(&raw mut helper).arrow().arrow().arrow(),
                    FeedbackVectorHelper::slot(&raw const helper, 2),
                ),
            );
            rt::check!(_cmp, v8_fatal, c"FeedbackSlotKind::kLoadKeyed == helper.vector()->GetKind(helper.slot(2))");
        }
        {
            TestWithIsolate::try_run_js(this as *mut TestWithIsolate, c"function testcompound(x) {  'use strict';  x.old = x.young = x.in_between = a;  return x.old + x.young;}%EnsureFeedbackVectorForFunction(testcompound);testcompound({ old: 3, young: 3, in_between: 3 });".as_ptr());
            let f = FeedbackVectorTest::get_function(this as *mut FeedbackVectorTest, c"testcompound".as_ptr());
            // There should be 1 LOAD_GLOBAL_IC for load of a and 2 LOAD_ICs, for load
            // of x.old and x.young. The `+` in `x.old + x.young` carries embedded
            // feedback in the BytecodeArray, so no FeedbackVector slot is allocated.
            let feedback_vector =
                Handle::<FeedbackVector>::with_object(JSFunction::feedback_vector(f.arrow().arrow().arrow()), isolate);
            rt::scoped!(FeedbackVectorHelper, helper = FeedbackVectorHelper::new(feedback_vector));
            let _cmp = cmp_eq_impl_i32(6, FeedbackVectorHelper::slot_count(&raw const helper));
            rt::check!(_cmp, v8_fatal, c"6 == helper.slot_count()");
            let _cmp = cmp_eq_impl_feedback_slot_kind(
                FeedbackSlotKind::LoadGlobalNotInsideTypeof,
                FeedbackVector::get_kind(
                    FeedbackVectorHelper::vector(&raw mut helper).arrow().arrow().arrow(),
                    FeedbackVectorHelper::slot(&raw const helper, 0),
                ),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"FeedbackSlotKind::kLoadGlobalNotInsideTypeof == helper.vector()->GetKind(helper.slot(0))"
            );
            let _cmp = cmp_eq_impl_feedback_slot_kind(
                FeedbackSlotKind::SetNamedStrict,
                FeedbackVector::get_kind(
                    FeedbackVectorHelper::vector(&raw mut helper).arrow().arrow().arrow(),
                    FeedbackVectorHelper::slot(&raw const helper, 1),
                ),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"FeedbackSlotKind::kSetNamedStrict == helper.vector()->GetKind(helper.slot(1))"
            );
            let _cmp = cmp_eq_impl_feedback_slot_kind(
                FeedbackSlotKind::SetNamedStrict,
                FeedbackVector::get_kind(
                    FeedbackVectorHelper::vector(&raw mut helper).arrow().arrow().arrow(),
                    FeedbackVectorHelper::slot(&raw const helper, 2),
                ),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"FeedbackSlotKind::kSetNamedStrict == helper.vector()->GetKind(helper.slot(2))"
            );
            let _cmp = cmp_eq_impl_feedback_slot_kind(
                FeedbackSlotKind::SetNamedStrict,
                FeedbackVector::get_kind(
                    FeedbackVectorHelper::vector(&raw mut helper).arrow().arrow().arrow(),
                    FeedbackVectorHelper::slot(&raw const helper, 3),
                ),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"FeedbackSlotKind::kSetNamedStrict == helper.vector()->GetKind(helper.slot(3))"
            );
            let _cmp = cmp_eq_impl_feedback_slot_kind(
                FeedbackSlotKind::LoadProperty,
                FeedbackVector::get_kind(
                    FeedbackVectorHelper::vector(&raw mut helper).arrow().arrow().arrow(),
                    FeedbackVectorHelper::slot(&raw const helper, 4),
                ),
            );
            rt::check!(_cmp, v8_fatal, c"FeedbackSlotKind::kLoadProperty == helper.vector()->GetKind(helper.slot(4))");
            let _cmp = cmp_eq_impl_feedback_slot_kind(
                FeedbackSlotKind::LoadProperty,
                FeedbackVector::get_kind(
                    FeedbackVectorHelper::vector(&raw mut helper).arrow().arrow().arrow(),
                    FeedbackVectorHelper::slot(&raw const helper, 5),
                ),
            );
            rt::check!(_cmp, v8_fatal, c"FeedbackSlotKind::kLoadProperty == helper.vector()->GetKind(helper.slot(5))");
        }
    }
}

pub static FEEDBACK_VECTOR_TEST_REFERENCE_CONTEXT_ALLOCATES_NO_SLOTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_feedback_vector_test_reference_context_allocates_no_slots_test_test_info() {
    *FEEDBACK_VECTOR_TEST_REFERENCE_CONTEXT_ALLOCATES_NO_SLOTS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"FeedbackVectorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"ReferenceContextAllocatesNoSlots".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                580,
            ))
            .0,
            get_type_id_feedback_vector_test(),
            SuiteApiResolver::<FeedbackVectorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                580,
            ),
            SuiteApiResolver::<FeedbackVectorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                580,
            ),
            UniquePtrFeedbackVectorTestReferenceContextAllocatesNoSlotsTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<FeedbackVectorTestReferenceContextAllocatesNoSlotsTest>,
                    UniquePtrFeedbackVectorTestReferenceContextAllocatesNoSlotsTest,
                >(TestFactoryImpl::<
                    FeedbackVectorTestReferenceContextAllocatesNoSlotsTest,
                >::new_feedback_vector_test_reference_context_allocates_no_slots_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl FeedbackVectorTestReferenceContextAllocatesNoSlotsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FeedbackVectorTest::construct(this as *mut FeedbackVectorTest);
        *(this as *mut *const rt::Table) =
            rt::table!(FEEDBACK_VECTOR_TEST_REFERENCE_CONTEXT_ALLOCATES_NO_SLOTS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FeedbackVectorTest::destroy(this as *mut FeedbackVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTestReferenceContextAllocatesNoSlotsTestVtable {
    pub destroy: unsafe fn(*mut FeedbackVectorTestReferenceContextAllocatesNoSlotsTest),
    pub delete: unsafe fn(*mut FeedbackVectorTestReferenceContextAllocatesNoSlotsTest),
    pub set_up: unsafe fn(*mut FeedbackVectorTestReferenceContextAllocatesNoSlotsTest),
    pub tear_down: unsafe fn(*mut FeedbackVectorTestReferenceContextAllocatesNoSlotsTest),
    pub test_body: unsafe fn(*mut FeedbackVectorTestReferenceContextAllocatesNoSlotsTest),
    pub setup:
        unsafe fn(*mut FeedbackVectorTestReferenceContextAllocatesNoSlotsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FEEDBACK_VECTOR_TEST_REFERENCE_CONTEXT_ALLOCATES_NO_SLOTS_TEST_VTABLE: rt::Const<(
    rt::VTable<FeedbackVectorTestReferenceContextAllocatesNoSlotsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FeedbackVectorTestReferenceContextAllocatesNoSlotsTestVtable {
        destroy: FeedbackVectorTestReferenceContextAllocatesNoSlotsTest::destroy,
        delete: |p0| unsafe {
            FeedbackVectorTestReferenceContextAllocatesNoSlotsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FeedbackVectorTestReferenceContextAllocatesNoSlotsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTestVectorStoreICBasicTest {
    pub base: FeedbackVectorTest,
}

impl FeedbackVectorTestVectorStoreICBasicTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !V8_FLAGS.use_ic.to_bool() {
            return;
        }
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<TestWithPlatform, { CountersMode::NoCounters as u32 }>,
        )));
        TestWithIsolate::try_run_js(
            this as *mut TestWithIsolate,
            c"function f(a) {  a.foo = 5;};%EnsureFeedbackVectorForFunction(f);var a = { foo: 3 };f(a);f(a);f(a);"
                .as_ptr(),
        );
        let f = FeedbackVectorTest::get_function(this as *mut FeedbackVectorTest, c"f".as_ptr());
        // There should be one IC slot.
        let feedback_vector = Handle::<FeedbackVector>::with_object(
            JSFunction::feedback_vector(f.arrow().arrow().arrow()),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        rt::scoped!(FeedbackVectorHelper, helper = FeedbackVectorHelper::new(feedback_vector));
        check_eq!(1, FeedbackVectorHelper::slot_count(&raw const helper), c"1 == helper.slot_count()");
        let slot = FeedbackSlot::with_id(0);
        rt::local!(
            nexus = FeedbackNexus::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                feedback_vector,
                slot
            )
        );
        let _cmp = cmp_eq_impl_inline_cache_state(InlineCacheState::MONOMORPHIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, v8_fatal, c"InlineCacheState::MONOMORPHIC == nexus.ic_state()");
    }
}

pub static FEEDBACK_VECTOR_TEST_VECTOR_STORE_IC_BASIC_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_feedback_vector_test_vector_store_ic_basic_test_test_info() {
    *FEEDBACK_VECTOR_TEST_VECTOR_STORE_IC_BASIC_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"FeedbackVectorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"VectorStoreICBasic".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 723)).0, get_type_id_feedback_vector_test(), SuiteApiResolver::<FeedbackVectorTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(), 723), SuiteApiResolver::<FeedbackVectorTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(), 723), UniquePtrFeedbackVectorTestVectorStoreICBasicTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<FeedbackVectorTestVectorStoreICBasicTest>, UniquePtrFeedbackVectorTestVectorStoreICBasicTest>(TestFactoryImpl::<FeedbackVectorTestVectorStoreICBasicTest>::new_feedback_vector_test_vector_store_ic_basic_test())).0) as *mut TestFactoryBase)
    };
}

impl FeedbackVectorTestVectorStoreICBasicTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FeedbackVectorTest::construct(this as *mut FeedbackVectorTest);
        *(this as *mut *const rt::Table) = rt::table!(FEEDBACK_VECTOR_TEST_VECTOR_STORE_IC_BASIC_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FeedbackVectorTest::destroy(this as *mut FeedbackVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTestVectorStoreICBasicTestVtable {
    pub destroy: unsafe fn(*mut FeedbackVectorTestVectorStoreICBasicTest),
    pub delete: unsafe fn(*mut FeedbackVectorTestVectorStoreICBasicTest),
    pub set_up: unsafe fn(*mut FeedbackVectorTestVectorStoreICBasicTest),
    pub tear_down: unsafe fn(*mut FeedbackVectorTestVectorStoreICBasicTest),
    pub test_body: unsafe fn(*mut FeedbackVectorTestVectorStoreICBasicTest),
    pub setup: unsafe fn(*mut FeedbackVectorTestVectorStoreICBasicTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FEEDBACK_VECTOR_TEST_VECTOR_STORE_IC_BASIC_TEST_VTABLE: rt::Const<(
    rt::VTable<FeedbackVectorTestVectorStoreICBasicTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FeedbackVectorTestVectorStoreICBasicTestVtable {
        destroy: FeedbackVectorTestVectorStoreICBasicTest::destroy,
        delete: |p0| unsafe {
            FeedbackVectorTestVectorStoreICBasicTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FeedbackVectorTestVectorStoreICBasicTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTestDefineNamedOwnInLiteralICTest {
    pub base: FeedbackVectorTest,
}

impl FeedbackVectorTestDefineNamedOwnInLiteralICTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !V8_FLAGS.use_ic.to_bool() {
            return;
        }
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<TestWithPlatform, { CountersMode::NoCounters as u32 }>,
        )));
        TestWithIsolate::try_run_js(
            this as *mut TestWithIsolate,
            c"function f(v) {  return {a: 0, b: v, c: 0};}%EnsureFeedbackVectorForFunction(f);f(1);f(2);f(3);".as_ptr(),
        );
        let f = FeedbackVectorTest::get_function(this as *mut FeedbackVectorTest, c"f".as_ptr());
        // There should be one IC slot.
        let feedback_vector = Handle::<FeedbackVector>::with_object(
            JSFunction::feedback_vector(f.arrow().arrow().arrow()),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        rt::scoped!(FeedbackVectorHelper, helper = FeedbackVectorHelper::new(feedback_vector));
        let _cmp = cmp_eq_impl_i32(2, FeedbackVectorHelper::slot_count(&raw const helper));
        rt::check!(_cmp, v8_fatal, c"2 == helper.slot_count()");
        let _cmp = cmp_eq_impl_feedback_slot_kind(
            FeedbackSlotKind::Literal,
            FeedbackVector::get_kind(
                FeedbackVectorHelper::vector(&raw mut helper).arrow().arrow().arrow(),
                FeedbackVectorHelper::slot(&raw const helper, 0),
            ),
        );
        rt::check!(_cmp, v8_fatal, c"FeedbackSlotKind::kLiteral == helper.vector()->GetKind(helper.slot(0))");
        let _cmp = cmp_eq_impl_feedback_slot_kind(
            FeedbackSlotKind::DefineNamedOwn,
            FeedbackVector::get_kind(
                FeedbackVectorHelper::vector(&raw mut helper).arrow().arrow().arrow(),
                FeedbackVectorHelper::slot(&raw const helper, 1),
            ),
        );
        rt::check!(_cmp, v8_fatal, c"FeedbackSlotKind::kDefineNamedOwn == helper.vector()->GetKind(helper.slot(1))");
        rt::local!(
            nexus = FeedbackNexus::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                feedback_vector,
                FeedbackVectorHelper::slot(&raw const helper, 1)
            )
        );
        let _cmp = cmp_eq_impl_inline_cache_state(InlineCacheState::MONOMORPHIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, v8_fatal, c"InlineCacheState::MONOMORPHIC == nexus.ic_state()");
    }
}

pub static FEEDBACK_VECTOR_TEST_DEFINE_NAMED_OWN_IN_LITERAL_IC_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_feedback_vector_test_define_named_own_in_literal_ic_test_test_info() {
    *FEEDBACK_VECTOR_TEST_DEFINE_NAMED_OWN_IN_LITERAL_IC_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"FeedbackVectorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"DefineNamedOwnInLiteralIC".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 748)).0, get_type_id_feedback_vector_test(), SuiteApiResolver::<FeedbackVectorTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(), 748), SuiteApiResolver::<FeedbackVectorTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(), 748), UniquePtrFeedbackVectorTestDefineNamedOwnInLiteralICTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<FeedbackVectorTestDefineNamedOwnInLiteralICTest>, UniquePtrFeedbackVectorTestDefineNamedOwnInLiteralICTest>(TestFactoryImpl::<FeedbackVectorTestDefineNamedOwnInLiteralICTest>::new_feedback_vector_test_define_named_own_in_literal_ic_test())).0) as *mut TestFactoryBase)
    };
}

impl FeedbackVectorTestDefineNamedOwnInLiteralICTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FeedbackVectorTest::construct(this as *mut FeedbackVectorTest);
        *(this as *mut *const rt::Table) = rt::table!(FEEDBACK_VECTOR_TEST_DEFINE_NAMED_OWN_IN_LITERAL_IC_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FeedbackVectorTest::destroy(this as *mut FeedbackVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTestDefineNamedOwnInLiteralICTestVtable {
    pub destroy: unsafe fn(*mut FeedbackVectorTestDefineNamedOwnInLiteralICTest),
    pub delete: unsafe fn(*mut FeedbackVectorTestDefineNamedOwnInLiteralICTest),
    pub set_up: unsafe fn(*mut FeedbackVectorTestDefineNamedOwnInLiteralICTest),
    pub tear_down: unsafe fn(*mut FeedbackVectorTestDefineNamedOwnInLiteralICTest),
    pub test_body: unsafe fn(*mut FeedbackVectorTestDefineNamedOwnInLiteralICTest),
    pub setup: unsafe fn(*mut FeedbackVectorTestDefineNamedOwnInLiteralICTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FEEDBACK_VECTOR_TEST_DEFINE_NAMED_OWN_IN_LITERAL_IC_TEST_VTABLE: rt::Const<(
    rt::VTable<FeedbackVectorTestDefineNamedOwnInLiteralICTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FeedbackVectorTestDefineNamedOwnInLiteralICTestVtable {
        destroy: FeedbackVectorTestDefineNamedOwnInLiteralICTest::destroy,
        delete: |p0| unsafe {
            FeedbackVectorTestDefineNamedOwnInLiteralICTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FeedbackVectorTestDefineNamedOwnInLiteralICTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTestDefineNamedOwnICTest {
    pub base: FeedbackVectorTest,
}

impl FeedbackVectorTestDefineNamedOwnICTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !V8_FLAGS.use_ic.to_bool() {
            return;
        }
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).lazy_feedback_allocation, false);
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<TestWithPlatform, { CountersMode::NoCounters as u32 }>,
        )));
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        TestWithIsolate::try_run_js(
            this as *mut TestWithIsolate,
            c"var C = class {  a = 1;};new C();new C();new C();".as_ptr(),
        );
        let c = FeedbackVectorTest::get_function(this as *mut FeedbackVectorTest, c"C".as_ptr());
        let initializer = DirectHandle::<JSFunction>::from_handle(cast::<
            Handle<objects::Object>,
            Handle<JSFunction>,
            JSFunction,
            objects::Object,
        >(
            JSReceiver::get_property(
                isolate,
                DirectHandle::<JSReceiver>::from_direct_handle_js_function(c),
                DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::class_fields_symbol::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                )),
            )
            .to_handle_checked(),
        ));
        // There should be one IC slot in the instance members initializer.
        let feedback_vector = Handle::<FeedbackVector>::with_object(
            JSFunction::feedback_vector(initializer.arrow().arrow().arrow()),
            isolate,
        );
        rt::scoped!(FeedbackVectorHelper, helper = FeedbackVectorHelper::new(feedback_vector));
        let _cmp = cmp_eq_impl_i32(1, FeedbackVectorHelper::slot_count(&raw const helper));
        rt::check!(_cmp, v8_fatal, c"1 == helper.slot_count()");
        let _cmp = cmp_eq_impl_feedback_slot_kind(
            FeedbackSlotKind::DefineNamedOwn,
            FeedbackVector::get_kind(
                FeedbackVectorHelper::vector(&raw mut helper).arrow().arrow().arrow(),
                FeedbackVectorHelper::slot(&raw const helper, 0),
            ),
        );
        rt::check!(_cmp, v8_fatal, c"FeedbackSlotKind::kDefineNamedOwn == helper.vector()->GetKind(helper.slot(0))");
        rt::local!(
            nexus =
                FeedbackNexus::construct(isolate, feedback_vector, FeedbackVectorHelper::slot(&raw const helper, 0))
        );
        let _cmp = cmp_eq_impl_inline_cache_state(InlineCacheState::MONOMORPHIC, FeedbackNexus::ic_state(nexus));
        rt::check!(_cmp, v8_fatal, c"InlineCacheState::MONOMORPHIC == nexus.ic_state()");
    }
}

pub static FEEDBACK_VECTOR_TEST_DEFINE_NAMED_OWN_IC_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_feedback_vector_test_define_named_own_ic_test_test_info() {
    *FEEDBACK_VECTOR_TEST_DEFINE_NAMED_OWN_IC_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"FeedbackVectorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"DefineNamedOwnIC".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 773)).0, get_type_id_feedback_vector_test(), SuiteApiResolver::<FeedbackVectorTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(), 773), SuiteApiResolver::<FeedbackVectorTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(), 773), UniquePtrFeedbackVectorTestDefineNamedOwnICTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<FeedbackVectorTestDefineNamedOwnICTest>, UniquePtrFeedbackVectorTestDefineNamedOwnICTest>(TestFactoryImpl::<FeedbackVectorTestDefineNamedOwnICTest>::new_feedback_vector_test_define_named_own_ic_test())).0) as *mut TestFactoryBase)
    };
}

impl FeedbackVectorTestDefineNamedOwnICTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FeedbackVectorTest::construct(this as *mut FeedbackVectorTest);
        *(this as *mut *const rt::Table) = rt::table!(FEEDBACK_VECTOR_TEST_DEFINE_NAMED_OWN_IC_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FeedbackVectorTest::destroy(this as *mut FeedbackVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTestDefineNamedOwnICTestVtable {
    pub destroy: unsafe fn(*mut FeedbackVectorTestDefineNamedOwnICTest),
    pub delete: unsafe fn(*mut FeedbackVectorTestDefineNamedOwnICTest),
    pub set_up: unsafe fn(*mut FeedbackVectorTestDefineNamedOwnICTest),
    pub tear_down: unsafe fn(*mut FeedbackVectorTestDefineNamedOwnICTest),
    pub test_body: unsafe fn(*mut FeedbackVectorTestDefineNamedOwnICTest),
    pub setup: unsafe fn(*mut FeedbackVectorTestDefineNamedOwnICTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FEEDBACK_VECTOR_TEST_DEFINE_NAMED_OWN_IC_TEST_VTABLE: rt::Const<(
    rt::VTable<FeedbackVectorTestDefineNamedOwnICTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FeedbackVectorTestDefineNamedOwnICTestVtable {
        destroy: FeedbackVectorTestDefineNamedOwnICTest::destroy,
        delete: |p0| unsafe {
            FeedbackVectorTestDefineNamedOwnICTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FeedbackVectorTestDefineNamedOwnICTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTestMaxLengthAndSizeForTest {
    pub base: FeedbackVectorTest,
}

impl FeedbackVectorTestMaxLengthAndSizeForTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"FeedbackVector::kHeaderSize".as_ptr(),
                c"FeedbackVector::SizeFor(0)".as_ptr(),
                HEADER_SIZE_STATIC.p(),
                &FeedbackVector::size_for(0),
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
                        c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                        810,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"FeedbackVector::kHeaderSize + 10 * kTaggedSize".as_ptr(),
                c"FeedbackVector::SizeFor(10)".as_ptr(),
                &(FeedbackVector::HEADER_SIZE + 10 * TAGGED_SIZE),
                &FeedbackVector::size_for(10),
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
                        c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                        812,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"FeedbackVector::kHeaderSize + FeedbackVector::kMaxLength * kTaggedSize".as_ptr(),
                c"FeedbackVector::SizeFor(FeedbackVector::kMaxLength)".as_ptr(),
                &(FeedbackVector::HEADER_SIZE + FeedbackVector::MAX_LENGTH * TAGGED_SIZE),
                &FeedbackVector::size_for(FeedbackVector::MAX_LENGTH),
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
                        c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                        815,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"{ FeedbackVector::SizeFor(-1); }".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), c".*".as_ptr());
                            t.live()
                        },
                        c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                        817,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_p(gtest_dt));
                    match DeathTest::assume_role(gtest_dt) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                FeedbackVector::size_for(-1);
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                        817,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"{ FeedbackVector::SizeFor(FeedbackVector::kMaxLength + 1); }".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), c".*".as_ptr());
                            t.live()
                        },
                        c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                        819,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 2;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_p(gtest_dt));
                    match DeathTest::assume_role(gtest_dt) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 2;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                FeedbackVector::size_for(FeedbackVector::MAX_LENGTH + 1);
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                        819,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"{ FeedbackVector::SizeFor(1 << 30); }".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), c".*".as_ptr());
                            t.live()
                        },
                        c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                        820,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 3;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_p(gtest_dt));
                    match DeathTest::assume_role(gtest_dt) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 3;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                FeedbackVector::size_for(1 << 30);
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(),
                        820,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static FEEDBACK_VECTOR_TEST_MAX_LENGTH_AND_SIZE_FOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_feedback_vector_test_max_length_and_size_for_test_test_info() {
    *FEEDBACK_VECTOR_TEST_MAX_LENGTH_AND_SIZE_FOR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"FeedbackVectorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"MaxLengthAndSizeFor".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 802)).0, get_type_id_feedback_vector_test(), SuiteApiResolver::<FeedbackVectorTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(), 802), SuiteApiResolver::<FeedbackVectorTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/feedback-vector-unittest.cc".as_ptr(), 802), UniquePtrFeedbackVectorTestMaxLengthAndSizeForTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<FeedbackVectorTestMaxLengthAndSizeForTest>, UniquePtrFeedbackVectorTestMaxLengthAndSizeForTest>(TestFactoryImpl::<FeedbackVectorTestMaxLengthAndSizeForTest>::new_feedback_vector_test_max_length_and_size_for_test())).0) as *mut TestFactoryBase)
    };
}

impl FeedbackVectorTestMaxLengthAndSizeForTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FeedbackVectorTest::construct(this as *mut FeedbackVectorTest);
        *(this as *mut *const rt::Table) = rt::table!(FEEDBACK_VECTOR_TEST_MAX_LENGTH_AND_SIZE_FOR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FeedbackVectorTest::destroy(this as *mut FeedbackVectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorTestMaxLengthAndSizeForTestVtable {
    pub destroy: unsafe fn(*mut FeedbackVectorTestMaxLengthAndSizeForTest),
    pub delete: unsafe fn(*mut FeedbackVectorTestMaxLengthAndSizeForTest),
    pub set_up: unsafe fn(*mut FeedbackVectorTestMaxLengthAndSizeForTest),
    pub tear_down: unsafe fn(*mut FeedbackVectorTestMaxLengthAndSizeForTest),
    pub test_body: unsafe fn(*mut FeedbackVectorTestMaxLengthAndSizeForTest),
    pub setup: unsafe fn(*mut FeedbackVectorTestMaxLengthAndSizeForTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FEEDBACK_VECTOR_TEST_MAX_LENGTH_AND_SIZE_FOR_TEST_VTABLE: rt::Const<(
    rt::VTable<FeedbackVectorTestMaxLengthAndSizeForTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FeedbackVectorTestMaxLengthAndSizeForTestVtable {
        destroy: FeedbackVectorTestMaxLengthAndSizeForTest::destroy,
        delete: |p0| unsafe {
            FeedbackVectorTestMaxLengthAndSizeForTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FeedbackVectorTestMaxLengthAndSizeForTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
