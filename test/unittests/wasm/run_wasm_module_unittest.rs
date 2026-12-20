// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/run-wasm-module-unittest.cc

use crate::include::v8_exception::TryCatch;
use crate::include::v8_external::{External, kExternalPointerTypeTagDefault};
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function_callback::FunctionCallbackInfo_Value;
use crate::include::v8_local_handle::{
    Local_Data, Local_External, Local_Function, Local_FunctionTemplate, Local_Signature, Local_String_,
    MaybeLocal_Function, MaybeLocal_String_,
};
use crate::include::v8_object::side_effect_type;
use crate::include::v8_persistent_handle::{Global_String_, PersistentBase_String_};
use crate::include::v8_primitive::{
    String_, String__ExternalOneByteStringResource, String__ExternalStringResource, String__ExternalStringResourceBase,
    String__ExternalStringResourceBase_SharedMemoryUsageRecorder, String__WriteFlags,
};
use crate::include::v8_template::{FunctionTemplate, constructor_behavior};
use crate::lib::__atomic::atomic::{__atomic_base_i32_0, atomic_i32};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__memory::shared_ptr::{make_shared_bool_bool_0, shared_ptr_bool};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::api::api::{Utils, ValidateCallbackInfo_Value};
use crate::src::base::logging::{CmpEQImpl_i32_i32, V8_Fatal};
use crate::src::base::platform::platform::{Thread, Thread_Options};
use crate::src::base::strong_alias::{SafeHeapObjectSize, SharedFlag};
use crate::src::base::unique_array::{UniqueArray_const_u8, UniqueArray_u8, UniqueCopyOf_Vector_u8};
use crate::src::base::vector::{Vector_const_DirectHandle_Object, Vector_const_u8};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::signature::FunctionSig;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{AllocationHint, allocation_type, new_js_object_type};
use crate::src::copies::base::logging::CmpEQImpl_u32_u32;
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_const_i8_array;
use crate::src::copies::lib::__vector::vector::__Cr_vector_u16_afb8d;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handles::{
    DirectHandle_JSFunction, DirectHandle_JSObject, DirectHandle_Name, DirectHandle_Object,
    DirectHandle_SeqOneByteString, DirectHandle_SeqTwoByteString, DirectHandle_String_,
    DirectHandle_WasmInstanceObject, DirectHandle_WasmMemoryObject, DirectHandle_WasmModuleObject, HandleScope,
    direct_handle_Smi,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle_JSReceiver, MaybeDirectHandle_Map};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::heap::heap::{
    DisableConservativeStackScanningScopeForTesting, Heap, complete_sweeping_reason,
    heap_sweeping_forced_finalization_mode,
};
use crate::src::objects::backing_store::BackingStore;
use crate::src::objects::fixed_array::WeakArrayList;
use crate::src::objects::heap_object::{
    IsInternalizedString_Tagged_HeapObject, IsSeqOneByteString_Tagged_HeapObject, IsThinString_Tagged_HeapObject,
};
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::managed::CppGCManaged_BackingStore_Ptr;
use crate::src::objects::property_details::NONE;
use crate::src::objects::script::Script;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{SeqOneByteString, SeqTwoByteString};
use crate::src::objects::tagged_impl::Print_1_usize;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::wasm::value_type::{ValueType, kWasmExternRef, kWasmF32, kWasmF64, kWasmI32};
use crate::src::wasm::wasm_constants::{
    kCodeSectionCode, kDataSectionCode, kExternalMemory, kFunctionSectionCode, kGlobalSectionCode, kI32Code, kI64Code,
    kImportSectionCode, kMemorySectionCode, kNoMaximum, kRefCode, kTableSectionCode, kTypeSectionCode, kVoidCode,
    kWasmArrayTypeCode, kWasmFunctionTypeCode, kWasmMagic, kWasmVersion, kWithMaximum,
};
use crate::src::wasm::wasm_engine::{GetWasmEngine, WasmEngine};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmEnabledFeatures, compile_time_import};
use crate::src::wasm::wasm_init_expr::WasmInitExpr;
use crate::src::wasm::wasm_module::address_type;
use crate::src::wasm::wasm_module_builder::{
    WasmFunctionBuilder, WasmModuleBuilder, ZoneBuffer, wasm_module_builder_import_encoding,
};
use crate::src::wasm::wasm_objects::{WasmInstanceObject, WasmMemoryObject, WasmModuleObject, WasmTrustedInstanceData};
use crate::src::wasm::wasm_opcodes::{
    kExprArrayNewDefault, kExprBlock, kExprBr, kExprBrIf, kExprCallFunction, kExprDrop, kExprElse, kExprEnd,
    kExprGlobalGet, kExprGlobalSet, kExprI32Add, kExprI32Const, kExprI32Eqz, kExprI32LtS, kExprIf, kExprLocalGet,
    kExprLocalSet, kExprLocalTee, kExprLoop, kExprMemoryGrow, kExprMemorySize, kExprRefFunc, kExprReturn, kGCPrefix,
};
use crate::src::wasm::wasm_result::ErrorThrower;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::common::copies::src::base::memory::ReadLittleEndianValue_i32;
use crate::test_::common::copies::src::base::vector::VectorOf_ZoneBuffer_ref;
use crate::test_::common::flag_utils::FlagScope_bool;
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::common::wasm::wasm_macro_gen::LoadStoreOpcodeOf;
use crate::test_::common::wasm::wasm_module_runner::{
    CallWasmFunctionForTesting, CompileAndInstantiateForTesting, CompileAndRunWasmModule, CompileForTesting,
};
use crate::test_::shared::copies::src::base::logging::CmpEQImpl_i8_u16;
use crate::test_::unittests::copies::lib::__algorithm::fill::{fill___wrap_iter_i8_ptr_i8, fill___wrap_iter_u16_ptr_u16};
use crate::test_::unittests::copies::lib::__algorithm::fill_n::{fill_n_u16_ptr_i32_u16, fill_n_u8_ptr_i32_u8};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_0f55_712_b0f55, __Cr_make_unique_7766_712_d7766, __Cr_make_unique_914c_712_c914c,
    __Cr_make_unique_c421_712_bc421, __Cr_unique_ptr_67e8_867e8, __Cr_unique_ptr_6f74_f6f74,
    __Cr_unique_ptr_89f1_489f1, __Cr_unique_ptr_be39_9be39, __Cr_unique_ptr_fde8_1fde8, make_unique_079e,
    make_unique_0add, make_unique_2482, make_unique_2ede, make_unique_35ee, make_unique_37d0, make_unique_3999,
    make_unique_3ea9, make_unique_52bf, make_unique_5747, make_unique_65f9, make_unique_6d51, make_unique_6ea1,
    make_unique_6fa1, make_unique_7563, make_unique_785c, make_unique_8a65, make_unique_938b_i32_ref, make_unique_abd7,
    make_unique_d172, make_unique_d9ee, make_unique_e3c8, make_unique_fd01, unique_ptr_21a9, unique_ptr_38a0,
    unique_ptr_3cb3, unique_ptr_41b2, unique_ptr_57be, unique_ptr_5a21, unique_ptr_6df2, unique_ptr_7607,
    unique_ptr_8c93, unique_ptr_908e, unique_ptr_Regress577353387OneByteResource,
    unique_ptr_Regress577353387TwoByteResource, unique_ptr_ac7b, unique_ptr_bd8f, unique_ptr_bea0, unique_ptr_c79a,
    unique_ptr_d3d6, unique_ptr_d750, unique_ptr_ec40, unique_ptr_f4c7,
};
use crate::test_::unittests::copies::src::base::memory::WriteLittleEndianValue_i32;
use crate::test_::unittests::copies::src::base::vector::{
    ArrayVector_DirectHandle_Object_1, VectorOf_DirectHandle_Object_array_ref,
    base_VectorOf_u8_array_ref_u8_array_ref_256_3c9f9, base_VectorOf_u8_array_ref_u8_array_ref_256_ae864,
    base_VectorOf_u8_array_ref_u8_array_ref_256_b834e, base_VectorOf_u8_array_ref_u8_array_ref_256_d5133,
    base_VectorOf_u8_array_ref_u8_array_ref_256_dcf31,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_WasmExecutionTestBase, SuiteApiResolver_WasmExecutionTestBase,
};
use crate::test_::unittests::heap::heap_utils::InvokeMemoryReducingMajorGCs;
use crate::test_::unittests::wasm::wasm_runner::WasmExecutionTestBase;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub unsafe fn Cleanup(isolate: *mut Isolate) {
    // By sending a low memory notifications, we will try hard to collect all
    // garbage and will therefore also invoke all weak callbacks of actually
    // unreachable persistent handles.
    crate::include::v8_isolate::Isolate::LowMemoryNotification(isolate as *mut crate::include::v8_isolate::Isolate);
}

pub unsafe fn TestModule(zone: *mut Zone, builder: *mut WasmModuleBuilder, expected_result: i32) {
    let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::kInitialSize);
    WasmModuleBuilder::WriteTo(builder, &raw mut buffer);
    let isolate = WasmExecutionTestBase::InitIsolateOnce();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let result =
        CompileAndRunWasmModule(isolate, ZoneBuffer::begin(&raw const buffer), ZoneBuffer::end(&raw const buffer));
    let _cmp = CmpEQImpl_i32_i32(expected_result, result);
    rt::check!(_cmp, V8_Fatal, c"expected_result == result");
}

pub unsafe fn TestModuleException(zone: *mut Zone, builder: *mut WasmModuleBuilder) {
    let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::kInitialSize);
    WasmModuleBuilder::WriteTo(builder, &raw mut buffer);
    let isolate = WasmExecutionTestBase::InitIsolateOnce();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut try_catch = rt::room!(TryCatch);
    TryCatch::ctor(&raw mut try_catch, isolate as *mut crate::include::v8_isolate::Isolate);
    let _try_catch = rt::guard(&raw mut try_catch);
    CompileAndRunWasmModule(isolate, ZoneBuffer::begin(&raw const buffer), ZoneBuffer::end(&raw const buffer));
    rt::check!(TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"try_catch.HasCaught()");
    Isolate::clear_exception(isolate);
}

pub unsafe fn ExportAsMain(f: *mut WasmFunctionBuilder) {
    WasmModuleBuilder::AddExport(
        WasmFunctionBuilder::builder(f),
        string_view { __data_: c"main".as_ptr(), __size_: 4 },
        f,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTest_Run_WasmModule_Return114_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTest_Run_WasmModule_Return114_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_Return114_Test),
    pub delete: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_Return114_Test),
    pub SetUp: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_Return114_Test),
    pub TearDown: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_Return114_Test),
    pub TestBody: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_Return114_Test),
    pub Setup:
        unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_Return114_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmModuleTest_Run_WasmModule_Return114_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmModuleTest_Run_WasmModule_Return114_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmModuleTest_Run_WasmModule_Return114_Test_vtable {
        destroy: RunWasmModuleTest_Run_WasmModule_Return114_Test::dtor,
        delete: |p0| unsafe {
            RunWasmModuleTest_Run_WasmModule_Return114_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmModuleTest_Run_WasmModule_Return114_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmModuleTest_Run_WasmModule_Return114_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmModuleTest_Run_WasmModule_Return114_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let sigs = rt::room!(TestSignatures);
            let mut allocator = rt::room!(AccountingAllocator);
            AccountingAllocator::ctor(&raw mut allocator);
            let _allocator = rt::guard(&raw mut allocator);
            let mut zone = rt::room!(Zone);
            Zone::ctor(&raw mut zone, &raw mut allocator, c"TestBody".as_ptr());
            let _zone = rt::guard(&raw mut zone);
            let builder = Zone::New_WasmModuleBuilder_Zone_ptr(&raw mut zone, &mut &raw mut zone);
            let f = WasmModuleBuilder::AddFunction(builder, TestSignatures::i_v());
            ExportAsMain(f);
            let mut code: [u8; 3] = [
                kExprI32Const as u8,
                ((RunWasmModuleTest_Run_WasmModule_Return114_Test_TestBody_kReturnValue & ((1 << 7) - 1)) | 0x80) as u8,
                ((RunWasmModuleTest_Run_WasmModule_Return114_Test_TestBody_kReturnValue >> 7) & ((1 << 7) - 1)) as u8,
            ];
            WasmFunctionBuilder::EmitCode_u8_ptr(f, &raw mut code as *const u8, size_of::<[u8; 3]>() as u32);
            WasmFunctionBuilder::Emit(f, kExprEnd);
            TestModule(&raw mut zone, builder, RunWasmModuleTest_Run_WasmModule_Return114_Test_TestBody_kReturnValue);
        }
        Cleanup(WasmExecutionTestBase::InitIsolateOnce());
    }
}

pub static RunWasmModuleTest_Run_WasmModule_Return114_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmModuleTest_Run_WasmModule_Return114_Test_test_info_() {
    *RunWasmModuleTest_Run_WasmModule_Return114_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_be39_9be39);
        string::ctor_0(t_1.p(), c"RunWasmModuleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_WasmModule_Return114".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    89,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                89,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                89,
            ),
            __Cr_unique_ptr_be39_9be39::release({
                *t_4.p() = make_unique_8a65();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmModuleTest_Run_WasmModule_Return114_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub const RunWasmModuleTest_Run_WasmModule_Return114_Test_TestBody_kReturnValue: i32 = 114;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTest_Run_WasmModule_CallAdd_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTest_Run_WasmModule_CallAdd_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_CallAdd_Test),
    pub delete: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_CallAdd_Test),
    pub SetUp: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_CallAdd_Test),
    pub TearDown: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_CallAdd_Test),
    pub TestBody: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_CallAdd_Test),
    pub Setup: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_CallAdd_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmModuleTest_Run_WasmModule_CallAdd_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmModuleTest_Run_WasmModule_CallAdd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmModuleTest_Run_WasmModule_CallAdd_Test_vtable {
        destroy: RunWasmModuleTest_Run_WasmModule_CallAdd_Test::dtor,
        delete: |p0| unsafe {
            RunWasmModuleTest_Run_WasmModule_CallAdd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmModuleTest_Run_WasmModule_CallAdd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmModuleTest_Run_WasmModule_CallAdd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmModuleTest_Run_WasmModule_CallAdd_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut allocator = rt::room!(AccountingAllocator);
            AccountingAllocator::ctor(&raw mut allocator);
            let _allocator = rt::guard(&raw mut allocator);
            let mut zone = rt::room!(Zone);
            Zone::ctor(&raw mut zone, &raw mut allocator, c"TestBody".as_ptr());
            let _zone = rt::guard(&raw mut zone);
            let sigs = rt::room!(TestSignatures);
            let builder = Zone::New_WasmModuleBuilder_Zone_ptr(&raw mut zone, &mut &raw mut zone);
            let f1 = WasmModuleBuilder::AddFunction(builder, TestSignatures::i_ii());
            let param1: u16 = 0;
            let param2: u16 = 1;
            let mut code1: [u8; 5] =
                [kExprLocalGet as u8, param1 as u8, kExprLocalGet as u8, param2 as u8, kExprI32Add as u8];
            WasmFunctionBuilder::EmitCode_u8_ptr(f1, &raw mut code1 as *const u8, size_of::<[u8; 5]>() as u32);
            WasmFunctionBuilder::Emit(f1, kExprEnd);
            let f2 = WasmModuleBuilder::AddFunction(builder, TestSignatures::i_v());
            ExportAsMain(f2);
            let mut code2: [u8; 7] = [
                kExprI32Const as u8,
                ((77i32 & ((1 << 7) - 1)) | 0x80) as u8,
                ((77i32 >> 7) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (22i32 & ((1 << 7) - 1)) as u8,
                kExprCallFunction as u8,
                WasmFunctionBuilder::func_index(f1) as u8,
            ];
            WasmFunctionBuilder::EmitCode_u8_ptr(f2, &raw mut code2 as *const u8, size_of::<[u8; 7]>() as u32);
            WasmFunctionBuilder::Emit(f2, kExprEnd);
            TestModule(&raw mut zone, builder, 99);
        }
        Cleanup(WasmExecutionTestBase::InitIsolateOnce());
    }
}

pub static RunWasmModuleTest_Run_WasmModule_CallAdd_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmModuleTest_Run_WasmModule_CallAdd_Test_test_info_() {
    *RunWasmModuleTest_Run_WasmModule_CallAdd_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_6f74_f6f74);
        string::ctor_0(t_1.p(), c"RunWasmModuleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_WasmModule_CallAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    106,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                106,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                106,
            ),
            __Cr_unique_ptr_6f74_f6f74::release({
                *t_4.p() = make_unique_6d51();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmModuleTest_Run_WasmModule_CallAdd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTest_Run_WasmModule_ReadLoadedDataSegment_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTest_Run_WasmModule_ReadLoadedDataSegment_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_ReadLoadedDataSegment_Test),
    pub delete: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_ReadLoadedDataSegment_Test),
    pub SetUp: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_ReadLoadedDataSegment_Test),
    pub TearDown: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_ReadLoadedDataSegment_Test),
    pub TestBody: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_ReadLoadedDataSegment_Test),
    pub Setup: unsafe fn(
        *mut RunWasmModuleTest_Run_WasmModule_ReadLoadedDataSegment_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmModuleTest_Run_WasmModule_ReadLoadedDataSegment_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmModuleTest_Run_WasmModule_ReadLoadedDataSegment_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmModuleTest_Run_WasmModule_ReadLoadedDataSegment_Test_vtable {
        destroy: RunWasmModuleTest_Run_WasmModule_ReadLoadedDataSegment_Test::dtor,
        delete: |p0| unsafe {
            RunWasmModuleTest_Run_WasmModule_ReadLoadedDataSegment_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmModuleTest_Run_WasmModule_ReadLoadedDataSegment_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmModuleTest_Run_WasmModule_ReadLoadedDataSegment_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmModuleTest_Run_WasmModule_ReadLoadedDataSegment_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut allocator = rt::room!(AccountingAllocator);
            AccountingAllocator::ctor(&raw mut allocator);
            let _allocator = rt::guard(&raw mut allocator);
            let mut zone = rt::room!(Zone);
            Zone::ctor(&raw mut zone, &raw mut allocator, c"TestBody".as_ptr());
            let _zone = rt::guard(&raw mut zone);
            let sigs = rt::room!(TestSignatures);
            let builder = Zone::New_WasmModuleBuilder_Zone_ptr(&raw mut zone, &mut &raw mut zone);
            WasmModuleBuilder::AddMemory(builder, 16);
            let f = WasmModuleBuilder::AddFunction(builder, TestSignatures::i_v());
            ExportAsMain(f);
            let mut code: [u8; 5] = [
                kExprI32Const as u8,
                RunWasmModuleTest_Run_WasmModule_ReadLoadedDataSegment_Test_TestBody_kDataSegmentDest0
                    & ((1i32 << 7) - 1) as u8,
                LoadStoreOpcodeOf(MachineType::Int32(), false) as u8,
                0,
                0,
            ];
            WasmFunctionBuilder::EmitCode_u8_ptr(f, &raw mut code as *const u8, size_of::<[u8; 5]>() as u32);
            WasmFunctionBuilder::Emit(f, kExprEnd);
            let mut data: [u8; 4] = [0xAA, 0xBB, 0xCC, 0xDD];
            WasmModuleBuilder::AddDataSegment(
                builder,
                &raw mut data as *const u8,
                size_of::<[u8; 4]>() as u32,
                RunWasmModuleTest_Run_WasmModule_ReadLoadedDataSegment_Test_TestBody_kDataSegmentDest0 as u32,
            );
            TestModule(&raw mut zone, builder, -573785174);
        }
        Cleanup(WasmExecutionTestBase::InitIsolateOnce());
    }
}

pub static RunWasmModuleTest_Run_WasmModule_ReadLoadedDataSegment_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmModuleTest_Run_WasmModule_ReadLoadedDataSegment_Test_test_info_() {
    *RunWasmModuleTest_Run_WasmModule_ReadLoadedDataSegment_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bea0);
        string::ctor_0(t_1.p(), c"RunWasmModuleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_WasmModule_ReadLoadedDataSegment".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    132,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                132,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                132,
            ),
            unique_ptr_bea0::release({
                *t_4.p() = __Cr_make_unique_0f55_712_b0f55();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmModuleTest_Run_WasmModule_ReadLoadedDataSegment_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub const RunWasmModuleTest_Run_WasmModule_ReadLoadedDataSegment_Test_TestBody_kDataSegmentDest0: u8 = 12;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTest_Run_WasmModule_CheckMemoryIsZero_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTest_Run_WasmModule_CheckMemoryIsZero_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_CheckMemoryIsZero_Test),
    pub delete: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_CheckMemoryIsZero_Test),
    pub SetUp: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_CheckMemoryIsZero_Test),
    pub TearDown: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_CheckMemoryIsZero_Test),
    pub TestBody: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_CheckMemoryIsZero_Test),
    pub Setup: unsafe fn(
        *mut RunWasmModuleTest_Run_WasmModule_CheckMemoryIsZero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmModuleTest_Run_WasmModule_CheckMemoryIsZero_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmModuleTest_Run_WasmModule_CheckMemoryIsZero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmModuleTest_Run_WasmModule_CheckMemoryIsZero_Test_vtable {
        destroy: RunWasmModuleTest_Run_WasmModule_CheckMemoryIsZero_Test::dtor,
        delete: |p0| unsafe {
            RunWasmModuleTest_Run_WasmModule_CheckMemoryIsZero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmModuleTest_Run_WasmModule_CheckMemoryIsZero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmModuleTest_Run_WasmModule_CheckMemoryIsZero_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmModuleTest_Run_WasmModule_CheckMemoryIsZero_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut allocator = rt::room!(AccountingAllocator);
            AccountingAllocator::ctor(&raw mut allocator);
            let _allocator = rt::guard(&raw mut allocator);
            let mut zone = rt::room!(Zone);
            Zone::ctor(&raw mut zone, &raw mut allocator, c"TestBody".as_ptr());
            let _zone = rt::guard(&raw mut zone);
            let sigs = rt::room!(TestSignatures);
            let builder = Zone::New_WasmModuleBuilder_Zone_ptr(&raw mut zone, &mut &raw mut zone);
            WasmModuleBuilder::AddMemory(builder, 16);
            let f = WasmModuleBuilder::AddFunction(builder, TestSignatures::i_v());
            let localIndex = WasmFunctionBuilder::AddLocal(f, kWasmI32.to_ValueType()) as u16;
            ExportAsMain(f);
            let mut code: [u8; 40] = [
                kExprBlock as u8,
                kI32Code,
                kExprLoop as u8,
                kVoidCode,
                kExprLocalGet as u8,
                localIndex as u8,
                kExprI32Const as u8,
                ((RunWasmModuleTest_Run_WasmModule_CheckMemoryIsZero_Test_TestBody_kCheckSize & ((1 << 7) - 1)) | 0x80)
                    as u8,
                (((RunWasmModuleTest_Run_WasmModule_CheckMemoryIsZero_Test_TestBody_kCheckSize >> 7) & ((1 << 7) - 1))
                    | 0x80) as u8,
                ((RunWasmModuleTest_Run_WasmModule_CheckMemoryIsZero_Test_TestBody_kCheckSize >> 14) & ((1 << 7) - 1))
                    as u8,
                kExprI32LtS as u8,
                kExprIf as u8,
                kVoidCode,
                kExprLocalGet as u8,
                localIndex as u8,
                LoadStoreOpcodeOf(MachineType::Int32(), false) as u8,
                0,
                0,
                kExprIf as u8,
                kVoidCode,
                kExprI32Const as u8,
                (-1i32 & ((1 << 7) - 1)) as u8,
                kExprBr as u8,
                3,
                kExprElse as u8,
                kExprLocalGet as u8,
                localIndex as u8,
                kExprI32Const as u8,
                4,
                kExprI32Add as u8,
                kExprLocalSet as u8,
                localIndex as u8,
                kExprEnd as u8,
                kExprBr as u8,
                1,
                kExprEnd as u8,
                kExprEnd as u8,
                kExprI32Const as u8,
                (11i32 & ((1 << 7) - 1)) as u8,
                kExprEnd as u8,
            ];
            WasmFunctionBuilder::EmitCode_u8_ptr(f, &raw mut code as *const u8, size_of::<[u8; 40]>() as u32);
            WasmFunctionBuilder::Emit(f, kExprEnd);
            TestModule(&raw mut zone, builder, 11);
        }
        Cleanup(WasmExecutionTestBase::InitIsolateOnce());
    }
}

pub static RunWasmModuleTest_Run_WasmModule_CheckMemoryIsZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmModuleTest_Run_WasmModule_CheckMemoryIsZero_Test_test_info_() {
    *RunWasmModuleTest_Run_WasmModule_CheckMemoryIsZero_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d750);
        string::ctor_0(t_1.p(), c"RunWasmModuleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_WasmModule_CheckMemoryIsZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    154,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                154,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                154,
            ),
            unique_ptr_d750::release({
                *t_4.p() = make_unique_35ee();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmModuleTest_Run_WasmModule_CheckMemoryIsZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub const RunWasmModuleTest_Run_WasmModule_CheckMemoryIsZero_Test_TestBody_kCheckSize: i32 = 16 * 1024;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTest_Run_WasmModule_CallMain_recursive_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTest_Run_WasmModule_CallMain_recursive_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_CallMain_recursive_Test),
    pub delete: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_CallMain_recursive_Test),
    pub SetUp: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_CallMain_recursive_Test),
    pub TearDown: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_CallMain_recursive_Test),
    pub TestBody: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_CallMain_recursive_Test),
    pub Setup: unsafe fn(
        *mut RunWasmModuleTest_Run_WasmModule_CallMain_recursive_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmModuleTest_Run_WasmModule_CallMain_recursive_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmModuleTest_Run_WasmModule_CallMain_recursive_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmModuleTest_Run_WasmModule_CallMain_recursive_Test_vtable {
        destroy: RunWasmModuleTest_Run_WasmModule_CallMain_recursive_Test::dtor,
        delete: |p0| unsafe {
            RunWasmModuleTest_Run_WasmModule_CallMain_recursive_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmModuleTest_Run_WasmModule_CallMain_recursive_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmModuleTest_Run_WasmModule_CallMain_recursive_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmModuleTest_Run_WasmModule_CallMain_recursive_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut allocator = rt::room!(AccountingAllocator);
            AccountingAllocator::ctor(&raw mut allocator);
            let _allocator = rt::guard(&raw mut allocator);
            let mut zone = rt::room!(Zone);
            Zone::ctor(&raw mut zone, &raw mut allocator, c"TestBody".as_ptr());
            let _zone = rt::guard(&raw mut zone);
            let sigs = rt::room!(TestSignatures);
            let builder = Zone::New_WasmModuleBuilder_Zone_ptr(&raw mut zone, &mut &raw mut zone);
            WasmModuleBuilder::AddMemory(builder, 16);
            let f = WasmModuleBuilder::AddFunction(builder, TestSignatures::i_v());
            let localIndex = WasmFunctionBuilder::AddLocal(f, kWasmI32.to_ValueType()) as u16;
            ExportAsMain(f);
            let mut code: [u8; 32] = [
                kExprI32Const as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
                LoadStoreOpcodeOf(MachineType::Int32(), false) as u8,
                0,
                0,
                kExprLocalSet as u8,
                localIndex as u8,
                kExprLocalGet as u8,
                localIndex as u8,
                kExprI32Const as u8,
                (5i32 & ((1 << 7) - 1)) as u8,
                kExprI32LtS as u8,
                kExprIf as u8,
                kI32Code,
                kExprI32Const as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                localIndex as u8,
                kExprI32Const as u8,
                1,
                kExprI32Add as u8,
                kExprLocalTee as u8,
                localIndex as u8,
                LoadStoreOpcodeOf(MachineType::Int32(), true) as u8,
                0,
                0,
                kExprCallFunction as u8,
                0,
                kExprElse as u8,
                kExprI32Const as u8,
                (55i32 & ((1 << 7) - 1)) as u8,
                kExprEnd as u8,
            ];
            WasmFunctionBuilder::EmitCode_u8_ptr(f, &raw mut code as *const u8, size_of::<[u8; 32]>() as u32);
            WasmFunctionBuilder::Emit(f, kExprEnd);
            TestModule(&raw mut zone, builder, 55);
        }
        Cleanup(WasmExecutionTestBase::InitIsolateOnce());
    }
}

pub static RunWasmModuleTest_Run_WasmModule_CallMain_recursive_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmModuleTest_Run_WasmModule_CallMain_recursive_Test_test_info_() {
    *RunWasmModuleTest_Run_WasmModule_CallMain_recursive_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_67e8_867e8);
        string::ctor_0(t_1.p(), c"RunWasmModuleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_WasmModule_CallMain_recursive".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    181,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                181,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                181,
            ),
            __Cr_unique_ptr_67e8_867e8::release({
                *t_4.p() = make_unique_5747();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmModuleTest_Run_WasmModule_CallMain_recursive_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTest_Run_WasmModule_Global_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTest_Run_WasmModule_Global_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_Global_Test),
    pub delete: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_Global_Test),
    pub SetUp: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_Global_Test),
    pub TearDown: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_Global_Test),
    pub TestBody: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_Global_Test),
    pub Setup: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_Global_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmModuleTest_Run_WasmModule_Global_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmModuleTest_Run_WasmModule_Global_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmModuleTest_Run_WasmModule_Global_Test_vtable {
        destroy: RunWasmModuleTest_Run_WasmModule_Global_Test::dtor,
        delete: |p0| unsafe {
            RunWasmModuleTest_Run_WasmModule_Global_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmModuleTest_Run_WasmModule_Global_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmModuleTest_Run_WasmModule_Global_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmModuleTest_Run_WasmModule_Global_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut allocator = rt::room!(AccountingAllocator);
            AccountingAllocator::ctor(&raw mut allocator);
            let _allocator = rt::guard(&raw mut allocator);
            let mut zone = rt::room!(Zone);
            Zone::ctor(&raw mut zone, &raw mut allocator, c"TestBody".as_ptr());
            let _zone = rt::guard(&raw mut zone);
            let sigs = rt::room!(TestSignatures);
            let builder = Zone::New_WasmModuleBuilder_Zone_ptr(&raw mut zone, &mut &raw mut zone);
            let global1 =
                WasmModuleBuilder::AddGlobal(builder, kWasmI32.to_ValueType(), true, WasmInitExpr::new_i32(0));
            let global2 =
                WasmModuleBuilder::AddGlobal(builder, kWasmI32.to_ValueType(), true, WasmInitExpr::new_i32(0));
            let f1 = WasmModuleBuilder::AddFunction(builder, TestSignatures::i_v());
            let mut code1: [u8; 5] =
                [kExprGlobalGet as u8, global1 as u8, kExprGlobalGet as u8, global2 as u8, kExprI32Add as u8];
            WasmFunctionBuilder::EmitCode_u8_ptr(f1, &raw mut code1 as *const u8, size_of::<[u8; 5]>() as u32);
            WasmFunctionBuilder::Emit(f1, kExprEnd);
            let f2 = WasmModuleBuilder::AddFunction(builder, TestSignatures::i_v());
            ExportAsMain(f2);
            let mut code2: [u8; 11] = [
                kExprI32Const as u8,
                (56i32 & ((1 << 7) - 1)) as u8,
                kExprGlobalSet as u8,
                global1 as u8,
                kExprI32Const as u8,
                (41i32 & ((1 << 7) - 1)) as u8,
                kExprGlobalSet as u8,
                global2 as u8,
                kExprCallFunction as u8,
                WasmFunctionBuilder::func_index(f1) as u8,
                kExprReturn as u8,
            ];
            WasmFunctionBuilder::EmitCode_u8_ptr(f2, &raw mut code2 as *const u8, size_of::<[u8; 11]>() as u32);
            WasmFunctionBuilder::Emit(f2, kExprEnd);
            TestModule(&raw mut zone, builder, 97);
        }
        Cleanup(WasmExecutionTestBase::InitIsolateOnce());
    }
}

pub static RunWasmModuleTest_Run_WasmModule_Global_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmModuleTest_Run_WasmModule_Global_Test_test_info_() {
    *RunWasmModuleTest_Run_WasmModule_Global_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3cb3);
        string::ctor_0(t_1.p(), c"RunWasmModuleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_WasmModule_Global".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    207,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                207,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                207,
            ),
            unique_ptr_3cb3::release({
                *t_4.p() = make_unique_3999();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmModuleTest_Run_WasmModule_Global_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTest_MemorySize_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTest_MemorySize_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmModuleTest_MemorySize_Test),
    pub delete: unsafe fn(*mut RunWasmModuleTest_MemorySize_Test),
    pub SetUp: unsafe fn(*mut RunWasmModuleTest_MemorySize_Test),
    pub TearDown: unsafe fn(*mut RunWasmModuleTest_MemorySize_Test),
    pub TestBody: unsafe fn(*mut RunWasmModuleTest_MemorySize_Test),
    pub Setup: unsafe fn(*mut RunWasmModuleTest_MemorySize_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmModuleTest_MemorySize_Test_VTABLE: rt::Const<
    (rt::VTable<RunWasmModuleTest_MemorySize_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmModuleTest_MemorySize_Test_vtable {
        destroy: RunWasmModuleTest_MemorySize_Test::dtor,
        delete: |p0| unsafe {
            RunWasmModuleTest_MemorySize_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmModuleTest_MemorySize_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmModuleTest_MemorySize_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmModuleTest_MemorySize_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            // Initial memory size is 16, see wasm-module-builder.cc
            let sigs = rt::room!(TestSignatures);
            let mut allocator = rt::room!(AccountingAllocator);
            AccountingAllocator::ctor(&raw mut allocator);
            let _allocator = rt::guard(&raw mut allocator);
            let mut zone = rt::room!(Zone);
            Zone::ctor(&raw mut zone, &raw mut allocator, c"TestBody".as_ptr());
            let _zone = rt::guard(&raw mut zone);
            let builder = Zone::New_WasmModuleBuilder_Zone_ptr(&raw mut zone, &mut &raw mut zone);
            WasmModuleBuilder::AddMemory(builder, 16);
            let f = WasmModuleBuilder::AddFunction(builder, TestSignatures::i_v());
            ExportAsMain(f);
            let mut code: [u8; 2] = [kExprMemorySize as u8, 0];
            WasmFunctionBuilder::EmitCode_u8_ptr(f, &raw mut code as *const u8, size_of::<[u8; 2]>() as u32);
            WasmFunctionBuilder::Emit(f, kExprEnd);
            TestModule(&raw mut zone, builder, RunWasmModuleTest_MemorySize_Test_TestBody_kExpectedValue);
        }
        Cleanup(WasmExecutionTestBase::InitIsolateOnce());
    }
}

pub static RunWasmModuleTest_MemorySize_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmModuleTest_MemorySize_Test_test_info_() {
    *RunWasmModuleTest_MemorySize_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bd8f);
        string::ctor_0(t_1.p(), c"RunWasmModuleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MemorySize".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    231,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                231,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                231,
            ),
            unique_ptr_bd8f::release({
                *t_4.p() = __Cr_make_unique_914c_712_c914c();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmModuleTest_MemorySize_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

// Initial memory size is 16, see wasm-module-builder.cc
pub const RunWasmModuleTest_MemorySize_Test_TestBody_kExpectedValue: i32 = 16;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTest_Run_WasmModule_MemSize_GrowMem_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTest_Run_WasmModule_MemSize_GrowMem_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_MemSize_GrowMem_Test),
    pub delete: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_MemSize_GrowMem_Test),
    pub SetUp: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_MemSize_GrowMem_Test),
    pub TearDown: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_MemSize_GrowMem_Test),
    pub TestBody: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_MemSize_GrowMem_Test),
    pub Setup: unsafe fn(
        *mut RunWasmModuleTest_Run_WasmModule_MemSize_GrowMem_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmModuleTest_Run_WasmModule_MemSize_GrowMem_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmModuleTest_Run_WasmModule_MemSize_GrowMem_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmModuleTest_Run_WasmModule_MemSize_GrowMem_Test_vtable {
        destroy: RunWasmModuleTest_Run_WasmModule_MemSize_GrowMem_Test::dtor,
        delete: |p0| unsafe {
            RunWasmModuleTest_Run_WasmModule_MemSize_GrowMem_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmModuleTest_Run_WasmModule_MemSize_GrowMem_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmModuleTest_Run_WasmModule_MemSize_GrowMem_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmModuleTest_Run_WasmModule_MemSize_GrowMem_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            // Initial memory size = 16 + MemoryGrow(10)
            let sigs = rt::room!(TestSignatures);
            let mut allocator = rt::room!(AccountingAllocator);
            AccountingAllocator::ctor(&raw mut allocator);
            let _allocator = rt::guard(&raw mut allocator);
            let mut zone = rt::room!(Zone);
            Zone::ctor(&raw mut zone, &raw mut allocator, c"TestBody".as_ptr());
            let _zone = rt::guard(&raw mut zone);
            let builder = Zone::New_WasmModuleBuilder_Zone_ptr(&raw mut zone, &mut &raw mut zone);
            WasmModuleBuilder::AddMemory(builder, 16);
            let f = WasmModuleBuilder::AddFunction(builder, TestSignatures::i_v());
            ExportAsMain(f);
            let mut code: [u8; 7] = [
                kExprI32Const as u8,
                (10i32 & ((1 << 7) - 1)) as u8,
                kExprMemoryGrow as u8,
                0,
                kExprDrop as u8,
                kExprMemorySize as u8,
                0,
            ];
            WasmFunctionBuilder::EmitCode_u8_ptr(f, &raw mut code as *const u8, size_of::<[u8; 7]>() as u32);
            WasmFunctionBuilder::Emit(f, kExprEnd);
            TestModule(
                &raw mut zone,
                builder,
                RunWasmModuleTest_Run_WasmModule_MemSize_GrowMem_Test_TestBody_kExpectedValue,
            );
        }
        Cleanup(WasmExecutionTestBase::InitIsolateOnce());
    }
}

pub static RunWasmModuleTest_Run_WasmModule_MemSize_GrowMem_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmModuleTest_Run_WasmModule_MemSize_GrowMem_Test_test_info_() {
    *RunWasmModuleTest_Run_WasmModule_MemSize_GrowMem_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_908e);
        string::ctor_0(t_1.p(), c"RunWasmModuleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_WasmModule_MemSize_GrowMem".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    250,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                250,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                250,
            ),
            unique_ptr_908e::release({
                *t_4.p() = make_unique_3ea9();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmModuleTest_Run_WasmModule_MemSize_GrowMem_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

// Initial memory size = 16 + MemoryGrow(10)
pub const RunWasmModuleTest_Run_WasmModule_MemSize_GrowMem_Test_TestBody_kExpectedValue: i32 = 26;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTest_MemoryGrowZero_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTest_MemoryGrowZero_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmModuleTest_MemoryGrowZero_Test),
    pub delete: unsafe fn(*mut RunWasmModuleTest_MemoryGrowZero_Test),
    pub SetUp: unsafe fn(*mut RunWasmModuleTest_MemoryGrowZero_Test),
    pub TearDown: unsafe fn(*mut RunWasmModuleTest_MemoryGrowZero_Test),
    pub TestBody: unsafe fn(*mut RunWasmModuleTest_MemoryGrowZero_Test),
    pub Setup: unsafe fn(*mut RunWasmModuleTest_MemoryGrowZero_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmModuleTest_MemoryGrowZero_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmModuleTest_MemoryGrowZero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmModuleTest_MemoryGrowZero_Test_vtable {
        destroy: RunWasmModuleTest_MemoryGrowZero_Test::dtor,
        delete: |p0| unsafe {
            RunWasmModuleTest_MemoryGrowZero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmModuleTest_MemoryGrowZero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmModuleTest_MemoryGrowZero_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmModuleTest_MemoryGrowZero_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            // Initial memory size is 16, see wasm-module-builder.cc
            let sigs = rt::room!(TestSignatures);
            let mut allocator = rt::room!(AccountingAllocator);
            AccountingAllocator::ctor(&raw mut allocator);
            let _allocator = rt::guard(&raw mut allocator);
            let mut zone = rt::room!(Zone);
            Zone::ctor(&raw mut zone, &raw mut allocator, c"TestBody".as_ptr());
            let _zone = rt::guard(&raw mut zone);
            let builder = Zone::New_WasmModuleBuilder_Zone_ptr(&raw mut zone, &mut &raw mut zone);
            WasmModuleBuilder::AddMemory(builder, 16);
            let f = WasmModuleBuilder::AddFunction(builder, TestSignatures::i_v());
            ExportAsMain(f);
            let mut code: [u8; 8] = [
                kExprI32Const as u8,
                ((0i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprMemoryGrow as u8,
                0,
            ];
            WasmFunctionBuilder::EmitCode_u8_ptr(f, &raw mut code as *const u8, size_of::<[u8; 8]>() as u32);
            WasmFunctionBuilder::Emit(f, kExprEnd);
            TestModule(&raw mut zone, builder, RunWasmModuleTest_MemoryGrowZero_Test_TestBody_kExpectedValue);
        }
        Cleanup(WasmExecutionTestBase::InitIsolateOnce());
    }
}

pub static RunWasmModuleTest_MemoryGrowZero_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmModuleTest_MemoryGrowZero_Test_test_info_() {
    *RunWasmModuleTest_MemoryGrowZero_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c79a);
        string::ctor_0(t_1.p(), c"RunWasmModuleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MemoryGrowZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    270,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                270,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                270,
            ),
            unique_ptr_c79a::release({
                *t_4.p() = make_unique_6fa1();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmModuleTest_MemoryGrowZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

// Initial memory size is 16, see wasm-module-builder.cc
pub const RunWasmModuleTest_MemoryGrowZero_Test_TestBody_kExpectedValue: i32 = 16;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterruptThread {
    pub base: Thread,
    pub isolate_: *mut Isolate,
    pub memory_: *mut atomic_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterruptThread_vtable {
    pub destroy: unsafe fn(*mut InterruptThread),
    pub delete: unsafe fn(*mut InterruptThread),
    pub Run: unsafe fn(*mut InterruptThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut InterruptThread),
    pub Dispatch: unsafe fn(*mut InterruptThread),
}

impl rt::Destroy for InterruptThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut InterruptThread) { InterruptThread::dtor(this) }
}

pub static InterruptThread_VTABLE: rt::Const<(rt::VTable<InterruptThread_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InterruptThread_vtable {
        destroy: InterruptThread::dtor,
        delete: |p0| unsafe {
            InterruptThread::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: InterruptThread::Run,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
    },
},));

impl InterruptThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, memory: *mut atomic_i32) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"TestInterruptLoop".as_ptr(), 0));
        (*this).base.vptr = &raw const InterruptThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).memory_ = memory;
    }

    #[inline]
    pub unsafe fn OnInterrupt(isolate: *mut crate::include::v8_isolate::Isolate, data: *mut rt::c_void) {
        let m = data as *mut i32;
        // Set the interrupt location to 0 to break the loop in {TestInterruptLoop}.
        let ptr = m.offset(Self::interrupt_location_ as isize) as usize;
        WriteLittleEndianValue_i32(ptr, Self::interrupt_value_);
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        // Wait for the main thread to write the signal value.
        let mut val: i32 = 0;
        loop {
            val = __atomic_base_i32_0::load(&raw const (*(*this).memory_.add(0)).base.base, memory_order_relaxed);
            val = ReadLittleEndianValue_i32(&raw mut val as usize);
            if val == Self::signal_value_ {
                break;
            }
        }
        Isolate::RequestInterrupt((*this).isolate_, Some(Self::OnInterrupt), (*this).memory_ as *mut rt::c_void);
    }

    pub const interrupt_location_: i32 = 10;

    pub const interrupt_value_: i32 = 154;

    pub const signal_value_: i32 = 1221;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTest_TestInterruptLoop_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTest_TestInterruptLoop_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmModuleTest_TestInterruptLoop_Test),
    pub delete: unsafe fn(*mut RunWasmModuleTest_TestInterruptLoop_Test),
    pub SetUp: unsafe fn(*mut RunWasmModuleTest_TestInterruptLoop_Test),
    pub TearDown: unsafe fn(*mut RunWasmModuleTest_TestInterruptLoop_Test),
    pub TestBody: unsafe fn(*mut RunWasmModuleTest_TestInterruptLoop_Test),
    pub Setup: unsafe fn(*mut RunWasmModuleTest_TestInterruptLoop_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmModuleTest_TestInterruptLoop_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmModuleTest_TestInterruptLoop_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmModuleTest_TestInterruptLoop_Test_vtable {
        destroy: RunWasmModuleTest_TestInterruptLoop_Test::dtor,
        delete: |p0| unsafe {
            RunWasmModuleTest_TestInterruptLoop_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmModuleTest_TestInterruptLoop_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmModuleTest_TestInterruptLoop_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmModuleTest_TestInterruptLoop_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            // Do not dump the module of this test because it contains an infinite loop.
            if FlagValues::dump_wasm_module.to_bool() {
                return;
            }
            // This test tests that WebAssembly loops can be interrupted, i.e. that if
            // an
            // InterruptCallback is registered by {Isolate::RequestInterrupt}, then the
            // InterruptCallback is eventually called even if a loop in WebAssembly code
            // is executed.
            // Test setup:
            // The main thread executes a WebAssembly function with a loop. In the loop
            // {signal_value_} is written to memory to signal a helper thread that the
            // main thread reached the loop in the WebAssembly program. When the helper
            // thread reads {signal_value_} from memory, it registers the
            // InterruptCallback. Upon exeution, the InterruptCallback write into the
            // WebAssemblyMemory to end the loop in the WebAssembly program.
            let sigs = rt::room!(TestSignatures);
            let isolate = WasmExecutionTestBase::InitIsolateOnce();
            let mut allocator = rt::room!(AccountingAllocator);
            AccountingAllocator::ctor(&raw mut allocator);
            let _allocator = rt::guard(&raw mut allocator);
            let mut zone = rt::room!(Zone);
            Zone::ctor(&raw mut zone, &raw mut allocator, c"TestBody".as_ptr());
            let _zone = rt::guard(&raw mut zone);
            let builder = Zone::New_WasmModuleBuilder_Zone_ptr(&raw mut zone, &mut &raw mut zone);
            WasmModuleBuilder::AddMemory(builder, 16);
            let f = WasmModuleBuilder::AddFunction(builder, TestSignatures::i_v());
            ExportAsMain(f);
            let mut code: [u8; 35] = [
                kExprLoop as u8,
                kVoidCode,
                kExprI32Const as u8,
                (((InterruptThread::interrupt_location_ * 4) & ((1 << 7) - 1)) | 0x80) as u8,
                ((((InterruptThread::interrupt_location_ * 4) >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                ((((InterruptThread::interrupt_location_ * 4) >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                ((((InterruptThread::interrupt_location_ * 4) >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                (((InterruptThread::interrupt_location_ * 4) >> 28) & ((1 << 7) - 1)) as u8,
                LoadStoreOpcodeOf(MachineType::Int32(), false) as u8,
                0,
                0,
                kExprI32Eqz as u8,
                kExprIf as u8,
                kVoidCode,
                kExprI32Const as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                ((InterruptThread::signal_value_ & ((1 << 7) - 1)) | 0x80) as u8,
                (((InterruptThread::signal_value_ >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((InterruptThread::signal_value_ >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((InterruptThread::signal_value_ >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((InterruptThread::signal_value_ >> 28) & ((1 << 7) - 1)) as u8,
                LoadStoreOpcodeOf(MachineType::Int32(), true) as u8,
                0,
                0,
                kExprBr as u8,
                1,
                kExprEnd as u8,
                kExprEnd as u8,
                kExprI32Const as u8,
                ((121i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((121i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((121i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((121i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((121i32 >> 28) & ((1 << 7) - 1)) as u8,
            ];
            WasmFunctionBuilder::EmitCode_u8_ptr(f, &raw mut code as *const u8, size_of::<[u8; 35]>() as u32);
            WasmFunctionBuilder::Emit(f, kExprEnd);
            let mut buffer = ZoneBuffer::new(&raw mut zone, ZoneBuffer::kInitialSize);
            WasmModuleBuilder::WriteTo(builder, &raw mut buffer);
            let _scope = rt::scoped(HandleScope::new(isolate));
            let mut thrower = rt::room!(ErrorThrower);
            ErrorThrower::ctor(&raw mut thrower, isolate, c"Test".as_ptr());
            let _thrower = rt::guard(&raw mut thrower);
            let instance: DirectHandle_WasmInstanceObject = CompileAndInstantiateForTesting(
                isolate,
                &raw mut thrower,
                VectorOf_ZoneBuffer_ref(&raw mut buffer).to_Vector_const_u8_u8(),
            )
            .ToHandleChecked();
            let mut backing_store = WasmMemoryObject::backing_store(
                WasmTrustedInstanceData::memory_object(
                    WasmInstanceObject::trusted_data(
                        instance.op_arrow().op_arrow().op_arrow(),
                        IsolateForSandbox::new_Isolate(isolate),
                    )
                    .op_arrow(),
                    0,
                )
                .op_arrow(),
            );
            let _backing_store = rt::guard(&raw mut backing_store);
            let memory_array =
                BackingStore::buffer_start(CppGCManaged_BackingStore_Ptr::op_arrow(&raw mut backing_store))
                    as *mut atomic_i32;
            rt::large!(thread, InterruptThread);
            InterruptThread::ctor(thread, isolate, memory_array);
            let _thread = rt::guard(thread);
            rt::check!(Thread::Start(thread as *mut Thread), V8_Fatal, c"thread.Start()");
            CallWasmFunctionForTesting(
                isolate,
                instance,
                c"main".as_ptr(),
                Vector_const_DirectHandle_Object::new(),
                std::ptr::null_mut::<unique_ptr_const_i8_array>(),
            );
            let address = memory_array.offset(InterruptThread::interrupt_location_ as isize) as usize;
            let _cmp = CmpEQImpl_i32_i32(InterruptThread::interrupt_value_, ReadLittleEndianValue_i32(address));
            rt::check!(_cmp, V8_Fatal, c"InterruptThread::interrupt_value_ == ReadLittleEndianValue<int32_t>(address)");
        }
        Cleanup(WasmExecutionTestBase::InitIsolateOnce());
    }
}

pub static RunWasmModuleTest_TestInterruptLoop_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmModuleTest_TestInterruptLoop_Test_test_info_() {
    *RunWasmModuleTest_TestInterruptLoop_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ac7b);
        string::ctor_0(t_1.p(), c"RunWasmModuleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestInterruptLoop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    320,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                320,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                320,
            ),
            unique_ptr_ac7b::release({
                *t_4.p() = make_unique_52bf();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmModuleTest_TestInterruptLoop_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Regress577353387OneByteResource {
    pub base: String__ExternalOneByteStringResource,
    pub data_: string,
    pub disposed_: shared_ptr_bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Regress577353387OneByteResource_vtable {
    pub destroy: unsafe fn(*mut Regress577353387OneByteResource),
    pub delete: unsafe fn(*mut Regress577353387OneByteResource),
    pub IsCacheable: unsafe fn(*const Regress577353387OneByteResource) -> bool,
    pub Unaccount: unsafe fn(*mut Regress577353387OneByteResource, *mut crate::include::v8_isolate::Isolate),
    pub EstimateMemoryUsage: unsafe fn(*const Regress577353387OneByteResource) -> usize,
    pub EstimateSharedMemoryUsage: unsafe fn(
        *const Regress577353387OneByteResource,
        *mut String__ExternalStringResourceBase_SharedMemoryUsageRecorder,
    ),
    pub Dispose: unsafe fn(*mut Regress577353387OneByteResource),
    pub Lock: unsafe fn(*const Regress577353387OneByteResource),
    pub Unlock: unsafe fn(*const Regress577353387OneByteResource),
    pub data: unsafe fn(*const Regress577353387OneByteResource) -> *const i8,
    pub length: unsafe fn(*const Regress577353387OneByteResource) -> usize,
}

pub static Regress577353387OneByteResource_VTABLE: rt::Const<(rt::VTable<Regress577353387OneByteResource_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Regress577353387OneByteResource_vtable {
            destroy: Regress577353387OneByteResource::dtor,
            delete: |p0| unsafe {
                Regress577353387OneByteResource::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            IsCacheable: |p0| unsafe {
                String__ExternalStringResourceBase::IsCacheable(p0 as *const String__ExternalStringResourceBase)
            },
            Unaccount: |p0, p1| unsafe {
                String__ExternalStringResourceBase::Unaccount(p0 as *mut String__ExternalStringResourceBase, p1)
            },
            EstimateMemoryUsage: |p0| unsafe {
                String__ExternalStringResourceBase::EstimateMemoryUsage(p0 as *const String__ExternalStringResourceBase)
            },
            EstimateSharedMemoryUsage: |p0, p1| unsafe {
                String__ExternalStringResourceBase::EstimateSharedMemoryUsage(
                    p0 as *const String__ExternalStringResourceBase,
                    p1,
                )
            },
            Dispose: |p0| unsafe {
                String__ExternalStringResourceBase::Dispose(p0 as *mut String__ExternalStringResourceBase)
            },
            Lock: |p0| unsafe {
                String__ExternalStringResourceBase::Lock(p0 as *const String__ExternalStringResourceBase)
            },
            Unlock: |p0| unsafe {
                String__ExternalStringResourceBase::Unlock(p0 as *const String__ExternalStringResourceBase)
            },
            data: Regress577353387OneByteResource::data,
            length: Regress577353387OneByteResource::length,
        },
    },));

impl Regress577353387OneByteResource {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, length: usize, ch: i8, mut disposed: shared_ptr_bool) {
        let _disposed = rt::guard(&raw mut disposed);
        *(this as *mut String__ExternalOneByteStringResource) = String__ExternalOneByteStringResource::new();
        (*this).base.base.vptr = &raw const Regress577353387OneByteResource_VTABLE.0.0.slots as *const rt::Table;
        string::ctor_0_usize(&raw mut (*this).data_, length, ch, rt::zeroed!(allocator_i8));
        (*this).disposed_ = shared_ptr_bool::__Cr_new_shared_ptr_bool_ref_adaab(&raw mut disposed);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const Regress577353387OneByteResource_VTABLE.0.0.slots as *const rt::Table;
        fill___wrap_iter_i8_ptr_i8(
            string::begin(&raw mut (*this).data_),
            string::end(&raw mut (*this).data_),
            &(b'X' as i8),
        );
        if (*this).disposed_.to_bool() {
            *(*this).disposed_.op_deref() = true;
        }
        shared_ptr_bool::dtor(&raw mut (*this).disposed_);
        string::dtor(&raw mut (*this).data_);
        String__ExternalOneByteStringResource::dtor(this as *mut String__ExternalOneByteStringResource);
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const i8 { string::data_const(&raw const (*this).data_) }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { string::size(&raw const (*this).data_) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Regress577353387TwoByteResource {
    pub base: String__ExternalStringResource,
    pub data_: __Cr_vector_u16_afb8d,
    pub disposed_: shared_ptr_bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Regress577353387TwoByteResource_vtable {
    pub destroy: unsafe fn(*mut Regress577353387TwoByteResource),
    pub delete: unsafe fn(*mut Regress577353387TwoByteResource),
    pub IsCacheable: unsafe fn(*const Regress577353387TwoByteResource) -> bool,
    pub Unaccount: unsafe fn(*mut Regress577353387TwoByteResource, *mut crate::include::v8_isolate::Isolate),
    pub EstimateMemoryUsage: unsafe fn(*const Regress577353387TwoByteResource) -> usize,
    pub EstimateSharedMemoryUsage: unsafe fn(
        *const Regress577353387TwoByteResource,
        *mut String__ExternalStringResourceBase_SharedMemoryUsageRecorder,
    ),
    pub Dispose: unsafe fn(*mut Regress577353387TwoByteResource),
    pub Lock: unsafe fn(*const Regress577353387TwoByteResource),
    pub Unlock: unsafe fn(*const Regress577353387TwoByteResource),
    pub data: unsafe fn(*const Regress577353387TwoByteResource) -> *const u16,
    pub length: unsafe fn(*const Regress577353387TwoByteResource) -> usize,
}

pub static Regress577353387TwoByteResource_VTABLE: rt::Const<(rt::VTable<Regress577353387TwoByteResource_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Regress577353387TwoByteResource_vtable {
            destroy: Regress577353387TwoByteResource::dtor,
            delete: |p0| unsafe {
                Regress577353387TwoByteResource::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            IsCacheable: |p0| unsafe {
                String__ExternalStringResourceBase::IsCacheable(p0 as *const String__ExternalStringResourceBase)
            },
            Unaccount: |p0, p1| unsafe {
                String__ExternalStringResourceBase::Unaccount(p0 as *mut String__ExternalStringResourceBase, p1)
            },
            EstimateMemoryUsage: |p0| unsafe {
                String__ExternalStringResourceBase::EstimateMemoryUsage(p0 as *const String__ExternalStringResourceBase)
            },
            EstimateSharedMemoryUsage: |p0, p1| unsafe {
                String__ExternalStringResourceBase::EstimateSharedMemoryUsage(
                    p0 as *const String__ExternalStringResourceBase,
                    p1,
                )
            },
            Dispose: |p0| unsafe {
                String__ExternalStringResourceBase::Dispose(p0 as *mut String__ExternalStringResourceBase)
            },
            Lock: |p0| unsafe {
                String__ExternalStringResourceBase::Lock(p0 as *const String__ExternalStringResourceBase)
            },
            Unlock: |p0| unsafe {
                String__ExternalStringResourceBase::Unlock(p0 as *const String__ExternalStringResourceBase)
            },
            data: Regress577353387TwoByteResource::data,
            length: Regress577353387TwoByteResource::length,
        },
    },));

impl Regress577353387TwoByteResource {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, length: usize, ch: u16, mut disposed: shared_ptr_bool) {
        let _disposed = rt::guard(&raw mut disposed);
        *(this as *mut String__ExternalStringResource) = String__ExternalStringResource::new();
        (*this).base.base.vptr = &raw const Regress577353387TwoByteResource_VTABLE.0.0.slots as *const rt::Table;
        __Cr_vector_u16_afb8d::ctor_u16_ref(&raw mut (*this).data_, length, &raw const ch);
        (*this).disposed_ = shared_ptr_bool::__Cr_new_shared_ptr_bool_ref_adaab(&raw mut disposed);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const Regress577353387TwoByteResource_VTABLE.0.0.slots as *const rt::Table;
        fill___wrap_iter_u16_ptr_u16(
            __Cr_vector_u16_afb8d::begin(&raw mut (*this).data_),
            __Cr_vector_u16_afb8d::end(&raw mut (*this).data_),
            &(b'X' as u16),
        );
        if (*this).disposed_.to_bool() {
            *(*this).disposed_.op_deref() = true;
        }
        shared_ptr_bool::dtor(&raw mut (*this).disposed_);
        __Cr_vector_u16_afb8d::dtor(&raw mut (*this).data_);
        String__ExternalStringResource::dtor(this as *mut String__ExternalStringResource);
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u16 { __Cr_vector_u16_afb8d::data_const(&raw const (*this).data_) }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { __Cr_vector_u16_afb8d::size(&raw const (*this).data_) }
}

pub unsafe fn MakeOldOneByteString(isolate: *mut Isolate, length: i32, ch: u8) -> DirectHandle_SeqOneByteString {
    let str_ = DirectHandle_SeqOneByteString::new_SeqOneByteString(
        FactoryBase_Factory::NewRawOneByteString(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            length as u32,
            allocation_type::kOld,
            AllocationHint::new(),
        )
        .ToHandleChecked(),
    );
    let no_gc = DisallowGarbageCollection::new();
    fill_n_u8_ptr_i32_u8(
        SeqOneByteString::GetChars(str_.op_arrow().op_arrow().op_arrow(), no_gc),
        length,
        &raw const ch,
    );
    str_
}

pub unsafe fn MakeOldTwoByteString(isolate: *mut Isolate, length: i32, ch: u16) -> DirectHandle_SeqTwoByteString {
    let str_ = DirectHandle_SeqTwoByteString::new_SeqTwoByteString(
        FactoryBase_Factory::NewRawTwoByteString(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            length as u32,
            allocation_type::kOld,
            AllocationHint::new(),
        )
        .ToHandleChecked(),
    );
    let no_gc = DisallowGarbageCollection::new();
    fill_n_u16_ptr_i32_u16(
        SeqTwoByteString::GetChars(str_.op_arrow().op_arrow().op_arrow(), no_gc),
        length,
        &raw const ch,
    );
    str_
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Regress577353387State {
    pub str_one_byte: Global_String_,
    pub str_two_byte: Global_String_,
    pub str_thin: Global_String_,
    pub str_seq_to_thin: Global_String_,
    pub str_ext_to_thin: Global_String_,
    pub str_ext_miss: Global_String_,
    pub res_one_byte: unique_ptr_Regress577353387OneByteResource,
    pub res_two_byte: unique_ptr_Regress577353387TwoByteResource,
    pub res_thin: unique_ptr_Regress577353387OneByteResource,
    pub ext_hit_disposed: shared_ptr_bool,
    pub ext_miss_disposed: shared_ptr_bool,
    pub interrupt_count: i32,
}

impl rt::Destroy for Regress577353387State {
    #[inline(always)]
    unsafe fn destroy(this: *mut Regress577353387State) { Regress577353387State::dtor(this) }
}

impl Regress577353387State {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            str_one_byte: Global_String_::new(),
            str_two_byte: Global_String_::new(),
            str_thin: Global_String_::new(),
            str_seq_to_thin: Global_String_::new(),
            str_ext_to_thin: Global_String_::new(),
            str_ext_miss: Global_String_::new(),
            res_one_byte: unique_ptr_Regress577353387OneByteResource::new_8697(),
            res_two_byte: unique_ptr_Regress577353387TwoByteResource::new_5c42(),
            res_thin: unique_ptr_Regress577353387OneByteResource::new_8697(),
            ext_hit_disposed: shared_ptr_bool::new(),
            ext_miss_disposed: shared_ptr_bool::new(),
            interrupt_count: 0,
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        shared_ptr_bool::dtor(&raw mut (*this).ext_miss_disposed);
        shared_ptr_bool::dtor(&raw mut (*this).ext_hit_disposed);
        unique_ptr_Regress577353387OneByteResource::dtor(&raw mut (*this).res_thin);
        unique_ptr_Regress577353387TwoByteResource::dtor(&raw mut (*this).res_two_byte);
        unique_ptr_Regress577353387OneByteResource::dtor(&raw mut (*this).res_one_byte);
        Global_String_::dtor(&raw mut (*this).str_ext_miss);
        Global_String_::dtor(&raw mut (*this).str_ext_to_thin);
        Global_String_::dtor(&raw mut (*this).str_seq_to_thin);
        Global_String_::dtor(&raw mut (*this).str_thin);
        Global_String_::dtor(&raw mut (*this).str_two_byte);
        Global_String_::dtor(&raw mut (*this).str_one_byte);
    }

    pub const kStringLen: i32 = 64;

    #[inline]
    pub unsafe fn SetupCallback(info: *const FunctionCallbackInfo_Value) {
        rt::check!(ValidateCallbackInfo_Value(info), V8_Fatal, c"i::ValidateCallbackInfo(info)");
        let state = External::Value(
            Local_External::op_arrow(&FunctionCallbackInfo_Value::DataV2(info).As_External()),
            kExternalPointerTypeTagDefault,
        ) as *mut Self;
        crate::include::v8_isolate::Isolate::RequestInterrupt(
            FunctionCallbackInfo_Value::GetIsolate(info),
            Some(Self::OnInterrupt),
            state as *mut rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn OnInterrupt(v8_isolate: *mut crate::include::v8_isolate::Isolate, data: *mut rt::c_void) {
        let state = data as *mut Self;
        let isolate = v8_isolate as *mut Isolate;
        rt::check!(Isolate::is_executing_api_interrupt(isolate), V8_Fatal, c"isolate->is_executing_api_interrupt()");
        let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(v8_isolate));
        (*state).interrupt_count = (*state).interrupt_count.wrapping_add(1);
        let s_one_byte = PersistentBase_String_::Get(&raw const (*state).str_one_byte.base, v8_isolate);
        let s_two_byte = PersistentBase_String_::Get(&raw const (*state).str_two_byte.base, v8_isolate);
        let s_thin = PersistentBase_String_::Get(&raw const (*state).str_thin.base, v8_isolate);
        let s_seq_to_thin = PersistentBase_String_::Get(&raw const (*state).str_seq_to_thin.base, v8_isolate);
        let s_ext_to_thin = PersistentBase_String_::Get(&raw const (*state).str_ext_to_thin.base, v8_isolate);
        let s_ext_miss = PersistentBase_String_::Get(&raw const (*state).str_ext_miss.base, v8_isolate);
        rt::check!(
            IsThinString_Tagged_HeapObject(
                Utils::OpenDirectHandle_String__ptr(Local_String_::op_deref(&raw const s_thin), false).op_deref().base
            ),
            V8_Fatal,
            c"IsThinString(*v8::Utils::OpenDirectHandle(*s_thin))"
        );
        rt::check!(
            !String_::CanMakeExternal(Local_String_::op_arrow(&raw const s_one_byte), String_::ONE_BYTE_ENCODING),
            V8_Fatal,
            c"!s_one_byte->CanMakeExternal(v8::String::Encoding::ONE_BYTE_ENCODING)"
        );
        rt::check!(
            !String_::MakeExternal_Isolate_ptr_ExternalOneByteStringResource_ptr(
                Local_String_::op_arrow(&raw const s_one_byte),
                v8_isolate,
                (*state).res_one_byte.get() as *mut String__ExternalOneByteStringResource
            ),
            V8_Fatal,
            c"!s_one_byte->MakeExternal(v8_isolate, state->res_one_byte.get())"
        );
        rt::check!(
            !String_::CanMakeExternal(Local_String_::op_arrow(&raw const s_two_byte), String_::TWO_BYTE_ENCODING),
            V8_Fatal,
            c"!s_two_byte->CanMakeExternal(v8::String::Encoding::TWO_BYTE_ENCODING)"
        );
        rt::check!(
            !String_::MakeExternal_Isolate_ptr_ExternalStringResource_ptr(
                Local_String_::op_arrow(&raw const s_two_byte),
                v8_isolate,
                (*state).res_two_byte.get() as *mut String__ExternalStringResource
            ),
            V8_Fatal,
            c"!s_two_byte->MakeExternal(v8_isolate, state->res_two_byte.get())"
        );
        rt::check!(
            !String_::CanMakeExternal(Local_String_::op_arrow(&raw const s_thin), String_::ONE_BYTE_ENCODING),
            V8_Fatal,
            c"!s_thin->CanMakeExternal(v8::String::Encoding::ONE_BYTE_ENCODING)"
        );
        rt::check!(
            !String_::MakeExternal_Isolate_ptr_ExternalOneByteStringResource_ptr(
                Local_String_::op_arrow(&raw const s_thin),
                v8_isolate,
                (*state).res_thin.get() as *mut String__ExternalOneByteStringResource
            ),
            V8_Fatal,
            c"!s_thin->MakeExternal(v8_isolate, state->res_thin.get())"
        );
        // 2. Internalizing strings (on both StringTable hits and kCopy misses) must
        // skip MakeThin during API interrupts.
        let int_seq = String_::InternalizeString(Local_String_::op_arrow(&raw const s_seq_to_thin), v8_isolate);
        let int_ext_hit = String_::InternalizeString(Local_String_::op_arrow(&raw const s_ext_to_thin), v8_isolate);
        let int_ext_miss = String_::InternalizeString(Local_String_::op_arrow(&raw const s_ext_miss), v8_isolate);
        rt::check!(
            IsInternalizedString_Tagged_HeapObject(
                Utils::OpenDirectHandle_String__ptr(Local_String_::op_deref(&raw const int_seq), false).op_deref().base
            ),
            V8_Fatal,
            c"IsInternalizedString(*v8::Utils::OpenDirectHandle(*int_seq))"
        );
        rt::check!(
            IsInternalizedString_Tagged_HeapObject(
                Utils::OpenDirectHandle_String__ptr(Local_String_::op_deref(&raw const int_ext_hit), false)
                    .op_deref()
                    .base
            ),
            V8_Fatal,
            c"IsInternalizedString(*v8::Utils::OpenDirectHandle(*int_ext_hit))"
        );
        rt::check!(
            IsInternalizedString_Tagged_HeapObject(
                Utils::OpenDirectHandle_String__ptr(Local_String_::op_deref(&raw const int_ext_miss), false)
                    .op_deref()
                    .base
            ),
            V8_Fatal,
            c"IsInternalizedString(*v8::Utils::OpenDirectHandle(*int_ext_miss))"
        );
        rt::check!(
            !IsThinString_Tagged_HeapObject(
                Utils::OpenDirectHandle_String__ptr(Local_String_::op_deref(&raw const s_seq_to_thin), false)
                    .op_deref()
                    .base
            ),
            V8_Fatal,
            c"!IsThinString(*v8::Utils::OpenDirectHandle(*s_seq_to_thin))"
        );
        rt::check!(
            !IsThinString_Tagged_HeapObject(
                Utils::OpenDirectHandle_String__ptr(Local_String_::op_deref(&raw const s_ext_to_thin), false)
                    .op_deref()
                    .base
            ),
            V8_Fatal,
            c"!IsThinString(*v8::Utils::OpenDirectHandle(*s_ext_to_thin))"
        );
        rt::check!(
            !IsThinString_Tagged_HeapObject(
                Utils::OpenDirectHandle_String__ptr(Local_String_::op_deref(&raw const s_ext_miss), false)
                    .op_deref()
                    .base
            ),
            V8_Fatal,
            c"!IsThinString(*v8::Utils::OpenDirectHandle(*s_ext_miss))"
        );
        rt::check!(!*(*state).ext_hit_disposed.op_deref(), V8_Fatal, c"!*state->ext_hit_disposed");
        rt::check!(!*(*state).ext_miss_disposed.op_deref(), V8_Fatal, c"!*state->ext_miss_disposed");
        rt::large!(buf, [u16; 64]);
        String_::Write(
            Local_String_::op_arrow(&raw const int_ext_miss),
            v8_isolate,
            0,
            Self::kStringLen as u32,
            buf as *mut u16,
            String__WriteFlags::kNone as i32,
        );
        let _cmp = CmpEQImpl_i8_u16(b'F' as i8, (*buf)[4]);
        rt::check!(_cmp, V8_Fatal, c"'F' == buf[4]");
        InvokeMemoryReducingMajorGCs(isolate);
        Heap::EnsureSweepingCompleted(
            Isolate::heap(isolate),
            heap_sweeping_forced_finalization_mode::kUnifiedHeap,
            complete_sweeping_reason::kTesting,
        );
        rt::check!(!*(*state).ext_hit_disposed.op_deref(), V8_Fatal, c"!*state->ext_hit_disposed");
        rt::check!(!*(*state).ext_miss_disposed.op_deref(), V8_Fatal, c"!*state->ext_miss_disposed");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTest_Regress577353387_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTest_Regress577353387_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmModuleTest_Regress577353387_Test),
    pub delete: unsafe fn(*mut RunWasmModuleTest_Regress577353387_Test),
    pub SetUp: unsafe fn(*mut RunWasmModuleTest_Regress577353387_Test),
    pub TearDown: unsafe fn(*mut RunWasmModuleTest_Regress577353387_Test),
    pub TestBody: unsafe fn(*mut RunWasmModuleTest_Regress577353387_Test),
    pub Setup: unsafe fn(*mut RunWasmModuleTest_Regress577353387_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmModuleTest_Regress577353387_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmModuleTest_Regress577353387_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmModuleTest_Regress577353387_Test_vtable {
        destroy: RunWasmModuleTest_Regress577353387_Test::dtor,
        delete: |p0| unsafe {
            RunWasmModuleTest_Regress577353387_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmModuleTest_Regress577353387_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmModuleTest_Regress577353387_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmModuleTest_Regress577353387_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).jitless.to_bool() {
            return;
        }
        let mut no_liftoff = rt::room!(FlagScope_bool);
        FlagScope_bool::ctor(&raw mut no_liftoff, &raw mut (*v8_flags.p()).liftoff, false);
        let _no_liftoff = rt::guard(&raw mut no_liftoff);
        let mut no_liftoff_only = rt::room!(FlagScope_bool);
        FlagScope_bool::ctor(&raw mut no_liftoff_only, &raw mut (*v8_flags.p()).liftoff_only, false);
        let _no_liftoff_only = rt::guard(&raw mut no_liftoff_only);
        let mut no_wasm_deopt = rt::room!(FlagScope_bool);
        FlagScope_bool::ctor(&raw mut no_wasm_deopt, &raw mut (*v8_flags.p()).wasm_deopt, false);
        let _no_wasm_deopt = rt::guard(&raw mut no_wasm_deopt);
        {
            let isolate = WasmExecutionTestBase::InitIsolateOnce();
            let v8_isolate = isolate as *mut crate::include::v8_isolate::Isolate;
            let _scope = rt::scoped(HandleScope::new(isolate));
            let context = crate::include::v8_isolate::Isolate::GetCurrentContext(v8_isolate);
            let mut allocator = rt::room!(AccountingAllocator);
            AccountingAllocator::ctor(&raw mut allocator);
            let _allocator = rt::guard(&raw mut allocator);
            let mut zone = rt::room!(Zone);
            Zone::ctor(&raw mut zone, &raw mut allocator, c"TestBody".as_ptr());
            let _zone = rt::guard(&raw mut zone);
            let sigs = rt::room!(TestSignatures);
            let builder = Zone::New_WasmModuleBuilder_Zone_ptr(&raw mut zone, &mut &raw mut zone);
            let setup_idx = WasmModuleBuilder::AddImport_FunctionSig_ptr(
                builder,
                string_view { __data_: c"setup".as_ptr(), __size_: 5 },
                TestSignatures::v_v(),
                string_view { __data_: c"env".as_ptr(), __size_: 3 },
                false,
                wasm_module_builder_import_encoding::kRegular,
            );
            let mut char_code_at_types: [ValueType; 3] =
                [kWasmI32.to_ValueType(), kWasmExternRef.base.to_ValueType(), kWasmI32.to_ValueType()];
            let char_code_at_sig = FunctionSig::new(1, 2, &raw mut char_code_at_types as *const ValueType);
            let char_code_at_idx = WasmModuleBuilder::AddImport_FunctionSig_ptr(
                builder,
                string_view { __data_: c"charCodeAt".as_ptr(), __size_: 10 },
                &raw const char_code_at_sig,
                string_view { __data_: c"wasm:js-string".as_ptr(), __size_: 14 },
                false,
                wasm_module_builder_import_encoding::kRegular,
            );
            let mut probe_types: [ValueType; 7] = [
                kWasmI32.to_ValueType(),
                kWasmExternRef.base.to_ValueType(),
                kWasmExternRef.base.to_ValueType(),
                kWasmExternRef.base.to_ValueType(),
                kWasmExternRef.base.to_ValueType(),
                kWasmExternRef.base.to_ValueType(),
                kWasmExternRef.base.to_ValueType(),
            ];
            let probe_sig = FunctionSig::new(1, 6, &raw mut probe_types as *const ValueType);
            let probe = WasmModuleBuilder::AddFunction(builder, &raw const probe_sig);
            WasmModuleBuilder::AddExport(builder, string_view { __data_: c"probe".as_ptr(), __size_: 5 }, probe);
            let loop_i = WasmFunctionBuilder::AddLocal(probe, kWasmI32.to_ValueType()) as u16;
            let sum = WasmFunctionBuilder::AddLocal(probe, kWasmI32.to_ValueType()) as u16;
            // 1. Schedule an API interrupt via `setup()`.
            // 2. Hoist `StringPrepareForGetCodeUnit` for all 6 strings before the loop.
            // 3. Loop 3 times: the loop stack check fires `OnInterrupt` while cached
            //    `StringPrepareForGetCodeUnit` pointers remain live, then reads
            //    character offset 4 bytes into the payload (index 4 for one-byte, index
            //    2 for two-byte) of each string.
            let mut code: [u8; 110] = [
                kExprCallFunction as u8,
                setup_idx as u8,
                kExprLocalGet as u8,
                0,
                kExprI32Const as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
                kExprCallFunction as u8,
                char_code_at_idx as u8,
                kExprLocalGet as u8,
                1,
                kExprI32Const as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
                kExprCallFunction as u8,
                char_code_at_idx as u8,
                kExprLocalGet as u8,
                2,
                kExprI32Const as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
                kExprCallFunction as u8,
                char_code_at_idx as u8,
                kExprLocalGet as u8,
                3,
                kExprI32Const as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
                kExprCallFunction as u8,
                char_code_at_idx as u8,
                kExprLocalGet as u8,
                4,
                kExprI32Const as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
                kExprCallFunction as u8,
                char_code_at_idx as u8,
                kExprLocalGet as u8,
                5,
                kExprI32Const as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
                kExprCallFunction as u8,
                char_code_at_idx as u8,
                kExprI32Add as u8,
                kExprI32Add as u8,
                kExprI32Add as u8,
                kExprI32Add as u8,
                kExprI32Add as u8,
                kExprLocalSet as u8,
                sum as u8,
                kExprLoop as u8,
                kVoidCode,
                kExprLocalGet as u8,
                sum as u8,
                kExprLocalGet as u8,
                0,
                kExprI32Const as u8,
                (4i32 & ((1 << 7) - 1)) as u8,
                kExprCallFunction as u8,
                char_code_at_idx as u8,
                kExprLocalGet as u8,
                1,
                kExprI32Const as u8,
                (2i32 & ((1 << 7) - 1)) as u8,
                kExprCallFunction as u8,
                char_code_at_idx as u8,
                kExprLocalGet as u8,
                2,
                kExprI32Const as u8,
                (4i32 & ((1 << 7) - 1)) as u8,
                kExprCallFunction as u8,
                char_code_at_idx as u8,
                kExprLocalGet as u8,
                3,
                kExprI32Const as u8,
                (4i32 & ((1 << 7) - 1)) as u8,
                kExprCallFunction as u8,
                char_code_at_idx as u8,
                kExprLocalGet as u8,
                4,
                kExprI32Const as u8,
                (4i32 & ((1 << 7) - 1)) as u8,
                kExprCallFunction as u8,
                char_code_at_idx as u8,
                kExprLocalGet as u8,
                5,
                kExprI32Const as u8,
                (4i32 & ((1 << 7) - 1)) as u8,
                kExprCallFunction as u8,
                char_code_at_idx as u8,
                kExprI32Add as u8,
                kExprI32Add as u8,
                kExprI32Add as u8,
                kExprI32Add as u8,
                kExprI32Add as u8,
                kExprI32Add as u8,
                kExprLocalSet as u8,
                sum as u8,
                kExprLocalGet as u8,
                loop_i as u8,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
                kExprI32Add as u8,
                kExprLocalSet as u8,
                loop_i as u8,
                kExprLocalGet as u8,
                loop_i as u8,
                kExprI32Const as u8,
                (3i32 & ((1 << 7) - 1)) as u8,
                kExprI32LtS as u8,
                kExprBrIf as u8,
                0,
                kExprEnd as u8,
                kExprLocalGet as u8,
                sum as u8,
            ];
            WasmFunctionBuilder::EmitCode_u8_ptr(probe, &raw mut code as *const u8, size_of::<[u8; 110]>() as u32);
            WasmFunctionBuilder::Emit(probe, kExprEnd);
            let mut buffer = ZoneBuffer::new(&raw mut zone, ZoneBuffer::kInitialSize);
            WasmModuleBuilder::WriteTo(builder, &raw mut buffer);
            let mut thrower = rt::room!(ErrorThrower);
            ErrorThrower::ctor(&raw mut thrower, isolate, c"Regress577353387".as_ptr());
            let _thrower = rt::guard(&raw mut thrower);
            let mut compile_imports = rt::room!(CompileTimeImports);
            CompileTimeImports::ctor(&raw mut compile_imports);
            let _compile_imports = rt::guard(&raw mut compile_imports);
            CompileTimeImports::Add(&raw mut compile_imports, compile_time_import::kJsString);
            let module_object: DirectHandle_WasmModuleObject = {
                rt::temp!(t_1, CompileTimeImports);
                rt::temp!(t_3, UniqueArray_u8);
                rt::temp!(t_2, UniqueArray_const_u8);
                WasmEngine::SyncCompile(
                    GetWasmEngine(),
                    isolate,
                    WasmEnabledFeatures::FromIsolate(isolate),
                    {
                        CompileTimeImports::wasm_ctor_CompileTimeImports_ref_30145(t_1.p(), &raw mut compile_imports);
                        t_1.live()
                    },
                    &raw mut thrower,
                    {
                        UniqueArray_const_u8::ctor_u8(t_2.p(), {
                            UniqueCopyOf_Vector_u8(t_3.p(), VectorOf_ZoneBuffer_ref(&raw mut buffer));
                            t_3.live()
                        });
                        t_2.live()
                    },
                    string_view::__Cr_new_41bb1(),
                    MaybeDirectHandle_Map::new(),
                )
                .ToHandleChecked()
            };
            rt::check!(!ErrorThrower::error(&raw const thrower), V8_Fatal, c"!thrower.error()");
            let mut state = Regress577353387State::new();
            let _state = rt::guard(&raw mut state);
            let setup_fn = MaybeLocal_Function::ToLocalChecked(&mut FunctionTemplate::GetFunction(
                Local_FunctionTemplate::op_arrow(&FunctionTemplate::New(
                    v8_isolate,
                    Some(Regress577353387State::SetupCallback),
                    Local_Data::new_External(External::New(
                        v8_isolate,
                        &raw mut state as *mut rt::c_void,
                        kExternalPointerTypeTagDefault,
                    )),
                    Local_Signature::new(),
                    0,
                    constructor_behavior::kAllow,
                    side_effect_type::kHasSideEffect,
                    std::ptr::null::<CFunction>(),
                    0,
                    0,
                    0,
                )),
                context,
            ));
            let ffi = DirectHandle_JSObject::new_JSObject(Factory::NewJSObject(
                Isolate::factory(isolate),
                DirectHandle_JSFunction::new_JSFunction(Isolate::object_function(isolate)),
                allocation_type::kYoung,
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            ));
            let env = DirectHandle_JSObject::new_JSObject(Factory::NewJSObject(
                Isolate::factory(isolate),
                DirectHandle_JSFunction::new_JSFunction(Isolate::object_function(isolate)),
                allocation_type::kYoung,
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            ));
            JSObject::AddProperty_DirectHandle_Name(
                isolate,
                env,
                DirectHandle_Name::new_String_(Factory::InternalizeUtf8String(
                    Isolate::factory(isolate),
                    string_view { __data_: c"setup".as_ptr(), __size_: 5 },
                )),
                DirectHandle_Object::new_JSReceiver_DirectHandle_JSReceiver(Utils::OpenDirectHandle_Function_ptr(
                    Local_Function::op_deref(&raw const setup_fn),
                    false,
                )),
                NONE,
            );
            JSObject::AddProperty_DirectHandle_Name(
                isolate,
                ffi,
                DirectHandle_Name::new_String_(Factory::InternalizeUtf8String(
                    Isolate::factory(isolate),
                    string_view { __data_: c"env".as_ptr(), __size_: 3 },
                )),
                DirectHandle_Object::new_JSObject_DirectHandle_JSObject(env),
                NONE,
            );
            let instance: DirectHandle_WasmInstanceObject = WasmEngine::SyncInstantiate(
                GetWasmEngine(),
                isolate,
                &raw mut thrower,
                module_object,
                MaybeDirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(ffi),
                MaybeDirectHandle_Map::new(),
            )
            .ToHandleChecked();
            rt::check!(!ErrorThrower::error(&raw const thrower), V8_Fatal, c"!thrower.error()");
            let kLen: i32 = Regress577353387State::kStringLen;
            let kTwoByteChar: u16 = 0x0142;
            // Pre-internalize targets for ThinString setup and StringTable hits.
            let thin_target = Factory::InternalizeString_SeqOneByteString_DirectHandle_SeqOneByteString(
                Isolate::factory(isolate),
                MakeOldOneByteString(isolate, kLen, b'C'),
            );
            rt::check!(
                IsSeqOneByteString_Tagged_HeapObject(thin_target.op_deref().base),
                V8_Fatal,
                c"IsSeqOneByteString(*thin_target)"
            );
            Factory::InternalizeString_SeqOneByteString_DirectHandle_SeqOneByteString(
                Isolate::factory(isolate),
                MakeOldOneByteString(isolate, kLen, b'D'),
            );
            Factory::InternalizeString_SeqOneByteString_DirectHandle_SeqOneByteString(
                Isolate::factory(isolate),
                MakeOldOneByteString(isolate, kLen, b'E'),
            );
            let str_one_byte = DirectHandle_String_::new_SeqOneByteString_DirectHandle_SeqOneByteString(
                MakeOldOneByteString(isolate, kLen, b'A'),
            );
            let str_two_byte = DirectHandle_String_::new_SeqTwoByteString_DirectHandle_SeqTwoByteString(
                MakeOldTwoByteString(isolate, kLen, kTwoByteChar),
            );
            let str_thin = DirectHandle_String_::new_SeqOneByteString_DirectHandle_SeqOneByteString(
                MakeOldOneByteString(isolate, kLen, b'C'),
            );
            Factory::InternalizeString_String__DirectHandle_String_(Isolate::factory(isolate), str_thin);
            rt::check!(IsThinString_Tagged_HeapObject(str_thin.op_deref().base), V8_Fatal, c"IsThinString(*str_thin)");
            let str_seq_to_thin = DirectHandle_String_::new_SeqOneByteString_DirectHandle_SeqOneByteString(
                MakeOldOneByteString(isolate, kLen, b'D'),
            );
            shared_ptr_bool::op_assign(
                &raw mut state.ext_hit_disposed,
                &mut rt::scoped(make_shared_bool_bool_0(&mut false)).0,
            );
            let mut res_ext_hit = make_unique_37d0(kLen, b'E' as i8, state.ext_hit_disposed);
            let _res_ext_hit = rt::guard(&raw mut res_ext_hit);
            let v8_str_ext_to_thin = MaybeLocal_String_::ToLocalChecked(&mut String_::NewExternalOneByte(
                v8_isolate,
                res_ext_hit.get() as *mut String__ExternalOneByteStringResource,
            ));
            unique_ptr_Regress577353387OneByteResource::release(&raw mut res_ext_hit);
            shared_ptr_bool::op_assign(
                &raw mut state.ext_miss_disposed,
                &mut rt::scoped(make_shared_bool_bool_0(&mut false)).0,
            );
            // Use a two-byte external string with one-byte content ('F') not yet in
            // the StringTable so LookupString takes the kCopy +
            // SetInternalizedReference path on a table miss rather than internalizing
            // the external map in place.
            let mut res_ext_miss = make_unique_fd01(kLen, b'F' as i8, state.ext_miss_disposed);
            let _res_ext_miss = rt::guard(&raw mut res_ext_miss);
            let v8_str_ext_miss = MaybeLocal_String_::ToLocalChecked(&mut String_::NewExternalTwoByte(
                v8_isolate,
                res_ext_miss.get() as *mut String__ExternalStringResource,
            ));
            unique_ptr_Regress577353387TwoByteResource::release(&raw mut res_ext_miss);
            unique_ptr_Regress577353387OneByteResource::op_assign(
                &raw mut state.res_one_byte,
                &mut rt::scoped(make_unique_6ea1(kLen, b'A' as i8)).0,
            );
            unique_ptr_Regress577353387TwoByteResource::op_assign(
                &raw mut state.res_two_byte,
                &mut rt::scoped(make_unique_938b_i32_ref(kLen, kTwoByteChar)).0,
            );
            unique_ptr_Regress577353387OneByteResource::op_assign(
                &raw mut state.res_thin,
                &mut rt::scoped(make_unique_6ea1(kLen, b'C' as i8)).0,
            );
            let v8_str_one_byte = Utils::ToLocal_DirectHandle_String_(str_one_byte);
            let v8_str_two_byte = Utils::ToLocal_DirectHandle_String_(str_two_byte);
            let v8_str_thin = Utils::ToLocal_DirectHandle_String_(str_thin);
            let v8_str_seq_to_thin = Utils::ToLocal_DirectHandle_String_(str_seq_to_thin);
            rt::check!(
                String_::CanMakeExternal(
                    Local_String_::op_arrow(&raw const v8_str_one_byte),
                    String_::ONE_BYTE_ENCODING
                ),
                V8_Fatal,
                c"v8_str_one_byte->CanMakeExternal( v8::String::Encoding::ONE_BYTE_ENCODING)"
            );
            rt::check!(
                String_::CanMakeExternal(
                    Local_String_::op_arrow(&raw const v8_str_two_byte),
                    String_::TWO_BYTE_ENCODING
                ),
                V8_Fatal,
                c"v8_str_two_byte->CanMakeExternal( v8::String::Encoding::TWO_BYTE_ENCODING)"
            );
            rt::check!(
                String_::CanMakeExternal(Local_String_::op_arrow(&raw const v8_str_thin), String_::ONE_BYTE_ENCODING),
                V8_Fatal,
                c"v8_str_thin->CanMakeExternal(v8::String::Encoding::ONE_BYTE_ENCODING)"
            );
            PersistentBase_String_::Reset_String_(
                &raw mut state.str_one_byte.base,
                v8_isolate,
                &raw const v8_str_one_byte,
            );
            PersistentBase_String_::Reset_String_(
                &raw mut state.str_two_byte.base,
                v8_isolate,
                &raw const v8_str_two_byte,
            );
            PersistentBase_String_::Reset_String_(&raw mut state.str_thin.base, v8_isolate, &raw const v8_str_thin);
            PersistentBase_String_::Reset_String_(
                &raw mut state.str_seq_to_thin.base,
                v8_isolate,
                &raw const v8_str_seq_to_thin,
            );
            PersistentBase_String_::Reset_String_(
                &raw mut state.str_ext_to_thin.base,
                v8_isolate,
                &raw const v8_str_ext_to_thin,
            );
            PersistentBase_String_::Reset_String_(
                &raw mut state.str_ext_miss.base,
                v8_isolate,
                &raw const v8_str_ext_miss,
            );
            let mut args: [DirectHandle_Object; 6] = [
                DirectHandle_Object::new_String__DirectHandle_String_(str_one_byte),
                DirectHandle_Object::new_String__DirectHandle_String_(str_two_byte),
                DirectHandle_Object::new_String__DirectHandle_String_(str_thin),
                DirectHandle_Object::new_String__DirectHandle_String_(str_seq_to_thin),
                DirectHandle_Object::new_String__DirectHandle_String_(Utils::OpenDirectHandle_String__ptr(
                    Local_String_::op_deref(&raw const v8_str_ext_to_thin),
                    false,
                )),
                DirectHandle_Object::new_String__DirectHandle_String_(Utils::OpenDirectHandle_String__ptr(
                    Local_String_::op_deref(&raw const v8_str_ext_miss),
                    false,
                )),
            ];
            let result = CallWasmFunctionForTesting(
                isolate,
                instance,
                c"probe".as_ptr(),
                VectorOf_DirectHandle_Object_array_ref(&raw mut args)
                    .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
                std::ptr::null_mut::<unique_ptr_const_i8_array>(),
            );
            let kExpectedIterSum: i32 = 661;
            let _cmp = CmpEQImpl_i32_i32(1, state.interrupt_count);
            rt::check!(_cmp, V8_Fatal, c"1 == state.interrupt_count");
            let _cmp = CmpEQImpl_i32_i32(4i32.wrapping_mul(kExpectedIterSum), result);
            rt::check!(_cmp, V8_Fatal, c"4 * kExpectedIterSum == result");
            rt::check!(
                !Isolate::is_executing_api_interrupt(isolate),
                V8_Fatal,
                c"!isolate->is_executing_api_interrupt()"
            );
            rt::check!(
                String_::CanMakeExternal(
                    Local_String_::op_arrow(&raw const v8_str_one_byte),
                    String_::ONE_BYTE_ENCODING
                ),
                V8_Fatal,
                c"v8_str_one_byte->CanMakeExternal( v8::String::Encoding::ONE_BYTE_ENCODING)"
            );
            rt::check!(
                String_::MakeExternal_Isolate_ptr_ExternalOneByteStringResource_ptr(
                    Local_String_::op_arrow(&raw const v8_str_one_byte),
                    v8_isolate,
                    state.res_one_byte.get() as *mut String__ExternalOneByteStringResource
                ),
                V8_Fatal,
                c"v8_str_one_byte->MakeExternal(v8_isolate, state.res_one_byte.get())"
            );
            unique_ptr_Regress577353387OneByteResource::release(&raw mut state.res_one_byte);
            rt::check!(
                String_::CanMakeExternal(
                    Local_String_::op_arrow(&raw const v8_str_two_byte),
                    String_::TWO_BYTE_ENCODING
                ),
                V8_Fatal,
                c"v8_str_two_byte->CanMakeExternal( v8::String::Encoding::TWO_BYTE_ENCODING)"
            );
            rt::check!(
                String_::MakeExternal_Isolate_ptr_ExternalStringResource_ptr(
                    Local_String_::op_arrow(&raw const v8_str_two_byte),
                    v8_isolate,
                    state.res_two_byte.get() as *mut String__ExternalStringResource
                ),
                V8_Fatal,
                c"v8_str_two_byte->MakeExternal(v8_isolate, state.res_two_byte.get())"
            );
            unique_ptr_Regress577353387TwoByteResource::release(&raw mut state.res_two_byte);
            rt::check!(
                String_::CanMakeExternal(Local_String_::op_arrow(&raw const v8_str_thin), String_::ONE_BYTE_ENCODING),
                V8_Fatal,
                c"v8_str_thin->CanMakeExternal(v8::String::Encoding::ONE_BYTE_ENCODING)"
            );
            rt::check!(
                String_::MakeExternal_Isolate_ptr_ExternalOneByteStringResource_ptr(
                    Local_String_::op_arrow(&raw const v8_str_thin),
                    v8_isolate,
                    state.res_thin.get() as *mut String__ExternalOneByteStringResource
                ),
                V8_Fatal,
                c"v8_str_thin->MakeExternal(v8_isolate, state.res_thin.get())"
            );
            unique_ptr_Regress577353387OneByteResource::release(&raw mut state.res_thin);
            String_::InternalizeString(Local_String_::op_arrow(&raw const v8_str_seq_to_thin), v8_isolate);
            String_::InternalizeString(Local_String_::op_arrow(&raw const v8_str_ext_to_thin), v8_isolate);
            String_::InternalizeString(Local_String_::op_arrow(&raw const v8_str_ext_miss), v8_isolate);
            rt::check!(
                IsThinString_Tagged_HeapObject(str_seq_to_thin.op_deref().base),
                V8_Fatal,
                c"IsThinString(*str_seq_to_thin)"
            );
            rt::check!(
                IsThinString_Tagged_HeapObject(
                    Utils::OpenDirectHandle_String__ptr(Local_String_::op_deref(&raw const v8_str_ext_to_thin), false)
                        .op_deref()
                        .base
                ),
                V8_Fatal,
                c"IsThinString(*v8::Utils::OpenDirectHandle(*v8_str_ext_to_thin))"
            );
            rt::check!(
                IsThinString_Tagged_HeapObject(
                    Utils::OpenDirectHandle_String__ptr(Local_String_::op_deref(&raw const v8_str_ext_miss), false)
                        .op_deref()
                        .base
                ),
                V8_Fatal,
                c"IsThinString(*v8::Utils::OpenDirectHandle(*v8_str_ext_miss))"
            );
            {
                let mut no_stack_scanning = rt::room!(DisableConservativeStackScanningScopeForTesting);
                DisableConservativeStackScanningScopeForTesting::ctor(
                    &raw mut no_stack_scanning,
                    Isolate::heap(isolate),
                );
                let _no_stack_scanning = rt::guard(&raw mut no_stack_scanning);
                InvokeMemoryReducingMajorGCs(isolate);
                Heap::EnsureSweepingCompleted(
                    Isolate::heap(isolate),
                    heap_sweeping_forced_finalization_mode::kUnifiedHeap,
                    complete_sweeping_reason::kTesting,
                );
            }
            rt::check!(*state.ext_hit_disposed.op_deref(), V8_Fatal, c"*state.ext_hit_disposed");
            rt::check!(*state.ext_miss_disposed.op_deref(), V8_Fatal, c"*state.ext_miss_disposed");
        }
        Cleanup(WasmExecutionTestBase::InitIsolateOnce());
    }
}

pub static RunWasmModuleTest_Regress577353387_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmModuleTest_Regress577353387_Test_test_info_() {
    *RunWasmModuleTest_Regress577353387_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8c93);
        string::ctor_0(t_1.p(), c"RunWasmModuleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Regress577353387".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    535,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                535,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                535,
            ),
            unique_ptr_8c93::release({
                *t_4.p() = make_unique_65f9();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmModuleTest_Regress577353387_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTest_Run_WasmModule_MemoryGrowInIf_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTest_Run_WasmModule_MemoryGrowInIf_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_MemoryGrowInIf_Test),
    pub delete: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_MemoryGrowInIf_Test),
    pub SetUp: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_MemoryGrowInIf_Test),
    pub TearDown: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_MemoryGrowInIf_Test),
    pub TestBody: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_MemoryGrowInIf_Test),
    pub Setup:
        unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_MemoryGrowInIf_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmModuleTest_Run_WasmModule_MemoryGrowInIf_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmModuleTest_Run_WasmModule_MemoryGrowInIf_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmModuleTest_Run_WasmModule_MemoryGrowInIf_Test_vtable {
        destroy: RunWasmModuleTest_Run_WasmModule_MemoryGrowInIf_Test::dtor,
        delete: |p0| unsafe {
            RunWasmModuleTest_Run_WasmModule_MemoryGrowInIf_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmModuleTest_Run_WasmModule_MemoryGrowInIf_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmModuleTest_Run_WasmModule_MemoryGrowInIf_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmModuleTest_Run_WasmModule_MemoryGrowInIf_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let sigs = rt::room!(TestSignatures);
            let mut allocator = rt::room!(AccountingAllocator);
            AccountingAllocator::ctor(&raw mut allocator);
            let _allocator = rt::guard(&raw mut allocator);
            let mut zone = rt::room!(Zone);
            Zone::ctor(&raw mut zone, &raw mut allocator, c"TestBody".as_ptr());
            let _zone = rt::guard(&raw mut zone);
            let builder = Zone::New_WasmModuleBuilder_Zone_ptr(&raw mut zone, &mut &raw mut zone);
            WasmModuleBuilder::AddMemory(builder, 16);
            let f = WasmModuleBuilder::AddFunction(builder, TestSignatures::i_v());
            ExportAsMain(f);
            let mut code: [u8; 24] = [
                kExprI32Const as u8,
                ((0i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprIf as u8,
                kI32Code,
                kExprI32Const as u8,
                ((1i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprMemoryGrow as u8,
                0,
                kExprElse as u8,
                kExprI32Const as u8,
                ((12i32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((12i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((12i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((12i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((12i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprEnd as u8,
            ];
            WasmFunctionBuilder::EmitCode_u8_ptr(f, &raw mut code as *const u8, size_of::<[u8; 24]>() as u32);
            WasmFunctionBuilder::Emit(f, kExprEnd);
            TestModule(&raw mut zone, builder, 12);
        }
        Cleanup(WasmExecutionTestBase::InitIsolateOnce());
    }
}

pub static RunWasmModuleTest_Run_WasmModule_MemoryGrowInIf_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmModuleTest_Run_WasmModule_MemoryGrowInIf_Test_test_info_() {
    *RunWasmModuleTest_Run_WasmModule_MemoryGrowInIf_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_89f1_489f1);
        string::ctor_0(t_1.p(), c"RunWasmModuleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_WasmModule_MemoryGrowInIf".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    800,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                800,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                800,
            ),
            __Cr_unique_ptr_89f1_489f1::release({
                *t_4.p() = make_unique_e3c8();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmModuleTest_Run_WasmModule_MemoryGrowInIf_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTest_Run_WasmModule_GrowMemOobOffset_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTest_Run_WasmModule_GrowMemOobOffset_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_GrowMemOobOffset_Test),
    pub delete: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_GrowMemOobOffset_Test),
    pub SetUp: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_GrowMemOobOffset_Test),
    pub TearDown: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_GrowMemOobOffset_Test),
    pub TestBody: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_GrowMemOobOffset_Test),
    pub Setup: unsafe fn(
        *mut RunWasmModuleTest_Run_WasmModule_GrowMemOobOffset_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmModuleTest_Run_WasmModule_GrowMemOobOffset_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmModuleTest_Run_WasmModule_GrowMemOobOffset_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmModuleTest_Run_WasmModule_GrowMemOobOffset_Test_vtable {
        destroy: RunWasmModuleTest_Run_WasmModule_GrowMemOobOffset_Test::dtor,
        delete: |p0| unsafe {
            RunWasmModuleTest_Run_WasmModule_GrowMemOobOffset_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmModuleTest_Run_WasmModule_GrowMemOobOffset_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmModuleTest_Run_WasmModule_GrowMemOobOffset_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmModuleTest_Run_WasmModule_GrowMemOobOffset_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            // Initial memory size = 16 + MemoryGrow(10)
            let value: i32 = 0xACED;
            let sigs = rt::room!(TestSignatures);
            let mut allocator = rt::room!(AccountingAllocator);
            AccountingAllocator::ctor(&raw mut allocator);
            let _allocator = rt::guard(&raw mut allocator);
            let mut zone = rt::room!(Zone);
            Zone::ctor(&raw mut zone, &raw mut allocator, c"TestBody".as_ptr());
            let _zone = rt::guard(&raw mut zone);
            let builder = Zone::New_WasmModuleBuilder_Zone_ptr(&raw mut zone, &mut &raw mut zone);
            let f = WasmModuleBuilder::AddFunction(builder, TestSignatures::i_v());
            ExportAsMain(f);
            let mut code: [u8; 19] = [
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
                kExprMemoryGrow as u8,
                0,
                kExprI32Const as u8,
                ((RunWasmModuleTest_Run_WasmModule_GrowMemOobOffset_Test_TestBody_index & ((1 << 7) - 1)) | 0x80) as u8,
                (((RunWasmModuleTest_Run_WasmModule_GrowMemOobOffset_Test_TestBody_index >> 7) & ((1 << 7) - 1)) | 0x80)
                    as u8,
                (((RunWasmModuleTest_Run_WasmModule_GrowMemOobOffset_Test_TestBody_index >> 14) & ((1 << 7) - 1))
                    | 0x80) as u8,
                (((RunWasmModuleTest_Run_WasmModule_GrowMemOobOffset_Test_TestBody_index >> 21) & ((1 << 7) - 1))
                    | 0x80) as u8,
                ((RunWasmModuleTest_Run_WasmModule_GrowMemOobOffset_Test_TestBody_index >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                ((value & ((1 << 7) - 1)) | 0x80) as u8,
                (((value >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((value >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((value >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((value >> 28) & ((1 << 7) - 1)) as u8,
                LoadStoreOpcodeOf(MachineType::Int32(), true) as u8,
                0,
                0,
            ];
            WasmFunctionBuilder::EmitCode_u8_ptr(f, &raw mut code as *const u8, size_of::<[u8; 19]>() as u32);
            WasmFunctionBuilder::Emit(f, kExprEnd);
            TestModuleException(&raw mut zone, builder);
        }
        Cleanup(WasmExecutionTestBase::InitIsolateOnce());
    }
}

pub static RunWasmModuleTest_Run_WasmModule_GrowMemOobOffset_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmModuleTest_Run_WasmModule_GrowMemOobOffset_Test_test_info_() {
    *RunWasmModuleTest_Run_WasmModule_GrowMemOobOffset_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5a21);
        string::ctor_0(t_1.p(), c"RunWasmModuleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_WasmModule_GrowMemOobOffset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    817,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                817,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                817,
            ),
            unique_ptr_5a21::release({
                *t_4.p() = make_unique_2ede();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmModuleTest_Run_WasmModule_GrowMemOobOffset_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub const RunWasmModuleTest_Run_WasmModule_GrowMemOobOffset_Test_TestBody_kPageSize: i32 = 0x10000;

// Initial memory size = 16 + MemoryGrow(10)
pub const RunWasmModuleTest_Run_WasmModule_GrowMemOobOffset_Test_TestBody_index: i32 =
    RunWasmModuleTest_Run_WasmModule_GrowMemOobOffset_Test_TestBody_kPageSize * 17 + 4;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTest_Run_WasmModule_GrowMemOobFixedIndex_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTest_Run_WasmModule_GrowMemOobFixedIndex_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_GrowMemOobFixedIndex_Test),
    pub delete: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_GrowMemOobFixedIndex_Test),
    pub SetUp: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_GrowMemOobFixedIndex_Test),
    pub TearDown: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_GrowMemOobFixedIndex_Test),
    pub TestBody: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_GrowMemOobFixedIndex_Test),
    pub Setup: unsafe fn(
        *mut RunWasmModuleTest_Run_WasmModule_GrowMemOobFixedIndex_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmModuleTest_Run_WasmModule_GrowMemOobFixedIndex_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmModuleTest_Run_WasmModule_GrowMemOobFixedIndex_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmModuleTest_Run_WasmModule_GrowMemOobFixedIndex_Test_vtable {
        destroy: RunWasmModuleTest_Run_WasmModule_GrowMemOobFixedIndex_Test::dtor,
        delete: |p0| unsafe {
            RunWasmModuleTest_Run_WasmModule_GrowMemOobFixedIndex_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmModuleTest_Run_WasmModule_GrowMemOobFixedIndex_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmModuleTest_Run_WasmModule_GrowMemOobFixedIndex_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmModuleTest_Run_WasmModule_GrowMemOobFixedIndex_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            // Initial memory size = 16 + MemoryGrow(10)
            let value: i32 = 0xACED;
            let sigs = rt::room!(TestSignatures);
            let isolate = WasmExecutionTestBase::InitIsolateOnce();
            let mut zone = rt::room!(Zone);
            Zone::ctor(&raw mut zone, Isolate::allocator(isolate), c"TestBody".as_ptr());
            let _zone = rt::guard(&raw mut zone);
            let builder = Zone::New_WasmModuleBuilder_Zone_ptr(&raw mut zone, &mut &raw mut zone);
            WasmModuleBuilder::AddMemory(builder, 16);
            let f = WasmModuleBuilder::AddFunction(builder, TestSignatures::i_i());
            ExportAsMain(f);
            let mut code: [u8; 29] = [
                kExprLocalGet as u8,
                0,
                kExprMemoryGrow as u8,
                0,
                kExprDrop as u8,
                kExprI32Const as u8,
                ((RunWasmModuleTest_Run_WasmModule_GrowMemOobFixedIndex_Test_TestBody_index & ((1 << 7) - 1)) | 0x80)
                    as u8,
                (((RunWasmModuleTest_Run_WasmModule_GrowMemOobFixedIndex_Test_TestBody_index >> 7) & ((1 << 7) - 1))
                    | 0x80) as u8,
                (((RunWasmModuleTest_Run_WasmModule_GrowMemOobFixedIndex_Test_TestBody_index >> 14) & ((1 << 7) - 1))
                    | 0x80) as u8,
                (((RunWasmModuleTest_Run_WasmModule_GrowMemOobFixedIndex_Test_TestBody_index >> 21) & ((1 << 7) - 1))
                    | 0x80) as u8,
                ((RunWasmModuleTest_Run_WasmModule_GrowMemOobFixedIndex_Test_TestBody_index >> 28) & ((1 << 7) - 1))
                    as u8,
                kExprI32Const as u8,
                ((value & ((1 << 7) - 1)) | 0x80) as u8,
                (((value >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((value >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((value >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((value >> 28) & ((1 << 7) - 1)) as u8,
                LoadStoreOpcodeOf(MachineType::Int32(), true) as u8,
                0,
                0,
                kExprI32Const as u8,
                ((RunWasmModuleTest_Run_WasmModule_GrowMemOobFixedIndex_Test_TestBody_index & ((1 << 7) - 1)) | 0x80)
                    as u8,
                (((RunWasmModuleTest_Run_WasmModule_GrowMemOobFixedIndex_Test_TestBody_index >> 7) & ((1 << 7) - 1))
                    | 0x80) as u8,
                (((RunWasmModuleTest_Run_WasmModule_GrowMemOobFixedIndex_Test_TestBody_index >> 14) & ((1 << 7) - 1))
                    | 0x80) as u8,
                (((RunWasmModuleTest_Run_WasmModule_GrowMemOobFixedIndex_Test_TestBody_index >> 21) & ((1 << 7) - 1))
                    | 0x80) as u8,
                ((RunWasmModuleTest_Run_WasmModule_GrowMemOobFixedIndex_Test_TestBody_index >> 28) & ((1 << 7) - 1))
                    as u8,
                LoadStoreOpcodeOf(MachineType::Int32(), false) as u8,
                0,
                0,
            ];
            WasmFunctionBuilder::EmitCode_u8_ptr(f, &raw mut code as *const u8, size_of::<[u8; 29]>() as u32);
            WasmFunctionBuilder::Emit(f, kExprEnd);
            let _scope = rt::scoped(HandleScope::new(isolate));
            let mut buffer = ZoneBuffer::new(&raw mut zone, ZoneBuffer::kInitialSize);
            WasmModuleBuilder::WriteTo(builder, &raw mut buffer);
            let mut thrower = rt::room!(ErrorThrower);
            ErrorThrower::ctor(&raw mut thrower, isolate, c"Test".as_ptr());
            let _thrower = rt::guard(&raw mut thrower);
            let instance: DirectHandle_WasmInstanceObject = CompileAndInstantiateForTesting(
                isolate,
                &raw mut thrower,
                VectorOf_ZoneBuffer_ref(&raw mut buffer).to_Vector_const_u8_u8(),
            )
            .ToHandleChecked();
            // Initial memory size is 16 pages, should trap till index > MemSize on
            // consecutive GrowMem calls
            for i in 1..5u32 {
                let mut params: [DirectHandle_Object; 1] =
                    [DirectHandle_Object::new_Smi_DirectHandle_Smi(direct_handle_Smi(Smi::FromInt(i as i32), isolate))];
                let mut try_catch = rt::room!(TryCatch);
                TryCatch::ctor(&raw mut try_catch, isolate as *mut crate::include::v8_isolate::Isolate);
                let _try_catch = rt::guard(&raw mut try_catch);
                CallWasmFunctionForTesting(
                    isolate,
                    instance,
                    c"main".as_ptr(),
                    ArrayVector_DirectHandle_Object_1(&raw mut params)
                        .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
                    std::ptr::null_mut::<unique_ptr_const_i8_array>(),
                );
                rt::check!(TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"try_catch.HasCaught()");
                Isolate::clear_exception(isolate);
            }
            let mut params: [DirectHandle_Object; 1] =
                [DirectHandle_Object::new_Smi_DirectHandle_Smi(direct_handle_Smi(Smi::FromInt(1), isolate))];
            let result = CallWasmFunctionForTesting(
                isolate,
                instance,
                c"main".as_ptr(),
                ArrayVector_DirectHandle_Object_1(&raw mut params)
                    .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
                std::ptr::null_mut::<unique_ptr_const_i8_array>(),
            );
            let _cmp = CmpEQImpl_i32_i32(0xACED, result);
            rt::check!(_cmp, V8_Fatal, c"0xACED == result");
        }
        Cleanup(WasmExecutionTestBase::InitIsolateOnce());
    }
}

pub static RunWasmModuleTest_Run_WasmModule_GrowMemOobFixedIndex_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmModuleTest_Run_WasmModule_GrowMemOobFixedIndex_Test_test_info_() {
    *RunWasmModuleTest_Run_WasmModule_GrowMemOobFixedIndex_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_fde8_1fde8);
        string::ctor_0(t_1.p(), c"RunWasmModuleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_WasmModule_GrowMemOobFixedIndex".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    839,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                839,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                839,
            ),
            __Cr_unique_ptr_fde8_1fde8::release({
                *t_4.p() = make_unique_0add();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmModuleTest_Run_WasmModule_GrowMemOobFixedIndex_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub const RunWasmModuleTest_Run_WasmModule_GrowMemOobFixedIndex_Test_TestBody_kPageSize: i32 = 0x10000;

// Initial memory size = 16 + MemoryGrow(10)
pub const RunWasmModuleTest_Run_WasmModule_GrowMemOobFixedIndex_Test_TestBody_index: i32 =
    RunWasmModuleTest_Run_WasmModule_GrowMemOobFixedIndex_Test_TestBody_kPageSize * 26 + 4;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTest_Run_WasmModule_GrowMemOobVariableIndex_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTest_Run_WasmModule_GrowMemOobVariableIndex_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_GrowMemOobVariableIndex_Test),
    pub delete: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_GrowMemOobVariableIndex_Test),
    pub SetUp: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_GrowMemOobVariableIndex_Test),
    pub TearDown: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_GrowMemOobVariableIndex_Test),
    pub TestBody: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_GrowMemOobVariableIndex_Test),
    pub Setup: unsafe fn(
        *mut RunWasmModuleTest_Run_WasmModule_GrowMemOobVariableIndex_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmModuleTest_Run_WasmModule_GrowMemOobVariableIndex_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmModuleTest_Run_WasmModule_GrowMemOobVariableIndex_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmModuleTest_Run_WasmModule_GrowMemOobVariableIndex_Test_vtable {
        destroy: RunWasmModuleTest_Run_WasmModule_GrowMemOobVariableIndex_Test::dtor,
        delete: |p0| unsafe {
            RunWasmModuleTest_Run_WasmModule_GrowMemOobVariableIndex_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmModuleTest_Run_WasmModule_GrowMemOobVariableIndex_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmModuleTest_Run_WasmModule_GrowMemOobVariableIndex_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmModuleTest_Run_WasmModule_GrowMemOobVariableIndex_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let value: i32 = 0xACED;
            let sigs = rt::room!(TestSignatures);
            let isolate = WasmExecutionTestBase::InitIsolateOnce();
            let mut allocator = rt::room!(AccountingAllocator);
            AccountingAllocator::ctor(&raw mut allocator);
            let _allocator = rt::guard(&raw mut allocator);
            let mut zone = rt::room!(Zone);
            Zone::ctor(&raw mut zone, &raw mut allocator, c"TestBody".as_ptr());
            let _zone = rt::guard(&raw mut zone);
            let builder = Zone::New_WasmModuleBuilder_Zone_ptr(&raw mut zone, &mut &raw mut zone);
            WasmModuleBuilder::AddMemory(builder, 16);
            let f = WasmModuleBuilder::AddFunction(builder, TestSignatures::i_i());
            ExportAsMain(f);
            let mut code: [u8; 21] = [
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
                kExprMemoryGrow as u8,
                0,
                kExprDrop as u8,
                kExprLocalGet as u8,
                0,
                kExprI32Const as u8,
                ((value & ((1 << 7) - 1)) | 0x80) as u8,
                (((value >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((value >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((value >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((value >> 28) & ((1 << 7) - 1)) as u8,
                LoadStoreOpcodeOf(MachineType::Int32(), true) as u8,
                0,
                0,
                kExprLocalGet as u8,
                0,
                LoadStoreOpcodeOf(MachineType::Int32(), false) as u8,
                0,
                0,
            ];
            WasmFunctionBuilder::EmitCode_u8_ptr(f, &raw mut code as *const u8, size_of::<[u8; 21]>() as u32);
            WasmFunctionBuilder::Emit(f, kExprEnd);
            let _scope = rt::scoped(HandleScope::new(isolate));
            let mut buffer = ZoneBuffer::new(&raw mut zone, ZoneBuffer::kInitialSize);
            WasmModuleBuilder::WriteTo(builder, &raw mut buffer);
            let mut thrower = rt::room!(ErrorThrower);
            ErrorThrower::ctor(&raw mut thrower, isolate, c"Test".as_ptr());
            let _thrower = rt::guard(&raw mut thrower);
            let instance: DirectHandle_WasmInstanceObject = CompileAndInstantiateForTesting(
                isolate,
                &raw mut thrower,
                VectorOf_ZoneBuffer_ref(&raw mut buffer).to_Vector_const_u8_u8(),
            )
            .ToHandleChecked();
            // Initial memory size is 16 pages, should trap till index > MemSize on
            // consecutive GrowMem calls
            for i in 1..5i32 {
                let mut params: [DirectHandle_Object; 1] =
                    [DirectHandle_Object::new_Smi_DirectHandle_Smi(direct_handle_Smi(
                        Smi::FromInt(
                            16i32
                                .wrapping_add(i)
                                .wrapping_mul(
                                    RunWasmModuleTest_Run_WasmModule_GrowMemOobVariableIndex_Test_TestBody_kPageSize,
                                )
                                .wrapping_sub(3),
                        ),
                        isolate,
                    ))];
                let mut try_catch = rt::room!(TryCatch);
                TryCatch::ctor(&raw mut try_catch, isolate as *mut crate::include::v8_isolate::Isolate);
                let _try_catch = rt::guard(&raw mut try_catch);
                CallWasmFunctionForTesting(
                    isolate,
                    instance,
                    c"main".as_ptr(),
                    ArrayVector_DirectHandle_Object_1(&raw mut params)
                        .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
                    std::ptr::null_mut::<unique_ptr_const_i8_array>(),
                );
                rt::check!(TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"try_catch.HasCaught()");
                Isolate::clear_exception(isolate);
            }
            for i in 1..5i32 {
                let mut params: [DirectHandle_Object; 1] =
                    [DirectHandle_Object::new_Smi_DirectHandle_Smi(direct_handle_Smi(
                        Smi::FromInt(
                            20i32
                                .wrapping_add(i)
                                .wrapping_mul(
                                    RunWasmModuleTest_Run_WasmModule_GrowMemOobVariableIndex_Test_TestBody_kPageSize,
                                )
                                .wrapping_sub(4),
                        ),
                        isolate,
                    ))];
                let result = CallWasmFunctionForTesting(
                    isolate,
                    instance,
                    c"main".as_ptr(),
                    ArrayVector_DirectHandle_Object_1(&raw mut params)
                        .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
                    std::ptr::null_mut::<unique_ptr_const_i8_array>(),
                );
                let _cmp = CmpEQImpl_i32_i32(0xACED, result);
                rt::check!(_cmp, V8_Fatal, c"0xACED == result");
            }
            let mut try_catch = rt::room!(TryCatch);
            TryCatch::ctor(&raw mut try_catch, isolate as *mut crate::include::v8_isolate::Isolate);
            let _try_catch_2 = rt::guard(&raw mut try_catch);
            let mut params: [DirectHandle_Object; 1] =
                [DirectHandle_Object::new_Smi_DirectHandle_Smi(direct_handle_Smi(
                    Smi::FromInt(25 * RunWasmModuleTest_Run_WasmModule_GrowMemOobVariableIndex_Test_TestBody_kPageSize),
                    isolate,
                ))];
            CallWasmFunctionForTesting(
                isolate,
                instance,
                c"main".as_ptr(),
                ArrayVector_DirectHandle_Object_1(&raw mut params)
                    .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
                std::ptr::null_mut::<unique_ptr_const_i8_array>(),
            );
            rt::check!(TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"try_catch.HasCaught()");
            Isolate::clear_exception(isolate);
        }
        Cleanup(WasmExecutionTestBase::InitIsolateOnce());
    }
}

pub static RunWasmModuleTest_Run_WasmModule_GrowMemOobVariableIndex_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmModuleTest_Run_WasmModule_GrowMemOobVariableIndex_Test_test_info_() {
    *RunWasmModuleTest_Run_WasmModule_GrowMemOobVariableIndex_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_57be);
        string::ctor_0(t_1.p(), c"RunWasmModuleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_WasmModule_GrowMemOobVariableIndex".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    889,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                889,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                889,
            ),
            unique_ptr_57be::release({
                *t_4.p() = make_unique_2482();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmModuleTest_Run_WasmModule_GrowMemOobVariableIndex_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub const RunWasmModuleTest_Run_WasmModule_GrowMemOobVariableIndex_Test_TestBody_kPageSize: i32 = 0x10000;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTest_Run_WasmModule_Global_init_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTest_Run_WasmModule_Global_init_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_Global_init_Test),
    pub delete: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_Global_init_Test),
    pub SetUp: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_Global_init_Test),
    pub TearDown: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_Global_init_Test),
    pub TestBody: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_Global_init_Test),
    pub Setup:
        unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_Global_init_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmModuleTest_Run_WasmModule_Global_init_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmModuleTest_Run_WasmModule_Global_init_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmModuleTest_Run_WasmModule_Global_init_Test_vtable {
        destroy: RunWasmModuleTest_Run_WasmModule_Global_init_Test::dtor,
        delete: |p0| unsafe {
            RunWasmModuleTest_Run_WasmModule_Global_init_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmModuleTest_Run_WasmModule_Global_init_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmModuleTest_Run_WasmModule_Global_init_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmModuleTest_Run_WasmModule_Global_init_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut allocator = rt::room!(AccountingAllocator);
            AccountingAllocator::ctor(&raw mut allocator);
            let _allocator = rt::guard(&raw mut allocator);
            let mut zone = rt::room!(Zone);
            Zone::ctor(&raw mut zone, &raw mut allocator, c"TestBody".as_ptr());
            let _zone = rt::guard(&raw mut zone);
            let sigs = rt::room!(TestSignatures);
            let builder = Zone::New_WasmModuleBuilder_Zone_ptr(&raw mut zone, &mut &raw mut zone);
            let global1 =
                WasmModuleBuilder::AddGlobal(builder, kWasmI32.to_ValueType(), false, WasmInitExpr::new_i32(777777));
            let global2 =
                WasmModuleBuilder::AddGlobal(builder, kWasmI32.to_ValueType(), false, WasmInitExpr::new_i32(222222));
            let f1 = WasmModuleBuilder::AddFunction(builder, TestSignatures::i_v());
            let mut code: [u8; 5] =
                [kExprGlobalGet as u8, global1 as u8, kExprGlobalGet as u8, global2 as u8, kExprI32Add as u8];
            WasmFunctionBuilder::EmitCode_u8_ptr(f1, &raw mut code as *const u8, size_of::<[u8; 5]>() as u32);
            WasmFunctionBuilder::Emit(f1, kExprEnd);
            ExportAsMain(f1);
            TestModule(&raw mut zone, builder, 999999);
        }
        Cleanup(WasmExecutionTestBase::InitIsolateOnce());
    }
}

pub static RunWasmModuleTest_Run_WasmModule_Global_init_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmModuleTest_Run_WasmModule_Global_init_Test_test_info_() {
    *RunWasmModuleTest_Run_WasmModule_Global_init_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_38a0);
        string::ctor_0(t_1.p(), c"RunWasmModuleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_WasmModule_Global_init".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    949,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                949,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                949,
            ),
            unique_ptr_38a0::release({
                *t_4.p() = make_unique_d9ee();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmModuleTest_Run_WasmModule_Global_init_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasmModuleGlobalInitTest_f64(type_: ValueType, expected: f64) {
    {
        let mut allocator = rt::room!(AccountingAllocator);
        AccountingAllocator::ctor(&raw mut allocator);
        let _allocator = rt::guard(&raw mut allocator);
        let mut zone = rt::room!(Zone);
        Zone::ctor(&raw mut zone, &raw mut allocator, c"RunWasmModuleGlobalInitTest".as_ptr());
        let _zone = rt::guard(&raw mut zone);
        let mut types: [ValueType; 1] = [type_];
        let sig = FunctionSig::new(1, 0, &raw mut types as *const ValueType);
        for padding in 0..5i32 {
            // Test with a simple initializer
            let builder = Zone::New_WasmModuleBuilder_Zone_ptr(&raw mut zone, &mut &raw mut zone);
            for i in 0..padding {
                WasmModuleBuilder::AddGlobal(
                    builder,
                    kWasmI32.to_ValueType(),
                    false,
                    WasmInitExpr::new_i32(i.wrapping_add(20000)),
                );
            }
            let global = WasmModuleBuilder::AddGlobal(builder, type_, false, WasmInitExpr::new_f64(expected));
            for i in 0..padding {
                WasmModuleBuilder::AddGlobal(
                    builder,
                    kWasmI32.to_ValueType(),
                    false,
                    WasmInitExpr::new_i32(i.wrapping_add(30000)),
                );
            }
            let f1 = WasmModuleBuilder::AddFunction(builder, &raw const sig);
            let mut code: [u8; 2] = [kExprGlobalGet as u8, global as u8];
            WasmFunctionBuilder::EmitCode_u8_ptr(f1, &raw mut code as *const u8, size_of::<[u8; 2]>() as u32);
            WasmFunctionBuilder::Emit(f1, kExprEnd);
            ExportAsMain(f1);
            TestModule(&raw mut zone, builder, rt::f64_to_i32(expected));
        }
    }
    Cleanup(WasmExecutionTestBase::InitIsolateOnce());
}

pub unsafe fn RunWasmModuleGlobalInitTest_f32(type_: ValueType, expected: f32) {
    {
        let mut allocator = rt::room!(AccountingAllocator);
        AccountingAllocator::ctor(&raw mut allocator);
        let _allocator = rt::guard(&raw mut allocator);
        let mut zone = rt::room!(Zone);
        Zone::ctor(&raw mut zone, &raw mut allocator, c"RunWasmModuleGlobalInitTest".as_ptr());
        let _zone = rt::guard(&raw mut zone);
        let mut types: [ValueType; 1] = [type_];
        let sig = FunctionSig::new(1, 0, &raw mut types as *const ValueType);
        for padding in 0..5i32 {
            // Test with a simple initializer
            let builder = Zone::New_WasmModuleBuilder_Zone_ptr(&raw mut zone, &mut &raw mut zone);
            for i in 0..padding {
                WasmModuleBuilder::AddGlobal(
                    builder,
                    kWasmI32.to_ValueType(),
                    false,
                    WasmInitExpr::new_i32(i.wrapping_add(20000)),
                );
            }
            let global = WasmModuleBuilder::AddGlobal(builder, type_, false, WasmInitExpr::new(expected));
            for i in 0..padding {
                WasmModuleBuilder::AddGlobal(
                    builder,
                    kWasmI32.to_ValueType(),
                    false,
                    WasmInitExpr::new_i32(i.wrapping_add(30000)),
                );
            }
            let f1 = WasmModuleBuilder::AddFunction(builder, &raw const sig);
            let mut code: [u8; 2] = [kExprGlobalGet as u8, global as u8];
            WasmFunctionBuilder::EmitCode_u8_ptr(f1, &raw mut code as *const u8, size_of::<[u8; 2]>() as u32);
            WasmFunctionBuilder::Emit(f1, kExprEnd);
            ExportAsMain(f1);
            TestModule(&raw mut zone, builder, rt::f32_to_i32(expected));
        }
    }
    Cleanup(WasmExecutionTestBase::InitIsolateOnce());
}

pub unsafe fn RunWasmModuleGlobalInitTest_i32(type_: ValueType, expected: i32) {
    {
        let mut allocator = rt::room!(AccountingAllocator);
        AccountingAllocator::ctor(&raw mut allocator);
        let _allocator = rt::guard(&raw mut allocator);
        let mut zone = rt::room!(Zone);
        Zone::ctor(&raw mut zone, &raw mut allocator, c"RunWasmModuleGlobalInitTest".as_ptr());
        let _zone = rt::guard(&raw mut zone);
        let mut types: [ValueType; 1] = [type_];
        let sig = FunctionSig::new(1, 0, &raw mut types as *const ValueType);
        for padding in 0..5i32 {
            // Test with a simple initializer
            let builder = Zone::New_WasmModuleBuilder_Zone_ptr(&raw mut zone, &mut &raw mut zone);
            for i in 0..padding {
                WasmModuleBuilder::AddGlobal(
                    builder,
                    kWasmI32.to_ValueType(),
                    false,
                    WasmInitExpr::new_i32(i.wrapping_add(20000)),
                );
            }
            let global = WasmModuleBuilder::AddGlobal(builder, type_, false, WasmInitExpr::new_i32(expected));
            for i in 0..padding {
                WasmModuleBuilder::AddGlobal(
                    builder,
                    kWasmI32.to_ValueType(),
                    false,
                    WasmInitExpr::new_i32(i.wrapping_add(30000)),
                );
            }
            let f1 = WasmModuleBuilder::AddFunction(builder, &raw const sig);
            let mut code: [u8; 2] = [kExprGlobalGet as u8, global as u8];
            WasmFunctionBuilder::EmitCode_u8_ptr(f1, &raw mut code as *const u8, size_of::<[u8; 2]>() as u32);
            WasmFunctionBuilder::Emit(f1, kExprEnd);
            ExportAsMain(f1);
            TestModule(&raw mut zone, builder, expected);
        }
    }
    Cleanup(WasmExecutionTestBase::InitIsolateOnce());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTest_Run_WasmModule_Global_i32_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTest_Run_WasmModule_Global_i32_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_Global_i32_Test),
    pub delete: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_Global_i32_Test),
    pub SetUp: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_Global_i32_Test),
    pub TearDown: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_Global_i32_Test),
    pub TestBody: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_Global_i32_Test),
    pub Setup:
        unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_Global_i32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmModuleTest_Run_WasmModule_Global_i32_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmModuleTest_Run_WasmModule_Global_i32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmModuleTest_Run_WasmModule_Global_i32_Test_vtable {
        destroy: RunWasmModuleTest_Run_WasmModule_Global_i32_Test::dtor,
        delete: |p0| unsafe {
            RunWasmModuleTest_Run_WasmModule_Global_i32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmModuleTest_Run_WasmModule_Global_i32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmModuleTest_Run_WasmModule_Global_i32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmModuleTest_Run_WasmModule_Global_i32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunWasmModuleGlobalInitTest_i32(kWasmI32.to_ValueType(), -983489);
        RunWasmModuleGlobalInitTest_i32(kWasmI32.to_ValueType(), 11223344);
    }
}

pub static RunWasmModuleTest_Run_WasmModule_Global_i32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmModuleTest_Run_WasmModule_Global_i32_Test_test_info_() {
    *RunWasmModuleTest_Run_WasmModule_Global_i32_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_41b2);
        string::ctor_0(t_1.p(), c"RunWasmModuleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_WasmModule_Global_i32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1001,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                1001,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                1001,
            ),
            unique_ptr_41b2::release({
                *t_4.p() = __Cr_make_unique_7766_712_d7766();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmModuleTest_Run_WasmModule_Global_i32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTest_Run_WasmModule_Global_f32_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTest_Run_WasmModule_Global_f32_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_Global_f32_Test),
    pub delete: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_Global_f32_Test),
    pub SetUp: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_Global_f32_Test),
    pub TearDown: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_Global_f32_Test),
    pub TestBody: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_Global_f32_Test),
    pub Setup:
        unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_Global_f32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmModuleTest_Run_WasmModule_Global_f32_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmModuleTest_Run_WasmModule_Global_f32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmModuleTest_Run_WasmModule_Global_f32_Test_vtable {
        destroy: RunWasmModuleTest_Run_WasmModule_Global_f32_Test::dtor,
        delete: |p0| unsafe {
            RunWasmModuleTest_Run_WasmModule_Global_f32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmModuleTest_Run_WasmModule_Global_f32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmModuleTest_Run_WasmModule_Global_f32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmModuleTest_Run_WasmModule_Global_f32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunWasmModuleGlobalInitTest_f32(kWasmF32.to_ValueType(), -983.9);
        RunWasmModuleGlobalInitTest_f32(kWasmF32.to_ValueType(), 1122.99);
    }
}

pub static RunWasmModuleTest_Run_WasmModule_Global_f32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmModuleTest_Run_WasmModule_Global_f32_Test_test_info_() {
    *RunWasmModuleTest_Run_WasmModule_Global_f32_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6df2);
        string::ctor_0(t_1.p(), c"RunWasmModuleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_WasmModule_Global_f32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1006,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                1006,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                1006,
            ),
            unique_ptr_6df2::release({
                *t_4.p() = make_unique_abd7();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmModuleTest_Run_WasmModule_Global_f32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTest_Run_WasmModule_Global_f64_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTest_Run_WasmModule_Global_f64_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_Global_f64_Test),
    pub delete: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_Global_f64_Test),
    pub SetUp: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_Global_f64_Test),
    pub TearDown: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_Global_f64_Test),
    pub TestBody: unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_Global_f64_Test),
    pub Setup:
        unsafe fn(*mut RunWasmModuleTest_Run_WasmModule_Global_f64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmModuleTest_Run_WasmModule_Global_f64_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmModuleTest_Run_WasmModule_Global_f64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmModuleTest_Run_WasmModule_Global_f64_Test_vtable {
        destroy: RunWasmModuleTest_Run_WasmModule_Global_f64_Test::dtor,
        delete: |p0| unsafe {
            RunWasmModuleTest_Run_WasmModule_Global_f64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmModuleTest_Run_WasmModule_Global_f64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmModuleTest_Run_WasmModule_Global_f64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmModuleTest_Run_WasmModule_Global_f64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunWasmModuleGlobalInitTest_f64(kWasmF64.to_ValueType(), -833.9);
        RunWasmModuleGlobalInitTest_f64(kWasmF64.to_ValueType(), 86374.25);
    }
}

pub static RunWasmModuleTest_Run_WasmModule_Global_f64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmModuleTest_Run_WasmModule_Global_f64_Test_test_info_() {
    *RunWasmModuleTest_Run_WasmModule_Global_f64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_21a9);
        string::ctor_0(t_1.p(), c"RunWasmModuleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_WasmModule_Global_f64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1011,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                1011,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                1011,
            ),
            unique_ptr_21a9::release({
                *t_4.p() = make_unique_079e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmModuleTest_Run_WasmModule_Global_f64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTest_InitDataAtTheUpperLimit_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTest_InitDataAtTheUpperLimit_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmModuleTest_InitDataAtTheUpperLimit_Test),
    pub delete: unsafe fn(*mut RunWasmModuleTest_InitDataAtTheUpperLimit_Test),
    pub SetUp: unsafe fn(*mut RunWasmModuleTest_InitDataAtTheUpperLimit_Test),
    pub TearDown: unsafe fn(*mut RunWasmModuleTest_InitDataAtTheUpperLimit_Test),
    pub TestBody: unsafe fn(*mut RunWasmModuleTest_InitDataAtTheUpperLimit_Test),
    pub Setup:
        unsafe fn(*mut RunWasmModuleTest_InitDataAtTheUpperLimit_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmModuleTest_InitDataAtTheUpperLimit_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmModuleTest_InitDataAtTheUpperLimit_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmModuleTest_InitDataAtTheUpperLimit_Test_vtable {
        destroy: RunWasmModuleTest_InitDataAtTheUpperLimit_Test::dtor,
        delete: |p0| unsafe {
            RunWasmModuleTest_InitDataAtTheUpperLimit_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmModuleTest_InitDataAtTheUpperLimit_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmModuleTest_InitDataAtTheUpperLimit_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmModuleTest_InitDataAtTheUpperLimit_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let isolate = WasmExecutionTestBase::InitIsolateOnce();
            let _scope = rt::scoped(HandleScope::new(isolate));
            let mut thrower = rt::room!(ErrorThrower);
            ErrorThrower::ctor(&raw mut thrower, isolate, c"Run_WasmModule_InitDataAtTheUpperLimit".as_ptr());
            let _thrower = rt::guard(&raw mut thrower);
            let data: [u8; 25] = [
                kWasmMagic as u8,
                (kWasmMagic >> 8) as u8,
                (kWasmMagic >> 16) as u8,
                (kWasmMagic >> 24) as u8,
                kWasmVersion as u8,
                (kWasmVersion >> 8) as u8,
                (kWasmVersion >> 16) as u8,
                (kWasmVersion >> 24) as u8,
                kMemorySectionCode as u8,
                (4i32 & ((1 << 7) - 1)) as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
                kWithMaximum,
                1,
                2,
                kDataSectionCode as u8,
                (9i32 & ((1 << 7) - 1)) as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
                0,
                kExprI32Const as u8,
                ((0xFFFFi32 & ((1 << 7) - 1)) | 0x80) as u8,
                (((0xFFFFi32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0xFFFFi32 >> 14) & ((1 << 7) - 1)) as u8,
                kExprEnd as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
                b'c',
            ];
            CompileAndInstantiateForTesting(
                isolate,
                &raw mut thrower,
                base_VectorOf_u8_array_ref_u8_array_ref_256_dcf31(&raw const data),
            );
            if ErrorThrower::error(&raw const thrower) {
                Print_1_usize(ErrorThrower::Reify(&raw mut thrower).op_deref().base.base);
                rt::fatal!(V8_Fatal, c"compile or instantiate error");
            }
        }
        Cleanup(WasmExecutionTestBase::InitIsolateOnce());
    }
}

pub static RunWasmModuleTest_InitDataAtTheUpperLimit_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmModuleTest_InitDataAtTheUpperLimit_Test_test_info_() {
    *RunWasmModuleTest_InitDataAtTheUpperLimit_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d3d6);
        string::ctor_0(t_1.p(), c"RunWasmModuleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InitDataAtTheUpperLimit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1016,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                1016,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                1016,
            ),
            unique_ptr_d3d6::release({
                *t_4.p() = make_unique_785c();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmModuleTest_InitDataAtTheUpperLimit_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTest_EmptyMemoryNonEmptyDataSegment_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTest_EmptyMemoryNonEmptyDataSegment_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmModuleTest_EmptyMemoryNonEmptyDataSegment_Test),
    pub delete: unsafe fn(*mut RunWasmModuleTest_EmptyMemoryNonEmptyDataSegment_Test),
    pub SetUp: unsafe fn(*mut RunWasmModuleTest_EmptyMemoryNonEmptyDataSegment_Test),
    pub TearDown: unsafe fn(*mut RunWasmModuleTest_EmptyMemoryNonEmptyDataSegment_Test),
    pub TestBody: unsafe fn(*mut RunWasmModuleTest_EmptyMemoryNonEmptyDataSegment_Test),
    pub Setup: unsafe fn(
        *mut RunWasmModuleTest_EmptyMemoryNonEmptyDataSegment_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmModuleTest_EmptyMemoryNonEmptyDataSegment_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmModuleTest_EmptyMemoryNonEmptyDataSegment_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmModuleTest_EmptyMemoryNonEmptyDataSegment_Test_vtable {
        destroy: RunWasmModuleTest_EmptyMemoryNonEmptyDataSegment_Test::dtor,
        delete: |p0| unsafe {
            RunWasmModuleTest_EmptyMemoryNonEmptyDataSegment_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmModuleTest_EmptyMemoryNonEmptyDataSegment_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmModuleTest_EmptyMemoryNonEmptyDataSegment_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmModuleTest_EmptyMemoryNonEmptyDataSegment_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let isolate = WasmExecutionTestBase::InitIsolateOnce();
            let _scope = rt::scoped(HandleScope::new(isolate));
            let mut thrower = rt::room!(ErrorThrower);
            ErrorThrower::ctor(&raw mut thrower, isolate, c"Run_WasmModule_InitDataAtTheUpperLimit".as_ptr());
            let _thrower = rt::guard(&raw mut thrower);
            let data: [u8; 23] = [
                kWasmMagic as u8,
                (kWasmMagic >> 8) as u8,
                (kWasmMagic >> 16) as u8,
                (kWasmMagic >> 24) as u8,
                kWasmVersion as u8,
                (kWasmVersion >> 8) as u8,
                (kWasmVersion >> 16) as u8,
                (kWasmVersion >> 24) as u8,
                kMemorySectionCode as u8,
                (4i32 & ((1 << 7) - 1)) as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
                kWithMaximum,
                0,
                0,
                kDataSectionCode as u8,
                (7i32 & ((1 << 7) - 1)) as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
                0,
                kExprI32Const as u8,
                (8i32 & ((1 << 7) - 1)) as u8,
                kExprEnd as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
                b'c',
            ];
            CompileAndInstantiateForTesting(
                isolate,
                &raw mut thrower,
                base_VectorOf_u8_array_ref_u8_array_ref_256_ae864(&raw const data),
            );
            rt::check!(ErrorThrower::error(&raw const thrower), V8_Fatal, c"thrower.error()");
        }
        Cleanup(WasmExecutionTestBase::InitIsolateOnce());
    }
}

pub static RunWasmModuleTest_EmptyMemoryNonEmptyDataSegment_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmModuleTest_EmptyMemoryNonEmptyDataSegment_Test_test_info_() {
    *RunWasmModuleTest_EmptyMemoryNonEmptyDataSegment_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f4c7);
        string::ctor_0(t_1.p(), c"RunWasmModuleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EmptyMemoryNonEmptyDataSegment".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1050,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                1050,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                1050,
            ),
            unique_ptr_f4c7::release({
                *t_4.p() = make_unique_7563();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmModuleTest_EmptyMemoryNonEmptyDataSegment_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTest_EmptyMemoryEmptyDataSegment_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTest_EmptyMemoryEmptyDataSegment_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmModuleTest_EmptyMemoryEmptyDataSegment_Test),
    pub delete: unsafe fn(*mut RunWasmModuleTest_EmptyMemoryEmptyDataSegment_Test),
    pub SetUp: unsafe fn(*mut RunWasmModuleTest_EmptyMemoryEmptyDataSegment_Test),
    pub TearDown: unsafe fn(*mut RunWasmModuleTest_EmptyMemoryEmptyDataSegment_Test),
    pub TestBody: unsafe fn(*mut RunWasmModuleTest_EmptyMemoryEmptyDataSegment_Test),
    pub Setup:
        unsafe fn(*mut RunWasmModuleTest_EmptyMemoryEmptyDataSegment_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmModuleTest_EmptyMemoryEmptyDataSegment_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmModuleTest_EmptyMemoryEmptyDataSegment_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmModuleTest_EmptyMemoryEmptyDataSegment_Test_vtable {
        destroy: RunWasmModuleTest_EmptyMemoryEmptyDataSegment_Test::dtor,
        delete: |p0| unsafe {
            RunWasmModuleTest_EmptyMemoryEmptyDataSegment_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmModuleTest_EmptyMemoryEmptyDataSegment_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmModuleTest_EmptyMemoryEmptyDataSegment_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmModuleTest_EmptyMemoryEmptyDataSegment_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let isolate = WasmExecutionTestBase::InitIsolateOnce();
            let _scope = rt::scoped(HandleScope::new(isolate));
            let mut thrower = rt::room!(ErrorThrower);
            ErrorThrower::ctor(&raw mut thrower, isolate, c"Run_WasmModule_InitDataAtTheUpperLimit".as_ptr());
            let _thrower = rt::guard(&raw mut thrower);
            let data: [u8; 22] = [
                kWasmMagic as u8,
                (kWasmMagic >> 8) as u8,
                (kWasmMagic >> 16) as u8,
                (kWasmMagic >> 24) as u8,
                kWasmVersion as u8,
                (kWasmVersion >> 8) as u8,
                (kWasmVersion >> 16) as u8,
                (kWasmVersion >> 24) as u8,
                kMemorySectionCode as u8,
                (4i32 & ((1 << 7) - 1)) as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
                kWithMaximum,
                0,
                0,
                kDataSectionCode as u8,
                (6i32 & ((1 << 7) - 1)) as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
                0,
                kExprI32Const as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
                kExprEnd as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
            ];
            CompileAndInstantiateForTesting(
                isolate,
                &raw mut thrower,
                base_VectorOf_u8_array_ref_u8_array_ref_256_b834e(&raw const data),
            );
            rt::check!(!ErrorThrower::error(&raw const thrower), V8_Fatal, c"!thrower.error()");
        }
        Cleanup(WasmExecutionTestBase::InitIsolateOnce());
    }
}

pub static RunWasmModuleTest_EmptyMemoryEmptyDataSegment_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmModuleTest_EmptyMemoryEmptyDataSegment_Test_test_info_() {
    *RunWasmModuleTest_EmptyMemoryEmptyDataSegment_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ec40);
        string::ctor_0(t_1.p(), c"RunWasmModuleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EmptyMemoryEmptyDataSegment".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1082,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                1082,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                1082,
            ),
            unique_ptr_ec40::release({
                *t_4.p() = __Cr_make_unique_c421_712_bc421();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmModuleTest_EmptyMemoryEmptyDataSegment_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn TestFailedInstantiation(module_bytes: Vector_const_u8, scenario: *const i8) {
    let isolate = WasmExecutionTestBase::current_i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut thrower = rt::room!(ErrorThrower);
    ErrorThrower::ctor(&raw mut thrower, isolate, scenario);
    let _thrower = rt::guard(&raw mut thrower);
    let module_object: DirectHandle_WasmModuleObject =
        CompileForTesting(isolate, &raw mut thrower, module_bytes).ToHandleChecked();
    let memory_object: DirectHandle_WasmMemoryObject = WasmMemoryObject::New(
        isolate,
        1,
        WasmMemoryObject::kNoMaximum,
        SharedFlag::base_new_bool_ref_758fd(false),
        address_type::kI32,
        MaybeDirectHandle_Map::new(),
    )
    .ToHandleChecked();
    let ffi = DirectHandle_JSObject::new_JSObject(Factory::NewJSObject(
        Isolate::factory(isolate),
        DirectHandle_JSFunction::new_JSFunction(Isolate::object_function(isolate)),
        allocation_type::kYoung,
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    ));
    let mod_ = DirectHandle_JSObject::new_JSObject(Factory::NewJSObject(
        Isolate::factory(isolate),
        DirectHandle_JSFunction::new_JSFunction(Isolate::object_function(isolate)),
        allocation_type::kYoung,
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    ));
    let m = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        string_view { __data_: c"m".as_ptr(), __size_: 1 },
    ));
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        mod_,
        DirectHandle_Name::new_String__DirectHandle_String_(m),
        DirectHandle_Object::new_WasmMemoryObject(memory_object),
        NONE,
    );
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        ffi,
        DirectHandle_Name::new_String__DirectHandle_String_(m),
        DirectHandle_Object::new_JSObject_DirectHandle_JSObject(mod_),
        NONE,
    );
    let maybe_instance = WasmEngine::SyncInstantiate(
        GetWasmEngine(),
        isolate,
        &raw mut thrower,
        module_object,
        MaybeDirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(ffi),
        MaybeDirectHandle_Map::new(),
    );
    rt::check!(maybe_instance.is_null(), V8_Fatal, c"maybe_instance.is_null()");
    rt::check!(ErrorThrower::error(&raw const thrower), V8_Fatal, c"thrower.error()");
    let _cmp = CmpEQImpl_u32_u32(
        0,
        *SafeHeapObjectSize::base_value_a903e(&mut WeakArrayList::length(
            Script::wasm_weak_instance_list(
                WasmModuleObject::script(module_object.op_arrow().op_arrow().op_arrow()).op_arrow(),
            )
            .op_arrow(),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"0u == module_object->script()->wasm_weak_instance_list()->length().value()");
    let _cmp = CmpEQImpl_u32_u32(
        0,
        *SafeHeapObjectSize::base_value_a903e(&mut WeakArrayList::length(
            WasmMemoryObject::instances(memory_object.op_arrow().op_arrow().op_arrow()).op_arrow(),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"0u == memory_object->instances()->length().value()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTest_FailedInitGlobalsAndTablesUnpublishesInstance_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTest_FailedInitGlobalsAndTablesUnpublishesInstance_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmModuleTest_FailedInitGlobalsAndTablesUnpublishesInstance_Test),
    pub delete: unsafe fn(*mut RunWasmModuleTest_FailedInitGlobalsAndTablesUnpublishesInstance_Test),
    pub SetUp: unsafe fn(*mut RunWasmModuleTest_FailedInitGlobalsAndTablesUnpublishesInstance_Test),
    pub TearDown: unsafe fn(*mut RunWasmModuleTest_FailedInitGlobalsAndTablesUnpublishesInstance_Test),
    pub TestBody: unsafe fn(*mut RunWasmModuleTest_FailedInitGlobalsAndTablesUnpublishesInstance_Test),
    pub Setup: unsafe fn(
        *mut RunWasmModuleTest_FailedInitGlobalsAndTablesUnpublishesInstance_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmModuleTest_FailedInitGlobalsAndTablesUnpublishesInstance_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmModuleTest_FailedInitGlobalsAndTablesUnpublishesInstance_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmModuleTest_FailedInitGlobalsAndTablesUnpublishesInstance_Test_vtable {
        destroy: RunWasmModuleTest_FailedInitGlobalsAndTablesUnpublishesInstance_Test::dtor,
        delete: |p0| unsafe {
            RunWasmModuleTest_FailedInitGlobalsAndTablesUnpublishesInstance_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmModuleTest_FailedInitGlobalsAndTablesUnpublishesInstance_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmModuleTest_FailedInitGlobalsAndTablesUnpublishesInstance_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmModuleTest_FailedInitGlobalsAndTablesUnpublishesInstance_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        WasmExecutionTestBase::InitIsolateOnce();
        // 1. Trapping constant expression in InitGlobals() (global 0 traps with
        // kWasmTrapArrayTooLarge, leaving global 1 uninitialized).
        TestFailedInstantiation(
            base_VectorOf_u8_array_ref_u8_array_ref_256_3c9f9(
                RunWasmModuleTest_FailedInitGlobalsAndTablesUnpublishesInstance_Test_TestBody_data1.p(),
            ),
            c"FailedInitGlobals".as_ptr(),
        );
        // 2. Trapping constant expression in SetTableInitialValues() (table 0 traps
        // with kWasmTrapArrayTooLarge, leaving non-nullable table 1 uninitialized).
        TestFailedInstantiation(
            base_VectorOf_u8_array_ref_u8_array_ref_256_d5133(
                RunWasmModuleTest_FailedInitGlobalsAndTablesUnpublishesInstance_Test_TestBody_data2.p(),
            ),
            c"FailedSetTableInitialValues".as_ptr(),
        );
        Cleanup(WasmExecutionTestBase::InitIsolateOnce());
    }
}

pub static RunWasmModuleTest_FailedInitGlobalsAndTablesUnpublishesInstance_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmModuleTest_FailedInitGlobalsAndTablesUnpublishesInstance_Test_test_info_() {
    *RunWasmModuleTest_FailedInitGlobalsAndTablesUnpublishesInstance_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7607);
        string::ctor_0(t_1.p(), c"RunWasmModuleTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FailedInitGlobalsAndTablesUnpublishesInstance".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1145,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                1145,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                1145,
            ),
            unique_ptr_7607::release({
                *t_4.p() = make_unique_d172();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmModuleTest_FailedInitGlobalsAndTablesUnpublishesInstance_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

// 1. Trapping constant expression in InitGlobals() (global 0 traps with
// kWasmTrapArrayTooLarge, leaving global 1 uninitialized).
pub static RunWasmModuleTest_FailedInitGlobalsAndTablesUnpublishesInstance_Test_TestBody_data1: rt::Const<[u8; 45]> =
    rt::Const::new([
        kWasmMagic as u8,
        (kWasmMagic >> 8) as u8,
        (kWasmMagic >> 16) as u8,
        (kWasmMagic >> 24) as u8,
        kWasmVersion as u8,
        (kWasmVersion >> 8) as u8,
        (kWasmVersion >> 16) as u8,
        (kWasmVersion >> 24) as u8,
        kTypeSectionCode as u8,
        4,
        1 & ((1 << 7) - 1),
        kWasmArrayTypeCode,
        kI64Code,
        1,
        kImportSectionCode as u8,
        8,
        1 & ((1 << 7) - 1),
        1,
        b'm',
        1,
        b'm',
        kExternalMemory,
        kNoMaximum,
        1,
        kGlobalSectionCode as u8,
        19,
        2 & ((1 << 7) - 1),
        kRefCode,
        0,
        0,
        kExprI32Const as u8,
        0x7f,
        kGCPrefix as u8,
        kExprArrayNewDefault as u8,
        0,
        kExprEnd as u8,
        kRefCode,
        0,
        0,
        kExprI32Const as u8,
        0,
        kGCPrefix as u8,
        kExprArrayNewDefault as u8,
        0,
        kExprEnd as u8,
    ]);

// 2. Trapping constant expression in SetTableInitialValues() (table 0 traps
// with kWasmTrapArrayTooLarge, leaving non-nullable table 1 uninitialized).
pub static RunWasmModuleTest_FailedInitGlobalsAndTablesUnpublishesInstance_Test_TestBody_data2: rt::Const<[u8; 61]> =
    rt::Const::new([
        kWasmMagic as u8,
        (kWasmMagic >> 8) as u8,
        (kWasmMagic >> 16) as u8,
        (kWasmMagic >> 24) as u8,
        kWasmVersion as u8,
        (kWasmVersion >> 8) as u8,
        (kWasmVersion >> 16) as u8,
        (kWasmVersion >> 24) as u8,
        kTypeSectionCode as u8,
        7,
        2 & ((1 << 7) - 1),
        kWasmFunctionTypeCode,
        0,
        0,
        kWasmArrayTypeCode,
        kI64Code,
        1,
        kImportSectionCode as u8,
        8,
        1 & ((1 << 7) - 1),
        1,
        b'm',
        1,
        b'm',
        kExternalMemory,
        kNoMaximum,
        1,
        kFunctionSectionCode as u8,
        2,
        1 & ((1 << 7) - 1),
        0,
        kTableSectionCode as u8,
        22,
        2 & ((1 << 7) - 1),
        0x40,
        0,
        kRefCode,
        1,
        kNoMaximum,
        1,
        kExprI32Const as u8,
        0x7f,
        kGCPrefix as u8,
        kExprArrayNewDefault as u8,
        1,
        kExprEnd as u8,
        0x40,
        0,
        kRefCode,
        0,
        kNoMaximum,
        1,
        kExprRefFunc as u8,
        0,
        kExprEnd as u8,
        kCodeSectionCode as u8,
        4,
        1 & ((1 << 7) - 1),
        2,
        0,
        kExprEnd as u8,
    ]);
