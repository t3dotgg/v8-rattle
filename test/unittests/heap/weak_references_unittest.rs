// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/weak-references-unittest.cc

use crate::instance_types;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_value::Value;
use crate::lib::memory::{
    UniquePtrAssemblerBuffer, UniquePtrWeakReferencesTestEmptyWeakArrayTest,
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
    allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::lib::variant::variant_2;
use crate::opaque::HeapObjectSizeTag;
use crate::src::api::api::Utils;
use crate::src::base::logging;
use crate::src::base::logging::{
    check, check_eq, check_eq_2, cmp_eq_impl_13, cmp_eq_impl_heap_object, cmp_eq_impl_tagged_heap_object, v8_fatal,
};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::assembler::{AssemblerOptions, BuiltinCallJumpMode};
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
use crate::src::objects::code::{Code, CodeWrapper};
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::data_handler::DataHandler;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::fixed_array::{
    DEFAULT_MODE, FixedArray, TaggedArrayBase, TaggedArrayBaseProtectedWeakFixedArray, TaggedArrayBaseWeakArrayList,
    TrustedFixedArray, WeakArrayList, WeakFixedArray,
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
    Tagged, TaggedHeapObject, TaggedMaybeObject, TaggedObject, TaggedSmi, TaggedSmiUnionCell,
    TaggedSmiUnionTrustedObjectTrustedObject, make_weak,
};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::UnionHeapObject;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_undefined;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_heap_internals_and_context;
use crate::test_::unittests::heap::heap_utils::{
    ManualEvacuationCandidatesSelectionScope, ManualGCScope,
    WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
    is_new_object_in_correct_generation,
};
use crate::test_::unittests::test_utils::{
    WithContextMixinVtable, WithInternalIsolateMixin, WithIsolateMixinTestWithPlatformWithCppHeap,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

pub unsafe fn create_load_handler_for_test(factory: *mut Factory, allocation: AllocationType) -> Handle<LoadHandler> {
    let result = Factory::new_load_handler(factory, 1, allocation);
    DataHandler::set_smi_handler(result.arrow().arrow() as *mut DataHandler, Smi::zero());
    DataHandler::set_validity_cell(
        result.arrow().arrow() as *mut DataHandler,
        TaggedSmiUnionCell::from_tagged_smi(Smi::zero()),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    DataHandler::set_data1(
        result.arrow().arrow() as *mut DataHandler,
        TaggedMaybeObject::from_tagged_smi(Smi::zero()),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    result
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTestWeakReferencesBasicTest {
    pub base: WithContextMixinVtable<
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
    >,
}

impl WeakReferencesTestWeakReferencesBasicTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithCppHeap,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>
            ))
        );
        rt::object!(no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin)));
        let lh = create_load_handler_for_test(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::factory_test_with_platform(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), AllocationType::Young);
        if !FlagValues::SINGLE_GENERATION.to_bool() {
            check!(HeapLayout::in_young_generation_heap_object(lh.deref().base), c"HeapLayout::InYoungGeneration(*lh)");
        }
        let code_object = DataHandler::data1(lh.arrow().arrow() as *const DataHandler);
        check!(is_smi(code_object.base), c"IsSmi(code_object)");
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_major_gc(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        check!(!HeapLayout::in_young_generation_heap_object(lh.deref().base), c"!HeapLayout::InYoungGeneration(*lh)");
        let _cmp = cmp_eq_impl_maybe_object(code_object, DataHandler::data1(lh.arrow().arrow() as *const DataHandler));
        rt::check!(_cmp, v8_fatal, c"code_object == lh->data1()");
        {
            let _inner_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithCppHeap,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
            )));
            // Create a new Code.
            rt::object!(
                assm = Assembler::construct_zone(
                    &<variant_2<*mut Zone, *mut AccountingAllocator>>::new(Isolate::allocator(
                        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                            this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>
                        )
                    )),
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
                    UniquePtrAssemblerBuffer::new()
                )
            );
            Assembler::nop(assm); // supported on all architectures
            let mut desc = CodeDesc::new();
            Assembler::get_code_isolate(
                assm,
                WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                ),
                &raw mut desc,
            );
            let code: Handle<Code> = {
                rt::local!(
                    t = CodeBuilder::construct(
                        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                            this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>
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
            DataHandler::set_data1(
                lh.arrow().arrow() as *mut DataHandler,
                TaggedMaybeObject::from_tagged_weak::<CodeWrapper>(make_weak::<CodeWrapper>(Code::wrapper(
                    code.arrow().arrow(),
                ))),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            let mut code_wrapper_heap_object = TaggedHeapObject::new();
            check!(
                DataHandler::data1(lh.arrow().arrow() as *const DataHandler)
                    .base
                    .get_heap_object_if_weak(&raw mut code_wrapper_heap_object),
                c"lh->data1().GetHeapObjectIfWeak(&code_wrapper_heap_object)"
            );
            let _cmp = cmp_eq_impl_tagged_heap_object::<CodeWrapper>(
                Code::wrapper(code.arrow().arrow()),
                code_wrapper_heap_object,
            );
            rt::check!(_cmp, v8_fatal, c"code->wrapper() == code_wrapper_heap_object");
            WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_major_gc(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
            check!(
                DataHandler::data1(lh.arrow().arrow() as *const DataHandler)
                    .base
                    .get_heap_object_if_weak(&raw mut code_wrapper_heap_object),
                c"lh->data1().GetHeapObjectIfWeak(&code_wrapper_heap_object)"
            );
            let _cmp = cmp_eq_impl_tagged_heap_object::<CodeWrapper>(
                Code::wrapper(code.arrow().arrow()),
                code_wrapper_heap_object,
            );
            rt::check!(_cmp, v8_fatal, c"code->wrapper() == code_wrapper_heap_object");
        }
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_major_gc(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        check!(
            DataHandler::data1(lh.arrow().arrow() as *const DataHandler).base.is_cleared(),
            c"lh->data1().IsCleared()"
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWeakReferencesTestWeakReferencesBasicTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WeakReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"WeakReferencesBasic".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 38);
            t_2.live()
        }, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_set_up_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 38), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_tear_down_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 38), UniquePtrWeakReferencesTestWeakReferencesBasicTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<WeakReferencesTestWeakReferencesBasicTest>>(TestFactoryImplVtable::<WeakReferencesTestWeakReferencesBasicTest>::new_weak_references_test_weak_references_basic_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl WeakReferencesTestWeakReferencesBasicTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::construct(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
        *(this as *mut *const rt::Table) =
            &raw const WEAK_REFERENCES_TEST_WEAK_REFERENCES_BASIC_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::destroy(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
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
    pub base: WithContextMixinVtable<
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
    >,
}

impl WeakReferencesTestWeakReferencesOldToOldTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Like WeakReferencesBasic, but the updated weak slot is in the old space,
        // and referring to an old space object.
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithCppHeap,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>
            ))
        );
        let _manual_evacuation_candidate_selection_scope =
            rt::scoped(ManualEvacuationCandidatesSelectionScope::new(manual_gc_scope));
        let lh = DirectHandle::<LoadHandler>::from_handle(create_load_handler_for_test(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::factory_test_with_platform(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), AllocationType::Old));
        check!(Heap::in_old_space(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin), TaggedObject::from_tagged_impl(lh.deref().base.base)), c"heap()->InOldSpace(*lh)");
        // Create a new FixedArray which the LoadHandler will point to.
        let fixed_array = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::factory_test_with_platform(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>) as *mut FactoryBase<Factory>, 1, AllocationType::Old, AllocationHint::new()));
        check!(Heap::in_old_space(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin), TaggedObject::from_tagged_impl(fixed_array.deref().base.base)), c"heap()->InOldSpace(*fixed_array)");
        DataHandler::set_data1(
            lh.arrow().arrow().arrow() as *mut DataHandler,
            TaggedMaybeObject::from_tagged_weak::<FixedArray>(make_weak::<FixedArray>(fixed_array.deref())),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        let page_before_gc = NormalPage::from_heap_object(fixed_array.deref().base);
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::force_evacuation_candidate(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin, page_before_gc);
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_major_gc(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        check!(Heap::in_old_space(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin), TaggedObject::from_tagged_impl(fixed_array.deref().base.base)), c"heap()->InOldSpace(*fixed_array)");
        let mut heap_object = TaggedHeapObject::new();
        check!(
            DataHandler::data1(lh.arrow().arrow().arrow() as *const DataHandler)
                .base
                .get_heap_object_if_weak(&raw mut heap_object),
            c"lh->data1().GetHeapObjectIfWeak(&heap_object)"
        );
        let _cmp = cmp_eq_impl_heap_object::<FixedArray>(heap_object, fixed_array.deref());
        rt::check!(_cmp, v8_fatal, c"heap_object == *fixed_array");
    }
}

pub static WEAK_REFERENCES_TEST_WEAK_REFERENCES_OLD_TO_OLD_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_weak_references_test_weak_references_old_to_old_test_test_info() {
    *WEAK_REFERENCES_TEST_WEAK_REFERENCES_OLD_TO_OLD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWeakReferencesTestWeakReferencesOldToOldTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WeakReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"WeakReferencesOldToOld".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 82);
            t_2.live()
        }, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_set_up_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 82), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_tear_down_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 82), UniquePtrWeakReferencesTestWeakReferencesOldToOldTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<WeakReferencesTestWeakReferencesOldToOldTest>>(TestFactoryImplVtable::<WeakReferencesTestWeakReferencesOldToOldTest>::new_weak_references_test_weak_references_old_to_old_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl WeakReferencesTestWeakReferencesOldToOldTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::construct(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
        *(this as *mut *const rt::Table) =
            &raw const WEAK_REFERENCES_TEST_WEAK_REFERENCES_OLD_TO_OLD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::destroy(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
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
    pub base: WithContextMixinVtable<
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
    >,
}

impl WeakReferencesTestWeakReferencesOldToNewTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Like WeakReferencesBasic, but the updated weak slot is in the old space,
        // and referring to an new space object.
        if FlagValues::SINGLE_GENERATION.to_bool() {
            return;
        }
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithCppHeap,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>
            ))
        );
        let lh = DirectHandle::<LoadHandler>::from_handle(create_load_handler_for_test(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::factory_test_with_platform(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), AllocationType::Old));
        check!(Heap::in_old_space(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin), TaggedObject::from_tagged_impl(lh.deref().base.base)), c"heap()->InOldSpace(*lh)");
        // Create a new FixedArray which the LoadHandler will point to.
        let fixed_array = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::factory_test_with_platform(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>) as *mut FactoryBase<Factory>, 1, AllocationType::Young, AllocationHint::new()));
        check!(
            HeapLayout::in_young_generation_heap_object(fixed_array.deref().base),
            c"HeapLayout::InYoungGeneration(*fixed_array)"
        );
        DataHandler::set_data1(
            lh.arrow().arrow().arrow() as *mut DataHandler,
            TaggedMaybeObject::from_tagged_weak::<FixedArray>(make_weak::<FixedArray>(fixed_array.deref())),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_major_gc(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        let mut heap_object = TaggedHeapObject::new();
        check!(
            DataHandler::data1(lh.arrow().arrow().arrow() as *const DataHandler)
                .base
                .get_heap_object_if_weak(&raw mut heap_object),
            c"lh->data1().GetHeapObjectIfWeak(&heap_object)"
        );
        let _cmp = cmp_eq_impl_heap_object::<FixedArray>(heap_object, fixed_array.deref());
        rt::check!(_cmp, v8_fatal, c"heap_object == *fixed_array");
    }
}

pub static WEAK_REFERENCES_TEST_WEAK_REFERENCES_OLD_TO_NEW_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_weak_references_test_weak_references_old_to_new_test_test_info() {
    *WEAK_REFERENCES_TEST_WEAK_REFERENCES_OLD_TO_NEW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWeakReferencesTestWeakReferencesOldToNewTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WeakReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"WeakReferencesOldToNew".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 109);
            t_2.live()
        }, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_set_up_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 109), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_tear_down_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 109), UniquePtrWeakReferencesTestWeakReferencesOldToNewTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<WeakReferencesTestWeakReferencesOldToNewTest>>(TestFactoryImplVtable::<WeakReferencesTestWeakReferencesOldToNewTest>::new_weak_references_test_weak_references_old_to_new_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl WeakReferencesTestWeakReferencesOldToNewTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::construct(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
        *(this as *mut *const rt::Table) =
            &raw const WEAK_REFERENCES_TEST_WEAK_REFERENCES_OLD_TO_NEW_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::destroy(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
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
    pub base: WithContextMixinVtable<
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
    >,
}

impl WeakReferencesTestWeakReferencesOldToNewScavengedTest {
    pub unsafe fn test_body(this: *mut Self) {
        if FlagValues::SINGLE_GENERATION.to_bool() {
            return;
        }
        // Like WeakReferencesBasic, but the updated weak slot is in the old space,
        // and referring to an new space object, which is then scavenged.
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithCppHeap,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>
            ))
        );
        let lh = DirectHandle::<LoadHandler>::from_handle(create_load_handler_for_test(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::factory_test_with_platform(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), AllocationType::Old));
        check!(Heap::in_old_space(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin), TaggedObject::from_tagged_impl(lh.deref().base.base)), c"heap()->InOldSpace(*lh)");
        // Create a new FixedArray which the LoadHandler will point to.
        let fixed_array = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::factory_test_with_platform(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>) as *mut FactoryBase<Factory>, 1, AllocationType::Young, AllocationHint::new()));
        check!(
            HeapLayout::in_young_generation_heap_object(fixed_array.deref().base),
            c"HeapLayout::InYoungGeneration(*fixed_array)"
        );
        DataHandler::set_data1(
            lh.arrow().arrow().arrow() as *mut DataHandler,
            TaggedMaybeObject::from_tagged_weak::<FixedArray>(make_weak::<FixedArray>(fixed_array.deref())),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_minor_gc(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        let mut heap_object = TaggedHeapObject::new();
        check!(
            DataHandler::data1(lh.arrow().arrow().arrow() as *const DataHandler)
                .base
                .get_heap_object_if_weak(&raw mut heap_object),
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWeakReferencesTestWeakReferencesOldToNewScavengedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WeakReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"WeakReferencesOldToNewScavenged".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 131);
            t_2.live()
        }, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_set_up_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 131), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_tear_down_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 131), UniquePtrWeakReferencesTestWeakReferencesOldToNewScavengedTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<WeakReferencesTestWeakReferencesOldToNewScavengedTest>>(TestFactoryImplVtable::<WeakReferencesTestWeakReferencesOldToNewScavengedTest>::new_weak_references_test_weak_references_old_to_new_scavenged_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl WeakReferencesTestWeakReferencesOldToNewScavengedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::construct(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
        *(this as *mut *const rt::Table) =
            &raw const WEAK_REFERENCES_TEST_WEAK_REFERENCES_OLD_TO_NEW_SCAVENGED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::destroy(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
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
    pub base: WithContextMixinVtable<
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
    >,
}

impl WeakReferencesTestWeakReferencesOldToClearedTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Like WeakReferencesBasic, but the updated weak slot is in the old space,
        // and is cleared.
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithCppHeap,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>
            ))
        );
        let _manual_evacuation_candidate_selection_scope =
            rt::scoped(ManualEvacuationCandidatesSelectionScope::new(manual_gc_scope));
        let lh = DirectHandle::<LoadHandler>::from_handle(create_load_handler_for_test(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::factory_test_with_platform(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), AllocationType::Old));
        check!(Heap::in_old_space(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin), TaggedObject::from_tagged_impl(lh.deref().base.base)), c"heap()->InOldSpace(*lh)");
        DataHandler::set_data1(
            lh.arrow().arrow().arrow() as *mut DataHandler,
            TaggedMaybeObject::from_tagged_cleared_weak_value(CLEARED_WEAK_VALUE),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_major_gc(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        check!(
            DataHandler::data1(lh.arrow().arrow().arrow() as *const DataHandler).base.is_cleared(),
            c"lh->data1().IsCleared()"
        );
    }
}

pub static WEAK_REFERENCES_TEST_WEAK_REFERENCES_OLD_TO_CLEARED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_weak_references_test_weak_references_old_to_cleared_test_test_info() {
    *WEAK_REFERENCES_TEST_WEAK_REFERENCES_OLD_TO_CLEARED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWeakReferencesTestWeakReferencesOldToClearedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WeakReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"WeakReferencesOldToCleared".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 153);
            t_2.live()
        }, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_set_up_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 153), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_tear_down_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 153), UniquePtrWeakReferencesTestWeakReferencesOldToClearedTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<WeakReferencesTestWeakReferencesOldToClearedTest>>(TestFactoryImplVtable::<WeakReferencesTestWeakReferencesOldToClearedTest>::new_weak_references_test_weak_references_old_to_cleared_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl WeakReferencesTestWeakReferencesOldToClearedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::construct(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
        *(this as *mut *const rt::Table) =
            &raw const WEAK_REFERENCES_TEST_WEAK_REFERENCES_OLD_TO_CLEARED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::destroy(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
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
    pub base: WithContextMixinVtable<
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
    >,
}

impl WeakReferencesTestObjectWithWeakFieldDiesTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !(*V8_FLAGS.p()).incremental_marking.to_bool() {
            return;
        }
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithCppHeap,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>
            ))
        );
        {
            let _outer_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithCppHeap,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
            )));
            let lh =
                DirectHandle::<LoadHandler>::from_handle(
                    create_load_handler_for_test(
                        WithInternalIsolateMixin::<
                            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                        >::factory_test_with_platform(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                            >,
                        ),
                        AllocationType::Young,
                    ),
                );
            check!(is_new_object_in_correct_generation(lh.deref().base), c"IsNewObjectInCorrectGeneration(*lh)");
            {
                let _inner_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithCppHeap,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                )));
                // Create a new FixedArray which the LoadHandler will point to.
                let fixed_array =
                    DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
                        WithInternalIsolateMixin::<
                            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                        >::factory_test_with_platform(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                            >,
                        ) as *mut FactoryBase<Factory>,
                        1,
                        AllocationType::Young,
                        AllocationHint::new(),
                    ));
                check!(
                    is_new_object_in_correct_generation(fixed_array.deref().base),
                    c"IsNewObjectInCorrectGeneration(*fixed_array)"
                );
                DataHandler::set_data1(
                    lh.arrow().arrow().arrow() as *mut DataHandler,
                    TaggedMaybeObject::from_tagged_weak::<FixedArray>(make_weak::<FixedArray>(fixed_array.deref())),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                // inner_scope will go out of scope, so when marking the next time,
                // *fixed_array will stay white.
            }
            // Do marking steps; this will store *lh into the list for later processing
            // (since it points to a white object).
            WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::simulate_incremental_marking(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin, true);
        }
        // lh will die
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_minor_gc(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        // This used to crash when processing the dead weak reference.
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_major_gc(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
    }
}

pub static WEAK_REFERENCES_TEST_OBJECT_WITH_WEAK_FIELD_DIES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_weak_references_test_object_with_weak_field_dies_test_test_info() {
    *WEAK_REFERENCES_TEST_OBJECT_WITH_WEAK_FIELD_DIES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWeakReferencesTestObjectWithWeakFieldDiesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WeakReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"ObjectWithWeakFieldDies".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 169);
            t_2.live()
        }, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_set_up_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 169), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_tear_down_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 169), UniquePtrWeakReferencesTestObjectWithWeakFieldDiesTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<WeakReferencesTestObjectWithWeakFieldDiesTest>>(TestFactoryImplVtable::<WeakReferencesTestObjectWithWeakFieldDiesTest>::new_weak_references_test_object_with_weak_field_dies_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl WeakReferencesTestObjectWithWeakFieldDiesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::construct(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
        *(this as *mut *const rt::Table) =
            &raw const WEAK_REFERENCES_TEST_OBJECT_WITH_WEAK_FIELD_DIES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::destroy(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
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
    pub base: WithContextMixinVtable<
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
    >,
}

impl WeakReferencesTestObjectWithWeakReferencePromotedTest {
    pub unsafe fn test_body(this: *mut Self) {
        if FlagValues::SINGLE_GENERATION.to_bool() {
            return;
        }
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithCppHeap,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>
            ))
        );
        let lh = DirectHandle::<LoadHandler>::from_handle(create_load_handler_for_test(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::factory_test_with_platform(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), AllocationType::Young));
        check!(HeapLayout::in_young_generation_heap_object(lh.deref().base), c"HeapLayout::InYoungGeneration(*lh)");
        // Create a new FixedArray which the LoadHandler will point to.
        let fixed_array = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::factory_test_with_platform(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>) as *mut FactoryBase<Factory>, 1, AllocationType::Young, AllocationHint::new()));
        check!(
            HeapLayout::in_young_generation_heap_object(fixed_array.deref().base),
            c"HeapLayout::InYoungGeneration(*fixed_array)"
        );
        DataHandler::set_data1(
            lh.arrow().arrow().arrow() as *mut DataHandler,
            TaggedMaybeObject::from_tagged_weak::<FixedArray>(make_weak::<FixedArray>(fixed_array.deref())),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::empty_new_space_using_gc(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        check!(Heap::in_old_space(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin), TaggedObject::from_tagged_impl(lh.deref().base.base)), c"heap()->InOldSpace(*lh)");
        check!(Heap::in_old_space(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin), TaggedObject::from_tagged_impl(fixed_array.deref().base.base)), c"heap()->InOldSpace(*fixed_array)");
        let mut heap_object = TaggedHeapObject::new();
        check!(
            DataHandler::data1(lh.arrow().arrow().arrow() as *const DataHandler)
                .base
                .get_heap_object_if_weak(&raw mut heap_object),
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWeakReferencesTestObjectWithWeakReferencePromotedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WeakReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"ObjectWithWeakReferencePromoted".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 201);
            t_2.live()
        }, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_set_up_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 201), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_tear_down_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 201), UniquePtrWeakReferencesTestObjectWithWeakReferencePromotedTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<WeakReferencesTestObjectWithWeakReferencePromotedTest>>(TestFactoryImplVtable::<WeakReferencesTestObjectWithWeakReferencePromotedTest>::new_weak_references_test_object_with_weak_reference_promoted_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl WeakReferencesTestObjectWithWeakReferencePromotedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::construct(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
        *(this as *mut *const rt::Table) =
            &raw const WEAK_REFERENCES_TEST_OBJECT_WITH_WEAK_REFERENCE_PROMOTED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::destroy(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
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
    pub base: WithContextMixinVtable<
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
    >,
}

impl WeakReferencesTestObjectWithClearedWeakReferencePromotedTest {
    pub unsafe fn test_body(this: *mut Self) {
        if FlagValues::SINGLE_GENERATION.to_bool() || (*V8_FLAGS.p()).stress_incremental_marking.to_bool() {
            return;
        }
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithCppHeap,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>
            ))
        );
        let lh = DirectHandle::<LoadHandler>::from_handle(create_load_handler_for_test(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::factory_test_with_platform(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), AllocationType::Young));
        check!(HeapLayout::in_young_generation_heap_object(lh.deref().base), c"HeapLayout::InYoungGeneration(*lh)");
        DataHandler::set_data1(
            lh.arrow().arrow().arrow() as *mut DataHandler,
            TaggedMaybeObject::from_tagged_cleared_weak_value(CLEARED_WEAK_VALUE),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::empty_new_space_using_gc(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        check!(Heap::in_old_space(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin), TaggedObject::from_tagged_impl(lh.deref().base.base)), c"heap()->InOldSpace(*lh)");
        check!(
            DataHandler::data1(lh.arrow().arrow().arrow() as *const DataHandler).base.is_cleared(),
            c"lh->data1().IsCleared()"
        );
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_major_gc(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        check!(
            DataHandler::data1(lh.arrow().arrow().arrow() as *const DataHandler).base.is_cleared(),
            c"lh->data1().IsCleared()"
        );
    }
}

pub static WEAK_REFERENCES_TEST_OBJECT_WITH_CLEARED_WEAK_REFERENCE_PROMOTED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_weak_references_test_object_with_cleared_weak_reference_promoted_test_test_info() {
    *WEAK_REFERENCES_TEST_OBJECT_WITH_CLEARED_WEAK_REFERENCE_PROMOTED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWeakReferencesTestObjectWithClearedWeakReferencePromotedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WeakReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"ObjectWithClearedWeakReferencePromoted".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 222);
            t_2.live()
        }, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_set_up_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 222), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_tear_down_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 222), UniquePtrWeakReferencesTestObjectWithClearedWeakReferencePromotedTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<WeakReferencesTestObjectWithClearedWeakReferencePromotedTest>>(TestFactoryImplVtable::<WeakReferencesTestObjectWithClearedWeakReferencePromotedTest>::new_weak_references_test_object_with_cleared_weak_reference_promoted_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl WeakReferencesTestObjectWithClearedWeakReferencePromotedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::construct(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
        *(this as *mut *const rt::Table) =
            &raw const WEAK_REFERENCES_TEST_OBJECT_WITH_CLEARED_WEAK_REFERENCE_PROMOTED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::destroy(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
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
    pub base: WithContextMixinVtable<
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
    >,
}

impl WeakReferencesTestWeakReferenceWriteBarrierTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !(*V8_FLAGS.p()).incremental_marking.to_bool() {
            return;
        }
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithCppHeap,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>
            ))
        );
        let lh = DirectHandle::<LoadHandler>::from_handle(create_load_handler_for_test(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::factory_test_with_platform(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), AllocationType::Young));
        check!(is_new_object_in_correct_generation(lh.deref().base), c"IsNewObjectInCorrectGeneration(*lh)");
        let _global_lh = rt::scoped(Global::<Value>::with_isolate(
            WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
            ),
            Utils::to_local_object(DirectHandle::<Object>::from_direct_handle_load_handler(lh)),
        ));
        {
            let _inner_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithCppHeap,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
            )));
            // Create a new FixedArray which the LoadHandler will point to.
            let fixed_array1 =
                DirectHandle::<FixedArray>::from_handle(
                    FactoryBase::<Factory>::new_fixed_array(
                        WithInternalIsolateMixin::<
                            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                        >::factory_test_with_platform(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                            >,
                        ) as *mut FactoryBase<Factory>,
                        1,
                        AllocationType::Young,
                        AllocationHint::new(),
                    ),
                );
            check!(
                is_new_object_in_correct_generation(fixed_array1.deref().base),
                c"IsNewObjectInCorrectGeneration(*fixed_array1)"
            );
            DataHandler::set_data1(
                lh.arrow().arrow().arrow() as *mut DataHandler,
                TaggedMaybeObject::from_tagged_weak::<FixedArray>(make_weak::<FixedArray>(fixed_array1.deref())),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::simulate_incremental_marking(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin, true);
            let fixed_array2 =
                DirectHandle::<FixedArray>::from_handle(
                    FactoryBase::<Factory>::new_fixed_array(
                        WithInternalIsolateMixin::<
                            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                        >::factory_test_with_platform(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                            >,
                        ) as *mut FactoryBase<Factory>,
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
            DataHandler::set_data1(
                lh.arrow().arrow().arrow() as *mut DataHandler,
                TaggedMaybeObject::from_tagged_weak::<FixedArray>(make_weak::<FixedArray>(fixed_array2.deref())),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_major_gc(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        // Check that the write barrier treated the weak reference as strong.
        check!(
            DataHandler::data1(lh.arrow().arrow().arrow() as *const DataHandler).base.is_weak(),
            c"lh->data1().IsWeak()"
        );
    }
}

pub static WEAK_REFERENCES_TEST_WEAK_REFERENCE_WRITE_BARRIER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_weak_references_test_weak_reference_write_barrier_test_test_info() {
    *WEAK_REFERENCES_TEST_WEAK_REFERENCE_WRITE_BARRIER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWeakReferencesTestWeakReferenceWriteBarrierTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WeakReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"WeakReferenceWriteBarrier".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 239);
            t_2.live()
        }, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_set_up_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 239), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_tear_down_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 239), UniquePtrWeakReferencesTestWeakReferenceWriteBarrierTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<WeakReferencesTestWeakReferenceWriteBarrierTest>>(TestFactoryImplVtable::<WeakReferencesTestWeakReferenceWriteBarrierTest>::new_weak_references_test_weak_reference_write_barrier_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl WeakReferencesTestWeakReferenceWriteBarrierTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::construct(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
        *(this as *mut *const rt::Table) =
            &raw const WEAK_REFERENCES_TEST_WEAK_REFERENCE_WRITE_BARRIER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::destroy(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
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
    pub base: WithContextMixinVtable<
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
    >,
}

impl WeakReferencesTestEmptyWeakArrayTest {
    pub unsafe fn test_body(this: *mut Self) {
        let array = DirectHandle::<WeakFixedArray>::from_handle(FactoryBase::<Factory>::empty_weak_fixed_array::<
            Isolate,
        >(WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
        >::factory_test_with_platform(
            this as *const WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
            >,
        ) as *mut FactoryBase<Factory>));
        check!(is_weak_fixed_array_heap_object(array.deref().base), c"IsWeakFixedArray(*array)");
        check!(!is_fixed_array_heap_object(array.deref().base), c"!IsFixedArray(*array)");
        check_eq_2!(
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::length(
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWeakReferencesTestEmptyWeakArrayTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WeakReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"EmptyWeakArray".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 273);
            t_2.live()
        }, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_set_up_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 273), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_tear_down_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 273), UniquePtrWeakReferencesTestEmptyWeakArrayTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<WeakReferencesTestEmptyWeakArrayTest>>(TestFactoryImplVtable::<WeakReferencesTestEmptyWeakArrayTest>::new_weak_references_test_empty_weak_array_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl WeakReferencesTestEmptyWeakArrayTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::construct(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
        *(this as *mut *const rt::Table) =
            &raw const WEAK_REFERENCES_TEST_EMPTY_WEAK_ARRAY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::destroy(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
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
    pub base: WithContextMixinVtable<
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
    >,
}

impl WeakReferencesTestWeakArraysBasicTest {
    pub unsafe fn test_body(this: *mut Self) {
        if FlagValues::SINGLE_GENERATION.to_bool() {
            return;
        }
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithCppHeap,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>
            ))
        );
        rt::object!(no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin)));
        let length: u32 = 4;
        let array = FactoryBase::<Factory>::new_weak_fixed_array(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::factory_test_with_platform(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>) as *mut FactoryBase<Factory>, length, AllocationType::Young);
        check!(is_weak_fixed_array_heap_object(array.deref().base), c"IsWeakFixedArray(*array)");
        check!(!is_fixed_array_heap_object(array.deref().base), c"!IsFixedArray(*array)");
        check_eq_2!(
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::length(
                array.arrow().arrow() as *const FixedArrayBase
            )),
            length,
            c"array->length().value() == length"
        );
        check!(
            HeapLayout::in_young_generation_heap_object(array.deref().base),
            c"HeapLayout::InYoungGeneration(*array)"
        );
        for i in 0..length {
            let mut heap_object = TaggedHeapObject::new();
            check!(<TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::get_u32_2(array.arrow().arrow() as *const TaggedArrayBase<WeakFixedArray, UnionHeapObject>, i).base.get_heap_object_if_strong::<{ TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::CAN_BE_WEAK }>(&raw mut heap_object), c"array->get(i).GetHeapObjectIfStrong(&heap_object)");
            let _cmp = cmp_eq_impl_undefined(heap_object, ReadOnlyRoots::from_heap(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin)).undefined_value());
            rt::check!(_cmp, v8_fatal, c"heap_object == ReadOnlyRoots(heap()).undefined_value()");
        }
        let saved: Handle<HeapObject> = {
            rt::scoped!(
                HandleScope,
                inner_scope = HandleScope::new(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithCppHeap,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>
                ))
            );
            let index0 = FactoryBase::<Factory>::new_fixed_array(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::factory_test_with_platform(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>) as *mut FactoryBase<Factory>, 1, AllocationType::Young, AllocationHint::new());
            <TaggedArrayBase<FixedArray, Object>>::set(
                index0.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                0,
                Smi::from_int(2016),
            );
            let index1 = FactoryBase::<Factory>::new_fixed_array(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::factory_test_with_platform(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>) as *mut FactoryBase<Factory>, 1, AllocationType::Young, AllocationHint::new());
            <TaggedArrayBase<FixedArray, Object>>::set(
                index1.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                0,
                Smi::from_int(2017),
            );
            let index2 = FactoryBase::<Factory>::new_fixed_array(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::factory_test_with_platform(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>) as *mut FactoryBase<Factory>, 1, AllocationType::Young, AllocationHint::new());
            <TaggedArrayBase<FixedArray, Object>>::set(
                index2.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                0,
                Smi::from_int(2018),
            );
            let index3 = FactoryBase::<Factory>::new_fixed_array(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::factory_test_with_platform(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>) as *mut FactoryBase<Factory>, 1, AllocationType::Young, AllocationHint::new());
            <TaggedArrayBase<FixedArray, Object>>::set(
                index3.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                0,
                Smi::from_int(2019),
            );
            <TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::set_value_u32(
                array.arrow().arrow() as *mut TaggedArrayBase<WeakFixedArray, UnionHeapObject>,
                0,
                TaggedMaybeObject::from_tagged_weak::<FixedArray>(make_weak::<FixedArray>(index0.deref())),
                DEFAULT_MODE,
            );
            <TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::set_value_u32(
                array.arrow().arrow() as *mut TaggedArrayBase<WeakFixedArray, UnionHeapObject>,
                1,
                TaggedMaybeObject::from_tagged_weak::<FixedArray>(make_weak::<FixedArray>(index1.deref())),
                DEFAULT_MODE,
            );
            <TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::set_value_u32(
                array.arrow().arrow() as *mut TaggedArrayBase<WeakFixedArray, UnionHeapObject>,
                2,
                TaggedMaybeObject::from_tagged::<FixedArray>(index2.deref()),
                DEFAULT_MODE,
            );
            <TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::set_value_u32(
                array.arrow().arrow() as *mut TaggedArrayBase<WeakFixedArray, UnionHeapObject>,
                3,
                TaggedMaybeObject::from_tagged_weak::<FixedArray>(make_weak::<FixedArray>(index3.deref())),
                DEFAULT_MODE,
            );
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
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_minor_gc(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        let mut heap_object = TaggedHeapObject::new();
        check!(
            <TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::get_u32_2(
                array.arrow().arrow() as *const TaggedArrayBase<WeakFixedArray, UnionHeapObject>,
                0
            )
            .base
            .get_heap_object_if_weak(&raw mut heap_object),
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
            <TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::get_u32_2(
                array.arrow().arrow() as *const TaggedArrayBase<WeakFixedArray, UnionHeapObject>,
                1
            )
            .base
            .get_heap_object_if_weak(&raw mut heap_object),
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
        check!(<TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::get_u32_2(array.arrow().arrow() as *const TaggedArrayBase<WeakFixedArray, UnionHeapObject>, 2).base.get_heap_object_if_strong::<{ TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::CAN_BE_WEAK }>(&raw mut heap_object), c"array->get(2).GetHeapObjectIfStrong(&heap_object)");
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
            <TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::get_u32_2(
                array.arrow().arrow() as *const TaggedArrayBase<WeakFixedArray, UnionHeapObject>,
                3
            )
            .base
            .get_heap_object_if_weak(&raw mut heap_object),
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
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_major_gc(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        check!(Heap::in_old_space(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin), TaggedObject::from_tagged_impl(array.deref().base.base)), c"heap()->InOldSpace(*array)");
        check!(
            <TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::get_u32_2(
                array.arrow().arrow() as *const TaggedArrayBase<WeakFixedArray, UnionHeapObject>,
                0
            )
            .base
            .is_cleared(),
            c"array->get(0).IsCleared()"
        );
        check!(
            <TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::get_u32_2(
                array.arrow().arrow() as *const TaggedArrayBase<WeakFixedArray, UnionHeapObject>,
                1
            )
            .base
            .get_heap_object_if_weak(&raw mut heap_object),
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
        check!(<TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::get_u32_2(array.arrow().arrow() as *const TaggedArrayBase<WeakFixedArray, UnionHeapObject>, 2).base.get_heap_object_if_strong::<{ TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::CAN_BE_WEAK }>(&raw mut heap_object), c"array->get(2).GetHeapObjectIfStrong(&heap_object)");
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
            <TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::get_u32_2(
                array.arrow().arrow() as *const TaggedArrayBase<WeakFixedArray, UnionHeapObject>,
                3
            )
            .base
            .is_cleared(),
            c"array->get(3).IsCleared()"
        );
    }
}

pub static WEAK_REFERENCES_TEST_WEAK_ARRAYS_BASIC_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_weak_references_test_weak_arrays_basic_test_test_info() {
    *WEAK_REFERENCES_TEST_WEAK_ARRAYS_BASIC_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWeakReferencesTestWeakArraysBasicTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WeakReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"WeakArraysBasic".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 280);
            t_2.live()
        }, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_set_up_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 280), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_tear_down_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 280), UniquePtrWeakReferencesTestWeakArraysBasicTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<WeakReferencesTestWeakArraysBasicTest>>(TestFactoryImplVtable::<WeakReferencesTestWeakArraysBasicTest>::new_weak_references_test_weak_arrays_basic_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl WeakReferencesTestWeakArraysBasicTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::construct(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
        *(this as *mut *const rt::Table) =
            &raw const WEAK_REFERENCES_TEST_WEAK_ARRAYS_BASIC_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::destroy(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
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
    pub base: WithContextMixinVtable<
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
    >,
}

impl WeakReferencesTestWeakArrayListBasicTest {
    pub unsafe fn test_body(this: *mut Self) {
        if FlagValues::SINGLE_GENERATION.to_bool() {
            return;
        }
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithCppHeap,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>
            ))
        );
        rt::object!(no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin)));
        let mut array = Handle::<WeakArrayList>::with_object(<Tagged<WeakArrayList>>::from_tagged_read_only(ReadOnlyRoots::from_heap(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin)).empty_weak_array_list()), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>));
        check!(is_weak_array_list_heap_object(array.deref().base), c"IsWeakArrayList(*array)");
        check!(!is_fixed_array_heap_object(array.deref().base), c"!IsFixedArray(*array)");
        check!(!is_weak_fixed_array_heap_object(array.deref().base), c"!IsWeakFixedArray(*array)");
        check_eq_2!(
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::length(array.arrow().arrow())),
            0,
            c"array->length().value() == 0u"
        );
        let index2 = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::factory_test_with_platform(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>) as *mut FactoryBase<Factory>, 1, AllocationType::Young, AllocationHint::new()));
        <TaggedArrayBase<FixedArray, Object>>::set(
            index2.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            0,
            Smi::from_int(2017),
        );
        {
            rt::scoped!(
                HandleScope,
                inner_scope = HandleScope::new(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithCppHeap,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>
                ))
            );
            let index0 =
                DirectHandle::<FixedArray>::from_handle(
                    FactoryBase::<Factory>::new_fixed_array(
                        WithInternalIsolateMixin::<
                            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                        >::factory_test_with_platform(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                            >,
                        ) as *mut FactoryBase<Factory>,
                        1,
                        AllocationType::Young,
                        AllocationHint::new(),
                    ),
                );
            <TaggedArrayBase<FixedArray, Object>>::set(
                index0.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                0,
                Smi::from_int(2016),
            );
            let index4 =
                DirectHandle::<FixedArray>::from_handle(
                    FactoryBase::<Factory>::new_fixed_array(
                        WithInternalIsolateMixin::<
                            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                        >::factory_test_with_platform(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                            >,
                        ) as *mut FactoryBase<Factory>,
                        1,
                        AllocationType::Young,
                        AllocationHint::new(),
                    ),
                );
            <TaggedArrayBase<FixedArray, Object>>::set(
                index4.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                0,
                Smi::from_int(2018),
            );
            let index6 =
                DirectHandle::<FixedArray>::from_handle(
                    FactoryBase::<Factory>::new_fixed_array(
                        WithInternalIsolateMixin::<
                            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                        >::factory_test_with_platform(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                            >,
                        ) as *mut FactoryBase<Factory>,
                        1,
                        AllocationType::Young,
                        AllocationHint::new(),
                    ),
                );
            <TaggedArrayBase<FixedArray, Object>>::set(
                index6.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                0,
                Smi::from_int(2019),
            );
            array = WeakArrayList::add_to_end(
                WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                ),
                array,
                MaybeObjectDirectHandle::weak(DirectHandle::<Object>::from_direct_handle_fixed_array(index0)),
            );
            array = WeakArrayList::add_to_end(
                WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                ),
                array,
                MaybeObjectDirectHandle::with_object_tagged_smi(
                    Smi::from_int(1),
                    WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                        this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                    ),
                ),
            );
            check_eq_2!(
                *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::length(array.arrow().arrow())),
                2,
                c"array->length().value() == 2u"
            );
            array = WeakArrayList::add_to_end(
                WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                ),
                array,
                MaybeObjectDirectHandle::weak(DirectHandle::<Object>::from_direct_handle_fixed_array(index2)),
            );
            array = WeakArrayList::add_to_end(
                WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                ),
                array,
                MaybeObjectDirectHandle::with_object_tagged_smi(
                    Smi::from_int(3),
                    WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                        this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                    ),
                ),
            );
            check_eq_2!(
                *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::length(array.arrow().arrow())),
                4,
                c"array->length().value() == 4u"
            );
            array = WeakArrayList::add_to_end(
                WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                ),
                array,
                MaybeObjectDirectHandle::weak(DirectHandle::<Object>::from_direct_handle_fixed_array(index4)),
            );
            array = WeakArrayList::add_to_end(
                WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                ),
                array,
                MaybeObjectDirectHandle::with_object_tagged_smi(
                    Smi::from_int(5),
                    WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                        this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                    ),
                ),
            );
            check_eq_2!(
                *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::length(array.arrow().arrow())),
                6,
                c"array->length().value() == 6u"
            );
            array = WeakArrayList::add_to_end(
                WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                ),
                array,
                MaybeObjectDirectHandle::weak(DirectHandle::<Object>::from_direct_handle_fixed_array(index6)),
            );
            array = WeakArrayList::add_to_end(
                WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                ),
                array,
                MaybeObjectDirectHandle::with_object_tagged_smi(
                    Smi::from_int(7),
                    WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                        this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                    ),
                ),
            );
            check_eq_2!(
                *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::length(array.arrow().arrow())),
                8,
                c"array->length().value() == 8u"
            );
            check!(is_new_object_in_correct_generation(array.deref().base), c"IsNewObjectInCorrectGeneration(*array)");
            let _cmp = logging::cmp_eq_impl_maybe_object::<FixedArray>(
                TaggedArrayBaseWeakArrayList::get_u32_2(
                    array.arrow().arrow() as *const TaggedArrayBaseWeakArrayList,
                    0,
                ),
                make_weak::<FixedArray>(index0.deref()),
            );
            rt::check!(_cmp, v8_fatal, c"array->get(0) == MakeWeak(*index0)");
            check_eq!(
                TaggedArrayBaseWeakArrayList::get_u32_2(
                    array.arrow().arrow() as *const TaggedArrayBaseWeakArrayList,
                    1
                )
                .base
                .to_smi()
                .value(),
                1,
                c"array->get(1).ToSmi().value() == 1"
            );
            let _cmp = logging::cmp_eq_impl_maybe_object::<FixedArray>(
                TaggedArrayBaseWeakArrayList::get_u32_2(
                    array.arrow().arrow() as *const TaggedArrayBaseWeakArrayList,
                    2,
                ),
                make_weak::<FixedArray>(index2.deref()),
            );
            rt::check!(_cmp, v8_fatal, c"array->get(2) == MakeWeak(*index2)");
            check_eq!(
                TaggedArrayBaseWeakArrayList::get_u32_2(
                    array.arrow().arrow() as *const TaggedArrayBaseWeakArrayList,
                    3
                )
                .base
                .to_smi()
                .value(),
                3,
                c"array->get(3).ToSmi().value() == 3"
            );
            let _cmp = logging::cmp_eq_impl_maybe_object::<FixedArray>(
                TaggedArrayBaseWeakArrayList::get_u32_2(
                    array.arrow().arrow() as *const TaggedArrayBaseWeakArrayList,
                    4,
                ),
                make_weak::<FixedArray>(index4.deref()),
            );
            rt::check!(_cmp, v8_fatal, c"array->get(4) == MakeWeak(*index4)");
            check_eq!(
                TaggedArrayBaseWeakArrayList::get_u32_2(
                    array.arrow().arrow() as *const TaggedArrayBaseWeakArrayList,
                    5
                )
                .base
                .to_smi()
                .value(),
                5,
                c"array->get(5).ToSmi().value() == 5"
            );
            let _cmp = logging::cmp_eq_impl_maybe_object::<FixedArray>(
                TaggedArrayBaseWeakArrayList::get_u32_2(
                    array.arrow().arrow() as *const TaggedArrayBaseWeakArrayList,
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
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_minor_gc(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        let mut heap_object = TaggedHeapObject::new();
        check_eq_2!(
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::length(array.arrow().arrow())),
            8,
            c"array->length().value() == 8u"
        );
        check!(
            TaggedArrayBaseWeakArrayList::get_u32_2(array.arrow().arrow() as *const TaggedArrayBaseWeakArrayList, 0)
                .base
                .get_heap_object_if_weak(&raw mut heap_object),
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
            TaggedArrayBaseWeakArrayList::get_u32_2(array.arrow().arrow() as *const TaggedArrayBaseWeakArrayList, 1)
                .base
                .to_smi()
                .value(),
            1,
            c"array->get(1).ToSmi().value() == 1"
        );
        check!(
            TaggedArrayBaseWeakArrayList::get_u32_2(array.arrow().arrow() as *const TaggedArrayBaseWeakArrayList, 2)
                .base
                .get_heap_object_if_weak(&raw mut heap_object),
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
            TaggedArrayBaseWeakArrayList::get_u32_2(array.arrow().arrow() as *const TaggedArrayBaseWeakArrayList, 3)
                .base
                .to_smi()
                .value(),
            3,
            c"array->get(3).ToSmi().value() == 3"
        );
        check!(
            TaggedArrayBaseWeakArrayList::get_u32_2(array.arrow().arrow() as *const TaggedArrayBaseWeakArrayList, 4)
                .base
                .get_heap_object_if_weak(&raw mut heap_object),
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
            TaggedArrayBaseWeakArrayList::get_u32_2(array.arrow().arrow() as *const TaggedArrayBaseWeakArrayList, 5)
                .base
                .to_smi()
                .value(),
            5,
            c"array->get(5).ToSmi().value() == 5"
        );
        check!(
            TaggedArrayBaseWeakArrayList::get_u32_2(array.arrow().arrow() as *const TaggedArrayBaseWeakArrayList, 6)
                .base
                .get_heap_object_if_weak(&raw mut heap_object),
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
            TaggedArrayBaseWeakArrayList::get_u32_2(array.arrow().arrow() as *const TaggedArrayBaseWeakArrayList, 7)
                .base
                .to_smi()
                .value(),
            7,
            c"array->get(7).ToSmi().value() == 7"
        );
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_major_gc(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        check!(Heap::in_old_space(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin), TaggedObject::from_tagged_impl(array.deref().base.base)), c"heap()->InOldSpace(*array)");
        check_eq_2!(
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::length(array.arrow().arrow())),
            8,
            c"array->length().value() == 8u"
        );
        check!(
            TaggedArrayBaseWeakArrayList::get_u32_2(array.arrow().arrow() as *const TaggedArrayBaseWeakArrayList, 0)
                .base
                .is_cleared(),
            c"array->get(0).IsCleared()"
        );
        check_eq!(
            TaggedArrayBaseWeakArrayList::get_u32_2(array.arrow().arrow() as *const TaggedArrayBaseWeakArrayList, 1)
                .base
                .to_smi()
                .value(),
            1,
            c"array->get(1).ToSmi().value() == 1"
        );
        check!(
            TaggedArrayBaseWeakArrayList::get_u32_2(array.arrow().arrow() as *const TaggedArrayBaseWeakArrayList, 2)
                .base
                .get_heap_object_if_weak(&raw mut heap_object),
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
            TaggedArrayBaseWeakArrayList::get_u32_2(array.arrow().arrow() as *const TaggedArrayBaseWeakArrayList, 3)
                .base
                .to_smi()
                .value(),
            3,
            c"array->get(3).ToSmi().value() == 3"
        );
        check!(
            TaggedArrayBaseWeakArrayList::get_u32_2(array.arrow().arrow() as *const TaggedArrayBaseWeakArrayList, 4)
                .base
                .is_cleared(),
            c"array->get(4).IsCleared()"
        );
        check_eq!(
            TaggedArrayBaseWeakArrayList::get_u32_2(array.arrow().arrow() as *const TaggedArrayBaseWeakArrayList, 5)
                .base
                .to_smi()
                .value(),
            5,
            c"array->get(5).ToSmi().value() == 5"
        );
        check!(
            TaggedArrayBaseWeakArrayList::get_u32_2(array.arrow().arrow() as *const TaggedArrayBaseWeakArrayList, 6)
                .base
                .is_cleared(),
            c"array->get(6).IsCleared()"
        );
        check_eq!(
            TaggedArrayBaseWeakArrayList::get_u32_2(array.arrow().arrow() as *const TaggedArrayBaseWeakArrayList, 7)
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWeakReferencesTestWeakArrayListBasicTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WeakReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"WeakArrayListBasic".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 347);
            t_2.live()
        }, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_set_up_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 347), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_tear_down_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 347), UniquePtrWeakReferencesTestWeakArrayListBasicTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<WeakReferencesTestWeakArrayListBasicTest>>(TestFactoryImplVtable::<WeakReferencesTestWeakArrayListBasicTest>::new_weak_references_test_weak_array_list_basic_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl WeakReferencesTestWeakArrayListBasicTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::construct(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
        *(this as *mut *const rt::Table) =
            &raw const WEAK_REFERENCES_TEST_WEAK_ARRAY_LIST_BASIC_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::destroy(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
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
    pub base: WithContextMixinVtable<
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
    >,
}

impl WeakReferencesTestWeakArrayListRemoveTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithCppHeap,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>
            ))
        );
        let mut array = Handle::<WeakArrayList>::with_object(<Tagged<WeakArrayList>>::from_tagged_read_only(ReadOnlyRoots::from_heap(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin)).empty_weak_array_list()), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>));
        let elem0 = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::factory_test_with_platform(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>) as *mut FactoryBase<Factory>, 1, AllocationType::Young, AllocationHint::new()));
        let elem1 = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::factory_test_with_platform(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>) as *mut FactoryBase<Factory>, 1, AllocationType::Young, AllocationHint::new()));
        let elem2 = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::factory_test_with_platform(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>) as *mut FactoryBase<Factory>, 1, AllocationType::Young, AllocationHint::new()));
        array = WeakArrayList::add_to_end(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
            ),
            array,
            MaybeObjectDirectHandle::weak(DirectHandle::<Object>::from_direct_handle_fixed_array(elem0)),
        );
        array = WeakArrayList::add_to_end(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
            ),
            array,
            MaybeObjectDirectHandle::weak(DirectHandle::<Object>::from_direct_handle_fixed_array(elem1)),
        );
        array = WeakArrayList::add_to_end(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
            ),
            array,
            MaybeObjectDirectHandle::weak(DirectHandle::<Object>::from_direct_handle_fixed_array(elem2)),
        );
        check_eq_2!(
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::length(array.arrow().arrow())),
            3,
            c"array->length().value() == 3u"
        );
        let _cmp = logging::cmp_eq_impl_maybe_object::<FixedArray>(
            TaggedArrayBaseWeakArrayList::get_u32_2(array.arrow().arrow() as *const TaggedArrayBaseWeakArrayList, 0),
            make_weak::<FixedArray>(elem0.deref()),
        );
        rt::check!(_cmp, v8_fatal, c"array->get(0) == MakeWeak(*elem0)");
        let _cmp = logging::cmp_eq_impl_maybe_object::<FixedArray>(
            TaggedArrayBaseWeakArrayList::get_u32_2(array.arrow().arrow() as *const TaggedArrayBaseWeakArrayList, 1),
            make_weak::<FixedArray>(elem1.deref()),
        );
        rt::check!(_cmp, v8_fatal, c"array->get(1) == MakeWeak(*elem1)");
        let _cmp = logging::cmp_eq_impl_maybe_object::<FixedArray>(
            TaggedArrayBaseWeakArrayList::get_u32_2(array.arrow().arrow() as *const TaggedArrayBaseWeakArrayList, 2),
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
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::length(array.arrow().arrow())),
            2,
            c"array->length().value() == 2u"
        );
        let _cmp = logging::cmp_eq_impl_maybe_object::<FixedArray>(
            TaggedArrayBaseWeakArrayList::get_u32_2(array.arrow().arrow() as *const TaggedArrayBaseWeakArrayList, 0),
            make_weak::<FixedArray>(elem0.deref()),
        );
        rt::check!(_cmp, v8_fatal, c"array->get(0) == MakeWeak(*elem0)");
        let _cmp = logging::cmp_eq_impl_maybe_object::<FixedArray>(
            TaggedArrayBaseWeakArrayList::get_u32_2(array.arrow().arrow() as *const TaggedArrayBaseWeakArrayList, 1),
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
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::length(array.arrow().arrow())),
            2,
            c"array->length().value() == 2u"
        );
        let _cmp = logging::cmp_eq_impl_maybe_object::<FixedArray>(
            TaggedArrayBaseWeakArrayList::get_u32_2(array.arrow().arrow() as *const TaggedArrayBaseWeakArrayList, 0),
            make_weak::<FixedArray>(elem0.deref()),
        );
        rt::check!(_cmp, v8_fatal, c"array->get(0) == MakeWeak(*elem0)");
        let _cmp = logging::cmp_eq_impl_maybe_object::<FixedArray>(
            TaggedArrayBaseWeakArrayList::get_u32_2(array.arrow().arrow() as *const TaggedArrayBaseWeakArrayList, 1),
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
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::length(array.arrow().arrow())),
            1,
            c"array->length().value() == 1u"
        );
        let _cmp = logging::cmp_eq_impl_maybe_object::<FixedArray>(
            TaggedArrayBaseWeakArrayList::get_u32_2(array.arrow().arrow() as *const TaggedArrayBaseWeakArrayList, 0),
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
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::length(array.arrow().arrow())),
            0,
            c"array->length().value() == 0u"
        );
    }
}

pub static WEAK_REFERENCES_TEST_WEAK_ARRAY_LIST_REMOVE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_weak_references_test_weak_array_list_remove_test_test_info() {
    *WEAK_REFERENCES_TEST_WEAK_ARRAY_LIST_REMOVE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWeakReferencesTestWeakArrayListRemoveTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WeakReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"WeakArrayListRemove".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 457);
            t_2.live()
        }, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_set_up_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 457), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_tear_down_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 457), UniquePtrWeakReferencesTestWeakArrayListRemoveTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<WeakReferencesTestWeakArrayListRemoveTest>>(TestFactoryImplVtable::<WeakReferencesTestWeakArrayListRemoveTest>::new_weak_references_test_weak_array_list_remove_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl WeakReferencesTestWeakArrayListRemoveTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::construct(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
        *(this as *mut *const rt::Table) =
            &raw const WEAK_REFERENCES_TEST_WEAK_ARRAY_LIST_REMOVE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::destroy(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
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
    pub base: WithContextMixinVtable<
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
    >,
}

impl WeakReferencesTestProtectedWeakFixedArrayTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithCppHeap,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>
            ))
        );
        let array = FactoryBase::<Factory>::new_protected_weak_fixed_array::<Isolate, Heap>(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::factory_test_with_platform(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>) as *mut FactoryBase<Factory>, 5);
        let elem1 = FactoryBase::<Factory>::new_trusted_fixed_array(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::factory_test_with_platform(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>) as *mut FactoryBase<Factory>, 1, AllocationType::Trusted);
        let elem3 = FactoryBase::<Factory>::new_trusted_fixed_array(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::factory_test_with_platform(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>) as *mut FactoryBase<Factory>, 1, AllocationType::Trusted);
        TaggedArrayBaseProtectedWeakFixedArray::set_value_protected_weak_fixed_array(
            array.arrow().arrow() as *mut TaggedArrayBaseProtectedWeakFixedArray,
            1,
            TaggedSmiUnionTrustedObjectTrustedObject::from_tagged_weak::<TrustedFixedArray>(make_weak::<
                TrustedFixedArray,
            >(
                elem1.deref()
            )),
            DEFAULT_MODE,
        );
        TaggedArrayBaseProtectedWeakFixedArray::set_value_protected_weak_fixed_array(
            array.arrow().arrow() as *mut TaggedArrayBaseProtectedWeakFixedArray,
            3,
            TaggedSmiUnionTrustedObjectTrustedObject::from_tagged_weak::<TrustedFixedArray>(make_weak::<
                TrustedFixedArray,
            >(
                elem3.deref()
            )),
            DEFAULT_MODE,
        );
        {
            let _inner_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithCppHeap,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
            )));
            let elem0 =
                DirectHandle::<TrustedFixedArray>::from_handle(
                    FactoryBase::<Factory>::new_trusted_fixed_array(
                        WithInternalIsolateMixin::<
                            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                        >::factory_test_with_platform(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                            >,
                        ) as *mut FactoryBase<Factory>,
                        1,
                        AllocationType::Trusted,
                    ),
                );
            let elem2 =
                DirectHandle::<TrustedFixedArray>::from_handle(
                    FactoryBase::<Factory>::new_trusted_fixed_array(
                        WithInternalIsolateMixin::<
                            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                        >::factory_test_with_platform(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                            >,
                        ) as *mut FactoryBase<Factory>,
                        1,
                        AllocationType::Trusted,
                    ),
                );
            let elem4 =
                DirectHandle::<TrustedFixedArray>::from_handle(
                    FactoryBase::<Factory>::new_trusted_fixed_array(
                        WithInternalIsolateMixin::<
                            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                        >::factory_test_with_platform(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                            >,
                        ) as *mut FactoryBase<Factory>,
                        1,
                        AllocationType::Trusted,
                    ),
                );
            TaggedArrayBaseProtectedWeakFixedArray::set_value_protected_weak_fixed_array(
                array.arrow().arrow() as *mut TaggedArrayBaseProtectedWeakFixedArray,
                0,
                TaggedSmiUnionTrustedObjectTrustedObject::from_tagged_weak::<TrustedFixedArray>(make_weak::<
                    TrustedFixedArray,
                >(
                    elem0.deref()
                )),
                DEFAULT_MODE,
            );
            TaggedArrayBaseProtectedWeakFixedArray::set_value_protected_weak_fixed_array(
                array.arrow().arrow() as *mut TaggedArrayBaseProtectedWeakFixedArray,
                2,
                TaggedSmiUnionTrustedObjectTrustedObject::from_tagged_weak::<TrustedFixedArray>(make_weak::<
                    TrustedFixedArray,
                >(
                    elem2.deref()
                )),
                DEFAULT_MODE,
            );
            TaggedArrayBaseProtectedWeakFixedArray::set_value_protected_weak_fixed_array(
                array.arrow().arrow() as *mut TaggedArrayBaseProtectedWeakFixedArray,
                4,
                TaggedSmiUnionTrustedObjectTrustedObject::from_tagged_weak::<TrustedFixedArray>(make_weak::<
                    TrustedFixedArray,
                >(
                    elem4.deref()
                )),
                DEFAULT_MODE,
            );
            WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_major_gc(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
            let _cmp = cmp_eq_impl_heap_object::<TrustedFixedArray>(
                TaggedArrayBaseProtectedWeakFixedArray::get_protected_weak_fixed_array(
                    array.arrow().arrow() as *const TaggedArrayBaseProtectedWeakFixedArray,
                    0,
                )
                .base
                .get_heap_object_assume_weak(),
                elem0.deref(),
            );
            rt::check!(_cmp, v8_fatal, c"array->get(0).GetHeapObjectAssumeWeak() == *elem0");
            let _cmp = cmp_eq_impl_heap_object::<TrustedFixedArray>(
                TaggedArrayBaseProtectedWeakFixedArray::get_protected_weak_fixed_array(
                    array.arrow().arrow() as *const TaggedArrayBaseProtectedWeakFixedArray,
                    1,
                )
                .base
                .get_heap_object_assume_weak(),
                elem1.deref(),
            );
            rt::check!(_cmp, v8_fatal, c"array->get(1).GetHeapObjectAssumeWeak() == *elem1");
            let _cmp = cmp_eq_impl_heap_object::<TrustedFixedArray>(
                TaggedArrayBaseProtectedWeakFixedArray::get_protected_weak_fixed_array(
                    array.arrow().arrow() as *const TaggedArrayBaseProtectedWeakFixedArray,
                    2,
                )
                .base
                .get_heap_object_assume_weak(),
                elem2.deref(),
            );
            rt::check!(_cmp, v8_fatal, c"array->get(2).GetHeapObjectAssumeWeak() == *elem2");
            let _cmp = cmp_eq_impl_heap_object::<TrustedFixedArray>(
                TaggedArrayBaseProtectedWeakFixedArray::get_protected_weak_fixed_array(
                    array.arrow().arrow() as *const TaggedArrayBaseProtectedWeakFixedArray,
                    3,
                )
                .base
                .get_heap_object_assume_weak(),
                elem3.deref(),
            );
            rt::check!(_cmp, v8_fatal, c"array->get(3).GetHeapObjectAssumeWeak() == *elem3");
            let _cmp = cmp_eq_impl_heap_object::<TrustedFixedArray>(
                TaggedArrayBaseProtectedWeakFixedArray::get_protected_weak_fixed_array(
                    array.arrow().arrow() as *const TaggedArrayBaseProtectedWeakFixedArray,
                    4,
                )
                .base
                .get_heap_object_assume_weak(),
                elem4.deref(),
            );
            rt::check!(_cmp, v8_fatal, c"array->get(4).GetHeapObjectAssumeWeak() == *elem4");
        }
        rt::object!(no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin)));
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_major_gc(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        check!(
            TaggedArrayBaseProtectedWeakFixedArray::get_protected_weak_fixed_array(
                array.arrow().arrow() as *const TaggedArrayBaseProtectedWeakFixedArray,
                0
            )
            .base
            .is_cleared(),
            c"array->get(0).IsCleared()"
        );
        let _cmp = cmp_eq_impl_heap_object::<TrustedFixedArray>(
            TaggedArrayBaseProtectedWeakFixedArray::get_protected_weak_fixed_array(
                array.arrow().arrow() as *const TaggedArrayBaseProtectedWeakFixedArray,
                1,
            )
            .base
            .get_heap_object_assume_weak(),
            elem1.deref(),
        );
        rt::check!(_cmp, v8_fatal, c"array->get(1).GetHeapObjectAssumeWeak() == *elem1");
        check!(
            TaggedArrayBaseProtectedWeakFixedArray::get_protected_weak_fixed_array(
                array.arrow().arrow() as *const TaggedArrayBaseProtectedWeakFixedArray,
                2
            )
            .base
            .is_cleared(),
            c"array->get(2).IsCleared()"
        );
        let _cmp = cmp_eq_impl_heap_object::<TrustedFixedArray>(
            TaggedArrayBaseProtectedWeakFixedArray::get_protected_weak_fixed_array(
                array.arrow().arrow() as *const TaggedArrayBaseProtectedWeakFixedArray,
                3,
            )
            .base
            .get_heap_object_assume_weak(),
            elem3.deref(),
        );
        rt::check!(_cmp, v8_fatal, c"array->get(3).GetHeapObjectAssumeWeak() == *elem3");
        check!(
            TaggedArrayBaseProtectedWeakFixedArray::get_protected_weak_fixed_array(
                array.arrow().arrow() as *const TaggedArrayBaseProtectedWeakFixedArray,
                4
            )
            .base
            .is_cleared(),
            c"array->get(4).IsCleared()"
        );
    }
}

pub static WEAK_REFERENCES_TEST_PROTECTED_WEAK_FIXED_ARRAY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_weak_references_test_protected_weak_fixed_array_test_test_info() {
    *WEAK_REFERENCES_TEST_PROTECTED_WEAK_FIXED_ARRAY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWeakReferencesTestProtectedWeakFixedArrayTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WeakReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"ProtectedWeakFixedArray".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 501);
            t_2.live()
        }, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_set_up_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 501), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_tear_down_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 501), UniquePtrWeakReferencesTestProtectedWeakFixedArrayTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<WeakReferencesTestProtectedWeakFixedArrayTest>>(TestFactoryImplVtable::<WeakReferencesTestProtectedWeakFixedArrayTest>::new_weak_references_test_protected_weak_fixed_array_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl WeakReferencesTestProtectedWeakFixedArrayTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::construct(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
        *(this as *mut *const rt::Table) =
            &raw const WEAK_REFERENCES_TEST_PROTECTED_WEAK_FIXED_ARRAY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::destroy(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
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
    pub base: WithContextMixinVtable<
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
    >,
}

impl WeakReferencesTestRegress7768Test {
    pub unsafe fn test_body(this: *mut Self) {
        if !(*V8_FLAGS.p()).incremental_marking.to_bool() {
            return;
        }
        rt::object!(
            allow_natives_syntax = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true)
        );
        rt::object!(no_turbo_inlining = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).turbo_inlining, false));
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithCppHeap,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>
            ))
        );
        // Create an optimized code which will contain a weak reference to another
        // function ("f"). The weak reference is the only reference to the function.
        WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::run_js_object(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>, c"function myfunc(f) { f(); } %PrepareFunctionForOptimization(myfunc); (function wrapper() {    function f() {}; myfunc(f); myfunc(f);    %OptimizeFunctionOnNextCall(myfunc); myfunc(f);    %ClearFunctionFeedback(wrapper);})(); %ClearFunctionFeedback(myfunc);".as_ptr());
        // Do marking steps; this will store the objects pointed by myfunc for later
        // processing.
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::simulate_incremental_marking(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin, true);
        // Deoptimize the code; now the pointers inside it will be replaced with
        // undefined, and the weak_objects_in_code is the only place pointing to the
        // function f.
        WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::run_js_object(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>, c"%DeoptimizeFunction(myfunc);".as_ptr());
        // The object pointed to by the weak reference won't be scavenged.
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_minor_gc(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        // Make sure the memory where it's stored is invalidated, so that we'll crash
        // if we try to access it.
        if !(*V8_FLAGS.p()).minor_ms.to_bool() {
            Heap::reduce_new_space_size_for_testing(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin));
        }
        MemoryAllocator::release_pooled_chunks_immediately(Heap::memory_allocator(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin)));
        // This used to crash when processing the dead weak reference.
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_major_gc(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
    }
}

pub static WEAK_REFERENCES_TEST_REGRESS7768_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_weak_references_test_regress7768_test_test_info() {
    *WEAK_REFERENCES_TEST_REGRESS7768_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWeakReferencesTestRegress7768Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"WeakReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"Regress7768".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 537);
            t_2.live()
        }, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_set_up_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 537), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_tear_down_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 537), UniquePtrWeakReferencesTestRegress7768Test::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<WeakReferencesTestRegress7768Test>>(TestFactoryImplVtable::<WeakReferencesTestRegress7768Test>::new_weak_references_test_regress7768_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl WeakReferencesTestRegress7768Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::construct(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
        *(this as *mut *const rt::Table) =
            &raw const WEAK_REFERENCES_TEST_REGRESS7768_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::destroy(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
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
    pub base: WithContextMixinVtable<
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
    >,
}

impl WeakReferencesTestPrototypeUsersBasicTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut array = Handle::<WeakArrayList>::with_object(<Tagged<WeakArrayList>>::from_tagged_read_only(ReadOnlyRoots::from_heap(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin)).empty_weak_array_list()), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>));
        // Add some objects into the array.
        let mut index: i32 = -1;
        let map = DirectHandle::<Map>::from_handle(Factory::new_contextful_map_for_current_context(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::factory_test_with_platform(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), instance_types::JS_OBJECT_TYPE, JSObject::HEADER_SIZE, ElementsKind::TERMINAL_FAST_ELEMENTS_KIND, 0, AllocationType::Map));
        array = PrototypeUsers::add(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
            ),
            array,
            map,
            &raw mut index,
        );
        let _cmp = cmp_eq_impl_13::<u32, i32>(
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::length(array.arrow().arrow())),
            index.wrapping_add(1),
        );
        rt::check!(_cmp, v8_fatal, c"array->length().value() == index + 1");
        check_eq!(index, 1, c"index == 1");
        let empty_index = index;
        PrototypeUsers::mark_slot_empty(array.deref(), empty_index);
        // Even though we have an empty slot, we still add to the end.
        let mut last_index = index;
        let mut old_capacity =
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::capacity(array.arrow().arrow()));
        while !WeakArrayList::is_full(array.arrow().arrow()) {
            let map =
                DirectHandle::<Map>::from_handle(
                    Factory::new_contextful_map_for_current_context(
                        WithInternalIsolateMixin::<
                            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                        >::factory_test_with_platform(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                            >,
                        ),
                        instance_types::JS_OBJECT_TYPE,
                        JSObject::HEADER_SIZE,
                        ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                        0,
                        AllocationType::Map,
                    ),
                );
            array = PrototypeUsers::add(
                WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                ),
                array,
                map,
                &raw mut index,
            );
            check_eq!(index, last_index.wrapping_add(1), c"index == last_index + 1");
            let _cmp = cmp_eq_impl_13::<u32, i32>(
                *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::length(array.arrow().arrow())),
                index.wrapping_add(1),
            );
            rt::check!(_cmp, v8_fatal, c"array->length().value() == index + 1");
            last_index = index;
        }
        // The next addition will fill the empty slot.
        let map = DirectHandle::<Map>::from_handle(Factory::new_contextful_map_for_current_context(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::factory_test_with_platform(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), instance_types::JS_OBJECT_TYPE, JSObject::HEADER_SIZE, ElementsKind::TERMINAL_FAST_ELEMENTS_KIND, 0, AllocationType::Map));
        array = PrototypeUsers::add(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
            ),
            array,
            map,
            &raw mut index,
        );
        check_eq!(index, empty_index, c"index == empty_index");
        // The next addition will make the array grow again.
        let map = DirectHandle::<Map>::from_handle(Factory::new_contextful_map_for_current_context(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::factory_test_with_platform(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), instance_types::JS_OBJECT_TYPE, JSObject::HEADER_SIZE, ElementsKind::TERMINAL_FAST_ELEMENTS_KIND, 0, AllocationType::Map));
        array = PrototypeUsers::add(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
            ),
            array,
            map,
            &raw mut index,
        );
        let _cmp = cmp_eq_impl_13::<u32, i32>(
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::length(array.arrow().arrow())),
            index.wrapping_add(1),
        );
        rt::check!(_cmp, v8_fatal, c"array->length().value() == index + 1");
        last_index = index;
        let _cmp = cmp_gt_impl_lhs_u32(
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::capacity(array.arrow().arrow())),
            old_capacity,
        );
        rt::check!(_cmp, v8_fatal, c"array->capacity().value() > old_capacity");
        // Make multiple slots empty.
        let empty_index1: i32 = 1;
        let empty_index2: i32 = 2;
        PrototypeUsers::mark_slot_empty(array.deref(), empty_index1);
        PrototypeUsers::mark_slot_empty(array.deref(), empty_index2);
        // Fill the array (still adding to the end)
        old_capacity =
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::capacity(array.arrow().arrow()));
        while !WeakArrayList::is_full(array.arrow().arrow()) {
            let map =
                DirectHandle::<Map>::from_handle(
                    Factory::new_contextful_map_for_current_context(
                        WithInternalIsolateMixin::<
                            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                        >::factory_test_with_platform(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                            >,
                        ),
                        instance_types::JS_OBJECT_TYPE,
                        JSObject::HEADER_SIZE,
                        ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                        0,
                        AllocationType::Map,
                    ),
                );
            array = PrototypeUsers::add(
                WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                ),
                array,
                map,
                &raw mut index,
            );
            check_eq!(index, last_index.wrapping_add(1), c"index == last_index + 1");
            let _cmp = cmp_eq_impl_13::<u32, i32>(
                *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::length(array.arrow().arrow())),
                index.wrapping_add(1),
            );
            rt::check!(_cmp, v8_fatal, c"array->length().value() == index + 1");
            last_index = index;
        }
        // Make sure we use the empty slots in (reverse) order.
        let map = DirectHandle::<Map>::from_handle(Factory::new_contextful_map_for_current_context(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::factory_test_with_platform(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), instance_types::JS_OBJECT_TYPE, JSObject::HEADER_SIZE, ElementsKind::TERMINAL_FAST_ELEMENTS_KIND, 0, AllocationType::Map));
        array = PrototypeUsers::add(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
            ),
            array,
            map,
            &raw mut index,
        );
        check_eq!(index, empty_index2, c"index == empty_index2");
        let map = DirectHandle::<Map>::from_handle(Factory::new_contextful_map_for_current_context(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::factory_test_with_platform(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), instance_types::JS_OBJECT_TYPE, JSObject::HEADER_SIZE, ElementsKind::TERMINAL_FAST_ELEMENTS_KIND, 0, AllocationType::Map));
        array = PrototypeUsers::add(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWeakReferencesTestPrototypeUsersBasicTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WeakReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"PrototypeUsersBasic".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 578);
            t_2.live()
        }, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_set_up_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 578), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_tear_down_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 578), UniquePtrWeakReferencesTestPrototypeUsersBasicTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<WeakReferencesTestPrototypeUsersBasicTest>>(TestFactoryImplVtable::<WeakReferencesTestPrototypeUsersBasicTest>::new_weak_references_test_prototype_users_basic_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl WeakReferencesTestPrototypeUsersBasicTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::construct(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
        *(this as *mut *const rt::Table) =
            &raw const WEAK_REFERENCES_TEST_PROTOTYPE_USERS_BASIC_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::destroy(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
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
    pub base: WithContextMixinVtable<
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
    >,
}

impl WeakReferencesTestPrototypeUsersCompactedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithCppHeap,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>
            ))
        );
        rt::object!(no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin)));
        let mut array = Handle::<WeakArrayList>::with_object(<Tagged<WeakArrayList>>::from_tagged_read_only(ReadOnlyRoots::from_heap(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin)).empty_weak_array_list()), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>));
        // Add some objects into the array.
        let mut index: i32 = -1;
        let map_cleared_by_user = DirectHandle::<Map>::from_handle(Factory::new_contextful_map_for_current_context(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::factory_test_with_platform(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), instance_types::JS_OBJECT_TYPE, JSObject::HEADER_SIZE, ElementsKind::TERMINAL_FAST_ELEMENTS_KIND, 0, AllocationType::Map));
        array = PrototypeUsers::add(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
            ),
            array,
            map_cleared_by_user,
            &raw mut index,
        );
        check_eq!(index, 1, c"index == 1");
        let live_map = DirectHandle::<Map>::from_handle(Factory::new_contextful_map_for_current_context(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::factory_test_with_platform(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), instance_types::JS_OBJECT_TYPE, JSObject::HEADER_SIZE, ElementsKind::TERMINAL_FAST_ELEMENTS_KIND, 0, AllocationType::Map));
        array = PrototypeUsers::add(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
            ),
            array,
            live_map,
            &raw mut index,
        );
        check_eq!(index, 2, c"index == 2");
        {
            rt::scoped!(
                HandleScope,
                inner_scope = HandleScope::new(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithCppHeap,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>
                ))
            );
            let soon_dead_map =
                DirectHandle::<Map>::from_handle(
                    Factory::new_contextful_map_for_current_context(
                        WithInternalIsolateMixin::<
                            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                        >::factory_test_with_platform(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                            >,
                        ),
                        instance_types::JS_OBJECT_TYPE,
                        JSObject::HEADER_SIZE,
                        ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                        0,
                        AllocationType::Map,
                    ),
                );
            array = PrototypeUsers::add(
                WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                ),
                array,
                soon_dead_map,
                &raw mut index,
            );
            check_eq!(index, 3, c"index == 3");
            array = HandleScope::close_and_escape::<WeakArrayList>(&raw mut inner_scope, array);
        }
        PrototypeUsers::mark_slot_empty(array.deref(), 1);
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_major_gc(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        check!(
            TaggedArrayBaseWeakArrayList::get_u32_2(array.arrow().arrow() as *const TaggedArrayBaseWeakArrayList, 3)
                .base
                .is_cleared(),
            c"array->get(3).IsCleared()"
        );
        let _cmp = cmp_eq_impl_13::<u32, i32>(
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::length(array.arrow().arrow())),
            3 + PrototypeUsers::FIRST_INDEX,
        );
        rt::check!(_cmp, v8_fatal, c"array->length().value() == 3 + PrototypeUsers::kFirstIndex");
        let new_array = PrototypeUsers::compact(DirectHandle::<WeakArrayList>::from_handle(array), WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin), Some(test_compact_callback_plain), AllocationType::Young);
        let _cmp = cmp_eq_impl_13::<u32, i32>(
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::length(new_array.arrow())),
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWeakReferencesTestPrototypeUsersCompactedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WeakReferencesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"PrototypeUsersCompacted".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 671);
            t_2.live()
        }, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_set_up_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 671), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_tear_down_case_or_suite(c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(), 671), UniquePtrWeakReferencesTestPrototypeUsersCompactedTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<WeakReferencesTestPrototypeUsersCompactedTest>>(TestFactoryImplVtable::<WeakReferencesTestPrototypeUsersCompactedTest>::new_weak_references_test_prototype_users_compacted_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl WeakReferencesTestPrototypeUsersCompactedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::construct(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
        *(this as *mut *const rt::Table) =
            &raw const WEAK_REFERENCES_TEST_PROTOTYPE_USERS_COMPACTED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::destroy(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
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
