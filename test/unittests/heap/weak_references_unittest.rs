// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/weak-references-unittest.cc

use crate::include::v8_persistent_handle::Global_Value;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::lib::variant::variant_Zone_ptr_AccountingAllocator_ptr;
use crate::src::api::api::Utils;
use crate::src::base::logging::{CmpEQImpl_i32_i32, V8_Fatal};
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::codegen::assembler::{AssemblerOptions, builtin_call_jump_mode};
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::x64::assembler_x64::Assembler;
use crate::src::common::globals::{AllocationHint, AllocationType, allocation_type};
use crate::src::copies::base::logging::{CmpEQImpl_6299, CmpEQImpl_u32_i32, CmpEQImpl_u32_u32, CmpGTImpl_u32_u32};
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_AssemblerBuffer;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handles::{
    DirectHandle_FixedArray, DirectHandle_LoadHandler, DirectHandle_Map, DirectHandle_Object,
    DirectHandle_TrustedFixedArray, DirectHandle_WeakArrayList, DirectHandle_WeakFixedArray, HandleScope, Handle_Code,
    Handle_HeapObject, Handle_LoadHandler, Handle_WeakArrayList,
};
use crate::src::handles::maybe_handles::MaybeObjectDirectHandle;
use crate::src::heap::factory::{Factory, Factory_CodeBuilder};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::heap::heap::{DisableConservativeStackScanningScopeForTesting, Heap};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::memory_allocator::MemoryAllocator;
use crate::src::heap::normal_page::NormalPage;
use crate::src::objects::casting::{Cast_FixedArray_HeapObject_Tagged, Cast_Smi_Object_Tagged};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::data_handler::DataHandler;
use crate::src::objects::elements_kind::TERMINAL_FAST_ELEMENTS_KIND;
use crate::src::objects::fixed_array::{
    TaggedArrayBase_0a70, TaggedArrayBase_FixedArray_Object, TaggedArrayBase_WeakArrayList_c721,
    TaggedArrayBase_WeakFixedArray_MaybeObject, WeakArrayList,
};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::{
    IsCode_Tagged_HeapObject, IsFixedArray_Tagged_HeapObject, IsWeakArrayList_Tagged_HeapObject,
    IsWeakFixedArray_Tagged_HeapObject,
};
use crate::src::objects::instance_type::JS_OBJECT_TYPE;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::maybe_object::kClearedWeakValue;
use crate::src::objects::object_predicates::IsSmi_0_usize;
use crate::src::objects::objects::UPDATE_WRITE_BARRIER;
use crate::src::objects::prototype_info::PrototypeUsers;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{
    MakeWeak_CodeWrapper, Tagged_8d14, Tagged_HeapObject, Tagged_MaybeObject, Tagged_Object, Tagged_Union_Smi_Cell,
    Tagged_WeakArrayList,
};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::test_::common::flag_utils::FlagScope_bool;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_716a_712_c716a, __Cr_unique_ptr_0b4b_10b4b, __Cr_unique_ptr_0e14_90e14,
    __Cr_unique_ptr_3b15_b22386bcee763b15, __Cr_unique_ptr_402a_5402a, __Cr_unique_ptr_cf6b_9cf6b, make_unique_04a0,
    make_unique_05fe, make_unique_2091, make_unique_24a9, make_unique_5292, make_unique_6bd9, make_unique_76d4,
    make_unique_7b44, make_unique_924b, make_unique_9d14, make_unique_afa6, make_unique_bdf2, make_unique_e0c2,
    make_unique_e0f0, make_unique_ee62, make_unique_ff39, unique_ptr_1229, unique_ptr_2715, unique_ptr_49bf,
    unique_ptr_51f9, unique_ptr_5d4a, unique_ptr_5eb5, unique_ptr_85f6, unique_ptr_c33f, unique_ptr_d089,
    unique_ptr_f0a7, unique_ptr_f8f3, unique_ptr_fb58,
};
use crate::test_::unittests::copies::src::base::logging::{
    CmpEQImpl_2d7f, CmpEQImpl_56be, CmpEQImpl_75be, CmpEQImpl_c039, CmpEQImpl_eb6b, CmpEQImpl_ed2b,
};
use crate::test_::unittests::copies::src::objects::tagged::{MakeWeak_FixedArray, MakeWeak_TrustedFixedArray};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_TestWithHeapInternalsAndContext, SuiteApiResolver_TestWithHeapInternalsAndContext,
};
use crate::test_::unittests::heap::heap_utils::{
    IsNewObjectInCorrectGeneration, ManualEvacuationCandidatesSelectionScope, ManualGCScope, TestWithHeapInternals,
};
use crate::test_::unittests::test_utils::{
    TestWithHeapInternalsAndContext, WithInternalIsolateMixin_091f, WithIsolateMixin_WithCppHeap_TestWithPlatform,
    WithIsolateScopeMixin_0583,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub unsafe fn CreateLoadHandlerForTest(factory: *mut Factory, allocation: AllocationType) -> Handle_LoadHandler {
    let result = Factory::NewLoadHandler(factory, 1, allocation);
    DataHandler::set_smi_handler(result.op_arrow().op_arrow() as *mut DataHandler, Smi::zero());
    DataHandler::set_validity_cell(
        result.op_arrow().op_arrow() as *mut DataHandler,
        Tagged_Union_Smi_Cell::new_Smi(Smi::zero()),
        UPDATE_WRITE_BARRIER,
    );
    DataHandler::set_data1(
        result.op_arrow().op_arrow() as *mut DataHandler,
        Tagged_MaybeObject::new_Smi(Smi::zero()),
        UPDATE_WRITE_BARRIER,
    );
    result
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTest_WeakReferencesBasic_Test {
    pub base: TestWithHeapInternalsAndContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTest_WeakReferencesBasic_Test_vtable {
    pub destroy: unsafe fn(*mut WeakReferencesTest_WeakReferencesBasic_Test),
    pub delete: unsafe fn(*mut WeakReferencesTest_WeakReferencesBasic_Test),
    pub SetUp: unsafe fn(*mut WeakReferencesTest_WeakReferencesBasic_Test),
    pub TearDown: unsafe fn(*mut WeakReferencesTest_WeakReferencesBasic_Test),
    pub TestBody: unsafe fn(*mut WeakReferencesTest_WeakReferencesBasic_Test),
    pub Setup: unsafe fn(*mut WeakReferencesTest_WeakReferencesBasic_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WeakReferencesTest_WeakReferencesBasic_Test_VTABLE: rt::Const<(
    rt::VTable<WeakReferencesTest_WeakReferencesBasic_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakReferencesTest_WeakReferencesBasic_Test_vtable {
        destroy: WeakReferencesTest_WeakReferencesBasic_Test::dtor,
        delete: |p0| unsafe {
            WeakReferencesTest_WeakReferencesBasic_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WeakReferencesTest_WeakReferencesBasic_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WeakReferencesTest_WeakReferencesBasic_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(
            &raw mut manual_gc_scope,
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
        );
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let mut no_stack_scanning = rt::room!(DisableConservativeStackScanningScopeForTesting);
        DisableConservativeStackScanningScopeForTesting::ctor(
            &raw mut no_stack_scanning,
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
        );
        let _no_stack_scanning = rt::guard(&raw mut no_stack_scanning);
        let lh = CreateLoadHandlerForTest(
            WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f),
            allocation_type::kYoung,
        );
        if !FlagValues::single_generation.to_bool() {
            rt::check!(
                HeapLayout::InYoungGeneration_Tagged_HeapObject(lh.op_deref().base),
                V8_Fatal,
                c"HeapLayout::InYoungGeneration(*lh)"
            );
        }
        let code_object = DataHandler::data1(lh.op_arrow().op_arrow() as *const DataHandler);
        rt::check!(IsSmi_0_usize(code_object.base), V8_Fatal, c"IsSmi(code_object)");
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        rt::check!(
            !HeapLayout::InYoungGeneration_Tagged_HeapObject(lh.op_deref().base),
            V8_Fatal,
            c"!HeapLayout::InYoungGeneration(*lh)"
        );
        let a_2 = DataHandler::data1(lh.op_arrow().op_arrow() as *const DataHandler);
        let _cmp: bool = CmpEQImpl_6299(code_object, a_2);
        rt::check!(_cmp, V8_Fatal, c"code_object == lh->data1()");
        {
            let _inner_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin_0583::i_isolate(
                this as *const WithIsolateScopeMixin_0583,
            )));
            // Create a new Code.
            rt::large!(assm, Assembler);
            Assembler::ctor_variant_Zone_ptr_AccountingAllocator_ptr_ref(
                assm,
                &variant_Zone_ptr_AccountingAllocator_ptr::new_2c4c(Isolate::allocator(
                    WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
                )),
                &AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: builtin_call_jump_mode::kAbsolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::code_comments.to_bool(),
                    is_wasm: false,
                },
                unique_ptr_AssemblerBuffer::new_default_delete_AssemblerBuffer_0(),
            );
            let _assm = rt::guard(assm);
            Assembler::nop(assm);
            let mut desc = CodeDesc::new();
            Assembler::GetCode(
                assm,
                WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
                &raw mut desc,
            );
            let code: Handle_Code = {
                let mut t_3 = rt::room!(Factory_CodeBuilder);
                Factory_CodeBuilder::ctor(
                    &raw mut t_3,
                    WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
                    &raw const desc,
                    code_kind::FOR_TESTING,
                );
                Factory_CodeBuilder::Build(&raw mut t_3)
            };
            rt::check!(IsCode_Tagged_HeapObject(code.op_deref().base), V8_Fatal, c"IsCode(*code)");
            // We cannot store the Code object itself into the tagged field as it will
            // be located outside of the main pointer compression cage when the sandbox
            // is enabled. So instead we use the Code's wrapper object.
            DataHandler::set_data1(
                lh.op_arrow().op_arrow() as *mut DataHandler,
                Tagged_MaybeObject::new_Weak_CodeWrapper(MakeWeak_CodeWrapper(Code::wrapper(
                    code.op_arrow().op_arrow(),
                ))),
                UPDATE_WRITE_BARRIER,
            );
            let mut code_wrapper_heap_object = Tagged_HeapObject::new();
            rt::check!(
                DataHandler::data1(lh.op_arrow().op_arrow() as *const DataHandler)
                    .base
                    .GetHeapObjectIfWeak(&raw mut code_wrapper_heap_object),
                V8_Fatal,
                c"lh->data1().GetHeapObjectIfWeak(&code_wrapper_heap_object)"
            );
            let _cmp = CmpEQImpl_75be(Code::wrapper(code.op_arrow().op_arrow()), code_wrapper_heap_object);
            rt::check!(_cmp, V8_Fatal, c"code->wrapper() == code_wrapper_heap_object");
            TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
            rt::check!(
                DataHandler::data1(lh.op_arrow().op_arrow() as *const DataHandler)
                    .base
                    .GetHeapObjectIfWeak(&raw mut code_wrapper_heap_object),
                V8_Fatal,
                c"lh->data1().GetHeapObjectIfWeak(&code_wrapper_heap_object)"
            );
            let _cmp = CmpEQImpl_75be(Code::wrapper(code.op_arrow().op_arrow()), code_wrapper_heap_object);
            rt::check!(_cmp, V8_Fatal, c"code->wrapper() == code_wrapper_heap_object");
        }
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        rt::check!(
            DataHandler::data1(lh.op_arrow().op_arrow() as *const DataHandler).base.IsCleared(),
            V8_Fatal,
            c"lh->data1().IsCleared()"
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const WeakReferencesTest_WeakReferencesBasic_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WeakReferencesTest_WeakReferencesBasic_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WeakReferencesTest_WeakReferencesBasic_Test_test_info_() {
    *WeakReferencesTest_WeakReferencesBasic_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5eb5);
        string::ctor_0(t_1.p(), c"WeakReferencesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WeakReferencesBasic".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    38,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                38,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                38,
            ),
            unique_ptr_5eb5::release({
                *t_4.p() = make_unique_e0c2();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WeakReferencesTest_WeakReferencesBasic_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTest_WeakReferencesOldToOld_Test {
    pub base: TestWithHeapInternalsAndContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTest_WeakReferencesOldToOld_Test_vtable {
    pub destroy: unsafe fn(*mut WeakReferencesTest_WeakReferencesOldToOld_Test),
    pub delete: unsafe fn(*mut WeakReferencesTest_WeakReferencesOldToOld_Test),
    pub SetUp: unsafe fn(*mut WeakReferencesTest_WeakReferencesOldToOld_Test),
    pub TearDown: unsafe fn(*mut WeakReferencesTest_WeakReferencesOldToOld_Test),
    pub TestBody: unsafe fn(*mut WeakReferencesTest_WeakReferencesOldToOld_Test),
    pub Setup:
        unsafe fn(*mut WeakReferencesTest_WeakReferencesOldToOld_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WeakReferencesTest_WeakReferencesOldToOld_Test_VTABLE: rt::Const<(
    rt::VTable<WeakReferencesTest_WeakReferencesOldToOld_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakReferencesTest_WeakReferencesOldToOld_Test_vtable {
        destroy: WeakReferencesTest_WeakReferencesOldToOld_Test::dtor,
        delete: |p0| unsafe {
            WeakReferencesTest_WeakReferencesOldToOld_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WeakReferencesTest_WeakReferencesOldToOld_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WeakReferencesTest_WeakReferencesOldToOld_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Like WeakReferencesBasic, but the updated weak slot is in the old space,
        // and referring to an old space object.
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(
            &raw mut manual_gc_scope,
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
        );
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let _manual_evacuation_candidate_selection_scope =
            rt::scoped(ManualEvacuationCandidatesSelectionScope::new(&raw mut manual_gc_scope));
        let lh = DirectHandle_LoadHandler::new_LoadHandler(CreateLoadHandlerForTest(
            WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f),
            allocation_type::kOld,
        ));
        rt::check!(
            Heap::InOldSpace(
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
                Tagged_Object::new_TaggedImpl_1_usize(lh.op_deref().base.base)
            ),
            V8_Fatal,
            c"heap()->InOldSpace(*lh)"
        );
        // Create a new FixedArray which the LoadHandler will point to.
        let fixed_array = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f)
                as *mut FactoryBase_Factory,
            1,
            allocation_type::kOld,
            AllocationHint::new(),
        ));
        rt::check!(
            Heap::InOldSpace(
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
                Tagged_Object::new_TaggedImpl_1_usize(fixed_array.op_deref().base.base)
            ),
            V8_Fatal,
            c"heap()->InOldSpace(*fixed_array)"
        );
        DataHandler::set_data1(
            lh.op_arrow().op_arrow().op_arrow() as *mut DataHandler,
            Tagged_MaybeObject::new_Weak_FixedArray(MakeWeak_FixedArray(fixed_array.op_deref())),
            UPDATE_WRITE_BARRIER,
        );
        let page_before_gc = NormalPage::FromHeapObject(fixed_array.op_deref().base);
        TestWithHeapInternals::ForceEvacuationCandidate(this as *mut TestWithHeapInternals, page_before_gc);
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        rt::check!(
            Heap::InOldSpace(
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
                Tagged_Object::new_TaggedImpl_1_usize(fixed_array.op_deref().base.base)
            ),
            V8_Fatal,
            c"heap()->InOldSpace(*fixed_array)"
        );
        let mut heap_object = Tagged_HeapObject::new();
        rt::check!(
            DataHandler::data1(lh.op_arrow().op_arrow().op_arrow() as *const DataHandler)
                .base
                .GetHeapObjectIfWeak(&raw mut heap_object),
            V8_Fatal,
            c"lh->data1().GetHeapObjectIfWeak(&heap_object)"
        );
        let _cmp = CmpEQImpl_2d7f(heap_object, fixed_array.op_deref());
        rt::check!(_cmp, V8_Fatal, c"heap_object == *fixed_array");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const WeakReferencesTest_WeakReferencesOldToOld_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WeakReferencesTest_WeakReferencesOldToOld_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WeakReferencesTest_WeakReferencesOldToOld_Test_test_info_() {
    *WeakReferencesTest_WeakReferencesOldToOld_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_402a_5402a);
        string::ctor_0(t_1.p(), c"WeakReferencesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WeakReferencesOldToOld".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    82,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                82,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                82,
            ),
            __Cr_unique_ptr_402a_5402a::release({
                *t_4.p() = make_unique_04a0();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WeakReferencesTest_WeakReferencesOldToOld_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTest_WeakReferencesOldToNew_Test {
    pub base: TestWithHeapInternalsAndContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTest_WeakReferencesOldToNew_Test_vtable {
    pub destroy: unsafe fn(*mut WeakReferencesTest_WeakReferencesOldToNew_Test),
    pub delete: unsafe fn(*mut WeakReferencesTest_WeakReferencesOldToNew_Test),
    pub SetUp: unsafe fn(*mut WeakReferencesTest_WeakReferencesOldToNew_Test),
    pub TearDown: unsafe fn(*mut WeakReferencesTest_WeakReferencesOldToNew_Test),
    pub TestBody: unsafe fn(*mut WeakReferencesTest_WeakReferencesOldToNew_Test),
    pub Setup:
        unsafe fn(*mut WeakReferencesTest_WeakReferencesOldToNew_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WeakReferencesTest_WeakReferencesOldToNew_Test_VTABLE: rt::Const<(
    rt::VTable<WeakReferencesTest_WeakReferencesOldToNew_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakReferencesTest_WeakReferencesOldToNew_Test_vtable {
        destroy: WeakReferencesTest_WeakReferencesOldToNew_Test::dtor,
        delete: |p0| unsafe {
            WeakReferencesTest_WeakReferencesOldToNew_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WeakReferencesTest_WeakReferencesOldToNew_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WeakReferencesTest_WeakReferencesOldToNew_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Like WeakReferencesBasic, but the updated weak slot is in the old space,
        // and referring to an new space object.
        if FlagValues::single_generation.to_bool() {
            return;
        }
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(
            &raw mut manual_gc_scope,
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
        );
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let lh = DirectHandle_LoadHandler::new_LoadHandler(CreateLoadHandlerForTest(
            WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f),
            allocation_type::kOld,
        ));
        rt::check!(
            Heap::InOldSpace(
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
                Tagged_Object::new_TaggedImpl_1_usize(lh.op_deref().base.base)
            ),
            V8_Fatal,
            c"heap()->InOldSpace(*lh)"
        );
        // Create a new FixedArray which the LoadHandler will point to.
        let fixed_array = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f)
                as *mut FactoryBase_Factory,
            1,
            allocation_type::kYoung,
            AllocationHint::new(),
        ));
        rt::check!(
            HeapLayout::InYoungGeneration_Tagged_HeapObject(fixed_array.op_deref().base),
            V8_Fatal,
            c"HeapLayout::InYoungGeneration(*fixed_array)"
        );
        DataHandler::set_data1(
            lh.op_arrow().op_arrow().op_arrow() as *mut DataHandler,
            Tagged_MaybeObject::new_Weak_FixedArray(MakeWeak_FixedArray(fixed_array.op_deref())),
            UPDATE_WRITE_BARRIER,
        );
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        let mut heap_object = Tagged_HeapObject::new();
        rt::check!(
            DataHandler::data1(lh.op_arrow().op_arrow().op_arrow() as *const DataHandler)
                .base
                .GetHeapObjectIfWeak(&raw mut heap_object),
            V8_Fatal,
            c"lh->data1().GetHeapObjectIfWeak(&heap_object)"
        );
        let _cmp = CmpEQImpl_2d7f(heap_object, fixed_array.op_deref());
        rt::check!(_cmp, V8_Fatal, c"heap_object == *fixed_array");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const WeakReferencesTest_WeakReferencesOldToNew_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WeakReferencesTest_WeakReferencesOldToNew_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WeakReferencesTest_WeakReferencesOldToNew_Test_test_info_() {
    *WeakReferencesTest_WeakReferencesOldToNew_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_85f6);
        string::ctor_0(t_1.p(), c"WeakReferencesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WeakReferencesOldToNew".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    109,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                109,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                109,
            ),
            unique_ptr_85f6::release({
                *t_4.p() = make_unique_ee62();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WeakReferencesTest_WeakReferencesOldToNew_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTest_WeakReferencesOldToNewScavenged_Test {
    pub base: TestWithHeapInternalsAndContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTest_WeakReferencesOldToNewScavenged_Test_vtable {
    pub destroy: unsafe fn(*mut WeakReferencesTest_WeakReferencesOldToNewScavenged_Test),
    pub delete: unsafe fn(*mut WeakReferencesTest_WeakReferencesOldToNewScavenged_Test),
    pub SetUp: unsafe fn(*mut WeakReferencesTest_WeakReferencesOldToNewScavenged_Test),
    pub TearDown: unsafe fn(*mut WeakReferencesTest_WeakReferencesOldToNewScavenged_Test),
    pub TestBody: unsafe fn(*mut WeakReferencesTest_WeakReferencesOldToNewScavenged_Test),
    pub Setup: unsafe fn(
        *mut WeakReferencesTest_WeakReferencesOldToNewScavenged_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WeakReferencesTest_WeakReferencesOldToNewScavenged_Test_VTABLE: rt::Const<(
    rt::VTable<WeakReferencesTest_WeakReferencesOldToNewScavenged_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakReferencesTest_WeakReferencesOldToNewScavenged_Test_vtable {
        destroy: WeakReferencesTest_WeakReferencesOldToNewScavenged_Test::dtor,
        delete: |p0| unsafe {
            WeakReferencesTest_WeakReferencesOldToNewScavenged_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WeakReferencesTest_WeakReferencesOldToNewScavenged_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WeakReferencesTest_WeakReferencesOldToNewScavenged_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        if FlagValues::single_generation.to_bool() {
            return;
        }
        // Like WeakReferencesBasic, but the updated weak slot is in the old space,
        // and referring to an new space object, which is then scavenged.
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(
            &raw mut manual_gc_scope,
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
        );
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let lh = DirectHandle_LoadHandler::new_LoadHandler(CreateLoadHandlerForTest(
            WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f),
            allocation_type::kOld,
        ));
        rt::check!(
            Heap::InOldSpace(
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
                Tagged_Object::new_TaggedImpl_1_usize(lh.op_deref().base.base)
            ),
            V8_Fatal,
            c"heap()->InOldSpace(*lh)"
        );
        // Create a new FixedArray which the LoadHandler will point to.
        let fixed_array = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f)
                as *mut FactoryBase_Factory,
            1,
            allocation_type::kYoung,
            AllocationHint::new(),
        ));
        rt::check!(
            HeapLayout::InYoungGeneration_Tagged_HeapObject(fixed_array.op_deref().base),
            V8_Fatal,
            c"HeapLayout::InYoungGeneration(*fixed_array)"
        );
        DataHandler::set_data1(
            lh.op_arrow().op_arrow().op_arrow() as *mut DataHandler,
            Tagged_MaybeObject::new_Weak_FixedArray(MakeWeak_FixedArray(fixed_array.op_deref())),
            UPDATE_WRITE_BARRIER,
        );
        TestWithHeapInternals::InvokeMinorGC(this as *mut TestWithHeapInternals);
        let mut heap_object = Tagged_HeapObject::new();
        rt::check!(
            DataHandler::data1(lh.op_arrow().op_arrow().op_arrow() as *const DataHandler)
                .base
                .GetHeapObjectIfWeak(&raw mut heap_object),
            V8_Fatal,
            c"lh->data1().GetHeapObjectIfWeak(&heap_object)"
        );
        let _cmp = CmpEQImpl_2d7f(heap_object, fixed_array.op_deref());
        rt::check!(_cmp, V8_Fatal, c"heap_object == *fixed_array");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const WeakReferencesTest_WeakReferencesOldToNewScavenged_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WeakReferencesTest_WeakReferencesOldToNewScavenged_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WeakReferencesTest_WeakReferencesOldToNewScavenged_Test_test_info_() {
    *WeakReferencesTest_WeakReferencesOldToNewScavenged_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1229);
        string::ctor_0(t_1.p(), c"WeakReferencesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WeakReferencesOldToNewScavenged".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    131,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                131,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                131,
            ),
            unique_ptr_1229::release({
                *t_4.p() = make_unique_24a9();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WeakReferencesTest_WeakReferencesOldToNewScavenged_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTest_WeakReferencesOldToCleared_Test {
    pub base: TestWithHeapInternalsAndContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTest_WeakReferencesOldToCleared_Test_vtable {
    pub destroy: unsafe fn(*mut WeakReferencesTest_WeakReferencesOldToCleared_Test),
    pub delete: unsafe fn(*mut WeakReferencesTest_WeakReferencesOldToCleared_Test),
    pub SetUp: unsafe fn(*mut WeakReferencesTest_WeakReferencesOldToCleared_Test),
    pub TearDown: unsafe fn(*mut WeakReferencesTest_WeakReferencesOldToCleared_Test),
    pub TestBody: unsafe fn(*mut WeakReferencesTest_WeakReferencesOldToCleared_Test),
    pub Setup:
        unsafe fn(*mut WeakReferencesTest_WeakReferencesOldToCleared_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WeakReferencesTest_WeakReferencesOldToCleared_Test_VTABLE: rt::Const<(
    rt::VTable<WeakReferencesTest_WeakReferencesOldToCleared_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakReferencesTest_WeakReferencesOldToCleared_Test_vtable {
        destroy: WeakReferencesTest_WeakReferencesOldToCleared_Test::dtor,
        delete: |p0| unsafe {
            WeakReferencesTest_WeakReferencesOldToCleared_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WeakReferencesTest_WeakReferencesOldToCleared_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WeakReferencesTest_WeakReferencesOldToCleared_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Like WeakReferencesBasic, but the updated weak slot is in the old space,
        // and is cleared.
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(
            &raw mut manual_gc_scope,
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
        );
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let _manual_evacuation_candidate_selection_scope =
            rt::scoped(ManualEvacuationCandidatesSelectionScope::new(&raw mut manual_gc_scope));
        let lh = DirectHandle_LoadHandler::new_LoadHandler(CreateLoadHandlerForTest(
            WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f),
            allocation_type::kOld,
        ));
        rt::check!(
            Heap::InOldSpace(
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
                Tagged_Object::new_TaggedImpl_1_usize(lh.op_deref().base.base)
            ),
            V8_Fatal,
            c"heap()->InOldSpace(*lh)"
        );
        DataHandler::set_data1(
            lh.op_arrow().op_arrow().op_arrow() as *mut DataHandler,
            Tagged_MaybeObject::new_ClearedWeakValue(kClearedWeakValue),
            UPDATE_WRITE_BARRIER,
        );
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        rt::check!(
            DataHandler::data1(lh.op_arrow().op_arrow().op_arrow() as *const DataHandler).base.IsCleared(),
            V8_Fatal,
            c"lh->data1().IsCleared()"
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const WeakReferencesTest_WeakReferencesOldToCleared_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WeakReferencesTest_WeakReferencesOldToCleared_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WeakReferencesTest_WeakReferencesOldToCleared_Test_test_info_() {
    *WeakReferencesTest_WeakReferencesOldToCleared_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_0e14_90e14);
        string::ctor_0(t_1.p(), c"WeakReferencesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WeakReferencesOldToCleared".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    153,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                153,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                153,
            ),
            __Cr_unique_ptr_0e14_90e14::release({
                *t_4.p() = make_unique_2091();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WeakReferencesTest_WeakReferencesOldToCleared_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTest_ObjectWithWeakFieldDies_Test {
    pub base: TestWithHeapInternalsAndContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTest_ObjectWithWeakFieldDies_Test_vtable {
    pub destroy: unsafe fn(*mut WeakReferencesTest_ObjectWithWeakFieldDies_Test),
    pub delete: unsafe fn(*mut WeakReferencesTest_ObjectWithWeakFieldDies_Test),
    pub SetUp: unsafe fn(*mut WeakReferencesTest_ObjectWithWeakFieldDies_Test),
    pub TearDown: unsafe fn(*mut WeakReferencesTest_ObjectWithWeakFieldDies_Test),
    pub TestBody: unsafe fn(*mut WeakReferencesTest_ObjectWithWeakFieldDies_Test),
    pub Setup:
        unsafe fn(*mut WeakReferencesTest_ObjectWithWeakFieldDies_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WeakReferencesTest_ObjectWithWeakFieldDies_Test_VTABLE: rt::Const<(
    rt::VTable<WeakReferencesTest_ObjectWithWeakFieldDies_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakReferencesTest_ObjectWithWeakFieldDies_Test_vtable {
        destroy: WeakReferencesTest_ObjectWithWeakFieldDies_Test::dtor,
        delete: |p0| unsafe {
            WeakReferencesTest_ObjectWithWeakFieldDies_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WeakReferencesTest_ObjectWithWeakFieldDies_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WeakReferencesTest_ObjectWithWeakFieldDies_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).incremental_marking.to_bool() {
            return;
        }
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(
            &raw mut manual_gc_scope,
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
        );
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        {
            let _outer_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin_0583::i_isolate(
                this as *const WithIsolateScopeMixin_0583,
            )));
            let lh = DirectHandle_LoadHandler::new_LoadHandler(CreateLoadHandlerForTest(
                WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f),
                allocation_type::kYoung,
            ));
            rt::check!(
                IsNewObjectInCorrectGeneration(lh.op_deref().base),
                V8_Fatal,
                c"IsNewObjectInCorrectGeneration(*lh)"
            );
            {
                let _inner_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin_0583::i_isolate(
                    this as *const WithIsolateScopeMixin_0583,
                )));
                // Create a new FixedArray which the LoadHandler will point to.
                let fixed_array = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
                    WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f)
                        as *mut FactoryBase_Factory,
                    1,
                    allocation_type::kYoung,
                    AllocationHint::new(),
                ));
                rt::check!(
                    IsNewObjectInCorrectGeneration(fixed_array.op_deref().base),
                    V8_Fatal,
                    c"IsNewObjectInCorrectGeneration(*fixed_array)"
                );
                DataHandler::set_data1(
                    lh.op_arrow().op_arrow().op_arrow() as *mut DataHandler,
                    Tagged_MaybeObject::new_Weak_FixedArray(MakeWeak_FixedArray(fixed_array.op_deref())),
                    UPDATE_WRITE_BARRIER,
                );
            }
            // Do marking steps; this will store *lh into the list for later processing
            // (since it points to a white object).
            TestWithHeapInternals::SimulateIncrementalMarking(this as *mut TestWithHeapInternals, true);
        }
        // lh will die
        TestWithHeapInternals::InvokeMinorGC(this as *mut TestWithHeapInternals);
        // This used to crash when processing the dead weak reference.
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const WeakReferencesTest_ObjectWithWeakFieldDies_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WeakReferencesTest_ObjectWithWeakFieldDies_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WeakReferencesTest_ObjectWithWeakFieldDies_Test_test_info_() {
    *WeakReferencesTest_ObjectWithWeakFieldDies_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_49bf);
        string::ctor_0(t_1.p(), c"WeakReferencesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ObjectWithWeakFieldDies".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    169,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                169,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                169,
            ),
            unique_ptr_49bf::release({
                *t_4.p() = make_unique_5292();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WeakReferencesTest_ObjectWithWeakFieldDies_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTest_ObjectWithWeakReferencePromoted_Test {
    pub base: TestWithHeapInternalsAndContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTest_ObjectWithWeakReferencePromoted_Test_vtable {
    pub destroy: unsafe fn(*mut WeakReferencesTest_ObjectWithWeakReferencePromoted_Test),
    pub delete: unsafe fn(*mut WeakReferencesTest_ObjectWithWeakReferencePromoted_Test),
    pub SetUp: unsafe fn(*mut WeakReferencesTest_ObjectWithWeakReferencePromoted_Test),
    pub TearDown: unsafe fn(*mut WeakReferencesTest_ObjectWithWeakReferencePromoted_Test),
    pub TestBody: unsafe fn(*mut WeakReferencesTest_ObjectWithWeakReferencePromoted_Test),
    pub Setup: unsafe fn(
        *mut WeakReferencesTest_ObjectWithWeakReferencePromoted_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WeakReferencesTest_ObjectWithWeakReferencePromoted_Test_VTABLE: rt::Const<(
    rt::VTable<WeakReferencesTest_ObjectWithWeakReferencePromoted_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakReferencesTest_ObjectWithWeakReferencePromoted_Test_vtable {
        destroy: WeakReferencesTest_ObjectWithWeakReferencePromoted_Test::dtor,
        delete: |p0| unsafe {
            WeakReferencesTest_ObjectWithWeakReferencePromoted_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WeakReferencesTest_ObjectWithWeakReferencePromoted_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WeakReferencesTest_ObjectWithWeakReferencePromoted_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        if FlagValues::single_generation.to_bool() {
            return;
        }
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(
            &raw mut manual_gc_scope,
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
        );
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let lh = DirectHandle_LoadHandler::new_LoadHandler(CreateLoadHandlerForTest(
            WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f),
            allocation_type::kYoung,
        ));
        rt::check!(
            HeapLayout::InYoungGeneration_Tagged_HeapObject(lh.op_deref().base),
            V8_Fatal,
            c"HeapLayout::InYoungGeneration(*lh)"
        );
        // Create a new FixedArray which the LoadHandler will point to.
        let fixed_array = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f)
                as *mut FactoryBase_Factory,
            1,
            allocation_type::kYoung,
            AllocationHint::new(),
        ));
        rt::check!(
            HeapLayout::InYoungGeneration_Tagged_HeapObject(fixed_array.op_deref().base),
            V8_Fatal,
            c"HeapLayout::InYoungGeneration(*fixed_array)"
        );
        DataHandler::set_data1(
            lh.op_arrow().op_arrow().op_arrow() as *mut DataHandler,
            Tagged_MaybeObject::new_Weak_FixedArray(MakeWeak_FixedArray(fixed_array.op_deref())),
            UPDATE_WRITE_BARRIER,
        );
        TestWithHeapInternals::EmptyNewSpaceUsingGC(this as *mut TestWithHeapInternals);
        rt::check!(
            Heap::InOldSpace(
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
                Tagged_Object::new_TaggedImpl_1_usize(lh.op_deref().base.base)
            ),
            V8_Fatal,
            c"heap()->InOldSpace(*lh)"
        );
        rt::check!(
            Heap::InOldSpace(
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
                Tagged_Object::new_TaggedImpl_1_usize(fixed_array.op_deref().base.base)
            ),
            V8_Fatal,
            c"heap()->InOldSpace(*fixed_array)"
        );
        let mut heap_object = Tagged_HeapObject::new();
        rt::check!(
            DataHandler::data1(lh.op_arrow().op_arrow().op_arrow() as *const DataHandler)
                .base
                .GetHeapObjectIfWeak(&raw mut heap_object),
            V8_Fatal,
            c"lh->data1().GetHeapObjectIfWeak(&heap_object)"
        );
        let _cmp = CmpEQImpl_2d7f(heap_object, fixed_array.op_deref());
        rt::check!(_cmp, V8_Fatal, c"heap_object == *fixed_array");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const WeakReferencesTest_ObjectWithWeakReferencePromoted_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WeakReferencesTest_ObjectWithWeakReferencePromoted_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WeakReferencesTest_ObjectWithWeakReferencePromoted_Test_test_info_() {
    *WeakReferencesTest_ObjectWithWeakReferencePromoted_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5d4a);
        string::ctor_0(t_1.p(), c"WeakReferencesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ObjectWithWeakReferencePromoted".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    201,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                201,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                201,
            ),
            unique_ptr_5d4a::release({
                *t_4.p() = make_unique_05fe();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WeakReferencesTest_ObjectWithWeakReferencePromoted_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTest_ObjectWithClearedWeakReferencePromoted_Test {
    pub base: TestWithHeapInternalsAndContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTest_ObjectWithClearedWeakReferencePromoted_Test_vtable {
    pub destroy: unsafe fn(*mut WeakReferencesTest_ObjectWithClearedWeakReferencePromoted_Test),
    pub delete: unsafe fn(*mut WeakReferencesTest_ObjectWithClearedWeakReferencePromoted_Test),
    pub SetUp: unsafe fn(*mut WeakReferencesTest_ObjectWithClearedWeakReferencePromoted_Test),
    pub TearDown: unsafe fn(*mut WeakReferencesTest_ObjectWithClearedWeakReferencePromoted_Test),
    pub TestBody: unsafe fn(*mut WeakReferencesTest_ObjectWithClearedWeakReferencePromoted_Test),
    pub Setup: unsafe fn(
        *mut WeakReferencesTest_ObjectWithClearedWeakReferencePromoted_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WeakReferencesTest_ObjectWithClearedWeakReferencePromoted_Test_VTABLE: rt::Const<(
    rt::VTable<WeakReferencesTest_ObjectWithClearedWeakReferencePromoted_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakReferencesTest_ObjectWithClearedWeakReferencePromoted_Test_vtable {
        destroy: WeakReferencesTest_ObjectWithClearedWeakReferencePromoted_Test::dtor,
        delete: |p0| unsafe {
            WeakReferencesTest_ObjectWithClearedWeakReferencePromoted_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WeakReferencesTest_ObjectWithClearedWeakReferencePromoted_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WeakReferencesTest_ObjectWithClearedWeakReferencePromoted_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        if FlagValues::single_generation.to_bool() || (*v8_flags.p()).stress_incremental_marking.to_bool() {
            return;
        }
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(
            &raw mut manual_gc_scope,
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
        );
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let lh = DirectHandle_LoadHandler::new_LoadHandler(CreateLoadHandlerForTest(
            WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f),
            allocation_type::kYoung,
        ));
        rt::check!(
            HeapLayout::InYoungGeneration_Tagged_HeapObject(lh.op_deref().base),
            V8_Fatal,
            c"HeapLayout::InYoungGeneration(*lh)"
        );
        DataHandler::set_data1(
            lh.op_arrow().op_arrow().op_arrow() as *mut DataHandler,
            Tagged_MaybeObject::new_ClearedWeakValue(kClearedWeakValue),
            UPDATE_WRITE_BARRIER,
        );
        TestWithHeapInternals::EmptyNewSpaceUsingGC(this as *mut TestWithHeapInternals);
        rt::check!(
            Heap::InOldSpace(
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
                Tagged_Object::new_TaggedImpl_1_usize(lh.op_deref().base.base)
            ),
            V8_Fatal,
            c"heap()->InOldSpace(*lh)"
        );
        rt::check!(
            DataHandler::data1(lh.op_arrow().op_arrow().op_arrow() as *const DataHandler).base.IsCleared(),
            V8_Fatal,
            c"lh->data1().IsCleared()"
        );
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        rt::check!(
            DataHandler::data1(lh.op_arrow().op_arrow().op_arrow() as *const DataHandler).base.IsCleared(),
            V8_Fatal,
            c"lh->data1().IsCleared()"
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const WeakReferencesTest_ObjectWithClearedWeakReferencePromoted_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static WeakReferencesTest_ObjectWithClearedWeakReferencePromoted_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WeakReferencesTest_ObjectWithClearedWeakReferencePromoted_Test_test_info_() {
    *WeakReferencesTest_ObjectWithClearedWeakReferencePromoted_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fb58);
        string::ctor_0(t_1.p(), c"WeakReferencesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ObjectWithClearedWeakReferencePromoted".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    222,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                222,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                222,
            ),
            unique_ptr_fb58::release({
                *t_4.p() = __Cr_make_unique_716a_712_c716a();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WeakReferencesTest_ObjectWithClearedWeakReferencePromoted_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTest_WeakReferenceWriteBarrier_Test {
    pub base: TestWithHeapInternalsAndContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTest_WeakReferenceWriteBarrier_Test_vtable {
    pub destroy: unsafe fn(*mut WeakReferencesTest_WeakReferenceWriteBarrier_Test),
    pub delete: unsafe fn(*mut WeakReferencesTest_WeakReferenceWriteBarrier_Test),
    pub SetUp: unsafe fn(*mut WeakReferencesTest_WeakReferenceWriteBarrier_Test),
    pub TearDown: unsafe fn(*mut WeakReferencesTest_WeakReferenceWriteBarrier_Test),
    pub TestBody: unsafe fn(*mut WeakReferencesTest_WeakReferenceWriteBarrier_Test),
    pub Setup:
        unsafe fn(*mut WeakReferencesTest_WeakReferenceWriteBarrier_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WeakReferencesTest_WeakReferenceWriteBarrier_Test_VTABLE: rt::Const<(
    rt::VTable<WeakReferencesTest_WeakReferenceWriteBarrier_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakReferencesTest_WeakReferenceWriteBarrier_Test_vtable {
        destroy: WeakReferencesTest_WeakReferenceWriteBarrier_Test::dtor,
        delete: |p0| unsafe {
            WeakReferencesTest_WeakReferenceWriteBarrier_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WeakReferencesTest_WeakReferenceWriteBarrier_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WeakReferencesTest_WeakReferenceWriteBarrier_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).incremental_marking.to_bool() {
            return;
        }
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(
            &raw mut manual_gc_scope,
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
        );
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let lh = DirectHandle_LoadHandler::new_LoadHandler(CreateLoadHandlerForTest(
            WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f),
            allocation_type::kYoung,
        ));
        rt::check!(
            IsNewObjectInCorrectGeneration(lh.op_deref().base),
            V8_Fatal,
            c"IsNewObjectInCorrectGeneration(*lh)"
        );
        let _global_lh = rt::scoped(Global_Value::new_Value(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            Utils::ToLocal_DirectHandle_Object(DirectHandle_Object::new_LoadHandler(lh)),
        ));
        {
            let _inner_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin_0583::i_isolate(
                this as *const WithIsolateScopeMixin_0583,
            )));
            // Create a new FixedArray which the LoadHandler will point to.
            let fixed_array1 = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
                WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f)
                    as *mut FactoryBase_Factory,
                1,
                allocation_type::kYoung,
                AllocationHint::new(),
            ));
            rt::check!(
                IsNewObjectInCorrectGeneration(fixed_array1.op_deref().base),
                V8_Fatal,
                c"IsNewObjectInCorrectGeneration(*fixed_array1)"
            );
            DataHandler::set_data1(
                lh.op_arrow().op_arrow().op_arrow() as *mut DataHandler,
                Tagged_MaybeObject::new_Weak_FixedArray(MakeWeak_FixedArray(fixed_array1.op_deref())),
                UPDATE_WRITE_BARRIER,
            );
            TestWithHeapInternals::SimulateIncrementalMarking(this as *mut TestWithHeapInternals, true);
            let fixed_array2 = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
                WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f)
                    as *mut FactoryBase_Factory,
                1,
                allocation_type::kYoung,
                AllocationHint::new(),
            ));
            rt::check!(
                IsNewObjectInCorrectGeneration(fixed_array2.op_deref().base),
                V8_Fatal,
                c"IsNewObjectInCorrectGeneration(*fixed_array2)"
            );
            // This write will trigger the write barrier.
            DataHandler::set_data1(
                lh.op_arrow().op_arrow().op_arrow() as *mut DataHandler,
                Tagged_MaybeObject::new_Weak_FixedArray(MakeWeak_FixedArray(fixed_array2.op_deref())),
                UPDATE_WRITE_BARRIER,
            );
        }
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        rt::check!(
            DataHandler::data1(lh.op_arrow().op_arrow().op_arrow() as *const DataHandler).base.IsWeak(),
            V8_Fatal,
            c"lh->data1().IsWeak()"
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const WeakReferencesTest_WeakReferenceWriteBarrier_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WeakReferencesTest_WeakReferenceWriteBarrier_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WeakReferencesTest_WeakReferenceWriteBarrier_Test_test_info_() {
    *WeakReferencesTest_WeakReferenceWriteBarrier_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d089);
        string::ctor_0(t_1.p(), c"WeakReferencesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WeakReferenceWriteBarrier".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    239,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                239,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                239,
            ),
            unique_ptr_d089::release({
                *t_4.p() = make_unique_ff39();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WeakReferencesTest_WeakReferenceWriteBarrier_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTest_EmptyWeakArray_Test {
    pub base: TestWithHeapInternalsAndContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTest_EmptyWeakArray_Test_vtable {
    pub destroy: unsafe fn(*mut WeakReferencesTest_EmptyWeakArray_Test),
    pub delete: unsafe fn(*mut WeakReferencesTest_EmptyWeakArray_Test),
    pub SetUp: unsafe fn(*mut WeakReferencesTest_EmptyWeakArray_Test),
    pub TearDown: unsafe fn(*mut WeakReferencesTest_EmptyWeakArray_Test),
    pub TestBody: unsafe fn(*mut WeakReferencesTest_EmptyWeakArray_Test),
    pub Setup: unsafe fn(*mut WeakReferencesTest_EmptyWeakArray_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WeakReferencesTest_EmptyWeakArray_Test_VTABLE: rt::Const<(
    rt::VTable<WeakReferencesTest_EmptyWeakArray_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakReferencesTest_EmptyWeakArray_Test_vtable {
        destroy: WeakReferencesTest_EmptyWeakArray_Test::dtor,
        delete: |p0| unsafe {
            WeakReferencesTest_EmptyWeakArray_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WeakReferencesTest_EmptyWeakArray_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WeakReferencesTest_EmptyWeakArray_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let array = DirectHandle_WeakFixedArray::new_WeakFixedArray(FactoryBase_Factory::empty_weak_fixed_array(
            WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f)
                as *mut FactoryBase_Factory,
        ));
        rt::check!(IsWeakFixedArray_Tagged_HeapObject(array.op_deref().base), V8_Fatal, c"IsWeakFixedArray(*array)");
        rt::check!(!IsFixedArray_Tagged_HeapObject(array.op_deref().base), V8_Fatal, c"!IsFixedArray(*array)");
        let _cmp = CmpEQImpl_u32_u32(
            *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::length(
                &raw const (*array.op_arrow().op_arrow().op_arrow()).base.base,
            )),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"array->length().value() == 0u");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const WeakReferencesTest_EmptyWeakArray_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WeakReferencesTest_EmptyWeakArray_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WeakReferencesTest_EmptyWeakArray_Test_test_info_() {
    *WeakReferencesTest_EmptyWeakArray_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f0a7);
        string::ctor_0(t_1.p(), c"WeakReferencesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EmptyWeakArray".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    273,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                273,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                273,
            ),
            unique_ptr_f0a7::release({
                *t_4.p() = make_unique_924b();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WeakReferencesTest_EmptyWeakArray_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTest_WeakArraysBasic_Test {
    pub base: TestWithHeapInternalsAndContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTest_WeakArraysBasic_Test_vtable {
    pub destroy: unsafe fn(*mut WeakReferencesTest_WeakArraysBasic_Test),
    pub delete: unsafe fn(*mut WeakReferencesTest_WeakArraysBasic_Test),
    pub SetUp: unsafe fn(*mut WeakReferencesTest_WeakArraysBasic_Test),
    pub TearDown: unsafe fn(*mut WeakReferencesTest_WeakArraysBasic_Test),
    pub TestBody: unsafe fn(*mut WeakReferencesTest_WeakArraysBasic_Test),
    pub Setup: unsafe fn(*mut WeakReferencesTest_WeakArraysBasic_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WeakReferencesTest_WeakArraysBasic_Test_VTABLE: rt::Const<(
    rt::VTable<WeakReferencesTest_WeakArraysBasic_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakReferencesTest_WeakArraysBasic_Test_vtable {
        destroy: WeakReferencesTest_WeakArraysBasic_Test::dtor,
        delete: |p0| unsafe {
            WeakReferencesTest_WeakArraysBasic_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WeakReferencesTest_WeakArraysBasic_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WeakReferencesTest_WeakArraysBasic_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        if FlagValues::single_generation.to_bool() {
            return;
        }
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(
            &raw mut manual_gc_scope,
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
        );
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let mut no_stack_scanning = rt::room!(DisableConservativeStackScanningScopeForTesting);
        DisableConservativeStackScanningScopeForTesting::ctor(
            &raw mut no_stack_scanning,
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
        );
        let _no_stack_scanning = rt::guard(&raw mut no_stack_scanning);
        let length: u32 = 4;
        let array = FactoryBase_Factory::NewWeakFixedArray(
            WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f)
                as *mut FactoryBase_Factory,
            length,
            allocation_type::kYoung,
        );
        rt::check!(IsWeakFixedArray_Tagged_HeapObject(array.op_deref().base), V8_Fatal, c"IsWeakFixedArray(*array)");
        rt::check!(!IsFixedArray_Tagged_HeapObject(array.op_deref().base), V8_Fatal, c"!IsFixedArray(*array)");
        let _cmp = CmpEQImpl_u32_u32(
            *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::length(
                &raw const (*array.op_arrow().op_arrow()).base.base,
            )),
            length,
        );
        rt::check!(_cmp, V8_Fatal, c"array->length().value() == length");
        rt::check!(
            HeapLayout::InYoungGeneration_Tagged_HeapObject(array.op_deref().base),
            V8_Fatal,
            c"HeapLayout::InYoungGeneration(*array)"
        );
        for i in 0..length {
            let mut heap_object = Tagged_HeapObject::new();
            rt::check!(
                TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                    array.op_arrow().op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                    i
                )
                .base
                .GetHeapObjectIfStrong(&raw mut heap_object),
                V8_Fatal,
                c"array->get(i).GetHeapObjectIfStrong(&heap_object)"
            );
            let _cmp = CmpEQImpl_c039(
                heap_object,
                ReadOnlyRoots::new(TestWithHeapInternals::heap(this as *const TestWithHeapInternals)).undefined_value(),
            );
            rt::check!(_cmp, V8_Fatal, c"heap_object == ReadOnlyRoots(heap()).undefined_value()");
        }
        let mut saved = Handle_HeapObject::new();
        {
            let mut inner_scope =
                HandleScope::new(WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583));
            let _inner_scope = rt::guard(&raw mut inner_scope);
            let index0 = FactoryBase_Factory::NewFixedArray(
                WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f)
                    as *mut FactoryBase_Factory,
                1,
                allocation_type::kYoung,
                AllocationHint::new(),
            );
            TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
                index0.op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                0,
                Smi::FromInt(2016),
            );
            let index1 = FactoryBase_Factory::NewFixedArray(
                WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f)
                    as *mut FactoryBase_Factory,
                1,
                allocation_type::kYoung,
                AllocationHint::new(),
            );
            TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
                index1.op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                0,
                Smi::FromInt(2017),
            );
            let index2 = FactoryBase_Factory::NewFixedArray(
                WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f)
                    as *mut FactoryBase_Factory,
                1,
                allocation_type::kYoung,
                AllocationHint::new(),
            );
            TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
                index2.op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                0,
                Smi::FromInt(2018),
            );
            let index3 = FactoryBase_Factory::NewFixedArray(
                WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f)
                    as *mut FactoryBase_Factory,
                1,
                allocation_type::kYoung,
                AllocationHint::new(),
            );
            TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
                index3.op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                0,
                Smi::FromInt(2019),
            );
            TaggedArrayBase_WeakFixedArray_MaybeObject::set(
                array.op_arrow().op_arrow() as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
                0,
                Tagged_MaybeObject::new_Weak_FixedArray(MakeWeak_FixedArray(index0.op_deref())),
                TaggedArrayBase_WeakFixedArray_MaybeObject::kDefaultMode,
            );
            TaggedArrayBase_WeakFixedArray_MaybeObject::set(
                array.op_arrow().op_arrow() as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
                1,
                Tagged_MaybeObject::new_Weak_FixedArray(MakeWeak_FixedArray(index1.op_deref())),
                TaggedArrayBase_WeakFixedArray_MaybeObject::kDefaultMode,
            );
            TaggedArrayBase_WeakFixedArray_MaybeObject::set(
                array.op_arrow().op_arrow() as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
                2,
                Tagged_MaybeObject::new_FixedArray(index2.op_deref()),
                TaggedArrayBase_WeakFixedArray_MaybeObject::kDefaultMode,
            );
            TaggedArrayBase_WeakFixedArray_MaybeObject::set(
                array.op_arrow().op_arrow() as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
                3,
                Tagged_MaybeObject::new_Weak_FixedArray(MakeWeak_FixedArray(index3.op_deref())),
                TaggedArrayBase_WeakFixedArray_MaybeObject::kDefaultMode,
            );
            saved = Handle_HeapObject::new_FixedArray(HandleScope::CloseAndEscape_FixedArray_Handle(
                &raw mut inner_scope,
                index1,
            ));
        }
        // TODO(marja): update this when/if we do handle weak references in the new
        // space.
        TestWithHeapInternals::InvokeMinorGC(this as *mut TestWithHeapInternals);
        let mut heap_object = Tagged_HeapObject::new();
        rt::check!(
            TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                array.op_arrow().op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                0
            )
            .base
            .GetHeapObjectIfWeak(&raw mut heap_object),
            V8_Fatal,
            c"array->get(0).GetHeapObjectIfWeak(&heap_object)"
        );
        let _cmp = CmpEQImpl_i32_i32(
            Cast_Smi_Object_Tagged(
                TaggedArrayBase_FixedArray_Object::get(
                    Cast_FixedArray_HeapObject_Tagged(heap_object, SourceLocation::CurrentIfDebug()).op_arrow()
                        as *const TaggedArrayBase_FixedArray_Object,
                    0,
                ),
                SourceLocation::CurrentIfDebug(),
            )
            .value(),
            2016,
        );
        rt::check!(_cmp, V8_Fatal, c"Cast<Smi>(Cast<FixedArray>(heap_object)->get(0)).value() == 2016");
        rt::check!(
            TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                array.op_arrow().op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                1
            )
            .base
            .GetHeapObjectIfWeak(&raw mut heap_object),
            V8_Fatal,
            c"array->get(1).GetHeapObjectIfWeak(&heap_object)"
        );
        let _cmp = CmpEQImpl_i32_i32(
            Cast_Smi_Object_Tagged(
                TaggedArrayBase_FixedArray_Object::get(
                    Cast_FixedArray_HeapObject_Tagged(heap_object, SourceLocation::CurrentIfDebug()).op_arrow()
                        as *const TaggedArrayBase_FixedArray_Object,
                    0,
                ),
                SourceLocation::CurrentIfDebug(),
            )
            .value(),
            2017,
        );
        rt::check!(_cmp, V8_Fatal, c"Cast<Smi>(Cast<FixedArray>(heap_object)->get(0)).value() == 2017");
        rt::check!(
            TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                array.op_arrow().op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                2
            )
            .base
            .GetHeapObjectIfStrong(&raw mut heap_object),
            V8_Fatal,
            c"array->get(2).GetHeapObjectIfStrong(&heap_object)"
        );
        let _cmp = CmpEQImpl_i32_i32(
            Cast_Smi_Object_Tagged(
                TaggedArrayBase_FixedArray_Object::get(
                    Cast_FixedArray_HeapObject_Tagged(heap_object, SourceLocation::CurrentIfDebug()).op_arrow()
                        as *const TaggedArrayBase_FixedArray_Object,
                    0,
                ),
                SourceLocation::CurrentIfDebug(),
            )
            .value(),
            2018,
        );
        rt::check!(_cmp, V8_Fatal, c"Cast<Smi>(Cast<FixedArray>(heap_object)->get(0)).value() == 2018");
        rt::check!(
            TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                array.op_arrow().op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                3
            )
            .base
            .GetHeapObjectIfWeak(&raw mut heap_object),
            V8_Fatal,
            c"array->get(3).GetHeapObjectIfWeak(&heap_object)"
        );
        let _cmp = CmpEQImpl_i32_i32(
            Cast_Smi_Object_Tagged(
                TaggedArrayBase_FixedArray_Object::get(
                    Cast_FixedArray_HeapObject_Tagged(heap_object, SourceLocation::CurrentIfDebug()).op_arrow()
                        as *const TaggedArrayBase_FixedArray_Object,
                    0,
                ),
                SourceLocation::CurrentIfDebug(),
            )
            .value(),
            2019,
        );
        rt::check!(_cmp, V8_Fatal, c"Cast<Smi>(Cast<FixedArray>(heap_object)->get(0)).value() == 2019");
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        rt::check!(
            Heap::InOldSpace(
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
                Tagged_Object::new_TaggedImpl_1_usize(array.op_deref().base.base)
            ),
            V8_Fatal,
            c"heap()->InOldSpace(*array)"
        );
        rt::check!(
            TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                array.op_arrow().op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                0
            )
            .base
            .IsCleared(),
            V8_Fatal,
            c"array->get(0).IsCleared()"
        );
        rt::check!(
            TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                array.op_arrow().op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                1
            )
            .base
            .GetHeapObjectIfWeak(&raw mut heap_object),
            V8_Fatal,
            c"array->get(1).GetHeapObjectIfWeak(&heap_object)"
        );
        let _cmp = CmpEQImpl_i32_i32(
            Cast_Smi_Object_Tagged(
                TaggedArrayBase_FixedArray_Object::get(
                    Cast_FixedArray_HeapObject_Tagged(heap_object, SourceLocation::CurrentIfDebug()).op_arrow()
                        as *const TaggedArrayBase_FixedArray_Object,
                    0,
                ),
                SourceLocation::CurrentIfDebug(),
            )
            .value(),
            2017,
        );
        rt::check!(_cmp, V8_Fatal, c"Cast<Smi>(Cast<FixedArray>(heap_object)->get(0)).value() == 2017");
        rt::check!(
            TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                array.op_arrow().op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                2
            )
            .base
            .GetHeapObjectIfStrong(&raw mut heap_object),
            V8_Fatal,
            c"array->get(2).GetHeapObjectIfStrong(&heap_object)"
        );
        let _cmp = CmpEQImpl_i32_i32(
            Cast_Smi_Object_Tagged(
                TaggedArrayBase_FixedArray_Object::get(
                    Cast_FixedArray_HeapObject_Tagged(heap_object, SourceLocation::CurrentIfDebug()).op_arrow()
                        as *const TaggedArrayBase_FixedArray_Object,
                    0,
                ),
                SourceLocation::CurrentIfDebug(),
            )
            .value(),
            2018,
        );
        rt::check!(_cmp, V8_Fatal, c"Cast<Smi>(Cast<FixedArray>(heap_object)->get(0)).value() == 2018");
        rt::check!(
            TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                array.op_arrow().op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                3
            )
            .base
            .IsCleared(),
            V8_Fatal,
            c"array->get(3).IsCleared()"
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const WeakReferencesTest_WeakArraysBasic_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WeakReferencesTest_WeakArraysBasic_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WeakReferencesTest_WeakArraysBasic_Test_test_info_() {
    *WeakReferencesTest_WeakArraysBasic_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2715);
        string::ctor_0(t_1.p(), c"WeakReferencesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WeakArraysBasic".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    280,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                280,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                280,
            ),
            unique_ptr_2715::release({
                *t_4.p() = make_unique_9d14();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WeakReferencesTest_WeakArraysBasic_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTest_WeakArrayListBasic_Test {
    pub base: TestWithHeapInternalsAndContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTest_WeakArrayListBasic_Test_vtable {
    pub destroy: unsafe fn(*mut WeakReferencesTest_WeakArrayListBasic_Test),
    pub delete: unsafe fn(*mut WeakReferencesTest_WeakArrayListBasic_Test),
    pub SetUp: unsafe fn(*mut WeakReferencesTest_WeakArrayListBasic_Test),
    pub TearDown: unsafe fn(*mut WeakReferencesTest_WeakArrayListBasic_Test),
    pub TestBody: unsafe fn(*mut WeakReferencesTest_WeakArrayListBasic_Test),
    pub Setup: unsafe fn(*mut WeakReferencesTest_WeakArrayListBasic_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WeakReferencesTest_WeakArrayListBasic_Test_VTABLE: rt::Const<(
    rt::VTable<WeakReferencesTest_WeakArrayListBasic_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakReferencesTest_WeakArrayListBasic_Test_vtable {
        destroy: WeakReferencesTest_WeakArrayListBasic_Test::dtor,
        delete: |p0| unsafe {
            WeakReferencesTest_WeakArrayListBasic_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WeakReferencesTest_WeakArrayListBasic_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WeakReferencesTest_WeakArrayListBasic_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        if FlagValues::single_generation.to_bool() {
            return;
        }
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(
            &raw mut manual_gc_scope,
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
        );
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let mut no_stack_scanning = rt::room!(DisableConservativeStackScanningScopeForTesting);
        DisableConservativeStackScanningScopeForTesting::ctor(
            &raw mut no_stack_scanning,
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
        );
        let _no_stack_scanning = rt::guard(&raw mut no_stack_scanning);
        let mut array = Handle_WeakArrayList::new_Tagged_WeakArrayList_Isolate_ptr(
            Tagged_WeakArrayList::new_ReadOnly_WeakArrayList(
                ReadOnlyRoots::new(TestWithHeapInternals::heap(this as *const TestWithHeapInternals))
                    .empty_weak_array_list(),
            ),
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
        );
        rt::check!(IsWeakArrayList_Tagged_HeapObject(array.op_deref().base), V8_Fatal, c"IsWeakArrayList(*array)");
        rt::check!(!IsFixedArray_Tagged_HeapObject(array.op_deref().base), V8_Fatal, c"!IsFixedArray(*array)");
        rt::check!(!IsWeakFixedArray_Tagged_HeapObject(array.op_deref().base), V8_Fatal, c"!IsWeakFixedArray(*array)");
        let _cmp = CmpEQImpl_u32_u32(
            *SafeHeapObjectSize::base_value_a903e(&mut WeakArrayList::length(array.op_arrow().op_arrow())),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"array->length().value() == 0u");
        let index2 = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f)
                as *mut FactoryBase_Factory,
            1,
            allocation_type::kYoung,
            AllocationHint::new(),
        ));
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            index2.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            0,
            Smi::FromInt(2017),
        );
        {
            let mut inner_scope =
                HandleScope::new(WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583));
            let _inner_scope = rt::guard(&raw mut inner_scope);
            let index0 = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
                WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f)
                    as *mut FactoryBase_Factory,
                1,
                allocation_type::kYoung,
                AllocationHint::new(),
            ));
            TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
                index0.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                0,
                Smi::FromInt(2016),
            );
            let index4 = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
                WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f)
                    as *mut FactoryBase_Factory,
                1,
                allocation_type::kYoung,
                AllocationHint::new(),
            ));
            TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
                index4.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                0,
                Smi::FromInt(2018),
            );
            let index6 = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
                WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f)
                    as *mut FactoryBase_Factory,
                1,
                allocation_type::kYoung,
                AllocationHint::new(),
            ));
            TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
                index6.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                0,
                Smi::FromInt(2019),
            );
            array = WeakArrayList::AddToEnd(
                WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
                array,
                MaybeObjectDirectHandle::Weak(DirectHandle_Object::new_FixedArray_DirectHandle_FixedArray(index0)),
            );
            array = WeakArrayList::AddToEnd(
                WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
                array,
                MaybeObjectDirectHandle::new_Smi(
                    Smi::FromInt(1),
                    WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
                ),
            );
            let _cmp = CmpEQImpl_u32_u32(
                *SafeHeapObjectSize::base_value_a903e(&mut WeakArrayList::length(array.op_arrow().op_arrow())),
                2,
            );
            rt::check!(_cmp, V8_Fatal, c"array->length().value() == 2u");
            array = WeakArrayList::AddToEnd(
                WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
                array,
                MaybeObjectDirectHandle::Weak(DirectHandle_Object::new_FixedArray_DirectHandle_FixedArray(index2)),
            );
            array = WeakArrayList::AddToEnd(
                WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
                array,
                MaybeObjectDirectHandle::new_Smi(
                    Smi::FromInt(3),
                    WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
                ),
            );
            let _cmp = CmpEQImpl_u32_u32(
                *SafeHeapObjectSize::base_value_a903e(&mut WeakArrayList::length(array.op_arrow().op_arrow())),
                4,
            );
            rt::check!(_cmp, V8_Fatal, c"array->length().value() == 4u");
            array = WeakArrayList::AddToEnd(
                WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
                array,
                MaybeObjectDirectHandle::Weak(DirectHandle_Object::new_FixedArray_DirectHandle_FixedArray(index4)),
            );
            array = WeakArrayList::AddToEnd(
                WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
                array,
                MaybeObjectDirectHandle::new_Smi(
                    Smi::FromInt(5),
                    WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
                ),
            );
            let _cmp = CmpEQImpl_u32_u32(
                *SafeHeapObjectSize::base_value_a903e(&mut WeakArrayList::length(array.op_arrow().op_arrow())),
                6,
            );
            rt::check!(_cmp, V8_Fatal, c"array->length().value() == 6u");
            array = WeakArrayList::AddToEnd(
                WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
                array,
                MaybeObjectDirectHandle::Weak(DirectHandle_Object::new_FixedArray_DirectHandle_FixedArray(index6)),
            );
            array = WeakArrayList::AddToEnd(
                WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
                array,
                MaybeObjectDirectHandle::new_Smi(
                    Smi::FromInt(7),
                    WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
                ),
            );
            let _cmp = CmpEQImpl_u32_u32(
                *SafeHeapObjectSize::base_value_a903e(&mut WeakArrayList::length(array.op_arrow().op_arrow())),
                8,
            );
            rt::check!(_cmp, V8_Fatal, c"array->length().value() == 8u");
            rt::check!(
                IsNewObjectInCorrectGeneration(array.op_deref().base),
                V8_Fatal,
                c"IsNewObjectInCorrectGeneration(*array)"
            );
            let _cmp = CmpEQImpl_ed2b(
                TaggedArrayBase_WeakArrayList_c721::get(
                    array.op_arrow().op_arrow() as *const TaggedArrayBase_WeakArrayList_c721,
                    0,
                ),
                MakeWeak_FixedArray(index0.op_deref()),
            );
            rt::check!(_cmp, V8_Fatal, c"array->get(0) == MakeWeak(*index0)");
            let _cmp = CmpEQImpl_i32_i32(
                TaggedArrayBase_WeakArrayList_c721::get(
                    array.op_arrow().op_arrow() as *const TaggedArrayBase_WeakArrayList_c721,
                    1,
                )
                .base
                .ToSmi()
                .value(),
                1,
            );
            rt::check!(_cmp, V8_Fatal, c"array->get(1).ToSmi().value() == 1");
            let _cmp = CmpEQImpl_ed2b(
                TaggedArrayBase_WeakArrayList_c721::get(
                    array.op_arrow().op_arrow() as *const TaggedArrayBase_WeakArrayList_c721,
                    2,
                ),
                MakeWeak_FixedArray(index2.op_deref()),
            );
            rt::check!(_cmp, V8_Fatal, c"array->get(2) == MakeWeak(*index2)");
            let _cmp = CmpEQImpl_i32_i32(
                TaggedArrayBase_WeakArrayList_c721::get(
                    array.op_arrow().op_arrow() as *const TaggedArrayBase_WeakArrayList_c721,
                    3,
                )
                .base
                .ToSmi()
                .value(),
                3,
            );
            rt::check!(_cmp, V8_Fatal, c"array->get(3).ToSmi().value() == 3");
            let _cmp = CmpEQImpl_ed2b(
                TaggedArrayBase_WeakArrayList_c721::get(
                    array.op_arrow().op_arrow() as *const TaggedArrayBase_WeakArrayList_c721,
                    4,
                ),
                MakeWeak_FixedArray(index4.op_deref()),
            );
            rt::check!(_cmp, V8_Fatal, c"array->get(4) == MakeWeak(*index4)");
            let _cmp = CmpEQImpl_i32_i32(
                TaggedArrayBase_WeakArrayList_c721::get(
                    array.op_arrow().op_arrow() as *const TaggedArrayBase_WeakArrayList_c721,
                    5,
                )
                .base
                .ToSmi()
                .value(),
                5,
            );
            rt::check!(_cmp, V8_Fatal, c"array->get(5).ToSmi().value() == 5");
            let _cmp = CmpEQImpl_ed2b(
                TaggedArrayBase_WeakArrayList_c721::get(
                    array.op_arrow().op_arrow() as *const TaggedArrayBase_WeakArrayList_c721,
                    6,
                ),
                MakeWeak_FixedArray(index6.op_deref()),
            );
            rt::check!(_cmp, V8_Fatal, c"array->get(6) == MakeWeak(*index6)");
            array = HandleScope::CloseAndEscape_WeakArrayList_Handle(&raw mut inner_scope, array);
        }
        // TODO(marja): update this when/if we do handle weak references in the new
        // space.
        TestWithHeapInternals::InvokeMinorGC(this as *mut TestWithHeapInternals);
        let mut heap_object = Tagged_HeapObject::new();
        let _cmp = CmpEQImpl_u32_u32(
            *SafeHeapObjectSize::base_value_a903e(&mut WeakArrayList::length(array.op_arrow().op_arrow())),
            8,
        );
        rt::check!(_cmp, V8_Fatal, c"array->length().value() == 8u");
        rt::check!(
            TaggedArrayBase_WeakArrayList_c721::get(
                array.op_arrow().op_arrow() as *const TaggedArrayBase_WeakArrayList_c721,
                0
            )
            .base
            .GetHeapObjectIfWeak(&raw mut heap_object),
            V8_Fatal,
            c"array->get(0).GetHeapObjectIfWeak(&heap_object)"
        );
        let _cmp = CmpEQImpl_i32_i32(
            Cast_Smi_Object_Tagged(
                TaggedArrayBase_FixedArray_Object::get(
                    Cast_FixedArray_HeapObject_Tagged(heap_object, SourceLocation::CurrentIfDebug()).op_arrow()
                        as *const TaggedArrayBase_FixedArray_Object,
                    0,
                ),
                SourceLocation::CurrentIfDebug(),
            )
            .value(),
            2016,
        );
        rt::check!(_cmp, V8_Fatal, c"Cast<Smi>(Cast<FixedArray>(heap_object)->get(0)).value() == 2016");
        let _cmp = CmpEQImpl_i32_i32(
            TaggedArrayBase_WeakArrayList_c721::get(
                array.op_arrow().op_arrow() as *const TaggedArrayBase_WeakArrayList_c721,
                1,
            )
            .base
            .ToSmi()
            .value(),
            1,
        );
        rt::check!(_cmp, V8_Fatal, c"array->get(1).ToSmi().value() == 1");
        rt::check!(
            TaggedArrayBase_WeakArrayList_c721::get(
                array.op_arrow().op_arrow() as *const TaggedArrayBase_WeakArrayList_c721,
                2
            )
            .base
            .GetHeapObjectIfWeak(&raw mut heap_object),
            V8_Fatal,
            c"array->get(2).GetHeapObjectIfWeak(&heap_object)"
        );
        let _cmp = CmpEQImpl_i32_i32(
            Cast_Smi_Object_Tagged(
                TaggedArrayBase_FixedArray_Object::get(
                    Cast_FixedArray_HeapObject_Tagged(heap_object, SourceLocation::CurrentIfDebug()).op_arrow()
                        as *const TaggedArrayBase_FixedArray_Object,
                    0,
                ),
                SourceLocation::CurrentIfDebug(),
            )
            .value(),
            2017,
        );
        rt::check!(_cmp, V8_Fatal, c"Cast<Smi>(Cast<FixedArray>(heap_object)->get(0)).value() == 2017");
        let _cmp = CmpEQImpl_i32_i32(
            TaggedArrayBase_WeakArrayList_c721::get(
                array.op_arrow().op_arrow() as *const TaggedArrayBase_WeakArrayList_c721,
                3,
            )
            .base
            .ToSmi()
            .value(),
            3,
        );
        rt::check!(_cmp, V8_Fatal, c"array->get(3).ToSmi().value() == 3");
        rt::check!(
            TaggedArrayBase_WeakArrayList_c721::get(
                array.op_arrow().op_arrow() as *const TaggedArrayBase_WeakArrayList_c721,
                4
            )
            .base
            .GetHeapObjectIfWeak(&raw mut heap_object),
            V8_Fatal,
            c"array->get(4).GetHeapObjectIfWeak(&heap_object)"
        );
        let _cmp = CmpEQImpl_i32_i32(
            Cast_Smi_Object_Tagged(
                TaggedArrayBase_FixedArray_Object::get(
                    Cast_FixedArray_HeapObject_Tagged(heap_object, SourceLocation::CurrentIfDebug()).op_arrow()
                        as *const TaggedArrayBase_FixedArray_Object,
                    0,
                ),
                SourceLocation::CurrentIfDebug(),
            )
            .value(),
            2018,
        );
        rt::check!(_cmp, V8_Fatal, c"Cast<Smi>(Cast<FixedArray>(heap_object)->get(0)).value() == 2018");
        let _cmp = CmpEQImpl_i32_i32(
            TaggedArrayBase_WeakArrayList_c721::get(
                array.op_arrow().op_arrow() as *const TaggedArrayBase_WeakArrayList_c721,
                5,
            )
            .base
            .ToSmi()
            .value(),
            5,
        );
        rt::check!(_cmp, V8_Fatal, c"array->get(5).ToSmi().value() == 5");
        rt::check!(
            TaggedArrayBase_WeakArrayList_c721::get(
                array.op_arrow().op_arrow() as *const TaggedArrayBase_WeakArrayList_c721,
                6
            )
            .base
            .GetHeapObjectIfWeak(&raw mut heap_object),
            V8_Fatal,
            c"array->get(6).GetHeapObjectIfWeak(&heap_object)"
        );
        let _cmp = CmpEQImpl_i32_i32(
            Cast_Smi_Object_Tagged(
                TaggedArrayBase_FixedArray_Object::get(
                    Cast_FixedArray_HeapObject_Tagged(heap_object, SourceLocation::CurrentIfDebug()).op_arrow()
                        as *const TaggedArrayBase_FixedArray_Object,
                    0,
                ),
                SourceLocation::CurrentIfDebug(),
            )
            .value(),
            2019,
        );
        rt::check!(_cmp, V8_Fatal, c"Cast<Smi>(Cast<FixedArray>(heap_object)->get(0)).value() == 2019");
        let _cmp = CmpEQImpl_i32_i32(
            TaggedArrayBase_WeakArrayList_c721::get(
                array.op_arrow().op_arrow() as *const TaggedArrayBase_WeakArrayList_c721,
                7,
            )
            .base
            .ToSmi()
            .value(),
            7,
        );
        rt::check!(_cmp, V8_Fatal, c"array->get(7).ToSmi().value() == 7");
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        rt::check!(
            Heap::InOldSpace(
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
                Tagged_Object::new_TaggedImpl_1_usize(array.op_deref().base.base)
            ),
            V8_Fatal,
            c"heap()->InOldSpace(*array)"
        );
        let _cmp = CmpEQImpl_u32_u32(
            *SafeHeapObjectSize::base_value_a903e(&mut WeakArrayList::length(array.op_arrow().op_arrow())),
            8,
        );
        rt::check!(_cmp, V8_Fatal, c"array->length().value() == 8u");
        rt::check!(
            TaggedArrayBase_WeakArrayList_c721::get(
                array.op_arrow().op_arrow() as *const TaggedArrayBase_WeakArrayList_c721,
                0
            )
            .base
            .IsCleared(),
            V8_Fatal,
            c"array->get(0).IsCleared()"
        );
        let _cmp = CmpEQImpl_i32_i32(
            TaggedArrayBase_WeakArrayList_c721::get(
                array.op_arrow().op_arrow() as *const TaggedArrayBase_WeakArrayList_c721,
                1,
            )
            .base
            .ToSmi()
            .value(),
            1,
        );
        rt::check!(_cmp, V8_Fatal, c"array->get(1).ToSmi().value() == 1");
        rt::check!(
            TaggedArrayBase_WeakArrayList_c721::get(
                array.op_arrow().op_arrow() as *const TaggedArrayBase_WeakArrayList_c721,
                2
            )
            .base
            .GetHeapObjectIfWeak(&raw mut heap_object),
            V8_Fatal,
            c"array->get(2).GetHeapObjectIfWeak(&heap_object)"
        );
        let _cmp = CmpEQImpl_i32_i32(
            Cast_Smi_Object_Tagged(
                TaggedArrayBase_FixedArray_Object::get(
                    Cast_FixedArray_HeapObject_Tagged(heap_object, SourceLocation::CurrentIfDebug()).op_arrow()
                        as *const TaggedArrayBase_FixedArray_Object,
                    0,
                ),
                SourceLocation::CurrentIfDebug(),
            )
            .value(),
            2017,
        );
        rt::check!(_cmp, V8_Fatal, c"Cast<Smi>(Cast<FixedArray>(heap_object)->get(0)).value() == 2017");
        let _cmp = CmpEQImpl_i32_i32(
            TaggedArrayBase_WeakArrayList_c721::get(
                array.op_arrow().op_arrow() as *const TaggedArrayBase_WeakArrayList_c721,
                3,
            )
            .base
            .ToSmi()
            .value(),
            3,
        );
        rt::check!(_cmp, V8_Fatal, c"array->get(3).ToSmi().value() == 3");
        rt::check!(
            TaggedArrayBase_WeakArrayList_c721::get(
                array.op_arrow().op_arrow() as *const TaggedArrayBase_WeakArrayList_c721,
                4
            )
            .base
            .IsCleared(),
            V8_Fatal,
            c"array->get(4).IsCleared()"
        );
        let _cmp = CmpEQImpl_i32_i32(
            TaggedArrayBase_WeakArrayList_c721::get(
                array.op_arrow().op_arrow() as *const TaggedArrayBase_WeakArrayList_c721,
                5,
            )
            .base
            .ToSmi()
            .value(),
            5,
        );
        rt::check!(_cmp, V8_Fatal, c"array->get(5).ToSmi().value() == 5");
        rt::check!(
            TaggedArrayBase_WeakArrayList_c721::get(
                array.op_arrow().op_arrow() as *const TaggedArrayBase_WeakArrayList_c721,
                6
            )
            .base
            .IsCleared(),
            V8_Fatal,
            c"array->get(6).IsCleared()"
        );
        let _cmp = CmpEQImpl_i32_i32(
            TaggedArrayBase_WeakArrayList_c721::get(
                array.op_arrow().op_arrow() as *const TaggedArrayBase_WeakArrayList_c721,
                7,
            )
            .base
            .ToSmi()
            .value(),
            7,
        );
        rt::check!(_cmp, V8_Fatal, c"array->get(7).ToSmi().value() == 7");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const WeakReferencesTest_WeakArrayListBasic_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WeakReferencesTest_WeakArrayListBasic_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WeakReferencesTest_WeakArrayListBasic_Test_test_info_() {
    *WeakReferencesTest_WeakArrayListBasic_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c33f);
        string::ctor_0(t_1.p(), c"WeakReferencesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WeakArrayListBasic".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    347,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                347,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                347,
            ),
            unique_ptr_c33f::release({
                *t_4.p() = make_unique_76d4();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WeakReferencesTest_WeakArrayListBasic_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTest_WeakArrayListRemove_Test {
    pub base: TestWithHeapInternalsAndContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTest_WeakArrayListRemove_Test_vtable {
    pub destroy: unsafe fn(*mut WeakReferencesTest_WeakArrayListRemove_Test),
    pub delete: unsafe fn(*mut WeakReferencesTest_WeakArrayListRemove_Test),
    pub SetUp: unsafe fn(*mut WeakReferencesTest_WeakArrayListRemove_Test),
    pub TearDown: unsafe fn(*mut WeakReferencesTest_WeakArrayListRemove_Test),
    pub TestBody: unsafe fn(*mut WeakReferencesTest_WeakArrayListRemove_Test),
    pub Setup: unsafe fn(*mut WeakReferencesTest_WeakArrayListRemove_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WeakReferencesTest_WeakArrayListRemove_Test_VTABLE: rt::Const<(
    rt::VTable<WeakReferencesTest_WeakArrayListRemove_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakReferencesTest_WeakArrayListRemove_Test_vtable {
        destroy: WeakReferencesTest_WeakArrayListRemove_Test::dtor,
        delete: |p0| unsafe {
            WeakReferencesTest_WeakArrayListRemove_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WeakReferencesTest_WeakArrayListRemove_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WeakReferencesTest_WeakArrayListRemove_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(
            &raw mut manual_gc_scope,
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
        );
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let mut array = Handle_WeakArrayList::new_Tagged_WeakArrayList_Isolate_ptr(
            Tagged_WeakArrayList::new_ReadOnly_WeakArrayList(
                ReadOnlyRoots::new(TestWithHeapInternals::heap(this as *const TestWithHeapInternals))
                    .empty_weak_array_list(),
            ),
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
        );
        let elem0 = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f)
                as *mut FactoryBase_Factory,
            1,
            allocation_type::kYoung,
            AllocationHint::new(),
        ));
        let elem1 = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f)
                as *mut FactoryBase_Factory,
            1,
            allocation_type::kYoung,
            AllocationHint::new(),
        ));
        let elem2 = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f)
                as *mut FactoryBase_Factory,
            1,
            allocation_type::kYoung,
            AllocationHint::new(),
        ));
        array = WeakArrayList::AddToEnd(
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
            array,
            MaybeObjectDirectHandle::Weak(DirectHandle_Object::new_FixedArray_DirectHandle_FixedArray(elem0)),
        );
        array = WeakArrayList::AddToEnd(
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
            array,
            MaybeObjectDirectHandle::Weak(DirectHandle_Object::new_FixedArray_DirectHandle_FixedArray(elem1)),
        );
        array = WeakArrayList::AddToEnd(
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
            array,
            MaybeObjectDirectHandle::Weak(DirectHandle_Object::new_FixedArray_DirectHandle_FixedArray(elem2)),
        );
        let _cmp = CmpEQImpl_u32_u32(
            *SafeHeapObjectSize::base_value_a903e(&mut WeakArrayList::length(array.op_arrow().op_arrow())),
            3,
        );
        rt::check!(_cmp, V8_Fatal, c"array->length().value() == 3u");
        let _cmp = CmpEQImpl_ed2b(
            TaggedArrayBase_WeakArrayList_c721::get(
                array.op_arrow().op_arrow() as *const TaggedArrayBase_WeakArrayList_c721,
                0,
            ),
            MakeWeak_FixedArray(elem0.op_deref()),
        );
        rt::check!(_cmp, V8_Fatal, c"array->get(0) == MakeWeak(*elem0)");
        let _cmp = CmpEQImpl_ed2b(
            TaggedArrayBase_WeakArrayList_c721::get(
                array.op_arrow().op_arrow() as *const TaggedArrayBase_WeakArrayList_c721,
                1,
            ),
            MakeWeak_FixedArray(elem1.op_deref()),
        );
        rt::check!(_cmp, V8_Fatal, c"array->get(1) == MakeWeak(*elem1)");
        let _cmp = CmpEQImpl_ed2b(
            TaggedArrayBase_WeakArrayList_c721::get(
                array.op_arrow().op_arrow() as *const TaggedArrayBase_WeakArrayList_c721,
                2,
            ),
            MakeWeak_FixedArray(elem2.op_deref()),
        );
        rt::check!(_cmp, V8_Fatal, c"array->get(2) == MakeWeak(*elem2)");
        rt::check!(
            WeakArrayList::RemoveOne(
                array.op_arrow().op_arrow(),
                MaybeObjectDirectHandle::Weak(DirectHandle_Object::new_FixedArray_DirectHandle_FixedArray(elem1))
            ),
            V8_Fatal,
            c"array->RemoveOne(MaybeObjectDirectHandle::Weak(elem1))"
        );
        let _cmp = CmpEQImpl_u32_u32(
            *SafeHeapObjectSize::base_value_a903e(&mut WeakArrayList::length(array.op_arrow().op_arrow())),
            2,
        );
        rt::check!(_cmp, V8_Fatal, c"array->length().value() == 2u");
        let _cmp = CmpEQImpl_ed2b(
            TaggedArrayBase_WeakArrayList_c721::get(
                array.op_arrow().op_arrow() as *const TaggedArrayBase_WeakArrayList_c721,
                0,
            ),
            MakeWeak_FixedArray(elem0.op_deref()),
        );
        rt::check!(_cmp, V8_Fatal, c"array->get(0) == MakeWeak(*elem0)");
        let _cmp = CmpEQImpl_ed2b(
            TaggedArrayBase_WeakArrayList_c721::get(
                array.op_arrow().op_arrow() as *const TaggedArrayBase_WeakArrayList_c721,
                1,
            ),
            MakeWeak_FixedArray(elem2.op_deref()),
        );
        rt::check!(_cmp, V8_Fatal, c"array->get(1) == MakeWeak(*elem2)");
        rt::check!(
            !WeakArrayList::RemoveOne(
                array.op_arrow().op_arrow(),
                MaybeObjectDirectHandle::Weak(DirectHandle_Object::new_FixedArray_DirectHandle_FixedArray(elem1))
            ),
            V8_Fatal,
            c"!array->RemoveOne(MaybeObjectDirectHandle::Weak(elem1))"
        );
        let _cmp = CmpEQImpl_u32_u32(
            *SafeHeapObjectSize::base_value_a903e(&mut WeakArrayList::length(array.op_arrow().op_arrow())),
            2,
        );
        rt::check!(_cmp, V8_Fatal, c"array->length().value() == 2u");
        let _cmp = CmpEQImpl_ed2b(
            TaggedArrayBase_WeakArrayList_c721::get(
                array.op_arrow().op_arrow() as *const TaggedArrayBase_WeakArrayList_c721,
                0,
            ),
            MakeWeak_FixedArray(elem0.op_deref()),
        );
        rt::check!(_cmp, V8_Fatal, c"array->get(0) == MakeWeak(*elem0)");
        let _cmp = CmpEQImpl_ed2b(
            TaggedArrayBase_WeakArrayList_c721::get(
                array.op_arrow().op_arrow() as *const TaggedArrayBase_WeakArrayList_c721,
                1,
            ),
            MakeWeak_FixedArray(elem2.op_deref()),
        );
        rt::check!(_cmp, V8_Fatal, c"array->get(1) == MakeWeak(*elem2)");
        rt::check!(
            WeakArrayList::RemoveOne(
                array.op_arrow().op_arrow(),
                MaybeObjectDirectHandle::Weak(DirectHandle_Object::new_FixedArray_DirectHandle_FixedArray(elem0))
            ),
            V8_Fatal,
            c"array->RemoveOne(MaybeObjectDirectHandle::Weak(elem0))"
        );
        let _cmp = CmpEQImpl_u32_u32(
            *SafeHeapObjectSize::base_value_a903e(&mut WeakArrayList::length(array.op_arrow().op_arrow())),
            1,
        );
        rt::check!(_cmp, V8_Fatal, c"array->length().value() == 1u");
        let _cmp = CmpEQImpl_ed2b(
            TaggedArrayBase_WeakArrayList_c721::get(
                array.op_arrow().op_arrow() as *const TaggedArrayBase_WeakArrayList_c721,
                0,
            ),
            MakeWeak_FixedArray(elem2.op_deref()),
        );
        rt::check!(_cmp, V8_Fatal, c"array->get(0) == MakeWeak(*elem2)");
        rt::check!(
            WeakArrayList::RemoveOne(
                array.op_arrow().op_arrow(),
                MaybeObjectDirectHandle::Weak(DirectHandle_Object::new_FixedArray_DirectHandle_FixedArray(elem2))
            ),
            V8_Fatal,
            c"array->RemoveOne(MaybeObjectDirectHandle::Weak(elem2))"
        );
        let _cmp = CmpEQImpl_u32_u32(
            *SafeHeapObjectSize::base_value_a903e(&mut WeakArrayList::length(array.op_arrow().op_arrow())),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"array->length().value() == 0u");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const WeakReferencesTest_WeakArrayListRemove_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WeakReferencesTest_WeakArrayListRemove_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WeakReferencesTest_WeakArrayListRemove_Test_test_info_() {
    *WeakReferencesTest_WeakArrayListRemove_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_0b4b_10b4b);
        string::ctor_0(t_1.p(), c"WeakReferencesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WeakArrayListRemove".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    457,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                457,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                457,
            ),
            __Cr_unique_ptr_0b4b_10b4b::release({
                *t_4.p() = make_unique_6bd9();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WeakReferencesTest_WeakArrayListRemove_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTest_ProtectedWeakFixedArray_Test {
    pub base: TestWithHeapInternalsAndContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTest_ProtectedWeakFixedArray_Test_vtable {
    pub destroy: unsafe fn(*mut WeakReferencesTest_ProtectedWeakFixedArray_Test),
    pub delete: unsafe fn(*mut WeakReferencesTest_ProtectedWeakFixedArray_Test),
    pub SetUp: unsafe fn(*mut WeakReferencesTest_ProtectedWeakFixedArray_Test),
    pub TearDown: unsafe fn(*mut WeakReferencesTest_ProtectedWeakFixedArray_Test),
    pub TestBody: unsafe fn(*mut WeakReferencesTest_ProtectedWeakFixedArray_Test),
    pub Setup:
        unsafe fn(*mut WeakReferencesTest_ProtectedWeakFixedArray_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WeakReferencesTest_ProtectedWeakFixedArray_Test_VTABLE: rt::Const<(
    rt::VTable<WeakReferencesTest_ProtectedWeakFixedArray_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakReferencesTest_ProtectedWeakFixedArray_Test_vtable {
        destroy: WeakReferencesTest_ProtectedWeakFixedArray_Test::dtor,
        delete: |p0| unsafe {
            WeakReferencesTest_ProtectedWeakFixedArray_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WeakReferencesTest_ProtectedWeakFixedArray_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WeakReferencesTest_ProtectedWeakFixedArray_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(
            &raw mut manual_gc_scope,
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
        );
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let array = FactoryBase_Factory::NewProtectedWeakFixedArray(
            WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f)
                as *mut FactoryBase_Factory,
            5,
        );
        let elem1 = FactoryBase_Factory::NewTrustedFixedArray(
            WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f)
                as *mut FactoryBase_Factory,
            1,
            allocation_type::kTrusted,
        );
        let elem3 = FactoryBase_Factory::NewTrustedFixedArray(
            WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f)
                as *mut FactoryBase_Factory,
            1,
            allocation_type::kTrusted,
        );
        TaggedArrayBase_0a70::set(
            array.op_arrow().op_arrow() as *mut TaggedArrayBase_0a70,
            1,
            Tagged_8d14::new_Weak_TrustedFixedArray(MakeWeak_TrustedFixedArray(elem1.op_deref())),
            TaggedArrayBase_0a70::kDefaultMode,
        );
        TaggedArrayBase_0a70::set(
            array.op_arrow().op_arrow() as *mut TaggedArrayBase_0a70,
            3,
            Tagged_8d14::new_Weak_TrustedFixedArray(MakeWeak_TrustedFixedArray(elem3.op_deref())),
            TaggedArrayBase_0a70::kDefaultMode,
        );
        {
            let _inner_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin_0583::i_isolate(
                this as *const WithIsolateScopeMixin_0583,
            )));
            let elem0 =
                DirectHandle_TrustedFixedArray::new_TrustedFixedArray(FactoryBase_Factory::NewTrustedFixedArray(
                    WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f)
                        as *mut FactoryBase_Factory,
                    1,
                    allocation_type::kTrusted,
                ));
            let elem2 =
                DirectHandle_TrustedFixedArray::new_TrustedFixedArray(FactoryBase_Factory::NewTrustedFixedArray(
                    WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f)
                        as *mut FactoryBase_Factory,
                    1,
                    allocation_type::kTrusted,
                ));
            let elem4 =
                DirectHandle_TrustedFixedArray::new_TrustedFixedArray(FactoryBase_Factory::NewTrustedFixedArray(
                    WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f)
                        as *mut FactoryBase_Factory,
                    1,
                    allocation_type::kTrusted,
                ));
            TaggedArrayBase_0a70::set(
                array.op_arrow().op_arrow() as *mut TaggedArrayBase_0a70,
                0,
                Tagged_8d14::new_Weak_TrustedFixedArray(MakeWeak_TrustedFixedArray(elem0.op_deref())),
                TaggedArrayBase_0a70::kDefaultMode,
            );
            TaggedArrayBase_0a70::set(
                array.op_arrow().op_arrow() as *mut TaggedArrayBase_0a70,
                2,
                Tagged_8d14::new_Weak_TrustedFixedArray(MakeWeak_TrustedFixedArray(elem2.op_deref())),
                TaggedArrayBase_0a70::kDefaultMode,
            );
            TaggedArrayBase_0a70::set(
                array.op_arrow().op_arrow() as *mut TaggedArrayBase_0a70,
                4,
                Tagged_8d14::new_Weak_TrustedFixedArray(MakeWeak_TrustedFixedArray(elem4.op_deref())),
                TaggedArrayBase_0a70::kDefaultMode,
            );
            TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
            let _cmp = CmpEQImpl_56be(
                TaggedArrayBase_0a70::get(array.op_arrow().op_arrow() as *const TaggedArrayBase_0a70, 0)
                    .base
                    .GetHeapObjectAssumeWeak(),
                elem0.op_deref(),
            );
            rt::check!(_cmp, V8_Fatal, c"array->get(0).GetHeapObjectAssumeWeak() == *elem0");
            let _cmp = CmpEQImpl_56be(
                TaggedArrayBase_0a70::get(array.op_arrow().op_arrow() as *const TaggedArrayBase_0a70, 1)
                    .base
                    .GetHeapObjectAssumeWeak(),
                elem1.op_deref(),
            );
            rt::check!(_cmp, V8_Fatal, c"array->get(1).GetHeapObjectAssumeWeak() == *elem1");
            let _cmp = CmpEQImpl_56be(
                TaggedArrayBase_0a70::get(array.op_arrow().op_arrow() as *const TaggedArrayBase_0a70, 2)
                    .base
                    .GetHeapObjectAssumeWeak(),
                elem2.op_deref(),
            );
            rt::check!(_cmp, V8_Fatal, c"array->get(2).GetHeapObjectAssumeWeak() == *elem2");
            let _cmp = CmpEQImpl_56be(
                TaggedArrayBase_0a70::get(array.op_arrow().op_arrow() as *const TaggedArrayBase_0a70, 3)
                    .base
                    .GetHeapObjectAssumeWeak(),
                elem3.op_deref(),
            );
            rt::check!(_cmp, V8_Fatal, c"array->get(3).GetHeapObjectAssumeWeak() == *elem3");
            let _cmp = CmpEQImpl_56be(
                TaggedArrayBase_0a70::get(array.op_arrow().op_arrow() as *const TaggedArrayBase_0a70, 4)
                    .base
                    .GetHeapObjectAssumeWeak(),
                elem4.op_deref(),
            );
            rt::check!(_cmp, V8_Fatal, c"array->get(4).GetHeapObjectAssumeWeak() == *elem4");
        }
        let mut no_stack_scanning = rt::room!(DisableConservativeStackScanningScopeForTesting);
        DisableConservativeStackScanningScopeForTesting::ctor(
            &raw mut no_stack_scanning,
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
        );
        let _no_stack_scanning = rt::guard(&raw mut no_stack_scanning);
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        rt::check!(
            TaggedArrayBase_0a70::get(array.op_arrow().op_arrow() as *const TaggedArrayBase_0a70, 0).base.IsCleared(),
            V8_Fatal,
            c"array->get(0).IsCleared()"
        );
        let _cmp = CmpEQImpl_56be(
            TaggedArrayBase_0a70::get(array.op_arrow().op_arrow() as *const TaggedArrayBase_0a70, 1)
                .base
                .GetHeapObjectAssumeWeak(),
            elem1.op_deref(),
        );
        rt::check!(_cmp, V8_Fatal, c"array->get(1).GetHeapObjectAssumeWeak() == *elem1");
        rt::check!(
            TaggedArrayBase_0a70::get(array.op_arrow().op_arrow() as *const TaggedArrayBase_0a70, 2).base.IsCleared(),
            V8_Fatal,
            c"array->get(2).IsCleared()"
        );
        let _cmp = CmpEQImpl_56be(
            TaggedArrayBase_0a70::get(array.op_arrow().op_arrow() as *const TaggedArrayBase_0a70, 3)
                .base
                .GetHeapObjectAssumeWeak(),
            elem3.op_deref(),
        );
        rt::check!(_cmp, V8_Fatal, c"array->get(3).GetHeapObjectAssumeWeak() == *elem3");
        rt::check!(
            TaggedArrayBase_0a70::get(array.op_arrow().op_arrow() as *const TaggedArrayBase_0a70, 4).base.IsCleared(),
            V8_Fatal,
            c"array->get(4).IsCleared()"
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const WeakReferencesTest_ProtectedWeakFixedArray_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WeakReferencesTest_ProtectedWeakFixedArray_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WeakReferencesTest_ProtectedWeakFixedArray_Test_test_info_() {
    *WeakReferencesTest_ProtectedWeakFixedArray_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_51f9);
        string::ctor_0(t_1.p(), c"WeakReferencesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ProtectedWeakFixedArray".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    501,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                501,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                501,
            ),
            unique_ptr_51f9::release({
                *t_4.p() = make_unique_afa6();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WeakReferencesTest_ProtectedWeakFixedArray_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTest_Regress7768_Test {
    pub base: TestWithHeapInternalsAndContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTest_Regress7768_Test_vtable {
    pub destroy: unsafe fn(*mut WeakReferencesTest_Regress7768_Test),
    pub delete: unsafe fn(*mut WeakReferencesTest_Regress7768_Test),
    pub SetUp: unsafe fn(*mut WeakReferencesTest_Regress7768_Test),
    pub TearDown: unsafe fn(*mut WeakReferencesTest_Regress7768_Test),
    pub TestBody: unsafe fn(*mut WeakReferencesTest_Regress7768_Test),
    pub Setup: unsafe fn(*mut WeakReferencesTest_Regress7768_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WeakReferencesTest_Regress7768_Test_VTABLE: rt::Const<(
    rt::VTable<WeakReferencesTest_Regress7768_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakReferencesTest_Regress7768_Test_vtable {
        destroy: WeakReferencesTest_Regress7768_Test::dtor,
        delete: |p0| unsafe {
            WeakReferencesTest_Regress7768_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WeakReferencesTest_Regress7768_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WeakReferencesTest_Regress7768_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).incremental_marking.to_bool() {
            return;
        }
        let mut allow_natives_syntax = rt::room!(FlagScope_bool);
        FlagScope_bool::ctor(&raw mut allow_natives_syntax, &raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let _allow_natives_syntax = rt::guard(&raw mut allow_natives_syntax);
        let mut no_turbo_inlining = rt::room!(FlagScope_bool);
        FlagScope_bool::ctor(&raw mut no_turbo_inlining, &raw mut (*v8_flags.p()).turbo_inlining, false);
        let _no_turbo_inlining = rt::guard(&raw mut no_turbo_inlining);
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(
            &raw mut manual_gc_scope,
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
        );
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        // Create an optimized code which will contain a weak reference to another
        // function ("f"). The weak reference is the only reference to the function.
        WithInternalIsolateMixin_091f::RunJS_Object(this as *mut WithInternalIsolateMixin_091f, c"function myfunc(f) { f(); } %PrepareFunctionForOptimization(myfunc); (function wrapper() {    function f() {}; myfunc(f); myfunc(f);    %OptimizeFunctionOnNextCall(myfunc); myfunc(f);    %ClearFunctionFeedback(wrapper);})(); %ClearFunctionFeedback(myfunc);".as_ptr());
        // Do marking steps; this will store the objects pointed by myfunc for later
        // processing.
        TestWithHeapInternals::SimulateIncrementalMarking(this as *mut TestWithHeapInternals, true);
        // Deoptimize the code; now the pointers inside it will be replaced with
        // undefined, and the weak_objects_in_code is the only place pointing to the
        // function f.
        WithInternalIsolateMixin_091f::RunJS_Object(
            this as *mut WithInternalIsolateMixin_091f,
            c"%DeoptimizeFunction(myfunc);".as_ptr(),
        );
        // The object pointed to by the weak reference won't be scavenged.
        TestWithHeapInternals::InvokeMinorGC(this as *mut TestWithHeapInternals);
        // Make sure the memory where it's stored is invalidated, so that we'll crash
        // if we try to access it.
        if !(*v8_flags.p()).minor_ms.to_bool() {
            Heap::ReduceNewSpaceSizeForTesting(TestWithHeapInternals::heap(this as *const TestWithHeapInternals));
        }
        MemoryAllocator::ReleasePooledChunksImmediately(Heap::memory_allocator(TestWithHeapInternals::heap(
            this as *const TestWithHeapInternals,
        )));
        // This used to crash when processing the dead weak reference.
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const WeakReferencesTest_Regress7768_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WeakReferencesTest_Regress7768_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WeakReferencesTest_Regress7768_Test_test_info_() {
    *WeakReferencesTest_Regress7768_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f8f3);
        string::ctor_0(t_1.p(), c"WeakReferencesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Regress7768".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    537,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                537,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                537,
            ),
            unique_ptr_f8f3::release({
                *t_4.p() = make_unique_e0f0();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WeakReferencesTest_Regress7768_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTest_PrototypeUsersBasic_Test {
    pub base: TestWithHeapInternalsAndContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTest_PrototypeUsersBasic_Test_vtable {
    pub destroy: unsafe fn(*mut WeakReferencesTest_PrototypeUsersBasic_Test),
    pub delete: unsafe fn(*mut WeakReferencesTest_PrototypeUsersBasic_Test),
    pub SetUp: unsafe fn(*mut WeakReferencesTest_PrototypeUsersBasic_Test),
    pub TearDown: unsafe fn(*mut WeakReferencesTest_PrototypeUsersBasic_Test),
    pub TestBody: unsafe fn(*mut WeakReferencesTest_PrototypeUsersBasic_Test),
    pub Setup: unsafe fn(*mut WeakReferencesTest_PrototypeUsersBasic_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WeakReferencesTest_PrototypeUsersBasic_Test_VTABLE: rt::Const<(
    rt::VTable<WeakReferencesTest_PrototypeUsersBasic_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakReferencesTest_PrototypeUsersBasic_Test_vtable {
        destroy: WeakReferencesTest_PrototypeUsersBasic_Test::dtor,
        delete: |p0| unsafe {
            WeakReferencesTest_PrototypeUsersBasic_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WeakReferencesTest_PrototypeUsersBasic_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WeakReferencesTest_PrototypeUsersBasic_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut array = Handle_WeakArrayList::new_Tagged_WeakArrayList_Isolate_ptr(
            Tagged_WeakArrayList::new_ReadOnly_WeakArrayList(
                ReadOnlyRoots::new(TestWithHeapInternals::heap(this as *const TestWithHeapInternals))
                    .empty_weak_array_list(),
            ),
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
        );
        // Add some objects into the array.
        let mut index: i32 = -1;
        let map = DirectHandle_Map::new_Map(Factory::NewContextfulMapForCurrentContext(
            WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f),
            JS_OBJECT_TYPE,
            JSObject::kHeaderSize,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
            allocation_type::kMap,
        ));
        array = PrototypeUsers::Add(
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
            array,
            map,
            &raw mut index,
        );
        let _cmp = CmpEQImpl_u32_i32(
            *SafeHeapObjectSize::base_value_a903e(&mut WeakArrayList::length(array.op_arrow().op_arrow())),
            index.wrapping_add(1),
        );
        rt::check!(_cmp, V8_Fatal, c"array->length().value() == index + 1");
        let _cmp = CmpEQImpl_i32_i32(index, 1);
        rt::check!(_cmp, V8_Fatal, c"index == 1");
        let empty_index = index;
        PrototypeUsers::MarkSlotEmpty(array.op_deref(), empty_index);
        // Even though we have an empty slot, we still add to the end.
        let mut last_index = index;
        let mut old_capacity =
            *SafeHeapObjectSize::base_value_a903e(&mut WeakArrayList::capacity(array.op_arrow().op_arrow()));
        while !WeakArrayList::IsFull(array.op_arrow().op_arrow()) {
            let map = DirectHandle_Map::new_Map(Factory::NewContextfulMapForCurrentContext(
                WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f),
                JS_OBJECT_TYPE,
                JSObject::kHeaderSize,
                TERMINAL_FAST_ELEMENTS_KIND,
                0,
                allocation_type::kMap,
            ));
            array = PrototypeUsers::Add(
                WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
                array,
                map,
                &raw mut index,
            );
            let _cmp = CmpEQImpl_i32_i32(index, last_index.wrapping_add(1));
            rt::check!(_cmp, V8_Fatal, c"index == last_index + 1");
            let _cmp = CmpEQImpl_u32_i32(
                *SafeHeapObjectSize::base_value_a903e(&mut WeakArrayList::length(array.op_arrow().op_arrow())),
                index.wrapping_add(1),
            );
            rt::check!(_cmp, V8_Fatal, c"array->length().value() == index + 1");
            last_index = index;
        }
        // The next addition will fill the empty slot.
        let map = DirectHandle_Map::new_Map(Factory::NewContextfulMapForCurrentContext(
            WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f),
            JS_OBJECT_TYPE,
            JSObject::kHeaderSize,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
            allocation_type::kMap,
        ));
        array = PrototypeUsers::Add(
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
            array,
            map,
            &raw mut index,
        );
        let _cmp = CmpEQImpl_i32_i32(index, empty_index);
        rt::check!(_cmp, V8_Fatal, c"index == empty_index");
        // The next addition will make the array grow again.
        let map = DirectHandle_Map::new_Map(Factory::NewContextfulMapForCurrentContext(
            WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f),
            JS_OBJECT_TYPE,
            JSObject::kHeaderSize,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
            allocation_type::kMap,
        ));
        array = PrototypeUsers::Add(
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
            array,
            map,
            &raw mut index,
        );
        let _cmp = CmpEQImpl_u32_i32(
            *SafeHeapObjectSize::base_value_a903e(&mut WeakArrayList::length(array.op_arrow().op_arrow())),
            index.wrapping_add(1),
        );
        rt::check!(_cmp, V8_Fatal, c"array->length().value() == index + 1");
        last_index = index;
        let _cmp = CmpGTImpl_u32_u32(
            *SafeHeapObjectSize::base_value_a903e(&mut WeakArrayList::capacity(array.op_arrow().op_arrow())),
            old_capacity,
        );
        rt::check!(_cmp, V8_Fatal, c"array->capacity().value() > old_capacity");
        // Make multiple slots empty.
        let empty_index1: i32 = 1;
        let empty_index2: i32 = 2;
        PrototypeUsers::MarkSlotEmpty(array.op_deref(), empty_index1);
        PrototypeUsers::MarkSlotEmpty(array.op_deref(), empty_index2);
        // Fill the array (still adding to the end)
        old_capacity = *SafeHeapObjectSize::base_value_a903e(&mut WeakArrayList::capacity(array.op_arrow().op_arrow()));
        while !WeakArrayList::IsFull(array.op_arrow().op_arrow()) {
            let map = DirectHandle_Map::new_Map(Factory::NewContextfulMapForCurrentContext(
                WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f),
                JS_OBJECT_TYPE,
                JSObject::kHeaderSize,
                TERMINAL_FAST_ELEMENTS_KIND,
                0,
                allocation_type::kMap,
            ));
            array = PrototypeUsers::Add(
                WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
                array,
                map,
                &raw mut index,
            );
            let _cmp = CmpEQImpl_i32_i32(index, last_index.wrapping_add(1));
            rt::check!(_cmp, V8_Fatal, c"index == last_index + 1");
            let _cmp = CmpEQImpl_u32_i32(
                *SafeHeapObjectSize::base_value_a903e(&mut WeakArrayList::length(array.op_arrow().op_arrow())),
                index.wrapping_add(1),
            );
            rt::check!(_cmp, V8_Fatal, c"array->length().value() == index + 1");
            last_index = index;
        }
        // Make sure we use the empty slots in (reverse) order.
        let map = DirectHandle_Map::new_Map(Factory::NewContextfulMapForCurrentContext(
            WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f),
            JS_OBJECT_TYPE,
            JSObject::kHeaderSize,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
            allocation_type::kMap,
        ));
        array = PrototypeUsers::Add(
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
            array,
            map,
            &raw mut index,
        );
        let _cmp = CmpEQImpl_i32_i32(index, empty_index2);
        rt::check!(_cmp, V8_Fatal, c"index == empty_index2");
        let map = DirectHandle_Map::new_Map(Factory::NewContextfulMapForCurrentContext(
            WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f),
            JS_OBJECT_TYPE,
            JSObject::kHeaderSize,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
            allocation_type::kMap,
        ));
        array = PrototypeUsers::Add(
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
            array,
            map,
            &raw mut index,
        );
        let _cmp = CmpEQImpl_i32_i32(index, empty_index1);
        rt::check!(_cmp, V8_Fatal, c"index == empty_index1");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const WeakReferencesTest_PrototypeUsersBasic_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WeakReferencesTest_PrototypeUsersBasic_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WeakReferencesTest_PrototypeUsersBasic_Test_test_info_() {
    *WeakReferencesTest_PrototypeUsersBasic_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_cf6b_9cf6b);
        string::ctor_0(t_1.p(), c"WeakReferencesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PrototypeUsersBasic".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    578,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                578,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                578,
            ),
            __Cr_unique_ptr_cf6b_9cf6b::release({
                *t_4.p() = make_unique_7b44();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WeakReferencesTest_PrototypeUsersBasic_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

pub static saved_heap_object: rt::Global<Tagged_HeapObject> = rt::Global::zeroed();

pub unsafe fn TestCompactCallback_plain(p0: usize, p1: i32, p2: i32) { TestCompactCallback(rt::same_bytes(p0), p1, p2) }

pub unsafe fn TestCompactCallback(value: Tagged_HeapObject, old_index: i32, new_index: i32) {
    *saved_heap_object.p() = value;
    let _cmp = CmpEQImpl_i32_i32(old_index, 2);
    rt::check!(_cmp, V8_Fatal, c"old_index == 2");
    let _cmp = CmpEQImpl_i32_i32(new_index, 1);
    rt::check!(_cmp, V8_Fatal, c"new_index == 1");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTest_PrototypeUsersCompacted_Test {
    pub base: TestWithHeapInternalsAndContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakReferencesTest_PrototypeUsersCompacted_Test_vtable {
    pub destroy: unsafe fn(*mut WeakReferencesTest_PrototypeUsersCompacted_Test),
    pub delete: unsafe fn(*mut WeakReferencesTest_PrototypeUsersCompacted_Test),
    pub SetUp: unsafe fn(*mut WeakReferencesTest_PrototypeUsersCompacted_Test),
    pub TearDown: unsafe fn(*mut WeakReferencesTest_PrototypeUsersCompacted_Test),
    pub TestBody: unsafe fn(*mut WeakReferencesTest_PrototypeUsersCompacted_Test),
    pub Setup:
        unsafe fn(*mut WeakReferencesTest_PrototypeUsersCompacted_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WeakReferencesTest_PrototypeUsersCompacted_Test_VTABLE: rt::Const<(
    rt::VTable<WeakReferencesTest_PrototypeUsersCompacted_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakReferencesTest_PrototypeUsersCompacted_Test_vtable {
        destroy: WeakReferencesTest_PrototypeUsersCompacted_Test::dtor,
        delete: |p0| unsafe {
            WeakReferencesTest_PrototypeUsersCompacted_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WeakReferencesTest_PrototypeUsersCompacted_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WeakReferencesTest_PrototypeUsersCompacted_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(
            &raw mut manual_gc_scope,
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
        );
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let mut no_stack_scanning = rt::room!(DisableConservativeStackScanningScopeForTesting);
        DisableConservativeStackScanningScopeForTesting::ctor(
            &raw mut no_stack_scanning,
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
        );
        let _no_stack_scanning = rt::guard(&raw mut no_stack_scanning);
        let mut array = Handle_WeakArrayList::new_Tagged_WeakArrayList_Isolate_ptr(
            Tagged_WeakArrayList::new_ReadOnly_WeakArrayList(
                ReadOnlyRoots::new(TestWithHeapInternals::heap(this as *const TestWithHeapInternals))
                    .empty_weak_array_list(),
            ),
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
        );
        // Add some objects into the array.
        let mut index: i32 = -1;
        let map_cleared_by_user = DirectHandle_Map::new_Map(Factory::NewContextfulMapForCurrentContext(
            WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f),
            JS_OBJECT_TYPE,
            JSObject::kHeaderSize,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
            allocation_type::kMap,
        ));
        array = PrototypeUsers::Add(
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
            array,
            map_cleared_by_user,
            &raw mut index,
        );
        let _cmp = CmpEQImpl_i32_i32(index, 1);
        rt::check!(_cmp, V8_Fatal, c"index == 1");
        let live_map = DirectHandle_Map::new_Map(Factory::NewContextfulMapForCurrentContext(
            WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f),
            JS_OBJECT_TYPE,
            JSObject::kHeaderSize,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
            allocation_type::kMap,
        ));
        array = PrototypeUsers::Add(
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
            array,
            live_map,
            &raw mut index,
        );
        let _cmp = CmpEQImpl_i32_i32(index, 2);
        rt::check!(_cmp, V8_Fatal, c"index == 2");
        {
            let mut inner_scope =
                HandleScope::new(WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583));
            let _inner_scope = rt::guard(&raw mut inner_scope);
            let soon_dead_map = DirectHandle_Map::new_Map(Factory::NewContextfulMapForCurrentContext(
                WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f),
                JS_OBJECT_TYPE,
                JSObject::kHeaderSize,
                TERMINAL_FAST_ELEMENTS_KIND,
                0,
                allocation_type::kMap,
            ));
            array = PrototypeUsers::Add(
                WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
                array,
                soon_dead_map,
                &raw mut index,
            );
            let _cmp = CmpEQImpl_i32_i32(index, 3);
            rt::check!(_cmp, V8_Fatal, c"index == 3");
            array = HandleScope::CloseAndEscape_WeakArrayList_Handle(&raw mut inner_scope, array);
        }
        PrototypeUsers::MarkSlotEmpty(array.op_deref(), 1);
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        rt::check!(
            TaggedArrayBase_WeakArrayList_c721::get(
                array.op_arrow().op_arrow() as *const TaggedArrayBase_WeakArrayList_c721,
                3
            )
            .base
            .IsCleared(),
            V8_Fatal,
            c"array->get(3).IsCleared()"
        );
        let _cmp = CmpEQImpl_u32_i32(
            *SafeHeapObjectSize::base_value_a903e(&mut WeakArrayList::length(array.op_arrow().op_arrow())),
            3 + PrototypeUsers::kFirstIndex,
        );
        rt::check!(_cmp, V8_Fatal, c"array->length().value() == 3 + PrototypeUsers::kFirstIndex");
        let new_array = PrototypeUsers::Compact(
            DirectHandle_WeakArrayList::new_WeakArrayList(array),
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
            Some(TestCompactCallback_plain),
            allocation_type::kYoung,
        );
        let _cmp = CmpEQImpl_u32_i32(
            *SafeHeapObjectSize::base_value_a903e(&mut WeakArrayList::length(new_array.op_arrow())),
            1 + PrototypeUsers::kFirstIndex,
        );
        rt::check!(_cmp, V8_Fatal, c"new_array->length().value() == 1 + PrototypeUsers::kFirstIndex");
        let _cmp = CmpEQImpl_eb6b(*saved_heap_object.p(), live_map.op_deref());
        rt::check!(_cmp, V8_Fatal, c"saved_heap_object == *live_map");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const WeakReferencesTest_PrototypeUsersCompacted_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WeakReferencesTest_PrototypeUsersCompacted_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WeakReferencesTest_PrototypeUsersCompacted_Test_test_info_() {
    *WeakReferencesTest_PrototypeUsersCompacted_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_3b15_b22386bcee763b15);
        string::ctor_0(t_1.p(), c"WeakReferencesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PrototypeUsersCompacted".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    671,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                671,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/weak-references-unittest.cc".as_ptr(),
                671,
            ),
            __Cr_unique_ptr_3b15_b22386bcee763b15::release({
                *t_4.p() = make_unique_bdf2();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WeakReferencesTest_PrototypeUsersCompacted_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}
