// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/weak-references-unittest.cc

use std::ptr;
use crate::instance_types;
use crate::include::v8_persistent_handle::Global;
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
    allocator, make_unique, unique_ptr,
};
use crate::lib::string::string;
use crate::lib::variant::{UnionZone, __traits_2, variant_3};
use crate::src::api::api::Utils;
use crate::src::base::logging::{
    check, check_eq, check_eq_3, check_gt, cmp_eq_impl_heap_object, cmp_eq_impl_maybe_object,
    cmp_eq_impl_tagged_heap_object, v8_fatal,
};
use crate::src::codegen::assembler::{AssemblerOptions, BuiltinCallJumpMode};
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::x64::assembler_x64::Assembler;
use crate::src::common::globals::{AllocationHint, AllocationType};
use crate::src::copies::base::logging::cmp_eq_impl_lhs_maybe_object;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2};
use crate::src::handles::maybe_handles::MaybeObjectDirectHandle;
use crate::src::heap::factory::{CodeBuilder, Factory};
use crate::src::heap::heap::DisableConservativeStackScanningScopeForTesting;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::normal_page::NormalPage;
use crate::src::ic::handler_configuration::LoadHandler;
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::fixed_array::{
    DEFAULT_MODE, FixedArray, TaggedArrayBase, TrustedFixedArray, WeakArrayList, WeakFixedArray,
};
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
use crate::src::objects::union::MaybeObject;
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
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn create_load_handler_for_test(factory: Ptr<Factory>, allocation: AllocationType) -> Handle_2<LoadHandler> {
    let result = factory.new_load_handler(1, allocation);
    result.set_smi_handler(Smi::zero());
    result.set_validity_cell(TaggedUnion::from_tagged_smi(Smi::zero()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    result.set_data1(TaggedUnion::from_tagged_smi(Smi::zero()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    result
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTestWeakReferencesBasicTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(WeakReferencesTestWeakReferencesBasicTest, base: TestWithHeapInternalsAndContext);

impl WeakReferencesTestWeakReferencesBasicTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        rt::object!(
            no_stack_scanning =
                DisableConservativeStackScanningScopeForTesting::construct(TestWithHeapInternals::heap(self))
        );
        let lh = create_load_handler_for_test(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self),
            AllocationType::Young,
        );
        if !FlagValues::SINGLE_GENERATION.to_value() {
            check!(HeapLayout::in_young_generation_heap_object(lh.deref().base), c"HeapLayout::InYoungGeneration(*lh)");
        }
        let code_object = lh.data1();
        check!(is_smi(code_object.base), c"IsSmi(code_object)");
        TestWithHeapInternals::invoke_major_gc(self);
        check!(!HeapLayout::in_young_generation_heap_object(lh.deref().base), c"!HeapLayout::InYoungGeneration(*lh)");
        let _cmp = cmp_eq_impl_lhs_maybe_object(code_object, lh.data1());
        rt::check!(_cmp, v8_fatal, c"code_object == lh->data1()");
        {
            let _inner_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self)));
            // Create a new Code.
            rt::object!(
                assm = Assembler::construct_zone(
                    Ptr::to(&mut variant_3::<__traits_2<Ptr<Zone>, Ptr<AccountingAllocator>>, UnionZone>::new::<
                        _,
                        Ptr<AccountingAllocator>,
                    >(
                        WithIsolateScopeMixin::<
                            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                        >::i_isolate(self)
                        .allocator()
                    )),
                    Ptr::to(&mut AssemblerOptions {
                        record_reloc_info_for_serialization: true,
                        enable_root_relative_access: false,
                        enable_simulator_code: false,
                        isolate_independent_code: false,
                        builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                        use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                        generating_embedded_builtin: false,
                        code_range_base: 0,
                        collect_win64_unwind_info: false,
                        emit_code_comments: FlagValues::CODE_COMMENTS.to_value(),
                        is_wasm: false
                    }),
                    unique_ptr::new()
                )
            );
            assm.nop(); // supported on all architectures
            let mut desc = CodeDesc::new();
            assm.get_code_isolate(
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(self),
                desc.p(),
            );
            let code: Handle_2<Code> = {
                rt::local!(
                    t = CodeBuilder::construct(
                        WithIsolateScopeMixin::<
                            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                        >::i_isolate(self),
                        desc.p(),
                        CodeKind::FOR_TESTING
                    )
                );
                t.build()
            };
            check!(is_code_heap_object(code.deref().base), c"IsCode(*code)");
            // We cannot store the Code object itself into the tagged field as it will
            // be located outside of the main pointer compression cage when the sandbox
            // is enabled. So instead we use the Code's wrapper object.
            lh.set_data1(
                TaggedUnion::from_tagged_weak(make_weak(code.wrapper())),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            let mut code_wrapper_heap_object = TaggedHeapObject::new();
            check!(
                lh.data1().get_heap_object_if_weak_weak(code_wrapper_heap_object.p()),
                c"lh->data1().GetHeapObjectIfWeak(&code_wrapper_heap_object)"
            );
            let _cmp = cmp_eq_impl_tagged_heap_object(code.wrapper(), code_wrapper_heap_object);
            rt::check!(_cmp, v8_fatal, c"code->wrapper() == code_wrapper_heap_object");
            TestWithHeapInternals::invoke_major_gc(self);
            check!(
                lh.data1().get_heap_object_if_weak_weak(code_wrapper_heap_object.p()),
                c"lh->data1().GetHeapObjectIfWeak(&code_wrapper_heap_object)"
            );
            let _cmp = cmp_eq_impl_tagged_heap_object(code.wrapper(), code_wrapper_heap_object);
            rt::check!(_cmp, v8_fatal, c"code->wrapper() == code_wrapper_heap_object");
        }
        TestWithHeapInternals::invoke_major_gc(self);
        check!(lh.data1().is_cleared_weak(), c"lh->data1().IsCleared()");
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WeakReferencesTest".p(), rt::zeroed!(allocator<i8>))).0), c"WeakReferencesBasic".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/weak-references-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 38)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".p(), 38), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".p(), 38), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWeakReferencesTestWeakReferencesBasicTest>(TestFactoryImpl::<WeakReferencesTestWeakReferencesBasicTest>::new_weak_references_test_weak_references_basic_test())).0).release().cast())
    };
}

impl WeakReferencesTestWeakReferencesBasicTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WEAK_REFERENCES_TEST_WEAK_REFERENCES_BASIC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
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
    type_info: ptr::null(),
    slots: WeakReferencesTestWeakReferencesBasicTestVtable {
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
pub struct WeakReferencesTestWeakReferencesOldToOldTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(WeakReferencesTestWeakReferencesOldToOldTest, base: TestWithHeapInternalsAndContext);

impl WeakReferencesTestWeakReferencesOldToOldTest {
    pub unsafe fn test_body(&self) {
        // Like WeakReferencesBasic, but the updated weak slot is in the old space,
        // and referring to an old space object.
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        let _manual_evacuation_candidate_selection_scope =
            rt::scoped(ManualEvacuationCandidatesSelectionScope::new(manual_gc_scope));
        let lh = <DirectHandle<LoadHandler>>::from_handle(create_load_handler_for_test(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self),
            AllocationType::Old,
        ));
        check!(
            TestWithHeapInternals::heap(self).in_old_space(TaggedObject::from_tagged_impl(lh.deref().base.base)),
            c"heap()->InOldSpace(*lh)"
        );
        // Create a new FixedArray which the LoadHandler will point to.
        let fixed_array = <DirectHandle<FixedArray>>::from_handle(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self).new_fixed_array(
                1,
                AllocationType::Old,
                AllocationHint::new(),
            ),
        );
        check!(
            TestWithHeapInternals::heap(self)
                .in_old_space(TaggedObject::from_tagged_impl(fixed_array.deref().base.base)),
            c"heap()->InOldSpace(*fixed_array)"
        );
        lh.set_data1(
            TaggedUnion::from_tagged_weak(make_weak(fixed_array.deref())),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        let page_before_gc = NormalPage::from_heap_object(fixed_array.deref().base);
        TestWithHeapInternals::force_evacuation_candidate(self, page_before_gc);
        TestWithHeapInternals::invoke_major_gc(self);
        check!(
            TestWithHeapInternals::heap(self)
                .in_old_space(TaggedObject::from_tagged_impl(fixed_array.deref().base.base)),
            c"heap()->InOldSpace(*fixed_array)"
        );
        let mut heap_object = TaggedHeapObject::new();
        check!(
            lh.data1().get_heap_object_if_weak_weak(heap_object.p()),
            c"lh->data1().GetHeapObjectIfWeak(&heap_object)"
        );
        let _cmp = cmp_eq_impl_heap_object(heap_object, fixed_array.deref());
        rt::check!(_cmp, v8_fatal, c"heap_object == *fixed_array");
    }
}

pub static WEAK_REFERENCES_TEST_WEAK_REFERENCES_OLD_TO_OLD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_weak_references_test_weak_references_old_to_old_test_test_info() {
    *WEAK_REFERENCES_TEST_WEAK_REFERENCES_OLD_TO_OLD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WeakReferencesTest".p(), rt::zeroed!(allocator<i8>))).0), c"WeakReferencesOldToOld".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/weak-references-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 82)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".p(), 82), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".p(), 82), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWeakReferencesTestWeakReferencesOldToOldTest>(TestFactoryImpl::<WeakReferencesTestWeakReferencesOldToOldTest>::new_weak_references_test_weak_references_old_to_old_test())).0).release().cast())
    };
}

impl WeakReferencesTestWeakReferencesOldToOldTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WEAK_REFERENCES_TEST_WEAK_REFERENCES_OLD_TO_OLD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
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
    type_info: ptr::null(),
    slots: WeakReferencesTestWeakReferencesOldToOldTestVtable {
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
pub struct WeakReferencesTestWeakReferencesOldToNewTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(WeakReferencesTestWeakReferencesOldToNewTest, base: TestWithHeapInternalsAndContext);

impl WeakReferencesTestWeakReferencesOldToNewTest {
    pub unsafe fn test_body(&self) {
        // Like WeakReferencesBasic, but the updated weak slot is in the old space,
        // and referring to an new space object.
        if FlagValues::SINGLE_GENERATION.to_value() {
            return;
        }
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        let lh = <DirectHandle<LoadHandler>>::from_handle(create_load_handler_for_test(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self),
            AllocationType::Old,
        ));
        check!(
            TestWithHeapInternals::heap(self).in_old_space(TaggedObject::from_tagged_impl(lh.deref().base.base)),
            c"heap()->InOldSpace(*lh)"
        );
        // Create a new FixedArray which the LoadHandler will point to.
        let fixed_array = <DirectHandle<FixedArray>>::from_handle(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self).new_fixed_array(
                1,
                AllocationType::Young,
                AllocationHint::new(),
            ),
        );
        check!(
            HeapLayout::in_young_generation_heap_object(fixed_array.deref().base),
            c"HeapLayout::InYoungGeneration(*fixed_array)"
        );
        lh.set_data1(
            TaggedUnion::from_tagged_weak(make_weak(fixed_array.deref())),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        TestWithHeapInternals::invoke_major_gc(self);
        let mut heap_object = TaggedHeapObject::new();
        check!(
            lh.data1().get_heap_object_if_weak_weak(heap_object.p()),
            c"lh->data1().GetHeapObjectIfWeak(&heap_object)"
        );
        let _cmp = cmp_eq_impl_heap_object(heap_object, fixed_array.deref());
        rt::check!(_cmp, v8_fatal, c"heap_object == *fixed_array");
    }
}

pub static WEAK_REFERENCES_TEST_WEAK_REFERENCES_OLD_TO_NEW_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_weak_references_test_weak_references_old_to_new_test_test_info() {
    *WEAK_REFERENCES_TEST_WEAK_REFERENCES_OLD_TO_NEW_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WeakReferencesTest".p(), rt::zeroed!(allocator<i8>))).0), c"WeakReferencesOldToNew".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/weak-references-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 109)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".p(), 109), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".p(), 109), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWeakReferencesTestWeakReferencesOldToNewTest>(TestFactoryImpl::<WeakReferencesTestWeakReferencesOldToNewTest>::new_weak_references_test_weak_references_old_to_new_test())).0).release().cast())
    };
}

impl WeakReferencesTestWeakReferencesOldToNewTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WEAK_REFERENCES_TEST_WEAK_REFERENCES_OLD_TO_NEW_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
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
    type_info: ptr::null(),
    slots: WeakReferencesTestWeakReferencesOldToNewTestVtable {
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
pub struct WeakReferencesTestWeakReferencesOldToNewScavengedTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(WeakReferencesTestWeakReferencesOldToNewScavengedTest, base: TestWithHeapInternalsAndContext);

impl WeakReferencesTestWeakReferencesOldToNewScavengedTest {
    pub unsafe fn test_body(&self) {
        if FlagValues::SINGLE_GENERATION.to_value() {
            return;
        }
        // Like WeakReferencesBasic, but the updated weak slot is in the old space,
        // and referring to an new space object, which is then scavenged.
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        let lh = <DirectHandle<LoadHandler>>::from_handle(create_load_handler_for_test(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self),
            AllocationType::Old,
        ));
        check!(
            TestWithHeapInternals::heap(self).in_old_space(TaggedObject::from_tagged_impl(lh.deref().base.base)),
            c"heap()->InOldSpace(*lh)"
        );
        // Create a new FixedArray which the LoadHandler will point to.
        let fixed_array = <DirectHandle<FixedArray>>::from_handle(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self).new_fixed_array(
                1,
                AllocationType::Young,
                AllocationHint::new(),
            ),
        );
        check!(
            HeapLayout::in_young_generation_heap_object(fixed_array.deref().base),
            c"HeapLayout::InYoungGeneration(*fixed_array)"
        );
        lh.set_data1(
            TaggedUnion::from_tagged_weak(make_weak(fixed_array.deref())),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        TestWithHeapInternals::invoke_minor_gc(self);
        let mut heap_object = TaggedHeapObject::new();
        check!(
            lh.data1().get_heap_object_if_weak_weak(heap_object.p()),
            c"lh->data1().GetHeapObjectIfWeak(&heap_object)"
        );
        let _cmp = cmp_eq_impl_heap_object(heap_object, fixed_array.deref());
        rt::check!(_cmp, v8_fatal, c"heap_object == *fixed_array");
    }
}

pub static WEAK_REFERENCES_TEST_WEAK_REFERENCES_OLD_TO_NEW_SCAVENGED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_weak_references_test_weak_references_old_to_new_scavenged_test_test_info() {
    *WEAK_REFERENCES_TEST_WEAK_REFERENCES_OLD_TO_NEW_SCAVENGED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WeakReferencesTest".p(), rt::zeroed!(allocator<i8>))).0), c"WeakReferencesOldToNewScavenged".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/weak-references-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 131)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".p(), 131), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".p(), 131), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWeakReferencesTestWeakReferencesOldToNewScavengedTest>(TestFactoryImpl::<WeakReferencesTestWeakReferencesOldToNewScavengedTest>::new_weak_references_test_weak_references_old_to_new_scavenged_test())).0).release().cast())
    };
}

impl WeakReferencesTestWeakReferencesOldToNewScavengedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WEAK_REFERENCES_TEST_WEAK_REFERENCES_OLD_TO_NEW_SCAVENGED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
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
    type_info: ptr::null(),
    slots: WeakReferencesTestWeakReferencesOldToNewScavengedTestVtable {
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
pub struct WeakReferencesTestWeakReferencesOldToClearedTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(WeakReferencesTestWeakReferencesOldToClearedTest, base: TestWithHeapInternalsAndContext);

impl WeakReferencesTestWeakReferencesOldToClearedTest {
    pub unsafe fn test_body(&self) {
        // Like WeakReferencesBasic, but the updated weak slot is in the old space,
        // and is cleared.
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        let _manual_evacuation_candidate_selection_scope =
            rt::scoped(ManualEvacuationCandidatesSelectionScope::new(manual_gc_scope));
        let lh = <DirectHandle<LoadHandler>>::from_handle(create_load_handler_for_test(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self),
            AllocationType::Old,
        ));
        check!(
            TestWithHeapInternals::heap(self).in_old_space(TaggedObject::from_tagged_impl(lh.deref().base.base)),
            c"heap()->InOldSpace(*lh)"
        );
        lh.set_data1(
            TaggedUnion::from_tagged_cleared_weak_value(CLEARED_WEAK_VALUE),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        TestWithHeapInternals::invoke_major_gc(self);
        check!(lh.data1().is_cleared_weak(), c"lh->data1().IsCleared()");
    }
}

pub static WEAK_REFERENCES_TEST_WEAK_REFERENCES_OLD_TO_CLEARED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_weak_references_test_weak_references_old_to_cleared_test_test_info() {
    *WEAK_REFERENCES_TEST_WEAK_REFERENCES_OLD_TO_CLEARED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WeakReferencesTest".p(), rt::zeroed!(allocator<i8>))).0), c"WeakReferencesOldToCleared".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/weak-references-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 153)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".p(), 153), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".p(), 153), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWeakReferencesTestWeakReferencesOldToClearedTest>(TestFactoryImpl::<WeakReferencesTestWeakReferencesOldToClearedTest>::new_weak_references_test_weak_references_old_to_cleared_test())).0).release().cast())
    };
}

impl WeakReferencesTestWeakReferencesOldToClearedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WEAK_REFERENCES_TEST_WEAK_REFERENCES_OLD_TO_CLEARED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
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
    type_info: ptr::null(),
    slots: WeakReferencesTestWeakReferencesOldToClearedTestVtable {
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
pub struct WeakReferencesTestObjectWithWeakFieldDiesTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(WeakReferencesTestObjectWithWeakFieldDiesTest, base: TestWithHeapInternalsAndContext);

impl WeakReferencesTestObjectWithWeakFieldDiesTest {
    pub unsafe fn test_body(&self) {
        if !V8_FLAGS.incremental_marking.to_value() {
            return;
        }
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        {
            let _outer_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self)));
            let lh = <DirectHandle<LoadHandler>>::from_handle(create_load_handler_for_test(
                WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self),
                AllocationType::Young,
            ));
            check!(is_new_object_in_correct_generation(lh.deref().base), c"IsNewObjectInCorrectGeneration(*lh)");
            {
                let _inner_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(self)));
                // Create a new FixedArray which the LoadHandler will point to.
                let fixed_array = <DirectHandle<FixedArray>>::from_handle(
                    WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self).new_fixed_array(
                        1,
                        AllocationType::Young,
                        AllocationHint::new(),
                    ),
                );
                check!(
                    is_new_object_in_correct_generation(fixed_array.deref().base),
                    c"IsNewObjectInCorrectGeneration(*fixed_array)"
                );
                lh.set_data1(
                    TaggedUnion::from_tagged_weak(make_weak(fixed_array.deref())),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                // inner_scope will go out of scope, so when marking the next time,
                // *fixed_array will stay white.
            }
            // Do marking steps; this will store *lh into the list for later processing
            // (since it points to a white object).
            TestWithHeapInternals::simulate_incremental_marking(self, true);
        }
        // lh will die
        TestWithHeapInternals::invoke_minor_gc(self);
        // This used to crash when processing the dead weak reference.
        TestWithHeapInternals::invoke_major_gc(self);
    }
}

pub static WEAK_REFERENCES_TEST_OBJECT_WITH_WEAK_FIELD_DIES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_weak_references_test_object_with_weak_field_dies_test_test_info() {
    *WEAK_REFERENCES_TEST_OBJECT_WITH_WEAK_FIELD_DIES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WeakReferencesTest".p(), rt::zeroed!(allocator<i8>))).0), c"ObjectWithWeakFieldDies".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/weak-references-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 169)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".p(), 169), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".p(), 169), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWeakReferencesTestObjectWithWeakFieldDiesTest>(TestFactoryImpl::<WeakReferencesTestObjectWithWeakFieldDiesTest>::new_weak_references_test_object_with_weak_field_dies_test())).0).release().cast())
    };
}

impl WeakReferencesTestObjectWithWeakFieldDiesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WEAK_REFERENCES_TEST_OBJECT_WITH_WEAK_FIELD_DIES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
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
    type_info: ptr::null(),
    slots: WeakReferencesTestObjectWithWeakFieldDiesTestVtable {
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
pub struct WeakReferencesTestObjectWithWeakReferencePromotedTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(WeakReferencesTestObjectWithWeakReferencePromotedTest, base: TestWithHeapInternalsAndContext);

impl WeakReferencesTestObjectWithWeakReferencePromotedTest {
    pub unsafe fn test_body(&self) {
        if FlagValues::SINGLE_GENERATION.to_value() {
            return;
        }
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        let lh = <DirectHandle<LoadHandler>>::from_handle(create_load_handler_for_test(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self),
            AllocationType::Young,
        ));
        check!(HeapLayout::in_young_generation_heap_object(lh.deref().base), c"HeapLayout::InYoungGeneration(*lh)");
        // Create a new FixedArray which the LoadHandler will point to.
        let fixed_array = <DirectHandle<FixedArray>>::from_handle(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self).new_fixed_array(
                1,
                AllocationType::Young,
                AllocationHint::new(),
            ),
        );
        check!(
            HeapLayout::in_young_generation_heap_object(fixed_array.deref().base),
            c"HeapLayout::InYoungGeneration(*fixed_array)"
        );
        lh.set_data1(
            TaggedUnion::from_tagged_weak(make_weak(fixed_array.deref())),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        TestWithHeapInternals::empty_new_space_using_gc(self);
        check!(
            TestWithHeapInternals::heap(self).in_old_space(TaggedObject::from_tagged_impl(lh.deref().base.base)),
            c"heap()->InOldSpace(*lh)"
        );
        check!(
            TestWithHeapInternals::heap(self)
                .in_old_space(TaggedObject::from_tagged_impl(fixed_array.deref().base.base)),
            c"heap()->InOldSpace(*fixed_array)"
        );
        let mut heap_object = TaggedHeapObject::new();
        check!(
            lh.data1().get_heap_object_if_weak_weak(heap_object.p()),
            c"lh->data1().GetHeapObjectIfWeak(&heap_object)"
        );
        let _cmp = cmp_eq_impl_heap_object(heap_object, fixed_array.deref());
        rt::check!(_cmp, v8_fatal, c"heap_object == *fixed_array");
    }
}

pub static WEAK_REFERENCES_TEST_OBJECT_WITH_WEAK_REFERENCE_PROMOTED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_weak_references_test_object_with_weak_reference_promoted_test_test_info() {
    *WEAK_REFERENCES_TEST_OBJECT_WITH_WEAK_REFERENCE_PROMOTED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WeakReferencesTest".p(), rt::zeroed!(allocator<i8>))).0), c"ObjectWithWeakReferencePromoted".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/weak-references-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 201)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".p(), 201), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".p(), 201), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWeakReferencesTestObjectWithWeakReferencePromotedTest>(TestFactoryImpl::<WeakReferencesTestObjectWithWeakReferencePromotedTest>::new_weak_references_test_object_with_weak_reference_promoted_test())).0).release().cast())
    };
}

impl WeakReferencesTestObjectWithWeakReferencePromotedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WEAK_REFERENCES_TEST_OBJECT_WITH_WEAK_REFERENCE_PROMOTED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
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
    type_info: ptr::null(),
    slots: WeakReferencesTestObjectWithWeakReferencePromotedTestVtable {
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
pub struct WeakReferencesTestObjectWithClearedWeakReferencePromotedTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(WeakReferencesTestObjectWithClearedWeakReferencePromotedTest, base: TestWithHeapInternalsAndContext);

impl WeakReferencesTestObjectWithClearedWeakReferencePromotedTest {
    pub unsafe fn test_body(&self) {
        if FlagValues::SINGLE_GENERATION.to_value() || V8_FLAGS.stress_incremental_marking.to_value() {
            return;
        }
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        let lh = <DirectHandle<LoadHandler>>::from_handle(create_load_handler_for_test(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self),
            AllocationType::Young,
        ));
        check!(HeapLayout::in_young_generation_heap_object(lh.deref().base), c"HeapLayout::InYoungGeneration(*lh)");
        lh.set_data1(
            TaggedUnion::from_tagged_cleared_weak_value(CLEARED_WEAK_VALUE),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        TestWithHeapInternals::empty_new_space_using_gc(self);
        check!(
            TestWithHeapInternals::heap(self).in_old_space(TaggedObject::from_tagged_impl(lh.deref().base.base)),
            c"heap()->InOldSpace(*lh)"
        );
        check!(lh.data1().is_cleared_weak(), c"lh->data1().IsCleared()");
        TestWithHeapInternals::invoke_major_gc(self);
        check!(lh.data1().is_cleared_weak(), c"lh->data1().IsCleared()");
    }
}

pub static WEAK_REFERENCES_TEST_OBJECT_WITH_CLEARED_WEAK_REFERENCE_PROMOTED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_weak_references_test_object_with_cleared_weak_reference_promoted_test_test_info() {
    *WEAK_REFERENCES_TEST_OBJECT_WITH_CLEARED_WEAK_REFERENCE_PROMOTED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WeakReferencesTest".p(), rt::zeroed!(allocator<i8>))).0), c"ObjectWithClearedWeakReferencePromoted".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/weak-references-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 222)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".p(), 222), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".p(), 222), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWeakReferencesTestObjectWithClearedWeakReferencePromotedTest>(TestFactoryImpl::<WeakReferencesTestObjectWithClearedWeakReferencePromotedTest>::new_weak_references_test_object_with_cleared_weak_reference_promoted_test())).0).release().cast())
    };
}

impl WeakReferencesTestObjectWithClearedWeakReferencePromotedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WEAK_REFERENCES_TEST_OBJECT_WITH_CLEARED_WEAK_REFERENCE_PROMOTED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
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
    type_info: ptr::null(),
    slots: WeakReferencesTestObjectWithClearedWeakReferencePromotedTestVtable {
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
pub struct WeakReferencesTestWeakReferenceWriteBarrierTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(WeakReferencesTestWeakReferenceWriteBarrierTest, base: TestWithHeapInternalsAndContext);

impl WeakReferencesTestWeakReferenceWriteBarrierTest {
    pub unsafe fn test_body(&self) {
        if !V8_FLAGS.incremental_marking.to_value() {
            return;
        }
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        let lh = <DirectHandle<LoadHandler>>::from_handle(create_load_handler_for_test(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self),
            AllocationType::Young,
        ));
        check!(is_new_object_in_correct_generation(lh.deref().base), c"IsNewObjectInCorrectGeneration(*lh)");
        let _global_lh = rt::scoped(Global::with_isolate(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Utils::to_local_object(DirectHandle::<Object, Handle<Object>>::from_direct_handle_load_handler(lh)),
        ));
        {
            let _inner_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self)));
            // Create a new FixedArray which the LoadHandler will point to.
            let fixed_array1 = <DirectHandle<FixedArray>>::from_handle(
                WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self).new_fixed_array(
                    1,
                    AllocationType::Young,
                    AllocationHint::new(),
                ),
            );
            check!(
                is_new_object_in_correct_generation(fixed_array1.deref().base),
                c"IsNewObjectInCorrectGeneration(*fixed_array1)"
            );
            lh.set_data1(
                TaggedUnion::from_tagged_weak(make_weak(fixed_array1.deref())),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            TestWithHeapInternals::simulate_incremental_marking(self, true);
            let fixed_array2 = <DirectHandle<FixedArray>>::from_handle(
                WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self).new_fixed_array(
                    1,
                    AllocationType::Young,
                    AllocationHint::new(),
                ),
            );
            check!(
                is_new_object_in_correct_generation(fixed_array2.deref().base),
                c"IsNewObjectInCorrectGeneration(*fixed_array2)"
            );
            // This write will trigger the write barrier.
            lh.set_data1(
                TaggedUnion::from_tagged_weak(make_weak(fixed_array2.deref())),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        TestWithHeapInternals::invoke_major_gc(self);
        // Check that the write barrier treated the weak reference as strong.
        check!(lh.data1().is_weak_weak(), c"lh->data1().IsWeak()");
    }
}

pub static WEAK_REFERENCES_TEST_WEAK_REFERENCE_WRITE_BARRIER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_weak_references_test_weak_reference_write_barrier_test_test_info() {
    *WEAK_REFERENCES_TEST_WEAK_REFERENCE_WRITE_BARRIER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WeakReferencesTest".p(), rt::zeroed!(allocator<i8>))).0), c"WeakReferenceWriteBarrier".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/weak-references-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 239)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".p(), 239), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".p(), 239), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWeakReferencesTestWeakReferenceWriteBarrierTest>(TestFactoryImpl::<WeakReferencesTestWeakReferenceWriteBarrierTest>::new_weak_references_test_weak_reference_write_barrier_test())).0).release().cast())
    };
}

impl WeakReferencesTestWeakReferenceWriteBarrierTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WEAK_REFERENCES_TEST_WEAK_REFERENCE_WRITE_BARRIER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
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
    type_info: ptr::null(),
    slots: WeakReferencesTestWeakReferenceWriteBarrierTestVtable {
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
pub struct WeakReferencesTestEmptyWeakArrayTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(WeakReferencesTestEmptyWeakArrayTest, base: TestWithHeapInternalsAndContext);

impl WeakReferencesTestEmptyWeakArrayTest {
    pub unsafe fn test_body(&self) {
        let array = <DirectHandle<WeakFixedArray>>::from_handle(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self).empty_weak_fixed_array(),
        );
        check!(is_weak_fixed_array_heap_object(array.deref().base), c"IsWeakFixedArray(*array)");
        check!(!is_fixed_array_heap_object(array.deref().base), c"!IsFixedArray(*array)");
        check_eq!(*Ptr::to(&mut array.length()).value_move(), 0, c"array->length().value() == 0u");
    }
}

pub static WEAK_REFERENCES_TEST_EMPTY_WEAK_ARRAY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_weak_references_test_empty_weak_array_test_test_info() {
    *WEAK_REFERENCES_TEST_EMPTY_WEAK_ARRAY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WeakReferencesTest".p(), rt::zeroed!(allocator<i8>))).0), c"EmptyWeakArray".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/weak-references-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 273)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".p(), 273), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".p(), 273), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWeakReferencesTestEmptyWeakArrayTest>(TestFactoryImpl::<WeakReferencesTestEmptyWeakArrayTest>::new_weak_references_test_empty_weak_array_test())).0).release().cast())
    };
}

impl WeakReferencesTestEmptyWeakArrayTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WEAK_REFERENCES_TEST_EMPTY_WEAK_ARRAY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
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
    type_info: ptr::null(),
    slots: WeakReferencesTestEmptyWeakArrayTestVtable {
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
pub struct WeakReferencesTestWeakArraysBasicTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(WeakReferencesTestWeakArraysBasicTest, base: TestWithHeapInternalsAndContext);

impl WeakReferencesTestWeakArraysBasicTest {
    pub unsafe fn test_body(&self) {
        if FlagValues::SINGLE_GENERATION.to_value() {
            return;
        }
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        rt::object!(
            no_stack_scanning =
                DisableConservativeStackScanningScopeForTesting::construct(TestWithHeapInternals::heap(self))
        );
        let length: u32 = 4;
        let array = WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self)
            .new_weak_fixed_array(length, AllocationType::Young);
        check!(is_weak_fixed_array_heap_object(array.deref().base), c"IsWeakFixedArray(*array)");
        check!(!is_fixed_array_heap_object(array.deref().base), c"!IsFixedArray(*array)");
        check_eq!(*Ptr::to(&mut array.length()).value_move(), length, c"array->length().value() == length");
        check!(
            HeapLayout::in_young_generation_heap_object(array.deref().base),
            c"HeapLayout::InYoungGeneration(*array)"
        );
        for i in 0..length {
            let mut heap_object = TaggedHeapObject::new();
            check!(
                array.get(i).get_heap_object_if_strong_weak(heap_object.p()),
                c"array->get(i).GetHeapObjectIfStrong(&heap_object)"
            );
            let _cmp = cmp_eq_impl_undefined(
                heap_object,
                ReadOnlyRoots::from_heap(TestWithHeapInternals::heap(self)).undefined_value(),
            );
            rt::check!(_cmp, v8_fatal, c"heap_object == ReadOnlyRoots(heap()).undefined_value()");
        }
        let saved: Handle_2<HeapObject> = {
            rt::scoped!(
                HandleScope,
                inner_scope = HandleScope::new(WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(self))
            );
            let index0 = WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self).new_fixed_array(
                1,
                AllocationType::Young,
                AllocationHint::new(),
            );
            index0.set(0, Smi::from_int(2016));
            let index1 = WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self).new_fixed_array(
                1,
                AllocationType::Young,
                AllocationHint::new(),
            );
            index1.set(0, Smi::from_int(2017));
            let index2 = WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self).new_fixed_array(
                1,
                AllocationType::Young,
                AllocationHint::new(),
            );
            index2.set(0, Smi::from_int(2018));
            let index3 = WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self).new_fixed_array(
                1,
                AllocationType::Young,
                AllocationHint::new(),
            );
            index3.set(0, Smi::from_int(2019));
            array.set_value(0, TaggedUnion::from_tagged_weak(make_weak(index0.deref())), DEFAULT_MODE);
            array.set_value(1, TaggedUnion::from_tagged_weak(make_weak(index1.deref())), DEFAULT_MODE);
            array.set_value(2, TaggedUnion::from_tagged(index2.deref()), DEFAULT_MODE);
            array.set_value(3, TaggedUnion::from_tagged_weak(make_weak(index3.deref())), DEFAULT_MODE);
            Handle_2::<HeapObject>::from_handle(inner_scope.close_and_escape(index1))
        };
        // The references are only cleared by the mark-compact (scavenger treats weak
        // references as strong). Thus we need to GC until the array reaches old
        // space.

        // TODO(marja): update this when/if we do handle weak references in the new
        // space.
        TestWithHeapInternals::invoke_minor_gc(self);
        let mut heap_object = TaggedHeapObject::new();
        check!(
            array.get(0).get_heap_object_if_weak_weak(heap_object.p()),
            c"array->get(0).GetHeapObjectIfWeak(&heap_object)"
        );
        check_eq!(
            cast::<Smi, Object, _, TaggedSmi>(
                cast::<FixedArray, HeapObject, _, Tagged<FixedArray>>(heap_object).get(0)
            )
            .value(),
            2016,
            c"Cast<Smi>(Cast<FixedArray>(heap_object)->get(0)).value() == 2016"
        );
        check!(
            array.get(1).get_heap_object_if_weak_weak(heap_object.p()),
            c"array->get(1).GetHeapObjectIfWeak(&heap_object)"
        );
        check_eq!(
            cast::<Smi, Object, _, TaggedSmi>(
                cast::<FixedArray, HeapObject, _, Tagged<FixedArray>>(heap_object).get(0)
            )
            .value(),
            2017,
            c"Cast<Smi>(Cast<FixedArray>(heap_object)->get(0)).value() == 2017"
        );
        check!(
            array.get(2).get_heap_object_if_strong_weak(heap_object.p()),
            c"array->get(2).GetHeapObjectIfStrong(&heap_object)"
        );
        check_eq!(
            cast::<Smi, Object, _, TaggedSmi>(
                cast::<FixedArray, HeapObject, _, Tagged<FixedArray>>(heap_object).get(0)
            )
            .value(),
            2018,
            c"Cast<Smi>(Cast<FixedArray>(heap_object)->get(0)).value() == 2018"
        );
        check!(
            array.get(3).get_heap_object_if_weak_weak(heap_object.p()),
            c"array->get(3).GetHeapObjectIfWeak(&heap_object)"
        );
        check_eq!(
            cast::<Smi, Object, _, TaggedSmi>(
                cast::<FixedArray, HeapObject, _, Tagged<FixedArray>>(heap_object).get(0)
            )
            .value(),
            2019,
            c"Cast<Smi>(Cast<FixedArray>(heap_object)->get(0)).value() == 2019"
        );
        TestWithHeapInternals::invoke_major_gc(self);
        check!(
            TestWithHeapInternals::heap(self).in_old_space(TaggedObject::from_tagged_impl(array.deref().base.base)),
            c"heap()->InOldSpace(*array)"
        );
        check!(array.get(0).is_cleared_weak(), c"array->get(0).IsCleared()");
        check!(
            array.get(1).get_heap_object_if_weak_weak(heap_object.p()),
            c"array->get(1).GetHeapObjectIfWeak(&heap_object)"
        );
        check_eq!(
            cast::<Smi, Object, _, TaggedSmi>(
                cast::<FixedArray, HeapObject, _, Tagged<FixedArray>>(heap_object).get(0)
            )
            .value(),
            2017,
            c"Cast<Smi>(Cast<FixedArray>(heap_object)->get(0)).value() == 2017"
        );
        check!(
            array.get(2).get_heap_object_if_strong_weak(heap_object.p()),
            c"array->get(2).GetHeapObjectIfStrong(&heap_object)"
        );
        check_eq!(
            cast::<Smi, Object, _, TaggedSmi>(
                cast::<FixedArray, HeapObject, _, Tagged<FixedArray>>(heap_object).get(0)
            )
            .value(),
            2018,
            c"Cast<Smi>(Cast<FixedArray>(heap_object)->get(0)).value() == 2018"
        );
        check!(array.get(3).is_cleared_weak(), c"array->get(3).IsCleared()");
    }
}

pub static WEAK_REFERENCES_TEST_WEAK_ARRAYS_BASIC_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_weak_references_test_weak_arrays_basic_test_test_info() {
    *WEAK_REFERENCES_TEST_WEAK_ARRAYS_BASIC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WeakReferencesTest".p(), rt::zeroed!(allocator<i8>))).0), c"WeakArraysBasic".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/weak-references-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 280)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".p(), 280), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".p(), 280), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWeakReferencesTestWeakArraysBasicTest>(TestFactoryImpl::<WeakReferencesTestWeakArraysBasicTest>::new_weak_references_test_weak_arrays_basic_test())).0).release().cast())
    };
}

impl WeakReferencesTestWeakArraysBasicTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WEAK_REFERENCES_TEST_WEAK_ARRAYS_BASIC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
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
    type_info: ptr::null(),
    slots: WeakReferencesTestWeakArraysBasicTestVtable {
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
pub struct WeakReferencesTestWeakArrayListBasicTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(WeakReferencesTestWeakArrayListBasicTest, base: TestWithHeapInternalsAndContext);

impl WeakReferencesTestWeakArrayListBasicTest {
    pub unsafe fn test_body(&self) {
        if FlagValues::SINGLE_GENERATION.to_value() {
            return;
        }
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        rt::object!(
            no_stack_scanning =
                DisableConservativeStackScanningScopeForTesting::construct(TestWithHeapInternals::heap(self))
        );
        let mut array =
            Handle_2::with_object(
                Tagged::from_tagged_read_only(
                    ReadOnlyRoots::from_heap(TestWithHeapInternals::heap(self)).empty_weak_array_list(),
                ),
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(self),
            );
        check!(is_weak_array_list_heap_object(array.deref().base), c"IsWeakArrayList(*array)");
        check!(!is_fixed_array_heap_object(array.deref().base), c"!IsFixedArray(*array)");
        check!(!is_weak_fixed_array_heap_object(array.deref().base), c"!IsWeakFixedArray(*array)");
        check_eq!(*Ptr::to(&mut array.length()).value_move(), 0, c"array->length().value() == 0u");
        let index2 = <DirectHandle<FixedArray>>::from_handle(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self).new_fixed_array(
                1,
                AllocationType::Young,
                AllocationHint::new(),
            ),
        );
        index2.set(0, Smi::from_int(2017));
        {
            rt::scoped!(
                HandleScope,
                inner_scope = HandleScope::new(WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(self))
            );
            let index0 = <DirectHandle<FixedArray>>::from_handle(
                WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self).new_fixed_array(
                    1,
                    AllocationType::Young,
                    AllocationHint::new(),
                ),
            );
            index0.set(0, Smi::from_int(2016));
            let index4 = <DirectHandle<FixedArray>>::from_handle(
                WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self).new_fixed_array(
                    1,
                    AllocationType::Young,
                    AllocationHint::new(),
                ),
            );
            index4.set(0, Smi::from_int(2018));
            let index6 = <DirectHandle<FixedArray>>::from_handle(
                WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self).new_fixed_array(
                    1,
                    AllocationType::Young,
                    AllocationHint::new(),
                ),
            );
            index6.set(0, Smi::from_int(2019));
            array = WeakArrayList::add_to_end(
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(self),
                array,
                MaybeObjectDirectHandle::weak(DirectHandle::from_direct_handle_fixed_array(index0)),
            );
            array = WeakArrayList::add_to_end(
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(self),
                array,
                MaybeObjectDirectHandle::with_object_tagged_smi(
                    Smi::from_int(1),
                    WithIsolateScopeMixin::<
                        WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                    >::i_isolate(self),
                ),
            );
            check_eq!(*Ptr::to(&mut array.length()).value_move(), 2, c"array->length().value() == 2u");
            array = WeakArrayList::add_to_end(
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(self),
                array,
                MaybeObjectDirectHandle::weak(DirectHandle::from_direct_handle_fixed_array(index2)),
            );
            array = WeakArrayList::add_to_end(
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(self),
                array,
                MaybeObjectDirectHandle::with_object_tagged_smi(
                    Smi::from_int(3),
                    WithIsolateScopeMixin::<
                        WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                    >::i_isolate(self),
                ),
            );
            check_eq!(*Ptr::to(&mut array.length()).value_move(), 4, c"array->length().value() == 4u");
            array = WeakArrayList::add_to_end(
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(self),
                array,
                MaybeObjectDirectHandle::weak(DirectHandle::from_direct_handle_fixed_array(index4)),
            );
            array = WeakArrayList::add_to_end(
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(self),
                array,
                MaybeObjectDirectHandle::with_object_tagged_smi(
                    Smi::from_int(5),
                    WithIsolateScopeMixin::<
                        WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                    >::i_isolate(self),
                ),
            );
            check_eq!(*Ptr::to(&mut array.length()).value_move(), 6, c"array->length().value() == 6u");
            array = WeakArrayList::add_to_end(
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(self),
                array,
                MaybeObjectDirectHandle::weak(DirectHandle::from_direct_handle_fixed_array(index6)),
            );
            array = WeakArrayList::add_to_end(
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(self),
                array,
                MaybeObjectDirectHandle::with_object_tagged_smi(
                    Smi::from_int(7),
                    WithIsolateScopeMixin::<
                        WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                    >::i_isolate(self),
                ),
            );
            check_eq!(*Ptr::to(&mut array.length()).value_move(), 8, c"array->length().value() == 8u");
            check!(is_new_object_in_correct_generation(array.deref().base), c"IsNewObjectInCorrectGeneration(*array)");
            let _cmp = cmp_eq_impl_maybe_object(
                TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(&array, 0),
                make_weak(index0.deref()),
            );
            rt::check!(_cmp, v8_fatal, c"array->get(0) == MakeWeak(*index0)");
            check_eq!(
                TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(&array, 1).to_smi().value(),
                1,
                c"array->get(1).ToSmi().value() == 1"
            );
            let _cmp = cmp_eq_impl_maybe_object(
                TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(&array, 2),
                make_weak(index2.deref()),
            );
            rt::check!(_cmp, v8_fatal, c"array->get(2) == MakeWeak(*index2)");
            check_eq!(
                TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(&array, 3).to_smi().value(),
                3,
                c"array->get(3).ToSmi().value() == 3"
            );
            let _cmp = cmp_eq_impl_maybe_object(
                TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(&array, 4),
                make_weak(index4.deref()),
            );
            rt::check!(_cmp, v8_fatal, c"array->get(4) == MakeWeak(*index4)");
            check_eq!(
                TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(&array, 5).to_smi().value(),
                5,
                c"array->get(5).ToSmi().value() == 5"
            );
            let _cmp = cmp_eq_impl_maybe_object(
                TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(&array, 6),
                make_weak(index6.deref()),
            );
            rt::check!(_cmp, v8_fatal, c"array->get(6) == MakeWeak(*index6)");
            array = inner_scope.close_and_escape(array);
        }
        // The references are only cleared by the mark-compact (scavenger treats weak
        // references as strong). Thus we need to GC until the array reaches old
        // space.

        // TODO(marja): update this when/if we do handle weak references in the new
        // space.
        TestWithHeapInternals::invoke_minor_gc(self);
        let mut heap_object = TaggedHeapObject::new();
        check_eq!(*Ptr::to(&mut array.length()).value_move(), 8, c"array->length().value() == 8u");
        check!(
            TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(&array, 0)
                .get_heap_object_if_weak_weak(heap_object.p()),
            c"array->get(0).GetHeapObjectIfWeak(&heap_object)"
        );
        check_eq!(
            cast::<Smi, Object, _, TaggedSmi>(
                cast::<FixedArray, HeapObject, _, Tagged<FixedArray>>(heap_object).get(0)
            )
            .value(),
            2016,
            c"Cast<Smi>(Cast<FixedArray>(heap_object)->get(0)).value() == 2016"
        );
        check_eq!(
            TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(&array, 1).to_smi().value(),
            1,
            c"array->get(1).ToSmi().value() == 1"
        );
        check!(
            TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(&array, 2)
                .get_heap_object_if_weak_weak(heap_object.p()),
            c"array->get(2).GetHeapObjectIfWeak(&heap_object)"
        );
        check_eq!(
            cast::<Smi, Object, _, TaggedSmi>(
                cast::<FixedArray, HeapObject, _, Tagged<FixedArray>>(heap_object).get(0)
            )
            .value(),
            2017,
            c"Cast<Smi>(Cast<FixedArray>(heap_object)->get(0)).value() == 2017"
        );
        check_eq!(
            TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(&array, 3).to_smi().value(),
            3,
            c"array->get(3).ToSmi().value() == 3"
        );
        check!(
            TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(&array, 4)
                .get_heap_object_if_weak_weak(heap_object.p()),
            c"array->get(4).GetHeapObjectIfWeak(&heap_object)"
        );
        check_eq!(
            cast::<Smi, Object, _, TaggedSmi>(
                cast::<FixedArray, HeapObject, _, Tagged<FixedArray>>(heap_object).get(0)
            )
            .value(),
            2018,
            c"Cast<Smi>(Cast<FixedArray>(heap_object)->get(0)).value() == 2018"
        );
        check_eq!(
            TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(&array, 5).to_smi().value(),
            5,
            c"array->get(5).ToSmi().value() == 5"
        );
        check!(
            TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(&array, 6)
                .get_heap_object_if_weak_weak(heap_object.p()),
            c"array->get(6).GetHeapObjectIfWeak(&heap_object)"
        );
        check_eq!(
            cast::<Smi, Object, _, TaggedSmi>(
                cast::<FixedArray, HeapObject, _, Tagged<FixedArray>>(heap_object).get(0)
            )
            .value(),
            2019,
            c"Cast<Smi>(Cast<FixedArray>(heap_object)->get(0)).value() == 2019"
        );
        check_eq!(
            TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(&array, 7).to_smi().value(),
            7,
            c"array->get(7).ToSmi().value() == 7"
        );
        TestWithHeapInternals::invoke_major_gc(self);
        check!(
            TestWithHeapInternals::heap(self).in_old_space(TaggedObject::from_tagged_impl(array.deref().base.base)),
            c"heap()->InOldSpace(*array)"
        );
        check_eq!(*Ptr::to(&mut array.length()).value_move(), 8, c"array->length().value() == 8u");
        check!(
            TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(&array, 0).is_cleared_weak(),
            c"array->get(0).IsCleared()"
        );
        check_eq!(
            TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(&array, 1).to_smi().value(),
            1,
            c"array->get(1).ToSmi().value() == 1"
        );
        check!(
            TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(&array, 2)
                .get_heap_object_if_weak_weak(heap_object.p()),
            c"array->get(2).GetHeapObjectIfWeak(&heap_object)"
        );
        check_eq!(
            cast::<Smi, Object, _, TaggedSmi>(
                cast::<FixedArray, HeapObject, _, Tagged<FixedArray>>(heap_object).get(0)
            )
            .value(),
            2017,
            c"Cast<Smi>(Cast<FixedArray>(heap_object)->get(0)).value() == 2017"
        );
        check_eq!(
            TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(&array, 3).to_smi().value(),
            3,
            c"array->get(3).ToSmi().value() == 3"
        );
        check!(
            TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(&array, 4).is_cleared_weak(),
            c"array->get(4).IsCleared()"
        );
        check_eq!(
            TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(&array, 5).to_smi().value(),
            5,
            c"array->get(5).ToSmi().value() == 5"
        );
        check!(
            TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(&array, 6).is_cleared_weak(),
            c"array->get(6).IsCleared()"
        );
        check_eq!(
            TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(&array, 7).to_smi().value(),
            7,
            c"array->get(7).ToSmi().value() == 7"
        );
    }
}

pub static WEAK_REFERENCES_TEST_WEAK_ARRAY_LIST_BASIC_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_weak_references_test_weak_array_list_basic_test_test_info() {
    *WEAK_REFERENCES_TEST_WEAK_ARRAY_LIST_BASIC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WeakReferencesTest".p(), rt::zeroed!(allocator<i8>))).0), c"WeakArrayListBasic".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/weak-references-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 347)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".p(), 347), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".p(), 347), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWeakReferencesTestWeakArrayListBasicTest>(TestFactoryImpl::<WeakReferencesTestWeakArrayListBasicTest>::new_weak_references_test_weak_array_list_basic_test())).0).release().cast())
    };
}

impl WeakReferencesTestWeakArrayListBasicTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WEAK_REFERENCES_TEST_WEAK_ARRAY_LIST_BASIC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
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
    type_info: ptr::null(),
    slots: WeakReferencesTestWeakArrayListBasicTestVtable {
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
pub struct WeakReferencesTestWeakArrayListRemoveTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(WeakReferencesTestWeakArrayListRemoveTest, base: TestWithHeapInternalsAndContext);

impl WeakReferencesTestWeakArrayListRemoveTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        let mut array =
            Handle_2::with_object(
                Tagged::from_tagged_read_only(
                    ReadOnlyRoots::from_heap(TestWithHeapInternals::heap(self)).empty_weak_array_list(),
                ),
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(self),
            );
        let elem0 = <DirectHandle<FixedArray>>::from_handle(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self).new_fixed_array(
                1,
                AllocationType::Young,
                AllocationHint::new(),
            ),
        );
        let elem1 = <DirectHandle<FixedArray>>::from_handle(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self).new_fixed_array(
                1,
                AllocationType::Young,
                AllocationHint::new(),
            ),
        );
        let elem2 = <DirectHandle<FixedArray>>::from_handle(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self).new_fixed_array(
                1,
                AllocationType::Young,
                AllocationHint::new(),
            ),
        );
        array =
            WeakArrayList::add_to_end(
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(self),
                array,
                MaybeObjectDirectHandle::weak(DirectHandle::from_direct_handle_fixed_array(elem0)),
            );
        array =
            WeakArrayList::add_to_end(
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(self),
                array,
                MaybeObjectDirectHandle::weak(DirectHandle::from_direct_handle_fixed_array(elem1)),
            );
        array =
            WeakArrayList::add_to_end(
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(self),
                array,
                MaybeObjectDirectHandle::weak(DirectHandle::from_direct_handle_fixed_array(elem2)),
            );
        check_eq!(*Ptr::to(&mut array.length()).value_move(), 3, c"array->length().value() == 3u");
        let _cmp = cmp_eq_impl_maybe_object(
            TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(&array, 0),
            make_weak(elem0.deref()),
        );
        rt::check!(_cmp, v8_fatal, c"array->get(0) == MakeWeak(*elem0)");
        let _cmp = cmp_eq_impl_maybe_object(
            TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(&array, 1),
            make_weak(elem1.deref()),
        );
        rt::check!(_cmp, v8_fatal, c"array->get(1) == MakeWeak(*elem1)");
        let _cmp = cmp_eq_impl_maybe_object(
            TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(&array, 2),
            make_weak(elem2.deref()),
        );
        rt::check!(_cmp, v8_fatal, c"array->get(2) == MakeWeak(*elem2)");
        check!(
            array.remove_one(MaybeObjectDirectHandle::weak(DirectHandle::from_direct_handle_fixed_array(elem1))),
            c"array->RemoveOne(MaybeObjectDirectHandle::Weak(elem1))"
        );
        check_eq!(*Ptr::to(&mut array.length()).value_move(), 2, c"array->length().value() == 2u");
        let _cmp = cmp_eq_impl_maybe_object(
            TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(&array, 0),
            make_weak(elem0.deref()),
        );
        rt::check!(_cmp, v8_fatal, c"array->get(0) == MakeWeak(*elem0)");
        let _cmp = cmp_eq_impl_maybe_object(
            TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(&array, 1),
            make_weak(elem2.deref()),
        );
        rt::check!(_cmp, v8_fatal, c"array->get(1) == MakeWeak(*elem2)");
        check!(
            !array.remove_one(MaybeObjectDirectHandle::weak(DirectHandle::from_direct_handle_fixed_array(elem1))),
            c"!array->RemoveOne(MaybeObjectDirectHandle::Weak(elem1))"
        );
        check_eq!(*Ptr::to(&mut array.length()).value_move(), 2, c"array->length().value() == 2u");
        let _cmp = cmp_eq_impl_maybe_object(
            TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(&array, 0),
            make_weak(elem0.deref()),
        );
        rt::check!(_cmp, v8_fatal, c"array->get(0) == MakeWeak(*elem0)");
        let _cmp = cmp_eq_impl_maybe_object(
            TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(&array, 1),
            make_weak(elem2.deref()),
        );
        rt::check!(_cmp, v8_fatal, c"array->get(1) == MakeWeak(*elem2)");
        check!(
            array.remove_one(MaybeObjectDirectHandle::weak(DirectHandle::from_direct_handle_fixed_array(elem0))),
            c"array->RemoveOne(MaybeObjectDirectHandle::Weak(elem0))"
        );
        check_eq!(*Ptr::to(&mut array.length()).value_move(), 1, c"array->length().value() == 1u");
        let _cmp = cmp_eq_impl_maybe_object(
            TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(&array, 0),
            make_weak(elem2.deref()),
        );
        rt::check!(_cmp, v8_fatal, c"array->get(0) == MakeWeak(*elem2)");
        check!(
            array.remove_one(MaybeObjectDirectHandle::weak(DirectHandle::from_direct_handle_fixed_array(elem2))),
            c"array->RemoveOne(MaybeObjectDirectHandle::Weak(elem2))"
        );
        check_eq!(*Ptr::to(&mut array.length()).value_move(), 0, c"array->length().value() == 0u");
    }
}

pub static WEAK_REFERENCES_TEST_WEAK_ARRAY_LIST_REMOVE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_weak_references_test_weak_array_list_remove_test_test_info() {
    *WEAK_REFERENCES_TEST_WEAK_ARRAY_LIST_REMOVE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WeakReferencesTest".p(), rt::zeroed!(allocator<i8>))).0), c"WeakArrayListRemove".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/weak-references-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 457)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".p(), 457), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".p(), 457), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWeakReferencesTestWeakArrayListRemoveTest>(TestFactoryImpl::<WeakReferencesTestWeakArrayListRemoveTest>::new_weak_references_test_weak_array_list_remove_test())).0).release().cast())
    };
}

impl WeakReferencesTestWeakArrayListRemoveTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WEAK_REFERENCES_TEST_WEAK_ARRAY_LIST_REMOVE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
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
    type_info: ptr::null(),
    slots: WeakReferencesTestWeakArrayListRemoveTestVtable {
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
pub struct WeakReferencesTestProtectedWeakFixedArrayTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(WeakReferencesTestProtectedWeakFixedArrayTest, base: TestWithHeapInternalsAndContext);

impl WeakReferencesTestProtectedWeakFixedArrayTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        let array = WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self)
            .new_protected_weak_fixed_array::<Isolate>(5);
        let elem1 = WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self)
            .new_trusted_fixed_array(1, AllocationType::Trusted);
        let elem3 = WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self)
            .new_trusted_fixed_array(1, AllocationType::Trusted);
        array.set_value(1, TaggedUnionTrustedObject::from_tagged_weak(make_weak(elem1.deref())), DEFAULT_MODE);
        array.set_value(3, TaggedUnionTrustedObject::from_tagged_weak(make_weak(elem3.deref())), DEFAULT_MODE);
        {
            let _inner_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self)));
            let elem0 = <DirectHandle<TrustedFixedArray>>::from_handle(
                WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self)
                    .new_trusted_fixed_array(1, AllocationType::Trusted),
            );
            let elem2 = <DirectHandle<TrustedFixedArray>>::from_handle(
                WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self)
                    .new_trusted_fixed_array(1, AllocationType::Trusted),
            );
            let elem4 = <DirectHandle<TrustedFixedArray>>::from_handle(
                WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self)
                    .new_trusted_fixed_array(1, AllocationType::Trusted),
            );
            array.set_value(0, TaggedUnionTrustedObject::from_tagged_weak(make_weak(elem0.deref())), DEFAULT_MODE);
            array.set_value(2, TaggedUnionTrustedObject::from_tagged_weak(make_weak(elem2.deref())), DEFAULT_MODE);
            array.set_value(4, TaggedUnionTrustedObject::from_tagged_weak(make_weak(elem4.deref())), DEFAULT_MODE);
            TestWithHeapInternals::invoke_major_gc(self);
            let _cmp = cmp_eq_impl_heap_object(array.get(0).base.get_heap_object_assume_weak_weak(), elem0.deref());
            rt::check!(_cmp, v8_fatal, c"array->get(0).GetHeapObjectAssumeWeak() == *elem0");
            let _cmp = cmp_eq_impl_heap_object(array.get(1).base.get_heap_object_assume_weak_weak(), elem1.deref());
            rt::check!(_cmp, v8_fatal, c"array->get(1).GetHeapObjectAssumeWeak() == *elem1");
            let _cmp = cmp_eq_impl_heap_object(array.get(2).base.get_heap_object_assume_weak_weak(), elem2.deref());
            rt::check!(_cmp, v8_fatal, c"array->get(2).GetHeapObjectAssumeWeak() == *elem2");
            let _cmp = cmp_eq_impl_heap_object(array.get(3).base.get_heap_object_assume_weak_weak(), elem3.deref());
            rt::check!(_cmp, v8_fatal, c"array->get(3).GetHeapObjectAssumeWeak() == *elem3");
            let _cmp = cmp_eq_impl_heap_object(array.get(4).base.get_heap_object_assume_weak_weak(), elem4.deref());
            rt::check!(_cmp, v8_fatal, c"array->get(4).GetHeapObjectAssumeWeak() == *elem4");
        }
        rt::object!(
            no_stack_scanning =
                DisableConservativeStackScanningScopeForTesting::construct(TestWithHeapInternals::heap(self))
        );
        TestWithHeapInternals::invoke_major_gc(self);
        check!(array.get(0).base.is_cleared_weak(), c"array->get(0).IsCleared()");
        let _cmp = cmp_eq_impl_heap_object(array.get(1).base.get_heap_object_assume_weak_weak(), elem1.deref());
        rt::check!(_cmp, v8_fatal, c"array->get(1).GetHeapObjectAssumeWeak() == *elem1");
        check!(array.get(2).base.is_cleared_weak(), c"array->get(2).IsCleared()");
        let _cmp = cmp_eq_impl_heap_object(array.get(3).base.get_heap_object_assume_weak_weak(), elem3.deref());
        rt::check!(_cmp, v8_fatal, c"array->get(3).GetHeapObjectAssumeWeak() == *elem3");
        check!(array.get(4).base.is_cleared_weak(), c"array->get(4).IsCleared()");
    }
}

pub static WEAK_REFERENCES_TEST_PROTECTED_WEAK_FIXED_ARRAY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_weak_references_test_protected_weak_fixed_array_test_test_info() {
    *WEAK_REFERENCES_TEST_PROTECTED_WEAK_FIXED_ARRAY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WeakReferencesTest".p(), rt::zeroed!(allocator<i8>))).0), c"ProtectedWeakFixedArray".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/weak-references-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 501)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".p(), 501), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".p(), 501), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWeakReferencesTestProtectedWeakFixedArrayTest>(TestFactoryImpl::<WeakReferencesTestProtectedWeakFixedArrayTest>::new_weak_references_test_protected_weak_fixed_array_test())).0).release().cast())
    };
}

impl WeakReferencesTestProtectedWeakFixedArrayTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WEAK_REFERENCES_TEST_PROTECTED_WEAK_FIXED_ARRAY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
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
    type_info: ptr::null(),
    slots: WeakReferencesTestProtectedWeakFixedArrayTestVtable {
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
pub struct WeakReferencesTestRegress7768Test {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(WeakReferencesTestRegress7768Test, base: TestWithHeapInternalsAndContext);

impl WeakReferencesTestRegress7768Test {
    pub unsafe fn test_body(&self) {
        if !V8_FLAGS.incremental_marking.to_value() {
            return;
        }
        rt::object!(allow_natives_syntax = FlagScope::<bool>::construct(V8_FLAGS.p().allow_natives_syntax.p(), true));
        rt::object!(no_turbo_inlining = FlagScope::<bool>::construct(V8_FLAGS.p().turbo_inlining.p(), false));
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        // Create an optimized code which will contain a weak reference to another
        // function ("f"). The weak reference is the only reference to the function.
        WithInternalIsolateMixinWithCppHeap::run_js_object(self, c"function myfunc(f) { f(); } %PrepareFunctionForOptimization(myfunc); (function wrapper() {    function f() {}; myfunc(f); myfunc(f);    %OptimizeFunctionOnNextCall(myfunc); myfunc(f);    %ClearFunctionFeedback(wrapper);})(); %ClearFunctionFeedback(myfunc);".p());
        // Do marking steps; this will store the objects pointed by myfunc for later
        // processing.
        TestWithHeapInternals::simulate_incremental_marking(self, true);
        // Deoptimize the code; now the pointers inside it will be replaced with
        // undefined, and the weak_objects_in_code is the only place pointing to the
        // function f.
        WithInternalIsolateMixinWithCppHeap::run_js_object(self, c"%DeoptimizeFunction(myfunc);".p());
        // The object pointed to by the weak reference won't be scavenged.
        TestWithHeapInternals::invoke_minor_gc(self);
        // Make sure the memory where it's stored is invalidated, so that we'll crash
        // if we try to access it.
        if !V8_FLAGS.minor_ms.to_value() {
            TestWithHeapInternals::heap(self).reduce_new_space_size_for_testing();
        }
        TestWithHeapInternals::heap(self).memory_allocator_mut().release_pooled_chunks_immediately();
        // This used to crash when processing the dead weak reference.
        TestWithHeapInternals::invoke_major_gc(self);
    }
}

pub static WEAK_REFERENCES_TEST_REGRESS7768_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_weak_references_test_regress7768_test_test_info() {
    *WEAK_REFERENCES_TEST_REGRESS7768_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"WeakReferencesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Regress7768".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/weak-references-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    537,
                ))
                .0,
            ),
            get_type_id_test_with_heap_internals_and_context(),
            SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/weak-references-unittest.cc".p(),
                537,
            ),
            SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/weak-references-unittest.cc".p(),
                537,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrWeakReferencesTestRegress7768Test>(
                    TestFactoryImpl::<WeakReferencesTestRegress7768Test>::new_weak_references_test_regress7768_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl WeakReferencesTestRegress7768Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WEAK_REFERENCES_TEST_REGRESS7768_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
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
    type_info: ptr::null(),
    slots: WeakReferencesTestRegress7768TestVtable {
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
pub struct WeakReferencesTestPrototypeUsersBasicTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(WeakReferencesTestPrototypeUsersBasicTest, base: TestWithHeapInternalsAndContext);

impl WeakReferencesTestPrototypeUsersBasicTest {
    pub unsafe fn test_body(&self) {
        let mut array =
            Handle_2::with_object(
                Tagged::from_tagged_read_only(
                    ReadOnlyRoots::from_heap(TestWithHeapInternals::heap(self)).empty_weak_array_list(),
                ),
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(self),
            );
        // Add some objects into the array.
        let mut index: i32 = -1;
        let map = <DirectHandle<Map>>::from_handle(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self)
                .new_contextful_map_for_current_context(
                    instance_types::JS_OBJECT_TYPE,
                    JSObject::HEADER_SIZE,
                    ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                    0,
                    AllocationType::Map,
                ),
        );
        array =
            PrototypeUsers::add(
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(self),
                array,
                map,
                index.p(),
            );
        check_eq_3!(
            *Ptr::to(&mut array.length()).value_move(),
            index.wrapping_add(1),
            c"array->length().value() == index + 1"
        );
        check_eq!(index, 1, c"index == 1");
        let empty_index = index;
        PrototypeUsers::mark_slot_empty(array.deref(), empty_index);
        // Even though we have an empty slot, we still add to the end.
        let mut last_index = index;
        let mut old_capacity = *Ptr::to(&mut array.capacity()).value_move();
        while !array.is_full() {
            let map = <DirectHandle<Map>>::from_handle(
                WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self)
                    .new_contextful_map_for_current_context(
                        instance_types::JS_OBJECT_TYPE,
                        JSObject::HEADER_SIZE,
                        ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                        0,
                        AllocationType::Map,
                    ),
            );
            array = PrototypeUsers::add(
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(self),
                array,
                map,
                index.p(),
            );
            check_eq!(index, last_index.wrapping_add(1), c"index == last_index + 1");
            check_eq_3!(
                *Ptr::to(&mut array.length()).value_move(),
                index.wrapping_add(1),
                c"array->length().value() == index + 1"
            );
            last_index = index;
        }
        // The next addition will fill the empty slot.
        let map = <DirectHandle<Map>>::from_handle(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self)
                .new_contextful_map_for_current_context(
                    instance_types::JS_OBJECT_TYPE,
                    JSObject::HEADER_SIZE,
                    ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                    0,
                    AllocationType::Map,
                ),
        );
        array =
            PrototypeUsers::add(
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(self),
                array,
                map,
                index.p(),
            );
        check_eq!(index, empty_index, c"index == empty_index");
        // The next addition will make the array grow again.
        let map = <DirectHandle<Map>>::from_handle(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self)
                .new_contextful_map_for_current_context(
                    instance_types::JS_OBJECT_TYPE,
                    JSObject::HEADER_SIZE,
                    ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                    0,
                    AllocationType::Map,
                ),
        );
        array =
            PrototypeUsers::add(
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(self),
                array,
                map,
                index.p(),
            );
        check_eq_3!(
            *Ptr::to(&mut array.length()).value_move(),
            index.wrapping_add(1),
            c"array->length().value() == index + 1"
        );
        last_index = index;
        check_gt!(
            *Ptr::to(&mut array.capacity()).value_move(),
            old_capacity,
            c"array->capacity().value() > old_capacity"
        );
        // Make multiple slots empty.
        let empty_index1: i32 = 1;
        let empty_index2: i32 = 2;
        PrototypeUsers::mark_slot_empty(array.deref(), empty_index1);
        PrototypeUsers::mark_slot_empty(array.deref(), empty_index2);
        // Fill the array (still adding to the end)
        old_capacity = *Ptr::to(&mut array.capacity()).value_move();
        while !array.is_full() {
            let map = <DirectHandle<Map>>::from_handle(
                WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self)
                    .new_contextful_map_for_current_context(
                        instance_types::JS_OBJECT_TYPE,
                        JSObject::HEADER_SIZE,
                        ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                        0,
                        AllocationType::Map,
                    ),
            );
            array = PrototypeUsers::add(
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(self),
                array,
                map,
                index.p(),
            );
            check_eq!(index, last_index.wrapping_add(1), c"index == last_index + 1");
            check_eq_3!(
                *Ptr::to(&mut array.length()).value_move(),
                index.wrapping_add(1),
                c"array->length().value() == index + 1"
            );
            last_index = index;
        }
        // Make sure we use the empty slots in (reverse) order.
        let map = <DirectHandle<Map>>::from_handle(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self)
                .new_contextful_map_for_current_context(
                    instance_types::JS_OBJECT_TYPE,
                    JSObject::HEADER_SIZE,
                    ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                    0,
                    AllocationType::Map,
                ),
        );
        array =
            PrototypeUsers::add(
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(self),
                array,
                map,
                index.p(),
            );
        check_eq!(index, empty_index2, c"index == empty_index2");
        let map = <DirectHandle<Map>>::from_handle(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self)
                .new_contextful_map_for_current_context(
                    instance_types::JS_OBJECT_TYPE,
                    JSObject::HEADER_SIZE,
                    ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                    0,
                    AllocationType::Map,
                ),
        );
        array =
            PrototypeUsers::add(
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(self),
                array,
                map,
                index.p(),
            );
        check_eq!(index, empty_index1, c"index == empty_index1");
    }
}

pub static WEAK_REFERENCES_TEST_PROTOTYPE_USERS_BASIC_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_weak_references_test_prototype_users_basic_test_test_info() {
    *WEAK_REFERENCES_TEST_PROTOTYPE_USERS_BASIC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WeakReferencesTest".p(), rt::zeroed!(allocator<i8>))).0), c"PrototypeUsersBasic".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/weak-references-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 578)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".p(), 578), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".p(), 578), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWeakReferencesTestPrototypeUsersBasicTest>(TestFactoryImpl::<WeakReferencesTestPrototypeUsersBasicTest>::new_weak_references_test_prototype_users_basic_test())).0).release().cast())
    };
}

impl WeakReferencesTestPrototypeUsersBasicTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WEAK_REFERENCES_TEST_PROTOTYPE_USERS_BASIC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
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
    type_info: ptr::null(),
    slots: WeakReferencesTestPrototypeUsersBasicTestVtable {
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

pub static SAVED_HEAP_OBJECT: rt::Global<TaggedHeapObject> = rt::Global::zeroed();

pub unsafe fn test_compact_callback_plain(p0: usize, p1: i32, p2: i32) {
    test_compact_callback(rt::same_bytes(p0), p1, p2)
}

pub unsafe fn test_compact_callback(value: TaggedHeapObject, old_index: i32, new_index: i32) {
    *SAVED_HEAP_OBJECT.p().m() = value;
    check_eq!(old_index, 2, c"old_index == 2");
    check_eq!(new_index, 1, c"new_index == 1");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTestPrototypeUsersCompactedTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(WeakReferencesTestPrototypeUsersCompactedTest, base: TestWithHeapInternalsAndContext);

impl WeakReferencesTestPrototypeUsersCompactedTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        rt::object!(
            no_stack_scanning =
                DisableConservativeStackScanningScopeForTesting::construct(TestWithHeapInternals::heap(self))
        );
        let mut array =
            Handle_2::with_object(
                Tagged::from_tagged_read_only(
                    ReadOnlyRoots::from_heap(TestWithHeapInternals::heap(self)).empty_weak_array_list(),
                ),
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(self),
            );
        // Add some objects into the array.
        let mut index: i32 = -1;
        let map_cleared_by_user = <DirectHandle<Map>>::from_handle(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self)
                .new_contextful_map_for_current_context(
                    instance_types::JS_OBJECT_TYPE,
                    JSObject::HEADER_SIZE,
                    ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                    0,
                    AllocationType::Map,
                ),
        );
        array =
            PrototypeUsers::add(
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(self),
                array,
                map_cleared_by_user,
                index.p(),
            );
        check_eq!(index, 1, c"index == 1");
        let live_map = <DirectHandle<Map>>::from_handle(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self)
                .new_contextful_map_for_current_context(
                    instance_types::JS_OBJECT_TYPE,
                    JSObject::HEADER_SIZE,
                    ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                    0,
                    AllocationType::Map,
                ),
        );
        array =
            PrototypeUsers::add(
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(self),
                array,
                live_map,
                index.p(),
            );
        check_eq!(index, 2, c"index == 2");
        {
            rt::scoped!(
                HandleScope,
                inner_scope = HandleScope::new(WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(self))
            );
            let soon_dead_map = <DirectHandle<Map>>::from_handle(
                WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self)
                    .new_contextful_map_for_current_context(
                        instance_types::JS_OBJECT_TYPE,
                        JSObject::HEADER_SIZE,
                        ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                        0,
                        AllocationType::Map,
                    ),
            );
            array = PrototypeUsers::add(
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(self),
                array,
                soon_dead_map,
                index.p(),
            );
            check_eq!(index, 3, c"index == 3");
            array = inner_scope.close_and_escape(array);
        }
        PrototypeUsers::mark_slot_empty(array.deref(), 1);
        TestWithHeapInternals::invoke_major_gc(self);
        check!(
            TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(&array, 3).is_cleared_weak(),
            c"array->get(3).IsCleared()"
        );
        check_eq_3!(
            *Ptr::to(&mut array.length()).value_move(),
            3 + PrototypeUsers::FIRST_INDEX,
            c"array->length().value() == 3 + PrototypeUsers::kFirstIndex"
        );
        let new_array = PrototypeUsers::compact(
            DirectHandle::from_handle(array),
            TestWithHeapInternals::heap(self),
            Some(test_compact_callback_plain),
            AllocationType::Young,
        );
        check_eq_3!(
            *Ptr::to(&mut new_array.length()).value_move(),
            1 + PrototypeUsers::FIRST_INDEX,
            c"new_array->length().value() == 1 + PrototypeUsers::kFirstIndex"
        );
        let _cmp = cmp_eq_impl_heap_object(*SAVED_HEAP_OBJECT.p(), live_map.deref());
        rt::check!(_cmp, v8_fatal, c"saved_heap_object == *live_map");
    }
}

pub static WEAK_REFERENCES_TEST_PROTOTYPE_USERS_COMPACTED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_weak_references_test_prototype_users_compacted_test_test_info() {
    *WEAK_REFERENCES_TEST_PROTOTYPE_USERS_COMPACTED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WeakReferencesTest".p(), rt::zeroed!(allocator<i8>))).0), c"PrototypeUsersCompacted".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/weak-references-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 671)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".p(), 671), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".p(), 671), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWeakReferencesTestPrototypeUsersCompactedTest>(TestFactoryImpl::<WeakReferencesTestPrototypeUsersCompactedTest>::new_weak_references_test_prototype_users_compacted_test())).0).release().cast())
    };
}

impl WeakReferencesTestPrototypeUsersCompactedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WEAK_REFERENCES_TEST_PROTOTYPE_USERS_COMPACTED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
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
    type_info: ptr::null(),
    slots: WeakReferencesTestPrototypeUsersCompactedTestVtable {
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
