// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/weak-references-unittest.cc

use crate::instance_types;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_value::Value;
use crate::lib::memory::{
    UniquePtrWeakReferencesTestEmptyWeakArrayTest,
    UniquePtrWeakReferencesTestObjectWithClearedWeakReferencePromotedTest,
    UniquePtrWeakReferencesTestObjectWithWeakFieldDiesTest,
    UniquePtrWeakReferencesTestObjectWithWeakReferencePromotedTest,
    UniquePtrWeakReferencesTestProtectedWeakFixedArrayTest, UniquePtrWeakReferencesTestPrototypeUsersBasicTest,
    UniquePtrWeakReferencesTestPrototypeUsersCompactedTest, UniquePtrWeakReferencesTestRegress7768Test,
    UniquePtrWeakReferencesTestWeakArrayListBasicTest, UniquePtrWeakReferencesTestWeakArrayListRemoveTest,
    UniquePtrWeakReferencesTestWeakArraysBasicTest, UniquePtrWeakReferencesTestWeakReferenceWriteBarrierTest,
    UniquePtrWeakReferencesTestWeakReferencesBasicTest, UniquePtrWeakReferencesTestWeakReferencesOldToClearedTest,
    UniquePtrWeakReferencesTestWeakReferencesOldToNewScavengedTest,
    UniquePtrWeakReferencesTestWeakReferencesOldToNewTest, UniquePtrWeakReferencesTestWeakReferencesOldToOldTest,
    allocator, default_delete, make_unique, unique_ptr,
};
use crate::lib::string::string;
use crate::lib::variant::{UnionZone, __traits_2, variant_2};
use crate::src::api::api::Utils;
use crate::src::base::logging;
use crate::src::base::logging::{
    check, check_eq, check_eq_2, cmp_eq_impl_heap_object, cmp_eq_impl_i32_lhs, cmp_eq_impl_tagged_heap_object, v8_fatal,
};
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::codegen::assembler::{AssemblerBuffer, AssemblerOptions, BuiltinCallJumpMode};
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::x64::assembler_x64::Assembler;
use crate::src::common::globals::{AllocationHint, AllocationType, HeapObjectReferenceType};
use crate::src::copies::base::logging::{cmp_eq_impl_maybe_object, cmp_gt_impl_lhs_u32};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::handles::maybe_handles::MaybeObjectDirectHandle;
use crate::src::heap::factory::{CodeBuilder, Factory};
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::{DisableConservativeStackScanningScopeForTesting, Heap};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::memory_allocator::MemoryAllocator;
use crate::src::heap::normal_page::NormalPage;
use crate::src::ic::handler_configuration::LoadHandler;
use crate::src::objects::casting::cast;
use crate::src::objects::cell::Cell;
use crate::src::objects::code::{Code, CodeWrapper};
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::data_handler::DataHandler;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::fixed_array::{
    DEFAULT_MODE, FixedArray, TaggedArrayBase, TaggedArrayBaseProtectedWeakFixedArray, TrustedFixedArray,
    WeakArrayList, WeakFixedArray,
};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::{
    HeapObject, is_code_heap_object, is_fixed_array_heap_object, is_weak_array_list_heap_object,
    is_weak_fixed_array_heap_object,
};
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::maybe_object::CLEARED_WEAK_VALUE;
use crate::src::objects::object_predicates::is_smi;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::prototype_info::PrototypeUsers;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{
    Tagged, TaggedHeapObject, TaggedObject, TaggedSmi, TaggedUnion, TaggedUnionTrustedObject, make_weak,
};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::{MaybeObject, Union};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_undefined;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_heap_internals_and_context;
use crate::test_::unittests::heap::heap_utils::{
    ManualEvacuationCandidatesSelectionScope, ManualGCScope, TestWithHeapInternals, WithCppHeap,
    is_new_object_in_correct_generation,
};
use crate::test_::unittests::test_utils::{
    CountersMode, TestWithHeapInternalsAndContext, TestWithPlatform, WithInternalIsolateMixinWithCppHeap,
    WithIsolateMixin, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

pub unsafe fn create_load_handler_for_test(factory: *mut Factory, allocation: AllocationType) -> Handle<LoadHandler> {
    let result = Factory::new_load_handler(factory, 1, allocation);
    DataHandler::set_smi_handler(result.arrow().arrow() as *mut DataHandler, Smi::zero());
    DataHandler::set_validity_cell(
        result.arrow().arrow() as *mut DataHandler,
        TaggedUnion::<Union<Smi, Cell>, TaggedObject>::from_tagged_smi(Smi::zero()),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    DataHandler::set_data1(
        result.arrow().arrow() as *mut DataHandler,
        TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_smi(
            Smi::zero(),
        ),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    result
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTestWeakReferencesBasicTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl WeakReferencesTestWeakReferencesBasicTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >
            ))
        );
        rt::object!(
            no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals)
            )
        );
        let lh = create_load_handler_for_test(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                this as *const WithInternalIsolateMixinWithCppHeap,
            ),
            AllocationType::Young,
        );
        if !FlagValues::SINGLE_GENERATION.to_bool() {
            check!(HeapLayout::in_young_generation_heap_object(lh.deref().base), c"HeapLayout::InYoungGeneration(*lh)");
        }
        let code_object = DataHandler::data1(lh.arrow().arrow() as *const DataHandler);
        check!(is_smi(code_object.base), c"IsSmi(code_object)");
        TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
        check!(!HeapLayout::in_young_generation_heap_object(lh.deref().base), c"!HeapLayout::InYoungGeneration(*lh)");
        let _cmp = cmp_eq_impl_maybe_object(code_object, DataHandler::data1(lh.arrow().arrow() as *const DataHandler));
        rt::check!(_cmp, v8_fatal, c"code_object == lh->data1()");
        {
            let _inner_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >,
            )));
            // Create a new Code.
            rt::object!(
                assm = Assembler::construct_zone(
                    &variant_2::<__traits_2<*mut Zone, *mut AccountingAllocator>, UnionZone>::new::<
                        *mut AccountingAllocator,
                        *mut AccountingAllocator,
                    >(Isolate::allocator(WithIsolateScopeMixin::<
                        WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                    >::i_isolate(
                        this as *const WithIsolateScopeMixin<
                            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                        >
                    ))),
                    &AssemblerOptions {
                        record_reloc_info_for_serialization: true,
                        enable_root_relative_access: false,
                        enable_simulator_code: false,
                        isolate_independent_code: false,
                        builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                        use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                        generating_embedded_builtin: false,
                        code_range_base: 0,
                        collect_win64_unwind_info: false,
                        emit_code_comments: FlagValues::CODE_COMMENTS.to_bool(),
                        is_wasm: false
                    },
                    unique_ptr::<AssemblerBuffer, default_delete<AssemblerBuffer>>::new()
                )
            );
            Assembler::nop(assm); // supported on all architectures
            let mut desc = CodeDesc::new();
            Assembler::get_code_isolate(
                assm,
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(
                    this as *const WithIsolateScopeMixin<
                        WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                    >,
                ),
                &raw mut desc,
            );
            let code: Handle<Code> = {
                rt::local!(
                    t = CodeBuilder::construct(
                        WithIsolateScopeMixin::<
                            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                        >::i_isolate(
                            this as *const WithIsolateScopeMixin<
                                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                            >
                        ),
                        &raw const desc,
                        CodeKind::FOR_TESTING
                    )
                );
                CodeBuilder::build(t)
            };
            check!(is_code_heap_object(code.deref().base), c"IsCode(*code)");
            // We cannot store the Code object itself into the tagged field as it will
            // be located outside of the main pointer compression cage when the sandbox
            // is enabled. So instead we use the Code's wrapper object.
            DataHandler::set_data1(lh.arrow().arrow() as *mut DataHandler, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_weak::<CodeWrapper>(make_weak::<CodeWrapper>(Code::wrapper(code.arrow().arrow()))), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            let mut code_wrapper_heap_object = TaggedHeapObject::new();
            check!(
                DataHandler::data1(lh.arrow().arrow() as *const DataHandler)
                    .base
                    .get_heap_object_if_weak_weak(&raw mut code_wrapper_heap_object),
                c"lh->data1().GetHeapObjectIfWeak(&code_wrapper_heap_object)"
            );
            let _cmp = cmp_eq_impl_tagged_heap_object::<CodeWrapper>(
                Code::wrapper(code.arrow().arrow()),
                code_wrapper_heap_object,
            );
            rt::check!(_cmp, v8_fatal, c"code->wrapper() == code_wrapper_heap_object");
            TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
            check!(
                DataHandler::data1(lh.arrow().arrow() as *const DataHandler)
                    .base
                    .get_heap_object_if_weak_weak(&raw mut code_wrapper_heap_object),
                c"lh->data1().GetHeapObjectIfWeak(&code_wrapper_heap_object)"
            );
            let _cmp = cmp_eq_impl_tagged_heap_object::<CodeWrapper>(
                Code::wrapper(code.arrow().arrow()),
                code_wrapper_heap_object,
            );
            rt::check!(_cmp, v8_fatal, c"code->wrapper() == code_wrapper_heap_object");
        }
        TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
        check!(
            DataHandler::data1(lh.arrow().arrow() as *const DataHandler).base.is_cleared_weak(),
            c"lh->data1().IsCleared()"
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WeakReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"WeakReferencesBasic".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 38)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 38), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 38), UniquePtrWeakReferencesTestWeakReferencesBasicTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WeakReferencesTestWeakReferencesBasicTest>, UniquePtrWeakReferencesTestWeakReferencesBasicTest>(TestFactoryImpl::<WeakReferencesTestWeakReferencesBasicTest>::new_weak_references_test_weak_references_basic_test())).0) as *mut TestFactoryBase)
    };
}

impl WeakReferencesTestWeakReferencesBasicTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) = rt::table!(WEAK_REFERENCES_TEST_WEAK_REFERENCES_BASIC_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTestWeakReferencesBasicTestVtable {
    pub destroy: unsafe fn(*mut WeakReferencesTestWeakReferencesBasicTest),
    pub delete: unsafe fn(*mut WeakReferencesTestWeakReferencesBasicTest),
    pub set_up: unsafe fn(*mut WeakReferencesTestWeakReferencesBasicTest),
    pub tear_down: unsafe fn(*mut WeakReferencesTestWeakReferencesBasicTest),
    pub test_body: unsafe fn(*mut WeakReferencesTestWeakReferencesBasicTest),
    pub setup: unsafe fn(*mut WeakReferencesTestWeakReferencesBasicTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WEAK_REFERENCES_TEST_WEAK_REFERENCES_BASIC_TEST_VTABLE: rt::Const<(
    rt::VTable<WeakReferencesTestWeakReferencesBasicTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakReferencesTestWeakReferencesBasicTestVtable {
        destroy: WeakReferencesTestWeakReferencesBasicTest::destroy,
        delete: |p0| unsafe {
            WeakReferencesTestWeakReferencesBasicTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WeakReferencesTestWeakReferencesBasicTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTestWeakReferencesOldToOldTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl WeakReferencesTestWeakReferencesOldToOldTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Like WeakReferencesBasic, but the updated weak slot is in the old space,
        // and referring to an old space object.
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >
            ))
        );
        let _manual_evacuation_candidate_selection_scope =
            rt::scoped(ManualEvacuationCandidatesSelectionScope::new(manual_gc_scope));
        let lh = DirectHandle::<LoadHandler>::from_handle(create_load_handler_for_test(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                this as *const WithInternalIsolateMixinWithCppHeap,
            ),
            AllocationType::Old,
        ));
        check!(
            Heap::in_old_space(
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
                TaggedObject::from_tagged_impl(lh.deref().base.base)
            ),
            c"heap()->InOldSpace(*lh)"
        );
        // Create a new FixedArray which the LoadHandler will point to.
        let fixed_array = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                this as *const WithInternalIsolateMixinWithCppHeap,
            ) as *mut FactoryBase<Factory>,
            1,
            AllocationType::Old,
            AllocationHint::new(),
        ));
        check!(
            Heap::in_old_space(
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
                TaggedObject::from_tagged_impl(fixed_array.deref().base.base)
            ),
            c"heap()->InOldSpace(*fixed_array)"
        );
        DataHandler::set_data1(
            lh.arrow().arrow().arrow() as *mut DataHandler,
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_weak::<
                FixedArray,
            >(make_weak::<FixedArray>(fixed_array.deref())),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        let page_before_gc = NormalPage::from_heap_object(fixed_array.deref().base);
        TestWithHeapInternals::force_evacuation_candidate(this as *mut TestWithHeapInternals, page_before_gc);
        TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
        check!(
            Heap::in_old_space(
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
                TaggedObject::from_tagged_impl(fixed_array.deref().base.base)
            ),
            c"heap()->InOldSpace(*fixed_array)"
        );
        let mut heap_object = TaggedHeapObject::new();
        check!(
            DataHandler::data1(lh.arrow().arrow().arrow() as *const DataHandler)
                .base
                .get_heap_object_if_weak_weak(&raw mut heap_object),
            c"lh->data1().GetHeapObjectIfWeak(&heap_object)"
        );
        let _cmp = cmp_eq_impl_heap_object::<FixedArray>(heap_object, fixed_array.deref());
        rt::check!(_cmp, v8_fatal, c"heap_object == *fixed_array");
    }
}

pub static WEAK_REFERENCES_TEST_WEAK_REFERENCES_OLD_TO_OLD_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_weak_references_test_weak_references_old_to_old_test_test_info() {
    *WEAK_REFERENCES_TEST_WEAK_REFERENCES_OLD_TO_OLD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WeakReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"WeakReferencesOldToOld".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 82)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 82), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 82), UniquePtrWeakReferencesTestWeakReferencesOldToOldTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WeakReferencesTestWeakReferencesOldToOldTest>, UniquePtrWeakReferencesTestWeakReferencesOldToOldTest>(TestFactoryImpl::<WeakReferencesTestWeakReferencesOldToOldTest>::new_weak_references_test_weak_references_old_to_old_test())).0) as *mut TestFactoryBase)
    };
}

impl WeakReferencesTestWeakReferencesOldToOldTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) = rt::table!(WEAK_REFERENCES_TEST_WEAK_REFERENCES_OLD_TO_OLD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTestWeakReferencesOldToOldTestVtable {
    pub destroy: unsafe fn(*mut WeakReferencesTestWeakReferencesOldToOldTest),
    pub delete: unsafe fn(*mut WeakReferencesTestWeakReferencesOldToOldTest),
    pub set_up: unsafe fn(*mut WeakReferencesTestWeakReferencesOldToOldTest),
    pub tear_down: unsafe fn(*mut WeakReferencesTestWeakReferencesOldToOldTest),
    pub test_body: unsafe fn(*mut WeakReferencesTestWeakReferencesOldToOldTest),
    pub setup: unsafe fn(*mut WeakReferencesTestWeakReferencesOldToOldTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WEAK_REFERENCES_TEST_WEAK_REFERENCES_OLD_TO_OLD_TEST_VTABLE: rt::Const<(
    rt::VTable<WeakReferencesTestWeakReferencesOldToOldTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakReferencesTestWeakReferencesOldToOldTestVtable {
        destroy: WeakReferencesTestWeakReferencesOldToOldTest::destroy,
        delete: |p0| unsafe {
            WeakReferencesTestWeakReferencesOldToOldTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WeakReferencesTestWeakReferencesOldToOldTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTestWeakReferencesOldToNewTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl WeakReferencesTestWeakReferencesOldToNewTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Like WeakReferencesBasic, but the updated weak slot is in the old space,
        // and referring to an new space object.
        if FlagValues::SINGLE_GENERATION.to_bool() {
            return;
        }
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >
            ))
        );
        let lh = DirectHandle::<LoadHandler>::from_handle(create_load_handler_for_test(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                this as *const WithInternalIsolateMixinWithCppHeap,
            ),
            AllocationType::Old,
        ));
        check!(
            Heap::in_old_space(
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
                TaggedObject::from_tagged_impl(lh.deref().base.base)
            ),
            c"heap()->InOldSpace(*lh)"
        );
        // Create a new FixedArray which the LoadHandler will point to.
        let fixed_array = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                this as *const WithInternalIsolateMixinWithCppHeap,
            ) as *mut FactoryBase<Factory>,
            1,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        check!(
            HeapLayout::in_young_generation_heap_object(fixed_array.deref().base),
            c"HeapLayout::InYoungGeneration(*fixed_array)"
        );
        DataHandler::set_data1(
            lh.arrow().arrow().arrow() as *mut DataHandler,
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_weak::<
                FixedArray,
            >(make_weak::<FixedArray>(fixed_array.deref())),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
        let mut heap_object = TaggedHeapObject::new();
        check!(
            DataHandler::data1(lh.arrow().arrow().arrow() as *const DataHandler)
                .base
                .get_heap_object_if_weak_weak(&raw mut heap_object),
            c"lh->data1().GetHeapObjectIfWeak(&heap_object)"
        );
        let _cmp = cmp_eq_impl_heap_object::<FixedArray>(heap_object, fixed_array.deref());
        rt::check!(_cmp, v8_fatal, c"heap_object == *fixed_array");
    }
}

pub static WEAK_REFERENCES_TEST_WEAK_REFERENCES_OLD_TO_NEW_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_weak_references_test_weak_references_old_to_new_test_test_info() {
    *WEAK_REFERENCES_TEST_WEAK_REFERENCES_OLD_TO_NEW_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WeakReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"WeakReferencesOldToNew".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 109)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 109), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 109), UniquePtrWeakReferencesTestWeakReferencesOldToNewTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WeakReferencesTestWeakReferencesOldToNewTest>, UniquePtrWeakReferencesTestWeakReferencesOldToNewTest>(TestFactoryImpl::<WeakReferencesTestWeakReferencesOldToNewTest>::new_weak_references_test_weak_references_old_to_new_test())).0) as *mut TestFactoryBase)
    };
}

impl WeakReferencesTestWeakReferencesOldToNewTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) = rt::table!(WEAK_REFERENCES_TEST_WEAK_REFERENCES_OLD_TO_NEW_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTestWeakReferencesOldToNewTestVtable {
    pub destroy: unsafe fn(*mut WeakReferencesTestWeakReferencesOldToNewTest),
    pub delete: unsafe fn(*mut WeakReferencesTestWeakReferencesOldToNewTest),
    pub set_up: unsafe fn(*mut WeakReferencesTestWeakReferencesOldToNewTest),
    pub tear_down: unsafe fn(*mut WeakReferencesTestWeakReferencesOldToNewTest),
    pub test_body: unsafe fn(*mut WeakReferencesTestWeakReferencesOldToNewTest),
    pub setup: unsafe fn(*mut WeakReferencesTestWeakReferencesOldToNewTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WEAK_REFERENCES_TEST_WEAK_REFERENCES_OLD_TO_NEW_TEST_VTABLE: rt::Const<(
    rt::VTable<WeakReferencesTestWeakReferencesOldToNewTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakReferencesTestWeakReferencesOldToNewTestVtable {
        destroy: WeakReferencesTestWeakReferencesOldToNewTest::destroy,
        delete: |p0| unsafe {
            WeakReferencesTestWeakReferencesOldToNewTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WeakReferencesTestWeakReferencesOldToNewTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTestWeakReferencesOldToNewScavengedTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl WeakReferencesTestWeakReferencesOldToNewScavengedTest {
    pub unsafe fn test_body(this: *mut Self) {
        if FlagValues::SINGLE_GENERATION.to_bool() {
            return;
        }
        // Like WeakReferencesBasic, but the updated weak slot is in the old space,
        // and referring to an new space object, which is then scavenged.
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >
            ))
        );
        let lh = DirectHandle::<LoadHandler>::from_handle(create_load_handler_for_test(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                this as *const WithInternalIsolateMixinWithCppHeap,
            ),
            AllocationType::Old,
        ));
        check!(
            Heap::in_old_space(
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
                TaggedObject::from_tagged_impl(lh.deref().base.base)
            ),
            c"heap()->InOldSpace(*lh)"
        );
        // Create a new FixedArray which the LoadHandler will point to.
        let fixed_array = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                this as *const WithInternalIsolateMixinWithCppHeap,
            ) as *mut FactoryBase<Factory>,
            1,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        check!(
            HeapLayout::in_young_generation_heap_object(fixed_array.deref().base),
            c"HeapLayout::InYoungGeneration(*fixed_array)"
        );
        DataHandler::set_data1(
            lh.arrow().arrow().arrow() as *mut DataHandler,
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_weak::<
                FixedArray,
            >(make_weak::<FixedArray>(fixed_array.deref())),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        TestWithHeapInternals::invoke_minor_gc(this as *mut TestWithHeapInternals);
        let mut heap_object = TaggedHeapObject::new();
        check!(
            DataHandler::data1(lh.arrow().arrow().arrow() as *const DataHandler)
                .base
                .get_heap_object_if_weak_weak(&raw mut heap_object),
            c"lh->data1().GetHeapObjectIfWeak(&heap_object)"
        );
        let _cmp = cmp_eq_impl_heap_object::<FixedArray>(heap_object, fixed_array.deref());
        rt::check!(_cmp, v8_fatal, c"heap_object == *fixed_array");
    }
}

pub static WEAK_REFERENCES_TEST_WEAK_REFERENCES_OLD_TO_NEW_SCAVENGED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_weak_references_test_weak_references_old_to_new_scavenged_test_test_info() {
    *WEAK_REFERENCES_TEST_WEAK_REFERENCES_OLD_TO_NEW_SCAVENGED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"WeakReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"WeakReferencesOldToNewScavenged".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                131,
            ))
            .0,
            get_type_id_test_with_heap_internals_and_context(),
            SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                131,
            ),
            SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                131,
            ),
            UniquePtrWeakReferencesTestWeakReferencesOldToNewScavengedTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<WeakReferencesTestWeakReferencesOldToNewScavengedTest>,
                    UniquePtrWeakReferencesTestWeakReferencesOldToNewScavengedTest,
                >(TestFactoryImpl::<
                    WeakReferencesTestWeakReferencesOldToNewScavengedTest,
                >::new_weak_references_test_weak_references_old_to_new_scavenged_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl WeakReferencesTestWeakReferencesOldToNewScavengedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(WEAK_REFERENCES_TEST_WEAK_REFERENCES_OLD_TO_NEW_SCAVENGED_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTestWeakReferencesOldToNewScavengedTestVtable {
    pub destroy: unsafe fn(*mut WeakReferencesTestWeakReferencesOldToNewScavengedTest),
    pub delete: unsafe fn(*mut WeakReferencesTestWeakReferencesOldToNewScavengedTest),
    pub set_up: unsafe fn(*mut WeakReferencesTestWeakReferencesOldToNewScavengedTest),
    pub tear_down: unsafe fn(*mut WeakReferencesTestWeakReferencesOldToNewScavengedTest),
    pub test_body: unsafe fn(*mut WeakReferencesTestWeakReferencesOldToNewScavengedTest),
    pub setup:
        unsafe fn(*mut WeakReferencesTestWeakReferencesOldToNewScavengedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WEAK_REFERENCES_TEST_WEAK_REFERENCES_OLD_TO_NEW_SCAVENGED_TEST_VTABLE: rt::Const<(
    rt::VTable<WeakReferencesTestWeakReferencesOldToNewScavengedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakReferencesTestWeakReferencesOldToNewScavengedTestVtable {
        destroy: WeakReferencesTestWeakReferencesOldToNewScavengedTest::destroy,
        delete: |p0| unsafe {
            WeakReferencesTestWeakReferencesOldToNewScavengedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WeakReferencesTestWeakReferencesOldToNewScavengedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTestWeakReferencesOldToClearedTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl WeakReferencesTestWeakReferencesOldToClearedTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Like WeakReferencesBasic, but the updated weak slot is in the old space,
        // and is cleared.
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >
            ))
        );
        let _manual_evacuation_candidate_selection_scope =
            rt::scoped(ManualEvacuationCandidatesSelectionScope::new(manual_gc_scope));
        let lh = DirectHandle::<LoadHandler>::from_handle(create_load_handler_for_test(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                this as *const WithInternalIsolateMixinWithCppHeap,
            ),
            AllocationType::Old,
        ));
        check!(
            Heap::in_old_space(
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
                TaggedObject::from_tagged_impl(lh.deref().base.base)
            ),
            c"heap()->InOldSpace(*lh)"
        );
        DataHandler::set_data1(lh.arrow().arrow().arrow() as *mut DataHandler, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_cleared_weak_value(CLEARED_WEAK_VALUE), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
        check!(
            DataHandler::data1(lh.arrow().arrow().arrow() as *const DataHandler).base.is_cleared_weak(),
            c"lh->data1().IsCleared()"
        );
    }
}

pub static WEAK_REFERENCES_TEST_WEAK_REFERENCES_OLD_TO_CLEARED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_weak_references_test_weak_references_old_to_cleared_test_test_info() {
    *WEAK_REFERENCES_TEST_WEAK_REFERENCES_OLD_TO_CLEARED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WeakReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"WeakReferencesOldToCleared".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 153)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 153), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 153), UniquePtrWeakReferencesTestWeakReferencesOldToClearedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WeakReferencesTestWeakReferencesOldToClearedTest>, UniquePtrWeakReferencesTestWeakReferencesOldToClearedTest>(TestFactoryImpl::<WeakReferencesTestWeakReferencesOldToClearedTest>::new_weak_references_test_weak_references_old_to_cleared_test())).0) as *mut TestFactoryBase)
    };
}

impl WeakReferencesTestWeakReferencesOldToClearedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) = rt::table!(WEAK_REFERENCES_TEST_WEAK_REFERENCES_OLD_TO_CLEARED_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTestWeakReferencesOldToClearedTestVtable {
    pub destroy: unsafe fn(*mut WeakReferencesTestWeakReferencesOldToClearedTest),
    pub delete: unsafe fn(*mut WeakReferencesTestWeakReferencesOldToClearedTest),
    pub set_up: unsafe fn(*mut WeakReferencesTestWeakReferencesOldToClearedTest),
    pub tear_down: unsafe fn(*mut WeakReferencesTestWeakReferencesOldToClearedTest),
    pub test_body: unsafe fn(*mut WeakReferencesTestWeakReferencesOldToClearedTest),
    pub setup: unsafe fn(*mut WeakReferencesTestWeakReferencesOldToClearedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WEAK_REFERENCES_TEST_WEAK_REFERENCES_OLD_TO_CLEARED_TEST_VTABLE: rt::Const<(
    rt::VTable<WeakReferencesTestWeakReferencesOldToClearedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakReferencesTestWeakReferencesOldToClearedTestVtable {
        destroy: WeakReferencesTestWeakReferencesOldToClearedTest::destroy,
        delete: |p0| unsafe {
            WeakReferencesTestWeakReferencesOldToClearedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WeakReferencesTestWeakReferencesOldToClearedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTestObjectWithWeakFieldDiesTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl WeakReferencesTestObjectWithWeakFieldDiesTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !V8_FLAGS.incremental_marking.to_bool() {
            return;
        }
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >
            ))
        );
        {
            let _outer_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >,
            )));
            let lh = DirectHandle::<LoadHandler>::from_handle(create_load_handler_for_test(
                WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                    this as *const WithInternalIsolateMixinWithCppHeap,
                ),
                AllocationType::Young,
            ));
            check!(is_new_object_in_correct_generation(lh.deref().base), c"IsNewObjectInCorrectGeneration(*lh)");
            {
                let _inner_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(
                    this as *const WithIsolateScopeMixin<
                        WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                    >,
                )));
                // Create a new FixedArray which the LoadHandler will point to.
                let fixed_array = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
                    WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                        this as *const WithInternalIsolateMixinWithCppHeap,
                    ) as *mut FactoryBase<Factory>,
                    1,
                    AllocationType::Young,
                    AllocationHint::new(),
                ));
                check!(
                    is_new_object_in_correct_generation(fixed_array.deref().base),
                    c"IsNewObjectInCorrectGeneration(*fixed_array)"
                );
                DataHandler::set_data1(lh.arrow().arrow().arrow() as *mut DataHandler, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_weak::<FixedArray>(make_weak::<FixedArray>(fixed_array.deref())), WriteBarrierMode::UPDATE_WRITE_BARRIER);
                // inner_scope will go out of scope, so when marking the next time,
                // *fixed_array will stay white.
            }
            // Do marking steps; this will store *lh into the list for later processing
            // (since it points to a white object).
            TestWithHeapInternals::simulate_incremental_marking(this as *mut TestWithHeapInternals, true);
        }
        // lh will die
        TestWithHeapInternals::invoke_minor_gc(this as *mut TestWithHeapInternals);
        // This used to crash when processing the dead weak reference.
        TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
    }
}

pub static WEAK_REFERENCES_TEST_OBJECT_WITH_WEAK_FIELD_DIES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_weak_references_test_object_with_weak_field_dies_test_test_info() {
    *WEAK_REFERENCES_TEST_OBJECT_WITH_WEAK_FIELD_DIES_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WeakReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ObjectWithWeakFieldDies".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 169)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 169), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 169), UniquePtrWeakReferencesTestObjectWithWeakFieldDiesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WeakReferencesTestObjectWithWeakFieldDiesTest>, UniquePtrWeakReferencesTestObjectWithWeakFieldDiesTest>(TestFactoryImpl::<WeakReferencesTestObjectWithWeakFieldDiesTest>::new_weak_references_test_object_with_weak_field_dies_test())).0) as *mut TestFactoryBase)
    };
}

impl WeakReferencesTestObjectWithWeakFieldDiesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) = rt::table!(WEAK_REFERENCES_TEST_OBJECT_WITH_WEAK_FIELD_DIES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTestObjectWithWeakFieldDiesTestVtable {
    pub destroy: unsafe fn(*mut WeakReferencesTestObjectWithWeakFieldDiesTest),
    pub delete: unsafe fn(*mut WeakReferencesTestObjectWithWeakFieldDiesTest),
    pub set_up: unsafe fn(*mut WeakReferencesTestObjectWithWeakFieldDiesTest),
    pub tear_down: unsafe fn(*mut WeakReferencesTestObjectWithWeakFieldDiesTest),
    pub test_body: unsafe fn(*mut WeakReferencesTestObjectWithWeakFieldDiesTest),
    pub setup: unsafe fn(*mut WeakReferencesTestObjectWithWeakFieldDiesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WEAK_REFERENCES_TEST_OBJECT_WITH_WEAK_FIELD_DIES_TEST_VTABLE: rt::Const<(
    rt::VTable<WeakReferencesTestObjectWithWeakFieldDiesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakReferencesTestObjectWithWeakFieldDiesTestVtable {
        destroy: WeakReferencesTestObjectWithWeakFieldDiesTest::destroy,
        delete: |p0| unsafe {
            WeakReferencesTestObjectWithWeakFieldDiesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WeakReferencesTestObjectWithWeakFieldDiesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTestObjectWithWeakReferencePromotedTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl WeakReferencesTestObjectWithWeakReferencePromotedTest {
    pub unsafe fn test_body(this: *mut Self) {
        if FlagValues::SINGLE_GENERATION.to_bool() {
            return;
        }
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >
            ))
        );
        let lh = DirectHandle::<LoadHandler>::from_handle(create_load_handler_for_test(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                this as *const WithInternalIsolateMixinWithCppHeap,
            ),
            AllocationType::Young,
        ));
        check!(HeapLayout::in_young_generation_heap_object(lh.deref().base), c"HeapLayout::InYoungGeneration(*lh)");
        // Create a new FixedArray which the LoadHandler will point to.
        let fixed_array = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                this as *const WithInternalIsolateMixinWithCppHeap,
            ) as *mut FactoryBase<Factory>,
            1,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        check!(
            HeapLayout::in_young_generation_heap_object(fixed_array.deref().base),
            c"HeapLayout::InYoungGeneration(*fixed_array)"
        );
        DataHandler::set_data1(
            lh.arrow().arrow().arrow() as *mut DataHandler,
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_weak::<
                FixedArray,
            >(make_weak::<FixedArray>(fixed_array.deref())),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        TestWithHeapInternals::empty_new_space_using_gc(this as *mut TestWithHeapInternals);
        check!(
            Heap::in_old_space(
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
                TaggedObject::from_tagged_impl(lh.deref().base.base)
            ),
            c"heap()->InOldSpace(*lh)"
        );
        check!(
            Heap::in_old_space(
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
                TaggedObject::from_tagged_impl(fixed_array.deref().base.base)
            ),
            c"heap()->InOldSpace(*fixed_array)"
        );
        let mut heap_object = TaggedHeapObject::new();
        check!(
            DataHandler::data1(lh.arrow().arrow().arrow() as *const DataHandler)
                .base
                .get_heap_object_if_weak_weak(&raw mut heap_object),
            c"lh->data1().GetHeapObjectIfWeak(&heap_object)"
        );
        let _cmp = cmp_eq_impl_heap_object::<FixedArray>(heap_object, fixed_array.deref());
        rt::check!(_cmp, v8_fatal, c"heap_object == *fixed_array");
    }
}

pub static WEAK_REFERENCES_TEST_OBJECT_WITH_WEAK_REFERENCE_PROMOTED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_weak_references_test_object_with_weak_reference_promoted_test_test_info() {
    *WEAK_REFERENCES_TEST_OBJECT_WITH_WEAK_REFERENCE_PROMOTED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"WeakReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"ObjectWithWeakReferencePromoted".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                201,
            ))
            .0,
            get_type_id_test_with_heap_internals_and_context(),
            SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                201,
            ),
            SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                201,
            ),
            UniquePtrWeakReferencesTestObjectWithWeakReferencePromotedTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<WeakReferencesTestObjectWithWeakReferencePromotedTest>,
                    UniquePtrWeakReferencesTestObjectWithWeakReferencePromotedTest,
                >(TestFactoryImpl::<
                    WeakReferencesTestObjectWithWeakReferencePromotedTest,
                >::new_weak_references_test_object_with_weak_reference_promoted_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl WeakReferencesTestObjectWithWeakReferencePromotedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(WEAK_REFERENCES_TEST_OBJECT_WITH_WEAK_REFERENCE_PROMOTED_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTestObjectWithWeakReferencePromotedTestVtable {
    pub destroy: unsafe fn(*mut WeakReferencesTestObjectWithWeakReferencePromotedTest),
    pub delete: unsafe fn(*mut WeakReferencesTestObjectWithWeakReferencePromotedTest),
    pub set_up: unsafe fn(*mut WeakReferencesTestObjectWithWeakReferencePromotedTest),
    pub tear_down: unsafe fn(*mut WeakReferencesTestObjectWithWeakReferencePromotedTest),
    pub test_body: unsafe fn(*mut WeakReferencesTestObjectWithWeakReferencePromotedTest),
    pub setup:
        unsafe fn(*mut WeakReferencesTestObjectWithWeakReferencePromotedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WEAK_REFERENCES_TEST_OBJECT_WITH_WEAK_REFERENCE_PROMOTED_TEST_VTABLE: rt::Const<(
    rt::VTable<WeakReferencesTestObjectWithWeakReferencePromotedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakReferencesTestObjectWithWeakReferencePromotedTestVtable {
        destroy: WeakReferencesTestObjectWithWeakReferencePromotedTest::destroy,
        delete: |p0| unsafe {
            WeakReferencesTestObjectWithWeakReferencePromotedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WeakReferencesTestObjectWithWeakReferencePromotedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTestObjectWithClearedWeakReferencePromotedTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl WeakReferencesTestObjectWithClearedWeakReferencePromotedTest {
    pub unsafe fn test_body(this: *mut Self) {
        if FlagValues::SINGLE_GENERATION.to_bool() || V8_FLAGS.stress_incremental_marking.to_bool() {
            return;
        }
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >
            ))
        );
        let lh = DirectHandle::<LoadHandler>::from_handle(create_load_handler_for_test(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                this as *const WithInternalIsolateMixinWithCppHeap,
            ),
            AllocationType::Young,
        ));
        check!(HeapLayout::in_young_generation_heap_object(lh.deref().base), c"HeapLayout::InYoungGeneration(*lh)");
        DataHandler::set_data1(lh.arrow().arrow().arrow() as *mut DataHandler, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_cleared_weak_value(CLEARED_WEAK_VALUE), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        TestWithHeapInternals::empty_new_space_using_gc(this as *mut TestWithHeapInternals);
        check!(
            Heap::in_old_space(
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
                TaggedObject::from_tagged_impl(lh.deref().base.base)
            ),
            c"heap()->InOldSpace(*lh)"
        );
        check!(
            DataHandler::data1(lh.arrow().arrow().arrow() as *const DataHandler).base.is_cleared_weak(),
            c"lh->data1().IsCleared()"
        );
        TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
        check!(
            DataHandler::data1(lh.arrow().arrow().arrow() as *const DataHandler).base.is_cleared_weak(),
            c"lh->data1().IsCleared()"
        );
    }
}

pub static WEAK_REFERENCES_TEST_OBJECT_WITH_CLEARED_WEAK_REFERENCE_PROMOTED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_weak_references_test_object_with_cleared_weak_reference_promoted_test_test_info() {
    *WEAK_REFERENCES_TEST_OBJECT_WITH_CLEARED_WEAK_REFERENCE_PROMOTED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"WeakReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"ObjectWithClearedWeakReferencePromoted".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                222,
            ))
            .0,
            get_type_id_test_with_heap_internals_and_context(),
            SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                222,
            ),
            SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                222,
            ),
            UniquePtrWeakReferencesTestObjectWithClearedWeakReferencePromotedTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<WeakReferencesTestObjectWithClearedWeakReferencePromotedTest>,
                        UniquePtrWeakReferencesTestObjectWithClearedWeakReferencePromotedTest,
                    >(TestFactoryImpl::<
                        WeakReferencesTestObjectWithClearedWeakReferencePromotedTest,
                    >::new_weak_references_test_object_with_cleared_weak_reference_promoted_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl WeakReferencesTestObjectWithClearedWeakReferencePromotedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(WEAK_REFERENCES_TEST_OBJECT_WITH_CLEARED_WEAK_REFERENCE_PROMOTED_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTestObjectWithClearedWeakReferencePromotedTestVtable {
    pub destroy: unsafe fn(*mut WeakReferencesTestObjectWithClearedWeakReferencePromotedTest),
    pub delete: unsafe fn(*mut WeakReferencesTestObjectWithClearedWeakReferencePromotedTest),
    pub set_up: unsafe fn(*mut WeakReferencesTestObjectWithClearedWeakReferencePromotedTest),
    pub tear_down: unsafe fn(*mut WeakReferencesTestObjectWithClearedWeakReferencePromotedTest),
    pub test_body: unsafe fn(*mut WeakReferencesTestObjectWithClearedWeakReferencePromotedTest),
    pub setup: unsafe fn(
        *mut WeakReferencesTestObjectWithClearedWeakReferencePromotedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WEAK_REFERENCES_TEST_OBJECT_WITH_CLEARED_WEAK_REFERENCE_PROMOTED_TEST_VTABLE: rt::Const<(
    rt::VTable<WeakReferencesTestObjectWithClearedWeakReferencePromotedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakReferencesTestObjectWithClearedWeakReferencePromotedTestVtable {
        destroy: WeakReferencesTestObjectWithClearedWeakReferencePromotedTest::destroy,
        delete: |p0| unsafe {
            WeakReferencesTestObjectWithClearedWeakReferencePromotedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WeakReferencesTestObjectWithClearedWeakReferencePromotedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTestWeakReferenceWriteBarrierTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl WeakReferencesTestWeakReferenceWriteBarrierTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !V8_FLAGS.incremental_marking.to_bool() {
            return;
        }
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >
            ))
        );
        let lh = DirectHandle::<LoadHandler>::from_handle(create_load_handler_for_test(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                this as *const WithInternalIsolateMixinWithCppHeap,
            ),
            AllocationType::Young,
        ));
        check!(is_new_object_in_correct_generation(lh.deref().base), c"IsNewObjectInCorrectGeneration(*lh)");
        let _global_lh = rt::scoped(Global::<Value>::with_isolate(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            Utils::to_local_object(DirectHandle::<Object>::from_direct_handle_load_handler(lh)),
        ));
        {
            let _inner_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >,
            )));
            // Create a new FixedArray which the LoadHandler will point to.
            let fixed_array1 = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
                WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                    this as *const WithInternalIsolateMixinWithCppHeap,
                ) as *mut FactoryBase<Factory>,
                1,
                AllocationType::Young,
                AllocationHint::new(),
            ));
            check!(
                is_new_object_in_correct_generation(fixed_array1.deref().base),
                c"IsNewObjectInCorrectGeneration(*fixed_array1)"
            );
            DataHandler::set_data1(lh.arrow().arrow().arrow() as *mut DataHandler, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_weak::<FixedArray>(make_weak::<FixedArray>(fixed_array1.deref())), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            TestWithHeapInternals::simulate_incremental_marking(this as *mut TestWithHeapInternals, true);
            let fixed_array2 = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
                WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                    this as *const WithInternalIsolateMixinWithCppHeap,
                ) as *mut FactoryBase<Factory>,
                1,
                AllocationType::Young,
                AllocationHint::new(),
            ));
            check!(
                is_new_object_in_correct_generation(fixed_array2.deref().base),
                c"IsNewObjectInCorrectGeneration(*fixed_array2)"
            );
            // This write will trigger the write barrier.
            DataHandler::set_data1(lh.arrow().arrow().arrow() as *mut DataHandler, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_weak::<FixedArray>(make_weak::<FixedArray>(fixed_array2.deref())), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
        TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
        // Check that the write barrier treated the weak reference as strong.
        check!(
            DataHandler::data1(lh.arrow().arrow().arrow() as *const DataHandler).base.is_weak_weak(),
            c"lh->data1().IsWeak()"
        );
    }
}

pub static WEAK_REFERENCES_TEST_WEAK_REFERENCE_WRITE_BARRIER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_weak_references_test_weak_reference_write_barrier_test_test_info() {
    *WEAK_REFERENCES_TEST_WEAK_REFERENCE_WRITE_BARRIER_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WeakReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"WeakReferenceWriteBarrier".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 239)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 239), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 239), UniquePtrWeakReferencesTestWeakReferenceWriteBarrierTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WeakReferencesTestWeakReferenceWriteBarrierTest>, UniquePtrWeakReferencesTestWeakReferenceWriteBarrierTest>(TestFactoryImpl::<WeakReferencesTestWeakReferenceWriteBarrierTest>::new_weak_references_test_weak_reference_write_barrier_test())).0) as *mut TestFactoryBase)
    };
}

impl WeakReferencesTestWeakReferenceWriteBarrierTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) = rt::table!(WEAK_REFERENCES_TEST_WEAK_REFERENCE_WRITE_BARRIER_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTestWeakReferenceWriteBarrierTestVtable {
    pub destroy: unsafe fn(*mut WeakReferencesTestWeakReferenceWriteBarrierTest),
    pub delete: unsafe fn(*mut WeakReferencesTestWeakReferenceWriteBarrierTest),
    pub set_up: unsafe fn(*mut WeakReferencesTestWeakReferenceWriteBarrierTest),
    pub tear_down: unsafe fn(*mut WeakReferencesTestWeakReferenceWriteBarrierTest),
    pub test_body: unsafe fn(*mut WeakReferencesTestWeakReferenceWriteBarrierTest),
    pub setup: unsafe fn(*mut WeakReferencesTestWeakReferenceWriteBarrierTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WEAK_REFERENCES_TEST_WEAK_REFERENCE_WRITE_BARRIER_TEST_VTABLE: rt::Const<(
    rt::VTable<WeakReferencesTestWeakReferenceWriteBarrierTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakReferencesTestWeakReferenceWriteBarrierTestVtable {
        destroy: WeakReferencesTestWeakReferenceWriteBarrierTest::destroy,
        delete: |p0| unsafe {
            WeakReferencesTestWeakReferenceWriteBarrierTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WeakReferencesTestWeakReferenceWriteBarrierTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTestEmptyWeakArrayTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl WeakReferencesTestEmptyWeakArrayTest {
    pub unsafe fn test_body(this: *mut Self) {
        let array =
            DirectHandle::<WeakFixedArray>::from_handle(FactoryBase::<Factory>::empty_weak_fixed_array::<Isolate>(
                WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                    this as *const WithInternalIsolateMixinWithCppHeap,
                ) as *mut FactoryBase<Factory>,
            ));
        check!(is_weak_fixed_array_heap_object(array.deref().base), c"IsWeakFixedArray(*array)");
        check!(!is_fixed_array_heap_object(array.deref().base), c"!IsFixedArray(*array)");
        check_eq_2!(
            *SafeHeapObjectSize::value_move(&mut FixedArrayBase::length(
                array.arrow().arrow().arrow() as *const FixedArrayBase
            )),
            0,
            c"array->length().value() == 0u"
        );
    }
}

pub static WEAK_REFERENCES_TEST_EMPTY_WEAK_ARRAY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_weak_references_test_empty_weak_array_test_test_info() {
    *WEAK_REFERENCES_TEST_EMPTY_WEAK_ARRAY_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WeakReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"EmptyWeakArray".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 273)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 273), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 273), UniquePtrWeakReferencesTestEmptyWeakArrayTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WeakReferencesTestEmptyWeakArrayTest>, UniquePtrWeakReferencesTestEmptyWeakArrayTest>(TestFactoryImpl::<WeakReferencesTestEmptyWeakArrayTest>::new_weak_references_test_empty_weak_array_test())).0) as *mut TestFactoryBase)
    };
}

impl WeakReferencesTestEmptyWeakArrayTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) = rt::table!(WEAK_REFERENCES_TEST_EMPTY_WEAK_ARRAY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTestEmptyWeakArrayTestVtable {
    pub destroy: unsafe fn(*mut WeakReferencesTestEmptyWeakArrayTest),
    pub delete: unsafe fn(*mut WeakReferencesTestEmptyWeakArrayTest),
    pub set_up: unsafe fn(*mut WeakReferencesTestEmptyWeakArrayTest),
    pub tear_down: unsafe fn(*mut WeakReferencesTestEmptyWeakArrayTest),
    pub test_body: unsafe fn(*mut WeakReferencesTestEmptyWeakArrayTest),
    pub setup: unsafe fn(*mut WeakReferencesTestEmptyWeakArrayTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WEAK_REFERENCES_TEST_EMPTY_WEAK_ARRAY_TEST_VTABLE: rt::Const<(
    rt::VTable<WeakReferencesTestEmptyWeakArrayTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakReferencesTestEmptyWeakArrayTestVtable {
        destroy: WeakReferencesTestEmptyWeakArrayTest::destroy,
        delete: |p0| unsafe {
            WeakReferencesTestEmptyWeakArrayTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WeakReferencesTestEmptyWeakArrayTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTestWeakArraysBasicTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl WeakReferencesTestWeakArraysBasicTest {
    pub unsafe fn test_body(this: *mut Self) {
        if FlagValues::SINGLE_GENERATION.to_bool() {
            return;
        }
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >
            ))
        );
        rt::object!(
            no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals)
            )
        );
        let length: u32 = 4;
        let array = FactoryBase::<Factory>::new_weak_fixed_array(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                this as *const WithInternalIsolateMixinWithCppHeap,
            ) as *mut FactoryBase<Factory>,
            length,
            AllocationType::Young,
        );
        check!(is_weak_fixed_array_heap_object(array.deref().base), c"IsWeakFixedArray(*array)");
        check!(!is_fixed_array_heap_object(array.deref().base), c"!IsFixedArray(*array)");
        check_eq_2!(
            *SafeHeapObjectSize::value_move(
                &mut FixedArrayBase::length(array.arrow().arrow() as *const FixedArrayBase)
            ),
            length,
            c"array->length().value() == length"
        );
        check!(
            HeapLayout::in_young_generation_heap_object(array.deref().base),
            c"HeapLayout::InYoungGeneration(*array)"
        );
        for i in 0..length {
            let mut heap_object = TaggedHeapObject::new();
            check!(<TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(array.arrow().arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>, i).base.get_heap_object_if_strong::<{ TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::CAN_BE_WEAK_WEAK }>(&raw mut heap_object), c"array->get(i).GetHeapObjectIfStrong(&heap_object)");
            let _cmp = cmp_eq_impl_undefined(
                heap_object,
                ReadOnlyRoots::from_heap(TestWithHeapInternals::heap(this as *const TestWithHeapInternals))
                    .undefined_value(),
            );
            rt::check!(_cmp, v8_fatal, c"heap_object == ReadOnlyRoots(heap()).undefined_value()");
        }
        let saved: Handle<HeapObject> = {
            rt::scoped!(
                HandleScope,
                inner_scope = HandleScope::new(WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(
                    this as *const WithIsolateScopeMixin<
                        WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                    >
                ))
            );
            let index0 = FactoryBase::<Factory>::new_fixed_array(
                WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                    this as *const WithInternalIsolateMixinWithCppHeap,
                ) as *mut FactoryBase<Factory>,
                1,
                AllocationType::Young,
                AllocationHint::new(),
            );
            <TaggedArrayBase<FixedArray, Object>>::set(
                index0.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                0,
                Smi::from_int(2016),
            );
            let index1 = FactoryBase::<Factory>::new_fixed_array(
                WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                    this as *const WithInternalIsolateMixinWithCppHeap,
                ) as *mut FactoryBase<Factory>,
                1,
                AllocationType::Young,
                AllocationHint::new(),
            );
            <TaggedArrayBase<FixedArray, Object>>::set(
                index1.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                0,
                Smi::from_int(2017),
            );
            let index2 = FactoryBase::<Factory>::new_fixed_array(
                WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                    this as *const WithInternalIsolateMixinWithCppHeap,
                ) as *mut FactoryBase<Factory>,
                1,
                AllocationType::Young,
                AllocationHint::new(),
            );
            <TaggedArrayBase<FixedArray, Object>>::set(
                index2.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                0,
                Smi::from_int(2018),
            );
            let index3 = FactoryBase::<Factory>::new_fixed_array(
                WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                    this as *const WithInternalIsolateMixinWithCppHeap,
                ) as *mut FactoryBase<Factory>,
                1,
                AllocationType::Young,
                AllocationHint::new(),
            );
            <TaggedArrayBase<FixedArray, Object>>::set(
                index3.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                0,
                Smi::from_int(2019),
            );
            <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set_value(array.arrow().arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>, 0, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_weak::<FixedArray>(make_weak::<FixedArray>(index0.deref())), DEFAULT_MODE);
            <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set_value(array.arrow().arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>, 1, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_weak::<FixedArray>(make_weak::<FixedArray>(index1.deref())), DEFAULT_MODE);
            <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set_value(
                array.arrow().arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>,
                2,
                TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged::<
                    FixedArray,
                >(index2.deref()),
                DEFAULT_MODE,
            );
            <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set_value(array.arrow().arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>, 3, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_weak::<FixedArray>(make_weak::<FixedArray>(index3.deref())), DEFAULT_MODE);
            Handle::<HeapObject>::from_handle::<FixedArray>(HandleScope::close_and_escape::<FixedArray>(
                &raw mut inner_scope,
                index1,
            ))
        };
        // The references are only cleared by the mark-compact (scavenger treats weak
        // references as strong). Thus we need to GC until the array reaches old
        // space.

        // TODO(marja): update this when/if we do handle weak references in the new
        // space.
        TestWithHeapInternals::invoke_minor_gc(this as *mut TestWithHeapInternals);
        let mut heap_object = TaggedHeapObject::new();
        check!(
            <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
                array.arrow().arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                0
            )
            .base
            .get_heap_object_if_weak_weak(&raw mut heap_object),
            c"array->get(0).GetHeapObjectIfWeak(&heap_object)"
        );
        check_eq!(
            cast::<TaggedObject, TaggedSmi, Smi, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                cast::<TaggedHeapObject, Tagged<FixedArray>, FixedArray, HeapObject>(heap_object).arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
                0
            ))
            .value(),
            2016,
            c"Cast<Smi>(Cast<FixedArray>(heap_object)->get(0)).value() == 2016"
        );
        check!(
            <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
                array.arrow().arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                1
            )
            .base
            .get_heap_object_if_weak_weak(&raw mut heap_object),
            c"array->get(1).GetHeapObjectIfWeak(&heap_object)"
        );
        check_eq!(
            cast::<TaggedObject, TaggedSmi, Smi, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                cast::<TaggedHeapObject, Tagged<FixedArray>, FixedArray, HeapObject>(heap_object).arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
                0
            ))
            .value(),
            2017,
            c"Cast<Smi>(Cast<FixedArray>(heap_object)->get(0)).value() == 2017"
        );
        check!(<TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(array.arrow().arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>, 2).base.get_heap_object_if_strong::<{ TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::CAN_BE_WEAK_WEAK }>(&raw mut heap_object), c"array->get(2).GetHeapObjectIfStrong(&heap_object)");
        check_eq!(
            cast::<TaggedObject, TaggedSmi, Smi, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                cast::<TaggedHeapObject, Tagged<FixedArray>, FixedArray, HeapObject>(heap_object).arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
                0
            ))
            .value(),
            2018,
            c"Cast<Smi>(Cast<FixedArray>(heap_object)->get(0)).value() == 2018"
        );
        check!(
            <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
                array.arrow().arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                3
            )
            .base
            .get_heap_object_if_weak_weak(&raw mut heap_object),
            c"array->get(3).GetHeapObjectIfWeak(&heap_object)"
        );
        check_eq!(
            cast::<TaggedObject, TaggedSmi, Smi, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                cast::<TaggedHeapObject, Tagged<FixedArray>, FixedArray, HeapObject>(heap_object).arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
                0
            ))
            .value(),
            2019,
            c"Cast<Smi>(Cast<FixedArray>(heap_object)->get(0)).value() == 2019"
        );
        TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
        check!(
            Heap::in_old_space(
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
                TaggedObject::from_tagged_impl(array.deref().base.base)
            ),
            c"heap()->InOldSpace(*array)"
        );
        check!(
            <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
                array.arrow().arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                0
            )
            .base
            .is_cleared_weak(),
            c"array->get(0).IsCleared()"
        );
        check!(
            <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
                array.arrow().arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                1
            )
            .base
            .get_heap_object_if_weak_weak(&raw mut heap_object),
            c"array->get(1).GetHeapObjectIfWeak(&heap_object)"
        );
        check_eq!(
            cast::<TaggedObject, TaggedSmi, Smi, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                cast::<TaggedHeapObject, Tagged<FixedArray>, FixedArray, HeapObject>(heap_object).arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
                0
            ))
            .value(),
            2017,
            c"Cast<Smi>(Cast<FixedArray>(heap_object)->get(0)).value() == 2017"
        );
        check!(<TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(array.arrow().arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>, 2).base.get_heap_object_if_strong::<{ TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::CAN_BE_WEAK_WEAK }>(&raw mut heap_object), c"array->get(2).GetHeapObjectIfStrong(&heap_object)");
        check_eq!(
            cast::<TaggedObject, TaggedSmi, Smi, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                cast::<TaggedHeapObject, Tagged<FixedArray>, FixedArray, HeapObject>(heap_object).arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
                0
            ))
            .value(),
            2018,
            c"Cast<Smi>(Cast<FixedArray>(heap_object)->get(0)).value() == 2018"
        );
        check!(
            <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
                array.arrow().arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                3
            )
            .base
            .is_cleared_weak(),
            c"array->get(3).IsCleared()"
        );
    }
}

pub static WEAK_REFERENCES_TEST_WEAK_ARRAYS_BASIC_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_weak_references_test_weak_arrays_basic_test_test_info() {
    *WEAK_REFERENCES_TEST_WEAK_ARRAYS_BASIC_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WeakReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"WeakArraysBasic".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 280)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 280), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 280), UniquePtrWeakReferencesTestWeakArraysBasicTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WeakReferencesTestWeakArraysBasicTest>, UniquePtrWeakReferencesTestWeakArraysBasicTest>(TestFactoryImpl::<WeakReferencesTestWeakArraysBasicTest>::new_weak_references_test_weak_arrays_basic_test())).0) as *mut TestFactoryBase)
    };
}

impl WeakReferencesTestWeakArraysBasicTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) = rt::table!(WEAK_REFERENCES_TEST_WEAK_ARRAYS_BASIC_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTestWeakArraysBasicTestVtable {
    pub destroy: unsafe fn(*mut WeakReferencesTestWeakArraysBasicTest),
    pub delete: unsafe fn(*mut WeakReferencesTestWeakArraysBasicTest),
    pub set_up: unsafe fn(*mut WeakReferencesTestWeakArraysBasicTest),
    pub tear_down: unsafe fn(*mut WeakReferencesTestWeakArraysBasicTest),
    pub test_body: unsafe fn(*mut WeakReferencesTestWeakArraysBasicTest),
    pub setup: unsafe fn(*mut WeakReferencesTestWeakArraysBasicTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WEAK_REFERENCES_TEST_WEAK_ARRAYS_BASIC_TEST_VTABLE: rt::Const<(
    rt::VTable<WeakReferencesTestWeakArraysBasicTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakReferencesTestWeakArraysBasicTestVtable {
        destroy: WeakReferencesTestWeakArraysBasicTest::destroy,
        delete: |p0| unsafe {
            WeakReferencesTestWeakArraysBasicTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WeakReferencesTestWeakArraysBasicTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTestWeakArrayListBasicTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl WeakReferencesTestWeakArrayListBasicTest {
    pub unsafe fn test_body(this: *mut Self) {
        if FlagValues::SINGLE_GENERATION.to_bool() {
            return;
        }
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >
            ))
        );
        rt::object!(
            no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals)
            )
        );
        let mut array =
            Handle::<WeakArrayList>::with_object(
                <Tagged<WeakArrayList>>::from_tagged_read_only(
                    ReadOnlyRoots::from_heap(TestWithHeapInternals::heap(this as *const TestWithHeapInternals))
                        .empty_weak_array_list(),
                ),
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(
                    this as *const WithIsolateScopeMixin<
                        WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                    >,
                ),
            );
        check!(is_weak_array_list_heap_object(array.deref().base), c"IsWeakArrayList(*array)");
        check!(!is_fixed_array_heap_object(array.deref().base), c"!IsFixedArray(*array)");
        check!(!is_weak_fixed_array_heap_object(array.deref().base), c"!IsWeakFixedArray(*array)");
        check_eq_2!(
            *SafeHeapObjectSize::value_move(&mut WeakArrayList::length(array.arrow().arrow())),
            0,
            c"array->length().value() == 0u"
        );
        let index2 = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                this as *const WithInternalIsolateMixinWithCppHeap,
            ) as *mut FactoryBase<Factory>,
            1,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        <TaggedArrayBase<FixedArray, Object>>::set(
            index2.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            0,
            Smi::from_int(2017),
        );
        {
            rt::scoped!(
                HandleScope,
                inner_scope = HandleScope::new(WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(
                    this as *const WithIsolateScopeMixin<
                        WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                    >
                ))
            );
            let index0 = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
                WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                    this as *const WithInternalIsolateMixinWithCppHeap,
                ) as *mut FactoryBase<Factory>,
                1,
                AllocationType::Young,
                AllocationHint::new(),
            ));
            <TaggedArrayBase<FixedArray, Object>>::set(
                index0.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                0,
                Smi::from_int(2016),
            );
            let index4 = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
                WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                    this as *const WithInternalIsolateMixinWithCppHeap,
                ) as *mut FactoryBase<Factory>,
                1,
                AllocationType::Young,
                AllocationHint::new(),
            ));
            <TaggedArrayBase<FixedArray, Object>>::set(
                index4.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                0,
                Smi::from_int(2018),
            );
            let index6 = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
                WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                    this as *const WithInternalIsolateMixinWithCppHeap,
                ) as *mut FactoryBase<Factory>,
                1,
                AllocationType::Young,
                AllocationHint::new(),
            ));
            <TaggedArrayBase<FixedArray, Object>>::set(
                index6.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                0,
                Smi::from_int(2019),
            );
            array = WeakArrayList::add_to_end(
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(
                    this as *const WithIsolateScopeMixin<
                        WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                    >,
                ),
                array,
                MaybeObjectDirectHandle::weak(DirectHandle::<Object>::from_direct_handle_fixed_array(index0)),
            );
            array = WeakArrayList::add_to_end(
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(
                    this as *const WithIsolateScopeMixin<
                        WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                    >,
                ),
                array,
                MaybeObjectDirectHandle::with_object_tagged_smi(
                    Smi::from_int(1),
                    WithIsolateScopeMixin::<
                        WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                    >::i_isolate(
                        this as *const WithIsolateScopeMixin<
                            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                        >,
                    ),
                ),
            );
            check_eq_2!(
                *SafeHeapObjectSize::value_move(&mut WeakArrayList::length(array.arrow().arrow())),
                2,
                c"array->length().value() == 2u"
            );
            array = WeakArrayList::add_to_end(
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(
                    this as *const WithIsolateScopeMixin<
                        WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                    >,
                ),
                array,
                MaybeObjectDirectHandle::weak(DirectHandle::<Object>::from_direct_handle_fixed_array(index2)),
            );
            array = WeakArrayList::add_to_end(
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(
                    this as *const WithIsolateScopeMixin<
                        WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                    >,
                ),
                array,
                MaybeObjectDirectHandle::with_object_tagged_smi(
                    Smi::from_int(3),
                    WithIsolateScopeMixin::<
                        WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                    >::i_isolate(
                        this as *const WithIsolateScopeMixin<
                            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                        >,
                    ),
                ),
            );
            check_eq_2!(
                *SafeHeapObjectSize::value_move(&mut WeakArrayList::length(array.arrow().arrow())),
                4,
                c"array->length().value() == 4u"
            );
            array = WeakArrayList::add_to_end(
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(
                    this as *const WithIsolateScopeMixin<
                        WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                    >,
                ),
                array,
                MaybeObjectDirectHandle::weak(DirectHandle::<Object>::from_direct_handle_fixed_array(index4)),
            );
            array = WeakArrayList::add_to_end(
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(
                    this as *const WithIsolateScopeMixin<
                        WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                    >,
                ),
                array,
                MaybeObjectDirectHandle::with_object_tagged_smi(
                    Smi::from_int(5),
                    WithIsolateScopeMixin::<
                        WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                    >::i_isolate(
                        this as *const WithIsolateScopeMixin<
                            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                        >,
                    ),
                ),
            );
            check_eq_2!(
                *SafeHeapObjectSize::value_move(&mut WeakArrayList::length(array.arrow().arrow())),
                6,
                c"array->length().value() == 6u"
            );
            array = WeakArrayList::add_to_end(
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(
                    this as *const WithIsolateScopeMixin<
                        WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                    >,
                ),
                array,
                MaybeObjectDirectHandle::weak(DirectHandle::<Object>::from_direct_handle_fixed_array(index6)),
            );
            array = WeakArrayList::add_to_end(
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(
                    this as *const WithIsolateScopeMixin<
                        WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                    >,
                ),
                array,
                MaybeObjectDirectHandle::with_object_tagged_smi(
                    Smi::from_int(7),
                    WithIsolateScopeMixin::<
                        WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                    >::i_isolate(
                        this as *const WithIsolateScopeMixin<
                            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                        >,
                    ),
                ),
            );
            check_eq_2!(
                *SafeHeapObjectSize::value_move(&mut WeakArrayList::length(array.arrow().arrow())),
                8,
                c"array->length().value() == 8u"
            );
            check!(is_new_object_in_correct_generation(array.deref().base), c"IsNewObjectInCorrectGeneration(*array)");
            let _cmp = logging::cmp_eq_impl_maybe_object::<FixedArray>(
                TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(
                    array.arrow().arrow() as *const TaggedArrayBase<WeakArrayList, MaybeObject, HeapObject>,
                    0,
                ),
                make_weak::<FixedArray>(index0.deref()),
            );
            rt::check!(_cmp, v8_fatal, c"array->get(0) == MakeWeak(*index0)");
            check_eq!(
                TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(
                    array.arrow().arrow() as *const TaggedArrayBase<WeakArrayList, MaybeObject, HeapObject>,
                    1
                )
                .base
                .to_smi()
                .value(),
                1,
                c"array->get(1).ToSmi().value() == 1"
            );
            let _cmp = logging::cmp_eq_impl_maybe_object::<FixedArray>(
                TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(
                    array.arrow().arrow() as *const TaggedArrayBase<WeakArrayList, MaybeObject, HeapObject>,
                    2,
                ),
                make_weak::<FixedArray>(index2.deref()),
            );
            rt::check!(_cmp, v8_fatal, c"array->get(2) == MakeWeak(*index2)");
            check_eq!(
                TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(
                    array.arrow().arrow() as *const TaggedArrayBase<WeakArrayList, MaybeObject, HeapObject>,
                    3
                )
                .base
                .to_smi()
                .value(),
                3,
                c"array->get(3).ToSmi().value() == 3"
            );
            let _cmp = logging::cmp_eq_impl_maybe_object::<FixedArray>(
                TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(
                    array.arrow().arrow() as *const TaggedArrayBase<WeakArrayList, MaybeObject, HeapObject>,
                    4,
                ),
                make_weak::<FixedArray>(index4.deref()),
            );
            rt::check!(_cmp, v8_fatal, c"array->get(4) == MakeWeak(*index4)");
            check_eq!(
                TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(
                    array.arrow().arrow() as *const TaggedArrayBase<WeakArrayList, MaybeObject, HeapObject>,
                    5
                )
                .base
                .to_smi()
                .value(),
                5,
                c"array->get(5).ToSmi().value() == 5"
            );
            let _cmp = logging::cmp_eq_impl_maybe_object::<FixedArray>(
                TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(
                    array.arrow().arrow() as *const TaggedArrayBase<WeakArrayList, MaybeObject, HeapObject>,
                    6,
                ),
                make_weak::<FixedArray>(index6.deref()),
            );
            rt::check!(_cmp, v8_fatal, c"array->get(6) == MakeWeak(*index6)");
            array = HandleScope::close_and_escape::<WeakArrayList>(&raw mut inner_scope, array);
        }
        // The references are only cleared by the mark-compact (scavenger treats weak
        // references as strong). Thus we need to GC until the array reaches old
        // space.

        // TODO(marja): update this when/if we do handle weak references in the new
        // space.
        TestWithHeapInternals::invoke_minor_gc(this as *mut TestWithHeapInternals);
        let mut heap_object = TaggedHeapObject::new();
        check_eq_2!(
            *SafeHeapObjectSize::value_move(&mut WeakArrayList::length(array.arrow().arrow())),
            8,
            c"array->length().value() == 8u"
        );
        check!(
            TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(
                array.arrow().arrow() as *const TaggedArrayBase<WeakArrayList, MaybeObject, HeapObject>,
                0
            )
            .base
            .get_heap_object_if_weak_weak(&raw mut heap_object),
            c"array->get(0).GetHeapObjectIfWeak(&heap_object)"
        );
        check_eq!(
            cast::<TaggedObject, TaggedSmi, Smi, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                cast::<TaggedHeapObject, Tagged<FixedArray>, FixedArray, HeapObject>(heap_object).arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
                0
            ))
            .value(),
            2016,
            c"Cast<Smi>(Cast<FixedArray>(heap_object)->get(0)).value() == 2016"
        );
        check_eq!(
            TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(
                array.arrow().arrow() as *const TaggedArrayBase<WeakArrayList, MaybeObject, HeapObject>,
                1
            )
            .base
            .to_smi()
            .value(),
            1,
            c"array->get(1).ToSmi().value() == 1"
        );
        check!(
            TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(
                array.arrow().arrow() as *const TaggedArrayBase<WeakArrayList, MaybeObject, HeapObject>,
                2
            )
            .base
            .get_heap_object_if_weak_weak(&raw mut heap_object),
            c"array->get(2).GetHeapObjectIfWeak(&heap_object)"
        );
        check_eq!(
            cast::<TaggedObject, TaggedSmi, Smi, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                cast::<TaggedHeapObject, Tagged<FixedArray>, FixedArray, HeapObject>(heap_object).arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
                0
            ))
            .value(),
            2017,
            c"Cast<Smi>(Cast<FixedArray>(heap_object)->get(0)).value() == 2017"
        );
        check_eq!(
            TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(
                array.arrow().arrow() as *const TaggedArrayBase<WeakArrayList, MaybeObject, HeapObject>,
                3
            )
            .base
            .to_smi()
            .value(),
            3,
            c"array->get(3).ToSmi().value() == 3"
        );
        check!(
            TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(
                array.arrow().arrow() as *const TaggedArrayBase<WeakArrayList, MaybeObject, HeapObject>,
                4
            )
            .base
            .get_heap_object_if_weak_weak(&raw mut heap_object),
            c"array->get(4).GetHeapObjectIfWeak(&heap_object)"
        );
        check_eq!(
            cast::<TaggedObject, TaggedSmi, Smi, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                cast::<TaggedHeapObject, Tagged<FixedArray>, FixedArray, HeapObject>(heap_object).arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
                0
            ))
            .value(),
            2018,
            c"Cast<Smi>(Cast<FixedArray>(heap_object)->get(0)).value() == 2018"
        );
        check_eq!(
            TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(
                array.arrow().arrow() as *const TaggedArrayBase<WeakArrayList, MaybeObject, HeapObject>,
                5
            )
            .base
            .to_smi()
            .value(),
            5,
            c"array->get(5).ToSmi().value() == 5"
        );
        check!(
            TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(
                array.arrow().arrow() as *const TaggedArrayBase<WeakArrayList, MaybeObject, HeapObject>,
                6
            )
            .base
            .get_heap_object_if_weak_weak(&raw mut heap_object),
            c"array->get(6).GetHeapObjectIfWeak(&heap_object)"
        );
        check_eq!(
            cast::<TaggedObject, TaggedSmi, Smi, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                cast::<TaggedHeapObject, Tagged<FixedArray>, FixedArray, HeapObject>(heap_object).arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
                0
            ))
            .value(),
            2019,
            c"Cast<Smi>(Cast<FixedArray>(heap_object)->get(0)).value() == 2019"
        );
        check_eq!(
            TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(
                array.arrow().arrow() as *const TaggedArrayBase<WeakArrayList, MaybeObject, HeapObject>,
                7
            )
            .base
            .to_smi()
            .value(),
            7,
            c"array->get(7).ToSmi().value() == 7"
        );
        TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
        check!(
            Heap::in_old_space(
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
                TaggedObject::from_tagged_impl(array.deref().base.base)
            ),
            c"heap()->InOldSpace(*array)"
        );
        check_eq_2!(
            *SafeHeapObjectSize::value_move(&mut WeakArrayList::length(array.arrow().arrow())),
            8,
            c"array->length().value() == 8u"
        );
        check!(
            TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(
                array.arrow().arrow() as *const TaggedArrayBase<WeakArrayList, MaybeObject, HeapObject>,
                0
            )
            .base
            .is_cleared_weak(),
            c"array->get(0).IsCleared()"
        );
        check_eq!(
            TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(
                array.arrow().arrow() as *const TaggedArrayBase<WeakArrayList, MaybeObject, HeapObject>,
                1
            )
            .base
            .to_smi()
            .value(),
            1,
            c"array->get(1).ToSmi().value() == 1"
        );
        check!(
            TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(
                array.arrow().arrow() as *const TaggedArrayBase<WeakArrayList, MaybeObject, HeapObject>,
                2
            )
            .base
            .get_heap_object_if_weak_weak(&raw mut heap_object),
            c"array->get(2).GetHeapObjectIfWeak(&heap_object)"
        );
        check_eq!(
            cast::<TaggedObject, TaggedSmi, Smi, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                cast::<TaggedHeapObject, Tagged<FixedArray>, FixedArray, HeapObject>(heap_object).arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
                0
            ))
            .value(),
            2017,
            c"Cast<Smi>(Cast<FixedArray>(heap_object)->get(0)).value() == 2017"
        );
        check_eq!(
            TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(
                array.arrow().arrow() as *const TaggedArrayBase<WeakArrayList, MaybeObject, HeapObject>,
                3
            )
            .base
            .to_smi()
            .value(),
            3,
            c"array->get(3).ToSmi().value() == 3"
        );
        check!(
            TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(
                array.arrow().arrow() as *const TaggedArrayBase<WeakArrayList, MaybeObject, HeapObject>,
                4
            )
            .base
            .is_cleared_weak(),
            c"array->get(4).IsCleared()"
        );
        check_eq!(
            TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(
                array.arrow().arrow() as *const TaggedArrayBase<WeakArrayList, MaybeObject, HeapObject>,
                5
            )
            .base
            .to_smi()
            .value(),
            5,
            c"array->get(5).ToSmi().value() == 5"
        );
        check!(
            TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(
                array.arrow().arrow() as *const TaggedArrayBase<WeakArrayList, MaybeObject, HeapObject>,
                6
            )
            .base
            .is_cleared_weak(),
            c"array->get(6).IsCleared()"
        );
        check_eq!(
            TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(
                array.arrow().arrow() as *const TaggedArrayBase<WeakArrayList, MaybeObject, HeapObject>,
                7
            )
            .base
            .to_smi()
            .value(),
            7,
            c"array->get(7).ToSmi().value() == 7"
        );
    }
}

pub static WEAK_REFERENCES_TEST_WEAK_ARRAY_LIST_BASIC_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_weak_references_test_weak_array_list_basic_test_test_info() {
    *WEAK_REFERENCES_TEST_WEAK_ARRAY_LIST_BASIC_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WeakReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"WeakArrayListBasic".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 347)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 347), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 347), UniquePtrWeakReferencesTestWeakArrayListBasicTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WeakReferencesTestWeakArrayListBasicTest>, UniquePtrWeakReferencesTestWeakArrayListBasicTest>(TestFactoryImpl::<WeakReferencesTestWeakArrayListBasicTest>::new_weak_references_test_weak_array_list_basic_test())).0) as *mut TestFactoryBase)
    };
}

impl WeakReferencesTestWeakArrayListBasicTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) = rt::table!(WEAK_REFERENCES_TEST_WEAK_ARRAY_LIST_BASIC_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTestWeakArrayListBasicTestVtable {
    pub destroy: unsafe fn(*mut WeakReferencesTestWeakArrayListBasicTest),
    pub delete: unsafe fn(*mut WeakReferencesTestWeakArrayListBasicTest),
    pub set_up: unsafe fn(*mut WeakReferencesTestWeakArrayListBasicTest),
    pub tear_down: unsafe fn(*mut WeakReferencesTestWeakArrayListBasicTest),
    pub test_body: unsafe fn(*mut WeakReferencesTestWeakArrayListBasicTest),
    pub setup: unsafe fn(*mut WeakReferencesTestWeakArrayListBasicTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WEAK_REFERENCES_TEST_WEAK_ARRAY_LIST_BASIC_TEST_VTABLE: rt::Const<(
    rt::VTable<WeakReferencesTestWeakArrayListBasicTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakReferencesTestWeakArrayListBasicTestVtable {
        destroy: WeakReferencesTestWeakArrayListBasicTest::destroy,
        delete: |p0| unsafe {
            WeakReferencesTestWeakArrayListBasicTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WeakReferencesTestWeakArrayListBasicTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTestWeakArrayListRemoveTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl WeakReferencesTestWeakArrayListRemoveTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >
            ))
        );
        let mut array =
            Handle::<WeakArrayList>::with_object(
                <Tagged<WeakArrayList>>::from_tagged_read_only(
                    ReadOnlyRoots::from_heap(TestWithHeapInternals::heap(this as *const TestWithHeapInternals))
                        .empty_weak_array_list(),
                ),
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(
                    this as *const WithIsolateScopeMixin<
                        WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                    >,
                ),
            );
        let elem0 = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                this as *const WithInternalIsolateMixinWithCppHeap,
            ) as *mut FactoryBase<Factory>,
            1,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let elem1 = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                this as *const WithInternalIsolateMixinWithCppHeap,
            ) as *mut FactoryBase<Factory>,
            1,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let elem2 = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                this as *const WithInternalIsolateMixinWithCppHeap,
            ) as *mut FactoryBase<Factory>,
            1,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        array =
            WeakArrayList::add_to_end(
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(
                    this as *const WithIsolateScopeMixin<
                        WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                    >,
                ),
                array,
                MaybeObjectDirectHandle::weak(DirectHandle::<Object>::from_direct_handle_fixed_array(elem0)),
            );
        array =
            WeakArrayList::add_to_end(
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(
                    this as *const WithIsolateScopeMixin<
                        WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                    >,
                ),
                array,
                MaybeObjectDirectHandle::weak(DirectHandle::<Object>::from_direct_handle_fixed_array(elem1)),
            );
        array =
            WeakArrayList::add_to_end(
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(
                    this as *const WithIsolateScopeMixin<
                        WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                    >,
                ),
                array,
                MaybeObjectDirectHandle::weak(DirectHandle::<Object>::from_direct_handle_fixed_array(elem2)),
            );
        check_eq_2!(
            *SafeHeapObjectSize::value_move(&mut WeakArrayList::length(array.arrow().arrow())),
            3,
            c"array->length().value() == 3u"
        );
        let _cmp = logging::cmp_eq_impl_maybe_object::<FixedArray>(
            TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(
                array.arrow().arrow() as *const TaggedArrayBase<WeakArrayList, MaybeObject, HeapObject>,
                0,
            ),
            make_weak::<FixedArray>(elem0.deref()),
        );
        rt::check!(_cmp, v8_fatal, c"array->get(0) == MakeWeak(*elem0)");
        let _cmp = logging::cmp_eq_impl_maybe_object::<FixedArray>(
            TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(
                array.arrow().arrow() as *const TaggedArrayBase<WeakArrayList, MaybeObject, HeapObject>,
                1,
            ),
            make_weak::<FixedArray>(elem1.deref()),
        );
        rt::check!(_cmp, v8_fatal, c"array->get(1) == MakeWeak(*elem1)");
        let _cmp = logging::cmp_eq_impl_maybe_object::<FixedArray>(
            TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(
                array.arrow().arrow() as *const TaggedArrayBase<WeakArrayList, MaybeObject, HeapObject>,
                2,
            ),
            make_weak::<FixedArray>(elem2.deref()),
        );
        rt::check!(_cmp, v8_fatal, c"array->get(2) == MakeWeak(*elem2)");
        check!(
            WeakArrayList::remove_one(
                array.arrow().arrow(),
                MaybeObjectDirectHandle::weak(DirectHandle::<Object>::from_direct_handle_fixed_array(elem1))
            ),
            c"array->RemoveOne(MaybeObjectDirectHandle::Weak(elem1))"
        );
        check_eq_2!(
            *SafeHeapObjectSize::value_move(&mut WeakArrayList::length(array.arrow().arrow())),
            2,
            c"array->length().value() == 2u"
        );
        let _cmp = logging::cmp_eq_impl_maybe_object::<FixedArray>(
            TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(
                array.arrow().arrow() as *const TaggedArrayBase<WeakArrayList, MaybeObject, HeapObject>,
                0,
            ),
            make_weak::<FixedArray>(elem0.deref()),
        );
        rt::check!(_cmp, v8_fatal, c"array->get(0) == MakeWeak(*elem0)");
        let _cmp = logging::cmp_eq_impl_maybe_object::<FixedArray>(
            TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(
                array.arrow().arrow() as *const TaggedArrayBase<WeakArrayList, MaybeObject, HeapObject>,
                1,
            ),
            make_weak::<FixedArray>(elem2.deref()),
        );
        rt::check!(_cmp, v8_fatal, c"array->get(1) == MakeWeak(*elem2)");
        check!(
            !WeakArrayList::remove_one(
                array.arrow().arrow(),
                MaybeObjectDirectHandle::weak(DirectHandle::<Object>::from_direct_handle_fixed_array(elem1))
            ),
            c"!array->RemoveOne(MaybeObjectDirectHandle::Weak(elem1))"
        );
        check_eq_2!(
            *SafeHeapObjectSize::value_move(&mut WeakArrayList::length(array.arrow().arrow())),
            2,
            c"array->length().value() == 2u"
        );
        let _cmp = logging::cmp_eq_impl_maybe_object::<FixedArray>(
            TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(
                array.arrow().arrow() as *const TaggedArrayBase<WeakArrayList, MaybeObject, HeapObject>,
                0,
            ),
            make_weak::<FixedArray>(elem0.deref()),
        );
        rt::check!(_cmp, v8_fatal, c"array->get(0) == MakeWeak(*elem0)");
        let _cmp = logging::cmp_eq_impl_maybe_object::<FixedArray>(
            TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(
                array.arrow().arrow() as *const TaggedArrayBase<WeakArrayList, MaybeObject, HeapObject>,
                1,
            ),
            make_weak::<FixedArray>(elem2.deref()),
        );
        rt::check!(_cmp, v8_fatal, c"array->get(1) == MakeWeak(*elem2)");
        check!(
            WeakArrayList::remove_one(
                array.arrow().arrow(),
                MaybeObjectDirectHandle::weak(DirectHandle::<Object>::from_direct_handle_fixed_array(elem0))
            ),
            c"array->RemoveOne(MaybeObjectDirectHandle::Weak(elem0))"
        );
        check_eq_2!(
            *SafeHeapObjectSize::value_move(&mut WeakArrayList::length(array.arrow().arrow())),
            1,
            c"array->length().value() == 1u"
        );
        let _cmp = logging::cmp_eq_impl_maybe_object::<FixedArray>(
            TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(
                array.arrow().arrow() as *const TaggedArrayBase<WeakArrayList, MaybeObject, HeapObject>,
                0,
            ),
            make_weak::<FixedArray>(elem2.deref()),
        );
        rt::check!(_cmp, v8_fatal, c"array->get(0) == MakeWeak(*elem2)");
        check!(
            WeakArrayList::remove_one(
                array.arrow().arrow(),
                MaybeObjectDirectHandle::weak(DirectHandle::<Object>::from_direct_handle_fixed_array(elem2))
            ),
            c"array->RemoveOne(MaybeObjectDirectHandle::Weak(elem2))"
        );
        check_eq_2!(
            *SafeHeapObjectSize::value_move(&mut WeakArrayList::length(array.arrow().arrow())),
            0,
            c"array->length().value() == 0u"
        );
    }
}

pub static WEAK_REFERENCES_TEST_WEAK_ARRAY_LIST_REMOVE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_weak_references_test_weak_array_list_remove_test_test_info() {
    *WEAK_REFERENCES_TEST_WEAK_ARRAY_LIST_REMOVE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WeakReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"WeakArrayListRemove".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 457)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 457), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 457), UniquePtrWeakReferencesTestWeakArrayListRemoveTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WeakReferencesTestWeakArrayListRemoveTest>, UniquePtrWeakReferencesTestWeakArrayListRemoveTest>(TestFactoryImpl::<WeakReferencesTestWeakArrayListRemoveTest>::new_weak_references_test_weak_array_list_remove_test())).0) as *mut TestFactoryBase)
    };
}

impl WeakReferencesTestWeakArrayListRemoveTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) = rt::table!(WEAK_REFERENCES_TEST_WEAK_ARRAY_LIST_REMOVE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTestWeakArrayListRemoveTestVtable {
    pub destroy: unsafe fn(*mut WeakReferencesTestWeakArrayListRemoveTest),
    pub delete: unsafe fn(*mut WeakReferencesTestWeakArrayListRemoveTest),
    pub set_up: unsafe fn(*mut WeakReferencesTestWeakArrayListRemoveTest),
    pub tear_down: unsafe fn(*mut WeakReferencesTestWeakArrayListRemoveTest),
    pub test_body: unsafe fn(*mut WeakReferencesTestWeakArrayListRemoveTest),
    pub setup: unsafe fn(*mut WeakReferencesTestWeakArrayListRemoveTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WEAK_REFERENCES_TEST_WEAK_ARRAY_LIST_REMOVE_TEST_VTABLE: rt::Const<(
    rt::VTable<WeakReferencesTestWeakArrayListRemoveTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakReferencesTestWeakArrayListRemoveTestVtable {
        destroy: WeakReferencesTestWeakArrayListRemoveTest::destroy,
        delete: |p0| unsafe {
            WeakReferencesTestWeakArrayListRemoveTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WeakReferencesTestWeakArrayListRemoveTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTestProtectedWeakFixedArrayTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl WeakReferencesTestProtectedWeakFixedArrayTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >
            ))
        );
        let array = FactoryBase::<Factory>::new_protected_weak_fixed_array::<Isolate, Heap>(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                this as *const WithInternalIsolateMixinWithCppHeap,
            ) as *mut FactoryBase<Factory>,
            5,
        );
        let elem1 = FactoryBase::<Factory>::new_trusted_fixed_array(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                this as *const WithInternalIsolateMixinWithCppHeap,
            ) as *mut FactoryBase<Factory>,
            1,
            AllocationType::Trusted,
        );
        let elem3 = FactoryBase::<Factory>::new_trusted_fixed_array(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                this as *const WithInternalIsolateMixinWithCppHeap,
            ) as *mut FactoryBase<Factory>,
            1,
            AllocationType::Trusted,
        );
        TaggedArrayBaseProtectedWeakFixedArray::set_value(
            array.arrow().arrow() as *mut TaggedArrayBaseProtectedWeakFixedArray,
            1,
            TaggedUnionTrustedObject::from_tagged_weak::<TrustedFixedArray>(make_weak::<TrustedFixedArray>(
                elem1.deref(),
            )),
            DEFAULT_MODE,
        );
        TaggedArrayBaseProtectedWeakFixedArray::set_value(
            array.arrow().arrow() as *mut TaggedArrayBaseProtectedWeakFixedArray,
            3,
            TaggedUnionTrustedObject::from_tagged_weak::<TrustedFixedArray>(make_weak::<TrustedFixedArray>(
                elem3.deref(),
            )),
            DEFAULT_MODE,
        );
        {
            let _inner_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >,
            )));
            let elem0 =
                DirectHandle::<TrustedFixedArray>::from_handle(FactoryBase::<Factory>::new_trusted_fixed_array(
                    WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                        this as *const WithInternalIsolateMixinWithCppHeap,
                    ) as *mut FactoryBase<Factory>,
                    1,
                    AllocationType::Trusted,
                ));
            let elem2 =
                DirectHandle::<TrustedFixedArray>::from_handle(FactoryBase::<Factory>::new_trusted_fixed_array(
                    WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                        this as *const WithInternalIsolateMixinWithCppHeap,
                    ) as *mut FactoryBase<Factory>,
                    1,
                    AllocationType::Trusted,
                ));
            let elem4 =
                DirectHandle::<TrustedFixedArray>::from_handle(FactoryBase::<Factory>::new_trusted_fixed_array(
                    WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                        this as *const WithInternalIsolateMixinWithCppHeap,
                    ) as *mut FactoryBase<Factory>,
                    1,
                    AllocationType::Trusted,
                ));
            TaggedArrayBaseProtectedWeakFixedArray::set_value(
                array.arrow().arrow() as *mut TaggedArrayBaseProtectedWeakFixedArray,
                0,
                TaggedUnionTrustedObject::from_tagged_weak::<TrustedFixedArray>(make_weak::<TrustedFixedArray>(
                    elem0.deref(),
                )),
                DEFAULT_MODE,
            );
            TaggedArrayBaseProtectedWeakFixedArray::set_value(
                array.arrow().arrow() as *mut TaggedArrayBaseProtectedWeakFixedArray,
                2,
                TaggedUnionTrustedObject::from_tagged_weak::<TrustedFixedArray>(make_weak::<TrustedFixedArray>(
                    elem2.deref(),
                )),
                DEFAULT_MODE,
            );
            TaggedArrayBaseProtectedWeakFixedArray::set_value(
                array.arrow().arrow() as *mut TaggedArrayBaseProtectedWeakFixedArray,
                4,
                TaggedUnionTrustedObject::from_tagged_weak::<TrustedFixedArray>(make_weak::<TrustedFixedArray>(
                    elem4.deref(),
                )),
                DEFAULT_MODE,
            );
            TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
            let _cmp = cmp_eq_impl_heap_object::<TrustedFixedArray>(
                TaggedArrayBaseProtectedWeakFixedArray::get(
                    array.arrow().arrow() as *const TaggedArrayBaseProtectedWeakFixedArray,
                    0,
                )
                .base
                .get_heap_object_assume_weak_weak(),
                elem0.deref(),
            );
            rt::check!(_cmp, v8_fatal, c"array->get(0).GetHeapObjectAssumeWeak() == *elem0");
            let _cmp = cmp_eq_impl_heap_object::<TrustedFixedArray>(
                TaggedArrayBaseProtectedWeakFixedArray::get(
                    array.arrow().arrow() as *const TaggedArrayBaseProtectedWeakFixedArray,
                    1,
                )
                .base
                .get_heap_object_assume_weak_weak(),
                elem1.deref(),
            );
            rt::check!(_cmp, v8_fatal, c"array->get(1).GetHeapObjectAssumeWeak() == *elem1");
            let _cmp = cmp_eq_impl_heap_object::<TrustedFixedArray>(
                TaggedArrayBaseProtectedWeakFixedArray::get(
                    array.arrow().arrow() as *const TaggedArrayBaseProtectedWeakFixedArray,
                    2,
                )
                .base
                .get_heap_object_assume_weak_weak(),
                elem2.deref(),
            );
            rt::check!(_cmp, v8_fatal, c"array->get(2).GetHeapObjectAssumeWeak() == *elem2");
            let _cmp = cmp_eq_impl_heap_object::<TrustedFixedArray>(
                TaggedArrayBaseProtectedWeakFixedArray::get(
                    array.arrow().arrow() as *const TaggedArrayBaseProtectedWeakFixedArray,
                    3,
                )
                .base
                .get_heap_object_assume_weak_weak(),
                elem3.deref(),
            );
            rt::check!(_cmp, v8_fatal, c"array->get(3).GetHeapObjectAssumeWeak() == *elem3");
            let _cmp = cmp_eq_impl_heap_object::<TrustedFixedArray>(
                TaggedArrayBaseProtectedWeakFixedArray::get(
                    array.arrow().arrow() as *const TaggedArrayBaseProtectedWeakFixedArray,
                    4,
                )
                .base
                .get_heap_object_assume_weak_weak(),
                elem4.deref(),
            );
            rt::check!(_cmp, v8_fatal, c"array->get(4).GetHeapObjectAssumeWeak() == *elem4");
        }
        rt::object!(
            no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals)
            )
        );
        TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
        check!(
            TaggedArrayBaseProtectedWeakFixedArray::get(
                array.arrow().arrow() as *const TaggedArrayBaseProtectedWeakFixedArray,
                0
            )
            .base
            .is_cleared_weak(),
            c"array->get(0).IsCleared()"
        );
        let _cmp = cmp_eq_impl_heap_object::<TrustedFixedArray>(
            TaggedArrayBaseProtectedWeakFixedArray::get(
                array.arrow().arrow() as *const TaggedArrayBaseProtectedWeakFixedArray,
                1,
            )
            .base
            .get_heap_object_assume_weak_weak(),
            elem1.deref(),
        );
        rt::check!(_cmp, v8_fatal, c"array->get(1).GetHeapObjectAssumeWeak() == *elem1");
        check!(
            TaggedArrayBaseProtectedWeakFixedArray::get(
                array.arrow().arrow() as *const TaggedArrayBaseProtectedWeakFixedArray,
                2
            )
            .base
            .is_cleared_weak(),
            c"array->get(2).IsCleared()"
        );
        let _cmp = cmp_eq_impl_heap_object::<TrustedFixedArray>(
            TaggedArrayBaseProtectedWeakFixedArray::get(
                array.arrow().arrow() as *const TaggedArrayBaseProtectedWeakFixedArray,
                3,
            )
            .base
            .get_heap_object_assume_weak_weak(),
            elem3.deref(),
        );
        rt::check!(_cmp, v8_fatal, c"array->get(3).GetHeapObjectAssumeWeak() == *elem3");
        check!(
            TaggedArrayBaseProtectedWeakFixedArray::get(
                array.arrow().arrow() as *const TaggedArrayBaseProtectedWeakFixedArray,
                4
            )
            .base
            .is_cleared_weak(),
            c"array->get(4).IsCleared()"
        );
    }
}

pub static WEAK_REFERENCES_TEST_PROTECTED_WEAK_FIXED_ARRAY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_weak_references_test_protected_weak_fixed_array_test_test_info() {
    *WEAK_REFERENCES_TEST_PROTECTED_WEAK_FIXED_ARRAY_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WeakReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ProtectedWeakFixedArray".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 501)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 501), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 501), UniquePtrWeakReferencesTestProtectedWeakFixedArrayTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WeakReferencesTestProtectedWeakFixedArrayTest>, UniquePtrWeakReferencesTestProtectedWeakFixedArrayTest>(TestFactoryImpl::<WeakReferencesTestProtectedWeakFixedArrayTest>::new_weak_references_test_protected_weak_fixed_array_test())).0) as *mut TestFactoryBase)
    };
}

impl WeakReferencesTestProtectedWeakFixedArrayTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) = rt::table!(WEAK_REFERENCES_TEST_PROTECTED_WEAK_FIXED_ARRAY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTestProtectedWeakFixedArrayTestVtable {
    pub destroy: unsafe fn(*mut WeakReferencesTestProtectedWeakFixedArrayTest),
    pub delete: unsafe fn(*mut WeakReferencesTestProtectedWeakFixedArrayTest),
    pub set_up: unsafe fn(*mut WeakReferencesTestProtectedWeakFixedArrayTest),
    pub tear_down: unsafe fn(*mut WeakReferencesTestProtectedWeakFixedArrayTest),
    pub test_body: unsafe fn(*mut WeakReferencesTestProtectedWeakFixedArrayTest),
    pub setup: unsafe fn(*mut WeakReferencesTestProtectedWeakFixedArrayTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WEAK_REFERENCES_TEST_PROTECTED_WEAK_FIXED_ARRAY_TEST_VTABLE: rt::Const<(
    rt::VTable<WeakReferencesTestProtectedWeakFixedArrayTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakReferencesTestProtectedWeakFixedArrayTestVtable {
        destroy: WeakReferencesTestProtectedWeakFixedArrayTest::destroy,
        delete: |p0| unsafe {
            WeakReferencesTestProtectedWeakFixedArrayTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WeakReferencesTestProtectedWeakFixedArrayTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTestRegress7768Test {
    pub base: TestWithHeapInternalsAndContext,
}

impl WeakReferencesTestRegress7768Test {
    pub unsafe fn test_body(this: *mut Self) {
        if !V8_FLAGS.incremental_marking.to_bool() {
            return;
        }
        rt::object!(
            allow_natives_syntax = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true)
        );
        rt::object!(no_turbo_inlining = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).turbo_inlining, false));
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >
            ))
        );
        // Create an optimized code which will contain a weak reference to another
        // function ("f"). The weak reference is the only reference to the function.
        WithInternalIsolateMixinWithCppHeap::run_js_object(this as *mut WithInternalIsolateMixinWithCppHeap, c"function myfunc(f) { f(); } %PrepareFunctionForOptimization(myfunc); (function wrapper() {    function f() {}; myfunc(f); myfunc(f);    %OptimizeFunctionOnNextCall(myfunc); myfunc(f);    %ClearFunctionFeedback(wrapper);})(); %ClearFunctionFeedback(myfunc);".as_ptr());
        // Do marking steps; this will store the objects pointed by myfunc for later
        // processing.
        TestWithHeapInternals::simulate_incremental_marking(this as *mut TestWithHeapInternals, true);
        // Deoptimize the code; now the pointers inside it will be replaced with
        // undefined, and the weak_objects_in_code is the only place pointing to the
        // function f.
        WithInternalIsolateMixinWithCppHeap::run_js_object(
            this as *mut WithInternalIsolateMixinWithCppHeap,
            c"%DeoptimizeFunction(myfunc);".as_ptr(),
        );
        // The object pointed to by the weak reference won't be scavenged.
        TestWithHeapInternals::invoke_minor_gc(this as *mut TestWithHeapInternals);
        // Make sure the memory where it's stored is invalidated, so that we'll crash
        // if we try to access it.
        if !V8_FLAGS.minor_ms.to_bool() {
            Heap::reduce_new_space_size_for_testing(TestWithHeapInternals::heap(this as *const TestWithHeapInternals));
        }
        MemoryAllocator::release_pooled_chunks_immediately(Heap::memory_allocator_mut(TestWithHeapInternals::heap(
            this as *const TestWithHeapInternals,
        )));
        // This used to crash when processing the dead weak reference.
        TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
    }
}

pub static WEAK_REFERENCES_TEST_REGRESS7768_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_weak_references_test_regress7768_test_test_info() {
    *WEAK_REFERENCES_TEST_REGRESS7768_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"WeakReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Regress7768".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                537,
            ))
            .0,
            get_type_id_test_with_heap_internals_and_context(),
            SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                537,
            ),
            SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                537,
            ),
            UniquePtrWeakReferencesTestRegress7768Test::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<WeakReferencesTestRegress7768Test>,
                    UniquePtrWeakReferencesTestRegress7768Test,
                >(
                    TestFactoryImpl::<WeakReferencesTestRegress7768Test>::new_weak_references_test_regress7768_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl WeakReferencesTestRegress7768Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) = rt::table!(WEAK_REFERENCES_TEST_REGRESS7768_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTestRegress7768TestVtable {
    pub destroy: unsafe fn(*mut WeakReferencesTestRegress7768Test),
    pub delete: unsafe fn(*mut WeakReferencesTestRegress7768Test),
    pub set_up: unsafe fn(*mut WeakReferencesTestRegress7768Test),
    pub tear_down: unsafe fn(*mut WeakReferencesTestRegress7768Test),
    pub test_body: unsafe fn(*mut WeakReferencesTestRegress7768Test),
    pub setup: unsafe fn(*mut WeakReferencesTestRegress7768Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WEAK_REFERENCES_TEST_REGRESS7768_TEST_VTABLE: rt::Const<(
    rt::VTable<WeakReferencesTestRegress7768TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakReferencesTestRegress7768TestVtable {
        destroy: WeakReferencesTestRegress7768Test::destroy,
        delete: |p0| unsafe {
            WeakReferencesTestRegress7768Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WeakReferencesTestRegress7768Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTestPrototypeUsersBasicTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl WeakReferencesTestPrototypeUsersBasicTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut array =
            Handle::<WeakArrayList>::with_object(
                <Tagged<WeakArrayList>>::from_tagged_read_only(
                    ReadOnlyRoots::from_heap(TestWithHeapInternals::heap(this as *const TestWithHeapInternals))
                        .empty_weak_array_list(),
                ),
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(
                    this as *const WithIsolateScopeMixin<
                        WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                    >,
                ),
            );
        // Add some objects into the array.
        let mut index: i32 = -1;
        let map = DirectHandle::<Map>::from_handle(Factory::new_contextful_map_for_current_context(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                this as *const WithInternalIsolateMixinWithCppHeap,
            ),
            instance_types::JS_OBJECT_TYPE,
            JSObject::HEADER_SIZE,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        ));
        array =
            PrototypeUsers::add(
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(
                    this as *const WithIsolateScopeMixin<
                        WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                    >,
                ),
                array,
                map,
                &raw mut index,
            );
        let _cmp = cmp_eq_impl_i32_lhs::<u32>(
            *SafeHeapObjectSize::value_move(&mut WeakArrayList::length(array.arrow().arrow())),
            index.wrapping_add(1),
        );
        rt::check!(_cmp, v8_fatal, c"array->length().value() == index + 1");
        check_eq!(index, 1, c"index == 1");
        let empty_index = index;
        PrototypeUsers::mark_slot_empty(array.deref(), empty_index);
        // Even though we have an empty slot, we still add to the end.
        let mut last_index = index;
        let mut old_capacity = *SafeHeapObjectSize::value_move(&mut WeakArrayList::capacity(array.arrow().arrow()));
        while !WeakArrayList::is_full(array.arrow().arrow()) {
            let map = DirectHandle::<Map>::from_handle(Factory::new_contextful_map_for_current_context(
                WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                    this as *const WithInternalIsolateMixinWithCppHeap,
                ),
                instance_types::JS_OBJECT_TYPE,
                JSObject::HEADER_SIZE,
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                0,
                AllocationType::Map,
            ));
            array = PrototypeUsers::add(
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(
                    this as *const WithIsolateScopeMixin<
                        WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                    >,
                ),
                array,
                map,
                &raw mut index,
            );
            check_eq!(index, last_index.wrapping_add(1), c"index == last_index + 1");
            let _cmp = cmp_eq_impl_i32_lhs::<u32>(
                *SafeHeapObjectSize::value_move(&mut WeakArrayList::length(array.arrow().arrow())),
                index.wrapping_add(1),
            );
            rt::check!(_cmp, v8_fatal, c"array->length().value() == index + 1");
            last_index = index;
        }
        // The next addition will fill the empty slot.
        let map = DirectHandle::<Map>::from_handle(Factory::new_contextful_map_for_current_context(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                this as *const WithInternalIsolateMixinWithCppHeap,
            ),
            instance_types::JS_OBJECT_TYPE,
            JSObject::HEADER_SIZE,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        ));
        array =
            PrototypeUsers::add(
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(
                    this as *const WithIsolateScopeMixin<
                        WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                    >,
                ),
                array,
                map,
                &raw mut index,
            );
        check_eq!(index, empty_index, c"index == empty_index");
        // The next addition will make the array grow again.
        let map = DirectHandle::<Map>::from_handle(Factory::new_contextful_map_for_current_context(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                this as *const WithInternalIsolateMixinWithCppHeap,
            ),
            instance_types::JS_OBJECT_TYPE,
            JSObject::HEADER_SIZE,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        ));
        array =
            PrototypeUsers::add(
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(
                    this as *const WithIsolateScopeMixin<
                        WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                    >,
                ),
                array,
                map,
                &raw mut index,
            );
        let _cmp = cmp_eq_impl_i32_lhs::<u32>(
            *SafeHeapObjectSize::value_move(&mut WeakArrayList::length(array.arrow().arrow())),
            index.wrapping_add(1),
        );
        rt::check!(_cmp, v8_fatal, c"array->length().value() == index + 1");
        last_index = index;
        let _cmp = cmp_gt_impl_lhs_u32(
            *SafeHeapObjectSize::value_move(&mut WeakArrayList::capacity(array.arrow().arrow())),
            old_capacity,
        );
        rt::check!(_cmp, v8_fatal, c"array->capacity().value() > old_capacity");
        // Make multiple slots empty.
        let empty_index1: i32 = 1;
        let empty_index2: i32 = 2;
        PrototypeUsers::mark_slot_empty(array.deref(), empty_index1);
        PrototypeUsers::mark_slot_empty(array.deref(), empty_index2);
        // Fill the array (still adding to the end)
        old_capacity = *SafeHeapObjectSize::value_move(&mut WeakArrayList::capacity(array.arrow().arrow()));
        while !WeakArrayList::is_full(array.arrow().arrow()) {
            let map = DirectHandle::<Map>::from_handle(Factory::new_contextful_map_for_current_context(
                WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                    this as *const WithInternalIsolateMixinWithCppHeap,
                ),
                instance_types::JS_OBJECT_TYPE,
                JSObject::HEADER_SIZE,
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                0,
                AllocationType::Map,
            ));
            array = PrototypeUsers::add(
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(
                    this as *const WithIsolateScopeMixin<
                        WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                    >,
                ),
                array,
                map,
                &raw mut index,
            );
            check_eq!(index, last_index.wrapping_add(1), c"index == last_index + 1");
            let _cmp = cmp_eq_impl_i32_lhs::<u32>(
                *SafeHeapObjectSize::value_move(&mut WeakArrayList::length(array.arrow().arrow())),
                index.wrapping_add(1),
            );
            rt::check!(_cmp, v8_fatal, c"array->length().value() == index + 1");
            last_index = index;
        }
        // Make sure we use the empty slots in (reverse) order.
        let map = DirectHandle::<Map>::from_handle(Factory::new_contextful_map_for_current_context(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                this as *const WithInternalIsolateMixinWithCppHeap,
            ),
            instance_types::JS_OBJECT_TYPE,
            JSObject::HEADER_SIZE,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        ));
        array =
            PrototypeUsers::add(
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(
                    this as *const WithIsolateScopeMixin<
                        WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                    >,
                ),
                array,
                map,
                &raw mut index,
            );
        check_eq!(index, empty_index2, c"index == empty_index2");
        let map = DirectHandle::<Map>::from_handle(Factory::new_contextful_map_for_current_context(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                this as *const WithInternalIsolateMixinWithCppHeap,
            ),
            instance_types::JS_OBJECT_TYPE,
            JSObject::HEADER_SIZE,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        ));
        array =
            PrototypeUsers::add(
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(
                    this as *const WithIsolateScopeMixin<
                        WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                    >,
                ),
                array,
                map,
                &raw mut index,
            );
        check_eq!(index, empty_index1, c"index == empty_index1");
    }
}

pub static WEAK_REFERENCES_TEST_PROTOTYPE_USERS_BASIC_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_weak_references_test_prototype_users_basic_test_test_info() {
    *WEAK_REFERENCES_TEST_PROTOTYPE_USERS_BASIC_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WeakReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"PrototypeUsersBasic".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 578)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 578), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 578), UniquePtrWeakReferencesTestPrototypeUsersBasicTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WeakReferencesTestPrototypeUsersBasicTest>, UniquePtrWeakReferencesTestPrototypeUsersBasicTest>(TestFactoryImpl::<WeakReferencesTestPrototypeUsersBasicTest>::new_weak_references_test_prototype_users_basic_test())).0) as *mut TestFactoryBase)
    };
}

impl WeakReferencesTestPrototypeUsersBasicTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) = rt::table!(WEAK_REFERENCES_TEST_PROTOTYPE_USERS_BASIC_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTestPrototypeUsersBasicTestVtable {
    pub destroy: unsafe fn(*mut WeakReferencesTestPrototypeUsersBasicTest),
    pub delete: unsafe fn(*mut WeakReferencesTestPrototypeUsersBasicTest),
    pub set_up: unsafe fn(*mut WeakReferencesTestPrototypeUsersBasicTest),
    pub tear_down: unsafe fn(*mut WeakReferencesTestPrototypeUsersBasicTest),
    pub test_body: unsafe fn(*mut WeakReferencesTestPrototypeUsersBasicTest),
    pub setup: unsafe fn(*mut WeakReferencesTestPrototypeUsersBasicTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WEAK_REFERENCES_TEST_PROTOTYPE_USERS_BASIC_TEST_VTABLE: rt::Const<(
    rt::VTable<WeakReferencesTestPrototypeUsersBasicTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakReferencesTestPrototypeUsersBasicTestVtable {
        destroy: WeakReferencesTestPrototypeUsersBasicTest::destroy,
        delete: |p0| unsafe {
            WeakReferencesTestPrototypeUsersBasicTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WeakReferencesTestPrototypeUsersBasicTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static SAVED_HEAP_OBJECT: rt::Global<TaggedHeapObject> = rt::Global::zeroed();

pub unsafe fn test_compact_callback_plain(p0: usize, p1: i32, p2: i32) {
    test_compact_callback(rt::same_bytes(p0), p1, p2)
}

pub unsafe fn test_compact_callback(value: TaggedHeapObject, old_index: i32, new_index: i32) {
    *SAVED_HEAP_OBJECT.p() = value;
    check_eq!(old_index, 2, c"old_index == 2");
    check_eq!(new_index, 1, c"new_index == 1");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTestPrototypeUsersCompactedTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl WeakReferencesTestPrototypeUsersCompactedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >
            ))
        );
        rt::object!(
            no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals)
            )
        );
        let mut array =
            Handle::<WeakArrayList>::with_object(
                <Tagged<WeakArrayList>>::from_tagged_read_only(
                    ReadOnlyRoots::from_heap(TestWithHeapInternals::heap(this as *const TestWithHeapInternals))
                        .empty_weak_array_list(),
                ),
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(
                    this as *const WithIsolateScopeMixin<
                        WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                    >,
                ),
            );
        // Add some objects into the array.
        let mut index: i32 = -1;
        let map_cleared_by_user = DirectHandle::<Map>::from_handle(Factory::new_contextful_map_for_current_context(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                this as *const WithInternalIsolateMixinWithCppHeap,
            ),
            instance_types::JS_OBJECT_TYPE,
            JSObject::HEADER_SIZE,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        ));
        array =
            PrototypeUsers::add(
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(
                    this as *const WithIsolateScopeMixin<
                        WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                    >,
                ),
                array,
                map_cleared_by_user,
                &raw mut index,
            );
        check_eq!(index, 1, c"index == 1");
        let live_map = DirectHandle::<Map>::from_handle(Factory::new_contextful_map_for_current_context(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                this as *const WithInternalIsolateMixinWithCppHeap,
            ),
            instance_types::JS_OBJECT_TYPE,
            JSObject::HEADER_SIZE,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        ));
        array =
            PrototypeUsers::add(
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(
                    this as *const WithIsolateScopeMixin<
                        WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                    >,
                ),
                array,
                live_map,
                &raw mut index,
            );
        check_eq!(index, 2, c"index == 2");
        {
            rt::scoped!(
                HandleScope,
                inner_scope = HandleScope::new(WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(
                    this as *const WithIsolateScopeMixin<
                        WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                    >
                ))
            );
            let soon_dead_map = DirectHandle::<Map>::from_handle(Factory::new_contextful_map_for_current_context(
                WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                    this as *const WithInternalIsolateMixinWithCppHeap,
                ),
                instance_types::JS_OBJECT_TYPE,
                JSObject::HEADER_SIZE,
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                0,
                AllocationType::Map,
            ));
            array = PrototypeUsers::add(
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(
                    this as *const WithIsolateScopeMixin<
                        WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                    >,
                ),
                array,
                soon_dead_map,
                &raw mut index,
            );
            check_eq!(index, 3, c"index == 3");
            array = HandleScope::close_and_escape::<WeakArrayList>(&raw mut inner_scope, array);
        }
        PrototypeUsers::mark_slot_empty(array.deref(), 1);
        TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
        check!(
            TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(
                array.arrow().arrow() as *const TaggedArrayBase<WeakArrayList, MaybeObject, HeapObject>,
                3
            )
            .base
            .is_cleared_weak(),
            c"array->get(3).IsCleared()"
        );
        let _cmp = cmp_eq_impl_i32_lhs::<u32>(
            *SafeHeapObjectSize::value_move(&mut WeakArrayList::length(array.arrow().arrow())),
            3 + PrototypeUsers::FIRST_INDEX,
        );
        rt::check!(_cmp, v8_fatal, c"array->length().value() == 3 + PrototypeUsers::kFirstIndex");
        let new_array = PrototypeUsers::compact(
            DirectHandle::<WeakArrayList>::from_handle(array),
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
            Some(test_compact_callback_plain),
            AllocationType::Young,
        );
        let _cmp = cmp_eq_impl_i32_lhs::<u32>(
            *SafeHeapObjectSize::value_move(&mut WeakArrayList::length(new_array.arrow())),
            1 + PrototypeUsers::FIRST_INDEX,
        );
        rt::check!(_cmp, v8_fatal, c"new_array->length().value() == 1 + PrototypeUsers::kFirstIndex");
        let _cmp = cmp_eq_impl_heap_object::<Map>(*SAVED_HEAP_OBJECT.p(), live_map.deref());
        rt::check!(_cmp, v8_fatal, c"saved_heap_object == *live_map");
    }
}

pub static WEAK_REFERENCES_TEST_PROTOTYPE_USERS_COMPACTED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_weak_references_test_prototype_users_compacted_test_test_info() {
    *WEAK_REFERENCES_TEST_PROTOTYPE_USERS_COMPACTED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WeakReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"PrototypeUsersCompacted".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 671)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 671), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 671), UniquePtrWeakReferencesTestPrototypeUsersCompactedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WeakReferencesTestPrototypeUsersCompactedTest>, UniquePtrWeakReferencesTestPrototypeUsersCompactedTest>(TestFactoryImpl::<WeakReferencesTestPrototypeUsersCompactedTest>::new_weak_references_test_prototype_users_compacted_test())).0) as *mut TestFactoryBase)
    };
}

impl WeakReferencesTestPrototypeUsersCompactedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) = rt::table!(WEAK_REFERENCES_TEST_PROTOTYPE_USERS_COMPACTED_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTestPrototypeUsersCompactedTestVtable {
    pub destroy: unsafe fn(*mut WeakReferencesTestPrototypeUsersCompactedTest),
    pub delete: unsafe fn(*mut WeakReferencesTestPrototypeUsersCompactedTest),
    pub set_up: unsafe fn(*mut WeakReferencesTestPrototypeUsersCompactedTest),
    pub tear_down: unsafe fn(*mut WeakReferencesTestPrototypeUsersCompactedTest),
    pub test_body: unsafe fn(*mut WeakReferencesTestPrototypeUsersCompactedTest),
    pub setup: unsafe fn(*mut WeakReferencesTestPrototypeUsersCompactedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WEAK_REFERENCES_TEST_PROTOTYPE_USERS_COMPACTED_TEST_VTABLE: rt::Const<(
    rt::VTable<WeakReferencesTestPrototypeUsersCompactedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakReferencesTestPrototypeUsersCompactedTestVtable {
        destroy: WeakReferencesTestPrototypeUsersCompactedTest::destroy,
        delete: |p0| unsafe {
            WeakReferencesTestPrototypeUsersCompactedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WeakReferencesTestPrototypeUsersCompactedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
