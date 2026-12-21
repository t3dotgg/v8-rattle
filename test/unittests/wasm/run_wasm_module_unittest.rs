// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/run-wasm-module-unittest.cc

use std::ptr;
use crate::include::{v8_isolate, v8_local_handle};
use crate::include::v8_exception::TryCatch;
use crate::include::v8_external::{EXTERNAL_POINTER_TYPE_TAG_DEFAULT, External};
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::SideEffectType;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_primitive::{
    ExternalOneByteStringResource, ExternalStringResource, ExternalStringResourceBase, SharedMemoryUsageRecorder,
    String, StringEncoding, WriteFlags,
};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate};
use crate::include::v8_value::Value;
use crate::lib::algorithm::{fill, fill_n};
use crate::lib::atomic::{MEMORY_ORDER_RELAXED, __atomic_base, atomic};
use crate::lib::memory::{
    NewWithLength, UniquePtrRunWasmModuleTestEmptyMemoryEmptyDataSegmentTest,
    UniquePtrRunWasmModuleTestEmptyMemoryNonEmptyDataSegmentTest,
    UniquePtrRunWasmModuleTestFailedInitGlobalsAndTablesUnpublishesInstanceTest,
    UniquePtrRunWasmModuleTestInitDataAtTheUpperLimitTest, UniquePtrRunWasmModuleTestMemoryGrowZeroTest,
    UniquePtrRunWasmModuleTestMemorySizeTest, UniquePtrRunWasmModuleTestRegress577353387Test,
    UniquePtrRunWasmModuleTestRunWasmModuleCallAddTest, UniquePtrRunWasmModuleTestRunWasmModuleCallMainRecursiveTest,
    UniquePtrRunWasmModuleTestRunWasmModuleCheckMemoryIsZeroTest, UniquePtrRunWasmModuleTestRunWasmModuleGlobalF32Test,
    UniquePtrRunWasmModuleTestRunWasmModuleGlobalF64Test, UniquePtrRunWasmModuleTestRunWasmModuleGlobalI32Test,
    UniquePtrRunWasmModuleTestRunWasmModuleGlobalInitTest, UniquePtrRunWasmModuleTestRunWasmModuleGlobalTest,
    UniquePtrRunWasmModuleTestRunWasmModuleGrowMemOobFixedIndexTest,
    UniquePtrRunWasmModuleTestRunWasmModuleGrowMemOobOffsetTest,
    UniquePtrRunWasmModuleTestRunWasmModuleGrowMemOobVariableIndexTest,
    UniquePtrRunWasmModuleTestRunWasmModuleMemSizeGrowMemTest,
    UniquePtrRunWasmModuleTestRunWasmModuleMemoryGrowInIfTest,
    UniquePtrRunWasmModuleTestRunWasmModuleReadLoadedDataSegmentTest,
    UniquePtrRunWasmModuleTestRunWasmModuleReturn114Test, UniquePtrRunWasmModuleTestTestInterruptLoopTest, allocator,
    default_delete, make_shared_with_arg, make_unique, make_unique_with_args_i32, shared_ptr, unique_ptr,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::src::api::api::{Utils, validate_callback_info_value};
use crate::src::base::logging::{check, check_eq, fatal, v8_fatal};
use crate::src::base::memory::{read_little_endian_value, write_little_endian_value};
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::base::strong_alias::SharedFlag;
use crate::src::base::unique_array::{UniqueArray, unique_copy_of};
use crate::src::base::vector::{Vector, array_vector, vector_of, vector_of_2};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::signature::FunctionSig;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{AllocationHint, AllocationType, NewJSObjectType};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::heap::{
    CompleteSweepingReason, DisableConservativeStackScanningScopeForTesting, SweepingForcedFinalizationMode,
};
use crate::src::objects::backing_store::BackingStore;
use crate::src::objects::heap_object::{
    is_internalized_string_heap_object, is_seq_one_byte_string_heap_object, is_thin_string_heap_object,
};
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::managed::CppGCManagedPtr;
use crate::src::objects::objects::Object;
use crate::src::objects::property_details::NONE;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{SeqOneByteString, SeqTwoByteString};
use crate::src::objects::tagged_impl::print;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::wasm::value_type::{ValueType, WASM_EXTERN_REF, WASM_F32, WASM_F64, WASM_I32};
use crate::src::wasm::wasm_constants::{
    CODE_SECTION_CODE, DATA_SECTION_CODE, EXTERNAL_MEMORY, FUNCTION_SECTION_CODE, GLOBAL_SECTION_CODE, I32_CODE,
    I64_CODE, IMPORT_SECTION_CODE, LimitsFlags, MEMORY_SECTION_CODE, REF_CODE, TABLE_SECTION_CODE, TYPE_SECTION_CODE,
    VOID_CODE, WASM_ARRAY_TYPE_CODE, WASM_FUNCTION_TYPE_CODE, WASM_MAGIC, WASM_VERSION,
};
use crate::src::wasm::wasm_engine::get_wasm_engine;
use crate::src::wasm::wasm_features::{CompileTimeImport, CompileTimeImports, WasmEnabledFeatures};
use crate::src::wasm::wasm_init_expr::WasmInitExpr;
use crate::src::wasm::wasm_module::AddressType;
use crate::src::wasm::wasm_module_builder::{ImportEncoding, WasmFunctionBuilder, WasmModuleBuilder, ZoneBuffer};
use crate::src::wasm::wasm_objects::{WasmMemoryObject, WasmModuleObject};
use crate::src::wasm::wasm_opcodes::{
    EXPR_ARRAY_NEW_DEFAULT, EXPR_BLOCK, EXPR_BR, EXPR_BR_IF, EXPR_CALL_FUNCTION, EXPR_DROP, EXPR_ELSE, EXPR_END,
    EXPR_GLOBAL_GET, EXPR_GLOBAL_SET, EXPR_I32_ADD, EXPR_I32_CONST, EXPR_I32_EQZ, EXPR_I32_LT_S, EXPR_IF,
    EXPR_LOCAL_GET, EXPR_LOCAL_SET, EXPR_LOCAL_TEE, EXPR_LOOP, EXPR_MEMORY_GROW, EXPR_MEMORY_SIZE, EXPR_REF_FUNC,
    EXPR_RETURN, GC_PREFIX,
};
use crate::src::wasm::wasm_result::ErrorThrower;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::common::wasm::wasm_macro_gen::{entry_count_2, load_store_opcode_of};
use crate::test_::common::wasm::wasm_module_runner::{
    call_wasm_function_for_testing, compile_and_instantiate_for_testing, compile_and_run_wasm_module,
    compile_for_testing,
};
use crate::test_::shared::copies::src::base::logging::cmp_eq_impl_i8;
use crate::test_::unittests::copies::lib::memory::{
    make_unique_with_args_regress577353387_one_byte_resource, make_unique_with_args_regress577353387_two_byte_resource,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_execution_test_base;
use crate::test_::unittests::heap::heap_utils::invoke_memory_reducing_major_gcs;
use crate::test_::unittests::wasm::wasm_runner::WasmExecutionTestBase;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn cleanup(isolate: Ptr<Isolate>) {
    // By sending a low memory notifications, we will try hard to collect all
    // garbage and will therefore also invoke all weak callbacks of actually
    // unreachable persistent handles.
    isolate.cast::<v8_isolate::Isolate>().low_memory_notification();
}

pub unsafe fn test_module(zone: Ptr<Zone>, builder: Ptr<WasmModuleBuilder>, expected_result: i32) {
    let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE);
    builder.write_to(buffer.p());
    let isolate = WasmExecutionTestBase::init_isolate_once();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let result = compile_and_run_wasm_module(isolate, buffer.begin(), buffer.end());
    check_eq!(expected_result, result, c"expected_result == result");
}

pub unsafe fn test_module_exception(zone: Ptr<Zone>, builder: Ptr<WasmModuleBuilder>) {
    let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE);
    builder.write_to(buffer.p());
    let isolate = WasmExecutionTestBase::init_isolate_once();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(try_catch = TryCatch::construct(isolate.cast()));
    compile_and_run_wasm_module(isolate, buffer.begin(), buffer.end());
    check!(try_catch.has_caught(), c"try_catch.HasCaught()");
    isolate.clear_exception();
}

pub unsafe fn export_as_main(f: Ptr<WasmFunctionBuilder>) { f.builder().add_export(string_view::of(c"main"), f); }

macro_rules! emit_code_with_end {
    ($f:expr, $code:expr, $code_2:expr) => {
        $f.emit_code_str($code, rt::len($code_2.p()) as u32);
        $f.emit(crate::src::wasm::wasm_opcodes::EXPR_END);
    };
}
pub(crate) use emit_code_with_end;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTestRunWasmModuleReturn114Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmModuleTestRunWasmModuleReturn114Test, base: WasmExecutionTestBase);

impl RunWasmModuleTestRunWasmModuleReturn114Test {
    pub unsafe fn test_body(&self) {
        {
            let sigs = rt::room!(TestSignatures);
            rt::object!(allocator = AccountingAllocator::construct());
            rt::object!(zone = Zone::construct(allocator, c"TestBody".p()));
            let builder = zone.make_wasm_module_builder(zone);
            let f = builder.add_function(TestSignatures::i_v());
            export_as_main(f);
            let mut code: [u8; 3] = [
                EXPR_I32_CONST as u8,
                ((RETURN_VALUE & ((1 << 7) - 1)) | 0x80) as u8,
                ((RETURN_VALUE >> 7) & ((1 << 7) - 1)) as u8,
            ];
            emit_code_with_end!(f, code.p().cast(), code);
            test_module(zone, builder, RETURN_VALUE);
        }
        cleanup(WasmExecutionTestBase::init_isolate_once());
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmModuleTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_WasmModule_Return114".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 89)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), 89), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), 89), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmModuleTestRunWasmModuleReturn114Test>(TestFactoryImpl::<RunWasmModuleTestRunWasmModuleReturn114Test>::new_run_wasm_module_test_run_wasm_module_return114_test())).0).release().cast())
    };
}

pub const RETURN_VALUE: i32 = 114;

impl RunWasmModuleTestRunWasmModuleReturn114Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_RETURN114_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTestRunWasmModuleReturn114TestVtable {
    pub destroy: unsafe fn(*mut RunWasmModuleTestRunWasmModuleReturn114Test),
    pub delete: unsafe fn(*mut RunWasmModuleTestRunWasmModuleReturn114Test),
    pub set_up: unsafe fn(*mut RunWasmModuleTestRunWasmModuleReturn114Test),
    pub tear_down: unsafe fn(*mut RunWasmModuleTestRunWasmModuleReturn114Test),
    pub test_body: unsafe fn(*mut RunWasmModuleTestRunWasmModuleReturn114Test),
    pub setup: unsafe fn(*mut RunWasmModuleTestRunWasmModuleReturn114Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_RETURN114_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmModuleTestRunWasmModuleReturn114TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmModuleTestRunWasmModuleReturn114TestVtable {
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
pub struct RunWasmModuleTestRunWasmModuleCallAddTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmModuleTestRunWasmModuleCallAddTest, base: WasmExecutionTestBase);

impl RunWasmModuleTestRunWasmModuleCallAddTest {
    pub unsafe fn test_body(&self) {
        {
            rt::object!(allocator = AccountingAllocator::construct());
            rt::object!(zone = Zone::construct(allocator, c"TestBody".p()));
            let sigs = rt::room!(TestSignatures);
            let builder = zone.make_wasm_module_builder(zone);
            let f1 = builder.add_function(TestSignatures::i_ii());
            let param1: u16 = 0;
            let param2: u16 = 1;
            let mut code1: [u8; 5] =
                [EXPR_LOCAL_GET as u8, param1 as u8, EXPR_LOCAL_GET as u8, param2 as u8, EXPR_I32_ADD as u8];
            emit_code_with_end!(f1, code1.p().cast(), code1);
            let f2 = builder.add_function(TestSignatures::i_v());
            export_as_main(f2);
            let mut code2: [u8; 7] = [
                EXPR_I32_CONST as u8,
                (77 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((77i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                22 & (1u8 << 7).wrapping_sub(1),
                EXPR_CALL_FUNCTION as u8,
                f1.func_index() as u8,
            ];
            emit_code_with_end!(f2, code2.p().cast(), code2);
            test_module(zone, builder, 99);
        }
        cleanup(WasmExecutionTestBase::init_isolate_once());
    }
}

pub static RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_CALL_ADD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_module_test_run_wasm_module_call_add_test_test_info() {
    *RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_CALL_ADD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmModuleTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_WasmModule_CallAdd".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 106)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), 106), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), 106), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmModuleTestRunWasmModuleCallAddTest>(TestFactoryImpl::<RunWasmModuleTestRunWasmModuleCallAddTest>::new_run_wasm_module_test_run_wasm_module_call_add_test())).0).release().cast())
    };
}

impl RunWasmModuleTestRunWasmModuleCallAddTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_CALL_ADD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTestRunWasmModuleCallAddTestVtable {
    pub destroy: unsafe fn(*mut RunWasmModuleTestRunWasmModuleCallAddTest),
    pub delete: unsafe fn(*mut RunWasmModuleTestRunWasmModuleCallAddTest),
    pub set_up: unsafe fn(*mut RunWasmModuleTestRunWasmModuleCallAddTest),
    pub tear_down: unsafe fn(*mut RunWasmModuleTestRunWasmModuleCallAddTest),
    pub test_body: unsafe fn(*mut RunWasmModuleTestRunWasmModuleCallAddTest),
    pub setup: unsafe fn(*mut RunWasmModuleTestRunWasmModuleCallAddTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_CALL_ADD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmModuleTestRunWasmModuleCallAddTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmModuleTestRunWasmModuleCallAddTestVtable {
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
pub struct RunWasmModuleTestRunWasmModuleReadLoadedDataSegmentTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmModuleTestRunWasmModuleReadLoadedDataSegmentTest, base: WasmExecutionTestBase);

impl RunWasmModuleTestRunWasmModuleReadLoadedDataSegmentTest {
    pub unsafe fn test_body(&self) {
        {
            rt::object!(allocator = AccountingAllocator::construct());
            rt::object!(zone = Zone::construct(allocator, c"TestBody".p()));
            let sigs = rt::room!(TestSignatures);
            let builder = zone.make_wasm_module_builder(zone);
            builder.add_memory(16);
            let f = builder.add_function(TestSignatures::i_v());
            export_as_main(f);
            let mut code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                DATA_SEGMENT_DEST0 & (1u8 << 7).wrapping_sub(1),
                load_store_opcode_of(MachineType::Int32(), false) as u8,
                0,
                0,
            ];
            emit_code_with_end!(f, code.p().cast(), code);
            let mut data: [u8; 4] = [0xAA, 0xBB, 0xCC, 0xDD];
            builder.add_data_segment(data.p().cast(), rt::len(data.p()) as u32, DATA_SEGMENT_DEST0 as u32);
            test_module(zone, builder, -573785174);
        }
        cleanup(WasmExecutionTestBase::init_isolate_once());
    }
}

pub static RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_READ_LOADED_DATA_SEGMENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_module_test_run_wasm_module_read_loaded_data_segment_test_test_info() {
    *RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_READ_LOADED_DATA_SEGMENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmModuleTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_WasmModule_ReadLoadedDataSegment".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 132)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), 132), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), 132), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmModuleTestRunWasmModuleReadLoadedDataSegmentTest>(TestFactoryImpl::<RunWasmModuleTestRunWasmModuleReadLoadedDataSegmentTest>::new_run_wasm_module_test_run_wasm_module_read_loaded_data_segment_test())).0).release().cast())
    };
}

pub const DATA_SEGMENT_DEST0: u8 = 12;

impl RunWasmModuleTestRunWasmModuleReadLoadedDataSegmentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_READ_LOADED_DATA_SEGMENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTestRunWasmModuleReadLoadedDataSegmentTestVtable {
    pub destroy: unsafe fn(*mut RunWasmModuleTestRunWasmModuleReadLoadedDataSegmentTest),
    pub delete: unsafe fn(*mut RunWasmModuleTestRunWasmModuleReadLoadedDataSegmentTest),
    pub set_up: unsafe fn(*mut RunWasmModuleTestRunWasmModuleReadLoadedDataSegmentTest),
    pub tear_down: unsafe fn(*mut RunWasmModuleTestRunWasmModuleReadLoadedDataSegmentTest),
    pub test_body: unsafe fn(*mut RunWasmModuleTestRunWasmModuleReadLoadedDataSegmentTest),
    pub setup:
        unsafe fn(*mut RunWasmModuleTestRunWasmModuleReadLoadedDataSegmentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_READ_LOADED_DATA_SEGMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmModuleTestRunWasmModuleReadLoadedDataSegmentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmModuleTestRunWasmModuleReadLoadedDataSegmentTestVtable {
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
pub struct RunWasmModuleTestRunWasmModuleCheckMemoryIsZeroTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmModuleTestRunWasmModuleCheckMemoryIsZeroTest, base: WasmExecutionTestBase);

impl RunWasmModuleTestRunWasmModuleCheckMemoryIsZeroTest {
    pub unsafe fn test_body(&self) {
        {
            rt::object!(allocator = AccountingAllocator::construct());
            rt::object!(zone = Zone::construct(allocator, c"TestBody".p()));
            let sigs = rt::room!(TestSignatures);
            let builder = zone.make_wasm_module_builder(zone);
            builder.add_memory(16);
            let f = builder.add_function(TestSignatures::i_v());
            let local_index = f.add_local(WASM_I32.to_value_type()) as u16;
            export_as_main(f);
            let mut code: [u8; 40] = [
                EXPR_BLOCK as u8,
                I32_CODE,
                EXPR_LOOP as u8,
                VOID_CODE,
                EXPR_LOCAL_GET as u8,
                local_index as u8,
                EXPR_I32_CONST as u8,
                ((CHECK_SIZE & ((1 << 7) - 1)) | 0x80) as u8,
                (((CHECK_SIZE >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                ((CHECK_SIZE >> 14) & ((1 << 7) - 1)) as u8,
                EXPR_I32_LT_S as u8,
                EXPR_IF as u8,
                VOID_CODE,
                EXPR_LOCAL_GET as u8,
                local_index as u8,
                load_store_opcode_of(MachineType::Int32(), false) as u8,
                0,
                0,
                EXPR_IF as u8,
                VOID_CODE,
                EXPR_I32_CONST as u8,
                255 & (1u8 << 7).wrapping_sub(1),
                EXPR_BR as u8,
                3,
                EXPR_ELSE as u8,
                EXPR_LOCAL_GET as u8,
                local_index as u8,
                EXPR_I32_CONST as u8,
                4,
                EXPR_I32_ADD as u8,
                EXPR_LOCAL_SET as u8,
                local_index as u8,
                EXPR_END as u8,
                EXPR_BR as u8,
                1,
                EXPR_END as u8,
                EXPR_END as u8,
                EXPR_I32_CONST as u8,
                11 & (1u8 << 7).wrapping_sub(1),
                EXPR_END as u8,
            ];
            emit_code_with_end!(f, code.p().cast(), code);
            test_module(zone, builder, 11);
        }
        cleanup(WasmExecutionTestBase::init_isolate_once());
    }
}

pub static RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_CHECK_MEMORY_IS_ZERO_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_module_test_run_wasm_module_check_memory_is_zero_test_test_info() {
    *RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_CHECK_MEMORY_IS_ZERO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmModuleTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_WasmModule_CheckMemoryIsZero".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 154)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), 154), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), 154), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmModuleTestRunWasmModuleCheckMemoryIsZeroTest>(TestFactoryImpl::<RunWasmModuleTestRunWasmModuleCheckMemoryIsZeroTest>::new_run_wasm_module_test_run_wasm_module_check_memory_is_zero_test())).0).release().cast())
    };
}

pub const CHECK_SIZE: i32 = 16 * 1024;

impl RunWasmModuleTestRunWasmModuleCheckMemoryIsZeroTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_CHECK_MEMORY_IS_ZERO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTestRunWasmModuleCheckMemoryIsZeroTestVtable {
    pub destroy: unsafe fn(*mut RunWasmModuleTestRunWasmModuleCheckMemoryIsZeroTest),
    pub delete: unsafe fn(*mut RunWasmModuleTestRunWasmModuleCheckMemoryIsZeroTest),
    pub set_up: unsafe fn(*mut RunWasmModuleTestRunWasmModuleCheckMemoryIsZeroTest),
    pub tear_down: unsafe fn(*mut RunWasmModuleTestRunWasmModuleCheckMemoryIsZeroTest),
    pub test_body: unsafe fn(*mut RunWasmModuleTestRunWasmModuleCheckMemoryIsZeroTest),
    pub setup:
        unsafe fn(*mut RunWasmModuleTestRunWasmModuleCheckMemoryIsZeroTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_CHECK_MEMORY_IS_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmModuleTestRunWasmModuleCheckMemoryIsZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmModuleTestRunWasmModuleCheckMemoryIsZeroTestVtable {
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
pub struct RunWasmModuleTestRunWasmModuleCallMainRecursiveTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmModuleTestRunWasmModuleCallMainRecursiveTest, base: WasmExecutionTestBase);

impl RunWasmModuleTestRunWasmModuleCallMainRecursiveTest {
    pub unsafe fn test_body(&self) {
        {
            rt::object!(allocator = AccountingAllocator::construct());
            rt::object!(zone = Zone::construct(allocator, c"TestBody".p()));
            let sigs = rt::room!(TestSignatures);
            let builder = zone.make_wasm_module_builder(zone);
            builder.add_memory(16);
            let f = builder.add_function(TestSignatures::i_v());
            let local_index = f.add_local(WASM_I32.to_value_type()) as u16;
            export_as_main(f);
            let mut code: [u8; 32] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                load_store_opcode_of(MachineType::Int32(), false) as u8,
                0,
                0,
                EXPR_LOCAL_SET as u8,
                local_index as u8,
                EXPR_LOCAL_GET as u8,
                local_index as u8,
                EXPR_I32_CONST as u8,
                5 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_LT_S as u8,
                EXPR_IF as u8,
                I32_CODE,
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_LOCAL_GET as u8,
                local_index as u8,
                EXPR_I32_CONST as u8,
                1,
                EXPR_I32_ADD as u8,
                EXPR_LOCAL_TEE as u8,
                local_index as u8,
                load_store_opcode_of(MachineType::Int32(), true) as u8,
                0,
                0,
                EXPR_CALL_FUNCTION as u8,
                0,
                EXPR_ELSE as u8,
                EXPR_I32_CONST as u8,
                55 & (1u8 << 7).wrapping_sub(1),
                EXPR_END as u8,
            ];
            emit_code_with_end!(f, code.p().cast(), code);
            test_module(zone, builder, 55);
        }
        cleanup(WasmExecutionTestBase::init_isolate_once());
    }
}

pub static RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_CALL_MAIN_RECURSIVE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_module_test_run_wasm_module_call_main_recursive_test_test_info() {
    *RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_CALL_MAIN_RECURSIVE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmModuleTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_WasmModule_CallMain_recursive".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 181)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), 181), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), 181), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmModuleTestRunWasmModuleCallMainRecursiveTest>(TestFactoryImpl::<RunWasmModuleTestRunWasmModuleCallMainRecursiveTest>::new_run_wasm_module_test_run_wasm_module_call_main_recursive_test())).0).release().cast())
    };
}

impl RunWasmModuleTestRunWasmModuleCallMainRecursiveTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_CALL_MAIN_RECURSIVE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTestRunWasmModuleCallMainRecursiveTestVtable {
    pub destroy: unsafe fn(*mut RunWasmModuleTestRunWasmModuleCallMainRecursiveTest),
    pub delete: unsafe fn(*mut RunWasmModuleTestRunWasmModuleCallMainRecursiveTest),
    pub set_up: unsafe fn(*mut RunWasmModuleTestRunWasmModuleCallMainRecursiveTest),
    pub tear_down: unsafe fn(*mut RunWasmModuleTestRunWasmModuleCallMainRecursiveTest),
    pub test_body: unsafe fn(*mut RunWasmModuleTestRunWasmModuleCallMainRecursiveTest),
    pub setup:
        unsafe fn(*mut RunWasmModuleTestRunWasmModuleCallMainRecursiveTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_CALL_MAIN_RECURSIVE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmModuleTestRunWasmModuleCallMainRecursiveTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmModuleTestRunWasmModuleCallMainRecursiveTestVtable {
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
pub struct RunWasmModuleTestRunWasmModuleGlobalTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmModuleTestRunWasmModuleGlobalTest, base: WasmExecutionTestBase);

impl RunWasmModuleTestRunWasmModuleGlobalTest {
    pub unsafe fn test_body(&self) {
        {
            rt::object!(allocator = AccountingAllocator::construct());
            rt::object!(zone = Zone::construct(allocator, c"TestBody".p()));
            let sigs = rt::room!(TestSignatures);
            let builder = zone.make_wasm_module_builder(zone);
            let global1 = builder.add_global(WASM_I32.to_value_type(), true, WasmInitExpr::new(0));
            let global2 = builder.add_global(WASM_I32.to_value_type(), true, WasmInitExpr::new(0));
            let f1 = builder.add_function(TestSignatures::i_v());
            let mut code1: [u8; 5] =
                [EXPR_GLOBAL_GET as u8, global1 as u8, EXPR_GLOBAL_GET as u8, global2 as u8, EXPR_I32_ADD as u8];
            emit_code_with_end!(f1, code1.p().cast(), code1);
            let f2 = builder.add_function(TestSignatures::i_v());
            export_as_main(f2);
            let mut code2: [u8; 11] = [
                EXPR_I32_CONST as u8,
                56 & (1u8 << 7).wrapping_sub(1),
                EXPR_GLOBAL_SET as u8,
                global1 as u8,
                EXPR_I32_CONST as u8,
                41 & (1u8 << 7).wrapping_sub(1),
                EXPR_GLOBAL_SET as u8,
                global2 as u8,
                EXPR_CALL_FUNCTION as u8,
                f1.func_index() as u8,
                EXPR_RETURN as u8,
            ];
            emit_code_with_end!(f2, code2.p().cast(), code2);
            test_module(zone, builder, 97);
        }
        cleanup(WasmExecutionTestBase::init_isolate_once());
    }
}

pub static RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GLOBAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_module_test_run_wasm_module_global_test_test_info() {
    *RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GLOBAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmModuleTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_WasmModule_Global".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 207)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), 207), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), 207), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmModuleTestRunWasmModuleGlobalTest>(TestFactoryImpl::<RunWasmModuleTestRunWasmModuleGlobalTest>::new_run_wasm_module_test_run_wasm_module_global_test())).0).release().cast())
    };
}

impl RunWasmModuleTestRunWasmModuleGlobalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GLOBAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTestRunWasmModuleGlobalTestVtable {
    pub destroy: unsafe fn(*mut RunWasmModuleTestRunWasmModuleGlobalTest),
    pub delete: unsafe fn(*mut RunWasmModuleTestRunWasmModuleGlobalTest),
    pub set_up: unsafe fn(*mut RunWasmModuleTestRunWasmModuleGlobalTest),
    pub tear_down: unsafe fn(*mut RunWasmModuleTestRunWasmModuleGlobalTest),
    pub test_body: unsafe fn(*mut RunWasmModuleTestRunWasmModuleGlobalTest),
    pub setup: unsafe fn(*mut RunWasmModuleTestRunWasmModuleGlobalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GLOBAL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmModuleTestRunWasmModuleGlobalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmModuleTestRunWasmModuleGlobalTestVtable {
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
pub struct RunWasmModuleTestMemorySizeTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmModuleTestMemorySizeTest, base: WasmExecutionTestBase);

impl RunWasmModuleTestMemorySizeTest {
    pub unsafe fn test_body(&self) {
        {
            // Initial memory size is 16, see wasm-module-builder.cc
            let sigs = rt::room!(TestSignatures);
            rt::object!(allocator = AccountingAllocator::construct());
            rt::object!(zone = Zone::construct(allocator, c"TestBody".p()));
            let builder = zone.make_wasm_module_builder(zone);
            builder.add_memory(16);
            let f = builder.add_function(TestSignatures::i_v());
            export_as_main(f);
            let mut code: [u8; 2] = [EXPR_MEMORY_SIZE as u8, 0];
            emit_code_with_end!(f, code.p().cast(), code);
            test_module(zone, builder, EXPECTED_VALUE);
        }
        cleanup(WasmExecutionTestBase::init_isolate_once());
    }
}

pub static RUN_WASM_MODULE_TEST_MEMORY_SIZE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_module_test_memory_size_test_test_info() {
    *RUN_WASM_MODULE_TEST_MEMORY_SIZE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmModuleTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"MemorySize".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    231,
                ))
                .0,
            ),
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(),
                231,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(),
                231,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunWasmModuleTestMemorySizeTest>(
                    TestFactoryImpl::<RunWasmModuleTestMemorySizeTest>::new_run_wasm_module_test_memory_size_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

/// Initial memory size is 16, see wasm-module-builder.cc
pub const EXPECTED_VALUE: i32 = 16;

impl RunWasmModuleTestMemorySizeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_WASM_MODULE_TEST_MEMORY_SIZE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTestMemorySizeTestVtable {
    pub destroy: unsafe fn(*mut RunWasmModuleTestMemorySizeTest),
    pub delete: unsafe fn(*mut RunWasmModuleTestMemorySizeTest),
    pub set_up: unsafe fn(*mut RunWasmModuleTestMemorySizeTest),
    pub tear_down: unsafe fn(*mut RunWasmModuleTestMemorySizeTest),
    pub test_body: unsafe fn(*mut RunWasmModuleTestMemorySizeTest),
    pub setup: unsafe fn(*mut RunWasmModuleTestMemorySizeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_MODULE_TEST_MEMORY_SIZE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmModuleTestMemorySizeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmModuleTestMemorySizeTestVtable {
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
pub struct RunWasmModuleTestRunWasmModuleMemSizeGrowMemTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmModuleTestRunWasmModuleMemSizeGrowMemTest, base: WasmExecutionTestBase);

impl RunWasmModuleTestRunWasmModuleMemSizeGrowMemTest {
    pub unsafe fn test_body(&self) {
        {
            // Initial memory size = 16 + memory_grow(10)
            let sigs = rt::room!(TestSignatures);
            rt::object!(allocator = AccountingAllocator::construct());
            rt::object!(zone = Zone::construct(allocator, c"TestBody".p()));
            let builder = zone.make_wasm_module_builder(zone);
            builder.add_memory(16);
            let f = builder.add_function(TestSignatures::i_v());
            export_as_main(f);
            let mut code: [u8; 7] = [
                EXPR_I32_CONST as u8,
                10 & (1u8 << 7).wrapping_sub(1),
                EXPR_MEMORY_GROW as u8,
                0,
                EXPR_DROP as u8,
                EXPR_MEMORY_SIZE as u8,
                0,
            ];
            emit_code_with_end!(f, code.p().cast(), code);
            test_module(zone, builder, TEST_BODY_EXPECTED_VALUE);
        }
        cleanup(WasmExecutionTestBase::init_isolate_once());
    }
}

pub static RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_MEM_SIZE_GROW_MEM_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_module_test_run_wasm_module_mem_size_grow_mem_test_test_info() {
    *RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_MEM_SIZE_GROW_MEM_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmModuleTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_WasmModule_MemSize_GrowMem".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 250)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), 250), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), 250), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmModuleTestRunWasmModuleMemSizeGrowMemTest>(TestFactoryImpl::<RunWasmModuleTestRunWasmModuleMemSizeGrowMemTest>::new_run_wasm_module_test_run_wasm_module_mem_size_grow_mem_test())).0).release().cast())
    };
}

/// Initial memory size = 16 + memory_grow(10)
pub const TEST_BODY_EXPECTED_VALUE: i32 = 26;

impl RunWasmModuleTestRunWasmModuleMemSizeGrowMemTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_MEM_SIZE_GROW_MEM_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTestRunWasmModuleMemSizeGrowMemTestVtable {
    pub destroy: unsafe fn(*mut RunWasmModuleTestRunWasmModuleMemSizeGrowMemTest),
    pub delete: unsafe fn(*mut RunWasmModuleTestRunWasmModuleMemSizeGrowMemTest),
    pub set_up: unsafe fn(*mut RunWasmModuleTestRunWasmModuleMemSizeGrowMemTest),
    pub tear_down: unsafe fn(*mut RunWasmModuleTestRunWasmModuleMemSizeGrowMemTest),
    pub test_body: unsafe fn(*mut RunWasmModuleTestRunWasmModuleMemSizeGrowMemTest),
    pub setup: unsafe fn(*mut RunWasmModuleTestRunWasmModuleMemSizeGrowMemTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_MEM_SIZE_GROW_MEM_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmModuleTestRunWasmModuleMemSizeGrowMemTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmModuleTestRunWasmModuleMemSizeGrowMemTestVtable {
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
pub struct RunWasmModuleTestMemoryGrowZeroTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmModuleTestMemoryGrowZeroTest, base: WasmExecutionTestBase);

impl RunWasmModuleTestMemoryGrowZeroTest {
    pub unsafe fn test_body(&self) {
        {
            // Initial memory size is 16, see wasm-module-builder.cc
            let sigs = rt::room!(TestSignatures);
            rt::object!(allocator = AccountingAllocator::construct());
            rt::object!(zone = Zone::construct(allocator, c"TestBody".p()));
            let builder = zone.make_wasm_module_builder(zone);
            builder.add_memory(16);
            let f = builder.add_function(TestSignatures::i_v());
            export_as_main(f);
            let mut code: [u8; 8] = [
                EXPR_I32_CONST as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_MEMORY_GROW as u8,
                0,
            ];
            emit_code_with_end!(f, code.p().cast(), code);
            test_module(zone, builder, RUN_WASM_MODULE_TEST_MEMORY_GROW_ZERO_TEST_TEST_BODY_EXPECTED_VALUE);
        }
        cleanup(WasmExecutionTestBase::init_isolate_once());
    }
}

pub static RUN_WASM_MODULE_TEST_MEMORY_GROW_ZERO_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_module_test_memory_grow_zero_test_test_info() {
    *RUN_WASM_MODULE_TEST_MEMORY_GROW_ZERO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmModuleTest".p(), rt::zeroed!(allocator<i8>))).0), c"MemoryGrowZero".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 270)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), 270), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), 270), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmModuleTestMemoryGrowZeroTest>(TestFactoryImpl::<RunWasmModuleTestMemoryGrowZeroTest>::new_run_wasm_module_test_memory_grow_zero_test())).0).release().cast())
    };
}

/// Initial memory size is 16, see wasm-module-builder.cc
pub const RUN_WASM_MODULE_TEST_MEMORY_GROW_ZERO_TEST_TEST_BODY_EXPECTED_VALUE: i32 = 16;

impl RunWasmModuleTestMemoryGrowZeroTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_MODULE_TEST_MEMORY_GROW_ZERO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTestMemoryGrowZeroTestVtable {
    pub destroy: unsafe fn(*mut RunWasmModuleTestMemoryGrowZeroTest),
    pub delete: unsafe fn(*mut RunWasmModuleTestMemoryGrowZeroTest),
    pub set_up: unsafe fn(*mut RunWasmModuleTestMemoryGrowZeroTest),
    pub tear_down: unsafe fn(*mut RunWasmModuleTestMemoryGrowZeroTest),
    pub test_body: unsafe fn(*mut RunWasmModuleTestMemoryGrowZeroTest),
    pub setup: unsafe fn(*mut RunWasmModuleTestMemoryGrowZeroTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_MODULE_TEST_MEMORY_GROW_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmModuleTestMemoryGrowZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmModuleTestMemoryGrowZeroTestVtable {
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
pub struct InterruptThread {
    pub base: Thread,
    pub isolate: Ptr<Isolate>,
    pub memory: Ptr<atomic<i32, __atomic_base<i32>>>,
}

rt::derives!(InterruptThread, base: Thread);

impl InterruptThread {
    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, memory: Ptr<atomic<i32, __atomic_base<i32>>>) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"TestInterruptLoop".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(INTERRUPT_THREAD_VTABLE));
        self.m().isolate = isolate;
        self.m().memory = memory;
    }

    #[inline]
    pub unsafe fn on_interrupt(isolate: Ptr<v8_isolate::Isolate>, data: Ptr<rt::c_void>) {
        let m = data.cast::<i32>();
        // Set the interrupt location to 0 to break the loop in {TestInterruptLoop}.
        let ptr = m.offset(Self::INTERRUPT_LOCATION as isize).raw() as usize;
        write_little_endian_value(ptr, Self::INTERRUPT_VALUE);
    }

    pub unsafe fn on_interrupt_plain(p0: *mut v8_isolate::Isolate, p1: *mut rt::c_void) {
        Self::on_interrupt(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn run(&self) {
        // Wait for the main thread to write the signal value.
        let mut val: i32 = 0;
        loop {
            val = self.memory.add(0).load(MEMORY_ORDER_RELAXED);
            val = read_little_endian_value::<i32>(val.p().raw() as usize);
            if val == Self::SIGNAL_VALUE {
                break;
            }
        }
        self.isolate.request_interrupt(Some(Self::on_interrupt_plain), self.memory.cast());
    }

    pub const INTERRUPT_LOCATION: i32 = 10;

    pub const INTERRUPT_VALUE: i32 = 154;

    pub const SIGNAL_VALUE: i32 = 1221;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterruptThreadVtable {
    pub destroy: unsafe fn(*mut InterruptThread),
    pub delete: unsafe fn(*mut InterruptThread),
    pub run: unsafe fn(*mut InterruptThread),
    pub notify_started_and_dispatch: unsafe fn(*mut InterruptThread),
    pub dispatch: unsafe fn(*mut InterruptThread),
}

impl rt::Destroy for InterruptThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut InterruptThread) { InterruptThread::destroy(&*this) }
}

pub static INTERRUPT_THREAD_VTABLE: rt::Const<(rt::VTable<InterruptThreadVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterruptThreadVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
        notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
        dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).dispatch() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTestTestInterruptLoopTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmModuleTestTestInterruptLoopTest, base: WasmExecutionTestBase);

impl RunWasmModuleTestTestInterruptLoopTest {
    pub unsafe fn test_body(&self) {
        {
            // Do not dump the module of this test because it contains an infinite loop.
            if FlagValues::DUMP_WASM_MODULE.to_value() {
                return;
            }
            // This test tests that WebAssembly loops can be interrupted, i.e. that if
            // an
            // InterruptCallback is registered by {Isolate::request_interrupt}, then the
            // InterruptCallback is eventually called even if a loop in WebAssembly code
            // is executed.
            // Test setup:
            // The main thread executes a WebAssembly function with a loop. In the loop
            // {signal_value} is written to memory to signal a helper thread that the
            // main thread reached the loop in the WebAssembly program. When the helper
            // thread reads {signal_value} from memory, it registers the
            // InterruptCallback. Upon exeution, the InterruptCallback write into the
            // WebAssemblyMemory to end the loop in the WebAssembly program.
            let sigs = rt::room!(TestSignatures);
            let isolate = WasmExecutionTestBase::init_isolate_once();
            rt::object!(allocator = AccountingAllocator::construct());
            rt::object!(zone = Zone::construct(allocator, c"TestBody".p()));
            let builder = zone.make_wasm_module_builder(zone);
            builder.add_memory(16);
            let f = builder.add_function(TestSignatures::i_v());
            export_as_main(f);
            let mut code: [u8; 35] = [
                EXPR_LOOP as u8,
                VOID_CODE,
                EXPR_I32_CONST as u8,
                (((InterruptThread::INTERRUPT_LOCATION * 4) & ((1 << 7) - 1)) | 0x80) as u8,
                ((((InterruptThread::INTERRUPT_LOCATION * 4) >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                ((((InterruptThread::INTERRUPT_LOCATION * 4) >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                ((((InterruptThread::INTERRUPT_LOCATION * 4) >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                (((InterruptThread::INTERRUPT_LOCATION * 4) >> 28) & ((1 << 7) - 1)) as u8,
                load_store_opcode_of(MachineType::Int32(), false) as u8,
                0,
                0,
                EXPR_I32_EQZ as u8,
                EXPR_IF as u8,
                VOID_CODE,
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                ((InterruptThread::SIGNAL_VALUE & ((1 << 7) - 1)) | 0x80) as u8,
                (((InterruptThread::SIGNAL_VALUE >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((InterruptThread::SIGNAL_VALUE >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((InterruptThread::SIGNAL_VALUE >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((InterruptThread::SIGNAL_VALUE >> 28) & ((1 << 7) - 1)) as u8,
                load_store_opcode_of(MachineType::Int32(), true) as u8,
                0,
                0,
                EXPR_BR as u8,
                1,
                EXPR_END as u8,
                EXPR_END as u8,
                EXPR_I32_CONST as u8,
                (121 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((121i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((121i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((121i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((121i32 >> 28) & ((1 << 7) - 1)) as u8,
            ];
            emit_code_with_end!(f, code.p().cast(), code);
            let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE);
            builder.write_to(buffer.p());
            let _scope = rt::scoped(HandleScope::new(isolate));
            rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(isolate, c"Test".p()));
            let instance = compile_and_instantiate_for_testing(isolate, thrower.p(), vector_of(buffer.p()).to_vector())
                .to_handle_checked();
            rt::scoped!(
                CppGCManagedPtr<BackingStore>,
                backing_store =
                    instance.trusted_data(IsolateForSandbox::from_isolate(isolate)).memory_object(0).backing_store()
            );
            let memory_array = backing_store.arrow_mut().buffer_start().cast::<atomic<i32, __atomic_base<i32>>>();
            rt::object!(thread = InterruptThread::construct(isolate, memory_array));
            check!(thread.start(), c"thread.Start()");
            call_wasm_function_for_testing(isolate, instance, c"main".p(), Vector::new(), Ptr::null());
            let address = memory_array.offset(InterruptThread::INTERRUPT_LOCATION as isize).raw() as usize;
            let _cmp = InterruptThread::INTERRUPT_VALUE == read_little_endian_value::<i32>(address);
            rt::check!(_cmp, v8_fatal, c"InterruptThread::interrupt_value_ == ReadLittleEndianValue<int32_t>(address)");
        }
        cleanup(WasmExecutionTestBase::init_isolate_once());
    }
}

pub static RUN_WASM_MODULE_TEST_TEST_INTERRUPT_LOOP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_module_test_test_interrupt_loop_test_test_info() {
    *RUN_WASM_MODULE_TEST_TEST_INTERRUPT_LOOP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmModuleTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestInterruptLoop".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 320)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), 320), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), 320), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmModuleTestTestInterruptLoopTest>(TestFactoryImpl::<RunWasmModuleTestTestInterruptLoopTest>::new_run_wasm_module_test_test_interrupt_loop_test())).0).release().cast())
    };
}

impl RunWasmModuleTestTestInterruptLoopTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_MODULE_TEST_TEST_INTERRUPT_LOOP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTestTestInterruptLoopTestVtable {
    pub destroy: unsafe fn(*mut RunWasmModuleTestTestInterruptLoopTest),
    pub delete: unsafe fn(*mut RunWasmModuleTestTestInterruptLoopTest),
    pub set_up: unsafe fn(*mut RunWasmModuleTestTestInterruptLoopTest),
    pub tear_down: unsafe fn(*mut RunWasmModuleTestTestInterruptLoopTest),
    pub test_body: unsafe fn(*mut RunWasmModuleTestTestInterruptLoopTest),
    pub setup: unsafe fn(*mut RunWasmModuleTestTestInterruptLoopTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_MODULE_TEST_TEST_INTERRUPT_LOOP_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmModuleTestTestInterruptLoopTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmModuleTestTestInterruptLoopTestVtable {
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
pub struct Regress577353387OneByteResource {
    pub base: ExternalOneByteStringResource,
    pub data: string,
    pub disposed: shared_ptr<bool>,
}

rt::derives!(Regress577353387OneByteResource, base: ExternalOneByteStringResource);

impl Regress577353387OneByteResource {
    #[inline]
    pub unsafe fn new(length: usize, ch: i8, mut disposed: shared_ptr<bool>) -> Self {
        let _disposed = rt::guard(disposed.p());
        let mut this = Self {
            base: ExternalOneByteStringResource::new(),
            data: string::with_n(length, ch, rt::zeroed!(allocator<i8>)),
            disposed: shared_ptr::new_move(disposed.p()),
        };
        this.vptr = Ptr::new(rt::table!(REGRESS577353387_ONE_BYTE_RESOURCE_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<Regress577353387OneByteResourceVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(REGRESS577353387_ONE_BYTE_RESOURCE_VTABLE));
        fill(self.data.begin_mut(), self.data.end_mut(), Ptr::to(&mut (b'X' as i8)));
        if self.disposed.to_bool() {
            *self.disposed.deref().m() = true;
        }
        self.disposed.destroy();
        self.data.destroy();
        ExternalOneByteStringResource::destroy(self);
    }

    #[inline]
    pub unsafe fn data(&self) -> Ptr<i8> { self.data.data() }

    #[inline]
    pub unsafe fn length(&self) -> usize { self.data.size() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Regress577353387OneByteResourceVtable {
    pub destroy: unsafe fn(*mut Regress577353387OneByteResource),
    pub delete: unsafe fn(*mut Regress577353387OneByteResource),
    pub is_cacheable: unsafe fn(*const Regress577353387OneByteResource) -> bool,
    pub unaccount: unsafe fn(*mut Regress577353387OneByteResource, *mut v8_isolate::Isolate),
    pub estimate_memory_usage: unsafe fn(*const Regress577353387OneByteResource) -> usize,
    pub estimate_shared_memory_usage: unsafe fn(*const Regress577353387OneByteResource, *mut SharedMemoryUsageRecorder),
    pub dispose: unsafe fn(*mut Regress577353387OneByteResource),
    pub lock: unsafe fn(*const Regress577353387OneByteResource),
    pub unlock: unsafe fn(*const Regress577353387OneByteResource),
    pub data: unsafe fn(*const Regress577353387OneByteResource) -> *const i8,
    pub length: unsafe fn(*const Regress577353387OneByteResource) -> usize,
}

pub static REGRESS577353387_ONE_BYTE_RESOURCE_VTABLE: rt::Const<(rt::VTable<Regress577353387OneByteResourceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Regress577353387OneByteResourceVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            is_cacheable: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).is_cacheable() },
            unaccount: |p0, p1| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unaccount(Ptr::new(p1)) },
            estimate_memory_usage: |p0| unsafe {
                Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_memory_usage()
            },
            estimate_shared_memory_usage: |p0, p1| unsafe {
                Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_shared_memory_usage(Ptr::new(p1))
            },
            dispose: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).dispose() },
            lock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).lock() },
            unlock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unlock() },
            data: |p0| unsafe { (*p0).data().raw() as *const i8 },
            length: |p0| unsafe { (*p0).length() },
        },
    },));

rt::forward!(Regress577353387OneByteResource as NewWithLength<i8>: new(length: usize, ch: i8, disposed: shared_ptr<bool>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Regress577353387TwoByteResource {
    pub base: ExternalStringResource,
    pub data: vector<u16, allocator<u16>>,
    pub disposed: shared_ptr<bool>,
}

rt::derives!(Regress577353387TwoByteResource, base: ExternalStringResource);

impl Regress577353387TwoByteResource {
    #[inline]
    pub unsafe fn new(length: usize, ch: u16, mut disposed: shared_ptr<bool>) -> Self {
        let _disposed = rt::guard(disposed.p());
        let mut this = Self {
            base: ExternalStringResource::new(),
            data: vector::with_n_and_value_2(length, ch.p()),
            disposed: shared_ptr::new_move(disposed.p()),
        };
        this.vptr = Ptr::new(rt::table!(REGRESS577353387_TWO_BYTE_RESOURCE_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<Regress577353387TwoByteResourceVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(REGRESS577353387_TWO_BYTE_RESOURCE_VTABLE));
        fill(self.data.begin_mut(), self.data.end_mut(), Ptr::to(&mut (b'X' as u16)));
        if self.disposed.to_bool() {
            *self.disposed.deref().m() = true;
        }
        self.disposed.destroy();
        self.data.destroy();
        ExternalStringResource::destroy(self);
    }

    #[inline]
    pub unsafe fn data(&self) -> Ptr<u16> { self.data.data() }

    #[inline]
    pub unsafe fn length(&self) -> usize { self.data.size() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Regress577353387TwoByteResourceVtable {
    pub destroy: unsafe fn(*mut Regress577353387TwoByteResource),
    pub delete: unsafe fn(*mut Regress577353387TwoByteResource),
    pub is_cacheable: unsafe fn(*const Regress577353387TwoByteResource) -> bool,
    pub unaccount: unsafe fn(*mut Regress577353387TwoByteResource, *mut v8_isolate::Isolate),
    pub estimate_memory_usage: unsafe fn(*const Regress577353387TwoByteResource) -> usize,
    pub estimate_shared_memory_usage: unsafe fn(*const Regress577353387TwoByteResource, *mut SharedMemoryUsageRecorder),
    pub dispose: unsafe fn(*mut Regress577353387TwoByteResource),
    pub lock: unsafe fn(*const Regress577353387TwoByteResource),
    pub unlock: unsafe fn(*const Regress577353387TwoByteResource),
    pub data: unsafe fn(*const Regress577353387TwoByteResource) -> *const u16,
    pub length: unsafe fn(*const Regress577353387TwoByteResource) -> usize,
}

pub static REGRESS577353387_TWO_BYTE_RESOURCE_VTABLE: rt::Const<(rt::VTable<Regress577353387TwoByteResourceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Regress577353387TwoByteResourceVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            is_cacheable: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).is_cacheable() },
            unaccount: |p0, p1| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unaccount(Ptr::new(p1)) },
            estimate_memory_usage: |p0| unsafe {
                Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_memory_usage()
            },
            estimate_shared_memory_usage: |p0, p1| unsafe {
                Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_shared_memory_usage(Ptr::new(p1))
            },
            dispose: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).dispose() },
            lock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).lock() },
            unlock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unlock() },
            data: |p0| unsafe { (*p0).data().raw() as *const u16 },
            length: |p0| unsafe { (*p0).length() },
        },
    },));

rt::forward!(Regress577353387TwoByteResource as NewWithLength<u16>: new(length: usize, ch: u16, disposed: shared_ptr<bool>) -> Self = Self::new);

pub unsafe fn make_old_one_byte_string(isolate: Ptr<Isolate>, length: i32, ch: u8) -> DirectHandle<SeqOneByteString> {
    let str_ = <DirectHandle<SeqOneByteString>>::from_handle(
        isolate
            .factory()
            .new_raw_one_byte_string(length as u32, AllocationType::Old, AllocationHint::new())
            .to_handle_checked(),
    );
    let no_gc = DisallowGarbageCollection::new();
    fill_n(str_.get_chars(no_gc), length, ch.p());
    str_
}

pub unsafe fn make_old_two_byte_string(isolate: Ptr<Isolate>, length: i32, ch: u16) -> DirectHandle<SeqTwoByteString> {
    let str_ = <DirectHandle<SeqTwoByteString>>::from_handle(
        isolate
            .factory()
            .new_raw_two_byte_string(length as u32, AllocationType::Old, AllocationHint::new())
            .to_handle_checked(),
    );
    let no_gc = DisallowGarbageCollection::new();
    fill_n(str_.get_chars(no_gc), length, ch.p());
    str_
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Regress577353387State {
    pub str_one_byte: Global<String>,
    pub str_two_byte: Global<String>,
    pub str_thin: Global<String>,
    pub str_seq_to_thin: Global<String>,
    pub str_ext_to_thin: Global<String>,
    pub str_ext_miss: Global<String>,
    pub res_one_byte: unique_ptr<Regress577353387OneByteResource, default_delete<Regress577353387OneByteResource>>,
    pub res_two_byte: unique_ptr<Regress577353387TwoByteResource, default_delete<Regress577353387TwoByteResource>>,
    pub res_thin: unique_ptr<Regress577353387OneByteResource, default_delete<Regress577353387OneByteResource>>,
    pub ext_hit_disposed: shared_ptr<bool>,
    pub ext_miss_disposed: shared_ptr<bool>,
    pub interrupt_count: i32,
}

impl Regress577353387State {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            str_one_byte: Global::new(),
            str_two_byte: Global::new(),
            str_thin: Global::new(),
            str_seq_to_thin: Global::new(),
            str_ext_to_thin: Global::new(),
            str_ext_miss: Global::new(),
            res_one_byte: unique_ptr::new(),
            res_two_byte: unique_ptr::new(),
            res_thin: unique_ptr::new(),
            ext_hit_disposed: shared_ptr::new(),
            ext_miss_disposed: shared_ptr::new(),
            interrupt_count: 0,
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.ext_miss_disposed.destroy();
        self.ext_hit_disposed.destroy();
        self.res_thin.destroy::<(), (), (), ()>();
        self.res_two_byte.destroy::<(), (), (), ()>();
        self.res_one_byte.destroy::<(), (), (), ()>();
        self.str_ext_miss.destroy();
        self.str_ext_to_thin.destroy();
        self.str_seq_to_thin.destroy();
        self.str_thin.destroy();
        self.str_two_byte.destroy();
        self.str_one_byte.destroy();
    }

    pub const STRING_LEN: i32 = 64;

    #[inline]
    pub unsafe fn setup_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
        check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
        let state = info.data_v2().as_external().value(EXTERNAL_POINTER_TYPE_TAG_DEFAULT).cast::<Self>();
        info.get_isolate().request_interrupt(Some(Self::on_interrupt_plain), state.cast());
    }

    pub unsafe fn setup_callback_plain(p0: *const FunctionCallbackInfo<Value>) { Self::setup_callback(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn on_interrupt(v8_isolate: Ptr<v8_isolate::Isolate>, data: Ptr<rt::c_void>) {
        let state = data.cast::<Self>();
        let isolate = v8_isolate.cast::<Isolate>();
        check!(isolate.is_executing_api_interrupt(), c"isolate->is_executing_api_interrupt()");
        let _scope = rt::scoped(v8_local_handle::HandleScope::new(v8_isolate));
        state.m().interrupt_count = state.interrupt_count.wrapping_add(1);
        let s_one_byte = state.str_one_byte.get(v8_isolate);
        let s_two_byte = state.str_two_byte.get(v8_isolate);
        let s_thin = state.str_thin.get(v8_isolate);
        let s_seq_to_thin = state.str_seq_to_thin.get(v8_isolate);
        let s_ext_to_thin = state.str_ext_to_thin.get(v8_isolate);
        let s_ext_miss = state.str_ext_miss.get(v8_isolate);
        check!(
            is_thin_string_heap_object(Utils::open_direct_handle_string(s_thin.deref()).deref().base),
            c"IsThinString(*v8::Utils::OpenDirectHandle(*s_thin))"
        );
        // 1. In-place externalization must be disallowed during API interrupts.
        check!(
            !s_one_byte.can_make_external(StringEncoding::ONE_BYTE_ENCODING),
            c"!s_one_byte->CanMakeExternal(v8::String::Encoding::ONE_BYTE_ENCODING)"
        );
        check!(
            !s_one_byte
                .make_external_isolate_external_one_byte_string_resource(v8_isolate, state.res_one_byte.get().cast()),
            c"!s_one_byte->MakeExternal(v8_isolate, state->res_one_byte.get())"
        );
        check!(
            !s_two_byte.can_make_external(StringEncoding::TWO_BYTE_ENCODING),
            c"!s_two_byte->CanMakeExternal(v8::String::Encoding::TWO_BYTE_ENCODING)"
        );
        check!(
            !s_two_byte.make_external_isolate(v8_isolate, state.res_two_byte.get().cast()),
            c"!s_two_byte->MakeExternal(v8_isolate, state->res_two_byte.get())"
        );
        check!(
            !s_thin.can_make_external(StringEncoding::ONE_BYTE_ENCODING),
            c"!s_thin->CanMakeExternal(v8::String::Encoding::ONE_BYTE_ENCODING)"
        );
        check!(
            !s_thin.make_external_isolate_external_one_byte_string_resource(v8_isolate, state.res_thin.get().cast()),
            c"!s_thin->MakeExternal(v8_isolate, state->res_thin.get())"
        );
        // 2. Internalizing strings (on both StringTable hits and kCopy misses) must
        // skip make_thin during API interrupts.
        let int_seq = s_seq_to_thin.internalize_string(v8_isolate);
        let int_ext_hit = s_ext_to_thin.internalize_string(v8_isolate);
        let int_ext_miss = s_ext_miss.internalize_string(v8_isolate);
        check!(
            is_internalized_string_heap_object(Utils::open_direct_handle_string(int_seq.deref()).deref().base),
            c"IsInternalizedString(*v8::Utils::OpenDirectHandle(*int_seq))"
        );
        check!(
            is_internalized_string_heap_object(Utils::open_direct_handle_string(int_ext_hit.deref()).deref().base),
            c"IsInternalizedString(*v8::Utils::OpenDirectHandle(*int_ext_hit))"
        );
        check!(
            is_internalized_string_heap_object(Utils::open_direct_handle_string(int_ext_miss.deref()).deref().base),
            c"IsInternalizedString(*v8::Utils::OpenDirectHandle(*int_ext_miss))"
        );
        check!(
            !is_thin_string_heap_object(Utils::open_direct_handle_string(s_seq_to_thin.deref()).deref().base),
            c"!IsThinString(*v8::Utils::OpenDirectHandle(*s_seq_to_thin))"
        );
        check!(
            !is_thin_string_heap_object(Utils::open_direct_handle_string(s_ext_to_thin.deref()).deref().base),
            c"!IsThinString(*v8::Utils::OpenDirectHandle(*s_ext_to_thin))"
        );
        check!(
            !is_thin_string_heap_object(Utils::open_direct_handle_string(s_ext_miss.deref()).deref().base),
            c"!IsThinString(*v8::Utils::OpenDirectHandle(*s_ext_miss))"
        );
        check!(!*state.ext_hit_disposed.deref(), c"!*state->ext_hit_disposed");
        check!(!*state.ext_miss_disposed.deref(), c"!*state->ext_miss_disposed");
        rt::local!(buf, [u16; Self::STRING_LEN as usize]);
        int_ext_miss.write(v8_isolate, 0, Self::STRING_LEN as u32, buf.cast(), WriteFlags::NONE as i32);
        let _cmp = cmp_eq_impl_i8(b'F' as i8, buf[4]);
        rt::check!(_cmp, v8_fatal, c"'F' == buf[4]");
        invoke_memory_reducing_major_gcs(isolate);
        isolate
            .heap_mut()
            .ensure_sweeping_completed(SweepingForcedFinalizationMode::UnifiedHeap, CompleteSweepingReason::Testing);
        check!(!*state.ext_hit_disposed.deref(), c"!*state->ext_hit_disposed");
        check!(!*state.ext_miss_disposed.deref(), c"!*state->ext_miss_disposed");
    }

    pub unsafe fn on_interrupt_plain(p0: *mut v8_isolate::Isolate, p1: *mut rt::c_void) {
        Self::on_interrupt(Ptr::new(p0), Ptr::new(p1))
    }
}

impl rt::Destroy for Regress577353387State {
    #[inline(always)]
    unsafe fn destroy(this: *mut Regress577353387State) { Regress577353387State::destroy(&*this) }
}

/// Regression test for https://crbug.com/577353387: API interrupts firing at a
/// Wasm loop stack check must not externalize strings in place or transition
/// strings to ThinStrings while hoisted string_prepare_for_get_code_unit pointers
/// remain live across loop back edges.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTestRegress577353387Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmModuleTestRegress577353387Test, base: WasmExecutionTestBase);

impl RunWasmModuleTestRegress577353387Test {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.jitless.to_value() {
            return;
        }
        rt::object!(no_liftoff = FlagScope::<bool>::construct(V8_FLAGS.p().liftoff.p(), false));
        rt::object!(no_liftoff_only = FlagScope::<bool>::construct(V8_FLAGS.p().liftoff_only.p(), false));
        rt::object!(no_wasm_deopt = FlagScope::<bool>::construct(V8_FLAGS.p().wasm_deopt.p(), false));
        {
            let isolate = WasmExecutionTestBase::init_isolate_once();
            let v8_isolate = isolate.cast::<v8_isolate::Isolate>();
            let _scope = rt::scoped(HandleScope::new(isolate));
            let context = v8_isolate.get_current_context();
            rt::object!(allocator = AccountingAllocator::construct());
            rt::object!(zone = Zone::construct(allocator, c"TestBody".p()));
            let sigs = rt::room!(TestSignatures);
            let builder = zone.make_wasm_module_builder(zone);
            let setup_idx = builder.add_import_function_sig(
                string_view::of(c"setup"),
                TestSignatures::v_v(),
                string_view::of(c"env"),
                false,
                ImportEncoding::Regular,
            );
            let mut char_code_at_types: [ValueType; 3] =
                [WASM_I32.to_value_type(), WASM_EXTERN_REF.to_value_type(), WASM_I32.to_value_type()];
            let mut char_code_at_sig = FunctionSig::new(1, 2, char_code_at_types.p().cast());
            let char_code_at_idx = builder.add_import_function_sig(
                string_view::of(c"charCodeAt"),
                char_code_at_sig.p(),
                string_view::of(c"wasm:js-string"),
                false,
                ImportEncoding::Regular,
            );
            let mut probe_types: [ValueType; 7] = [
                WASM_I32.to_value_type(),
                WASM_EXTERN_REF.to_value_type(),
                WASM_EXTERN_REF.to_value_type(),
                WASM_EXTERN_REF.to_value_type(),
                WASM_EXTERN_REF.to_value_type(),
                WASM_EXTERN_REF.to_value_type(),
                WASM_EXTERN_REF.to_value_type(),
            ];
            let mut probe_sig = FunctionSig::new(1, 6, probe_types.p().cast());
            let probe = builder.add_function(probe_sig.p());
            builder.add_export(string_view::of(c"probe"), probe);
            let loop_i = probe.add_local(WASM_I32.to_value_type()) as u16;
            let sum = probe.add_local(WASM_I32.to_value_type()) as u16;
            // 1. Schedule an API interrupt via `setup()`.
            // 2. Hoist `StringPrepareForGetCodeUnit` for all 6 strings before the loop.
            // 3. Loop 3 times: the loop stack check fires `OnInterrupt` while cached
            //    `string_prepare_for_get_code_unit` pointers remain live, then reads
            //    character offset 4 bytes into the payload (index 4 for one-byte, index
            //    2 for two-byte) of each string.
            let mut code: [u8; 110] = [
                EXPR_CALL_FUNCTION as u8,
                setup_idx as u8,
                EXPR_LOCAL_GET as u8,
                0,
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_CALL_FUNCTION as u8,
                char_code_at_idx as u8,
                EXPR_LOCAL_GET as u8,
                1,
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_CALL_FUNCTION as u8,
                char_code_at_idx as u8,
                EXPR_LOCAL_GET as u8,
                2,
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_CALL_FUNCTION as u8,
                char_code_at_idx as u8,
                EXPR_LOCAL_GET as u8,
                3,
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_CALL_FUNCTION as u8,
                char_code_at_idx as u8,
                EXPR_LOCAL_GET as u8,
                4,
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_CALL_FUNCTION as u8,
                char_code_at_idx as u8,
                EXPR_LOCAL_GET as u8,
                5,
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_CALL_FUNCTION as u8,
                char_code_at_idx as u8,
                EXPR_I32_ADD as u8,
                EXPR_I32_ADD as u8,
                EXPR_I32_ADD as u8,
                EXPR_I32_ADD as u8,
                EXPR_I32_ADD as u8,
                EXPR_LOCAL_SET as u8,
                sum as u8,
                EXPR_LOOP as u8,
                VOID_CODE,
                EXPR_LOCAL_GET as u8,
                sum as u8,
                EXPR_LOCAL_GET as u8,
                0,
                EXPR_I32_CONST as u8,
                4 & (1u8 << 7).wrapping_sub(1),
                EXPR_CALL_FUNCTION as u8,
                char_code_at_idx as u8,
                EXPR_LOCAL_GET as u8,
                1,
                EXPR_I32_CONST as u8,
                2 & (1u8 << 7).wrapping_sub(1),
                EXPR_CALL_FUNCTION as u8,
                char_code_at_idx as u8,
                EXPR_LOCAL_GET as u8,
                2,
                EXPR_I32_CONST as u8,
                4 & (1u8 << 7).wrapping_sub(1),
                EXPR_CALL_FUNCTION as u8,
                char_code_at_idx as u8,
                EXPR_LOCAL_GET as u8,
                3,
                EXPR_I32_CONST as u8,
                4 & (1u8 << 7).wrapping_sub(1),
                EXPR_CALL_FUNCTION as u8,
                char_code_at_idx as u8,
                EXPR_LOCAL_GET as u8,
                4,
                EXPR_I32_CONST as u8,
                4 & (1u8 << 7).wrapping_sub(1),
                EXPR_CALL_FUNCTION as u8,
                char_code_at_idx as u8,
                EXPR_LOCAL_GET as u8,
                5,
                EXPR_I32_CONST as u8,
                4 & (1u8 << 7).wrapping_sub(1),
                EXPR_CALL_FUNCTION as u8,
                char_code_at_idx as u8,
                EXPR_I32_ADD as u8,
                EXPR_I32_ADD as u8,
                EXPR_I32_ADD as u8,
                EXPR_I32_ADD as u8,
                EXPR_I32_ADD as u8,
                EXPR_I32_ADD as u8,
                EXPR_LOCAL_SET as u8,
                sum as u8,
                EXPR_LOCAL_GET as u8,
                loop_i as u8,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_ADD as u8,
                EXPR_LOCAL_SET as u8,
                loop_i as u8,
                EXPR_LOCAL_GET as u8,
                loop_i as u8,
                EXPR_I32_CONST as u8,
                3 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_LT_S as u8,
                EXPR_BR_IF as u8,
                0,
                EXPR_END as u8,
                EXPR_LOCAL_GET as u8,
                sum as u8,
            ];
            emit_code_with_end!(probe, code.p().cast(), code);
            let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE);
            builder.write_to(buffer.p());
            rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(isolate, c"Regress577353387".p()));
            rt::scoped!(CompileTimeImports, compile_imports = CompileTimeImports::new());
            compile_imports.add(CompileTimeImport::JsString);
            let module_object: DirectHandle<WasmModuleObject> = {
                rt::temp!(t, CompileTimeImports);
                rt::temp!(t_3, UniqueArray<u8>);
                rt::temp!(t_2, UniqueArray<u8>);
                get_wasm_engine()
                    .sync_compile(
                        isolate,
                        WasmEnabledFeatures::from_isolate(isolate),
                        {
                            t.p().construct_move(compile_imports.p());
                            t.live()
                        },
                        thrower.p(),
                        {
                            unique_copy_of::<_, _, Vector<u8>>(t_3.p(), vector_of(buffer.p()));
                            t_2.p().construct_2(t_3.live());
                            t_2.live()
                        },
                        string_view::new(),
                        MaybeDirectHandle::new(),
                    )
                    .to_handle_checked()
            };
            check!(!thrower.error(), c"!thrower.error()");
            rt::scoped!(Regress577353387State, state = Regress577353387State::new());
            let setup_fn = Ptr::to(
                &mut FunctionTemplate::make(
                    v8_isolate,
                    Some(Regress577353387State::setup_callback_plain),
                    Local::from_local_external(External::make(
                        v8_isolate,
                        state.p().cast(),
                        EXTERNAL_POINTER_TYPE_TAG_DEFAULT,
                    )),
                    Local::new(),
                    0,
                    ConstructorBehavior::Allow,
                    SideEffectType::HasSideEffect,
                    Ptr::null(),
                    0,
                    0,
                    0,
                )
                .get_function(context),
            )
            .to_local_checked();
            let ffi = <DirectHandle<JSObject>>::from_handle(isolate.factory().new_js_object(
                DirectHandle::from_handle(isolate.object_function()),
                AllocationType::Young,
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            ));
            let env = <DirectHandle<JSObject>>::from_handle(isolate.factory().new_js_object(
                DirectHandle::from_handle(isolate.object_function()),
                AllocationType::Young,
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            ));
            JSObject::add_property(
                isolate,
                env,
                DirectHandle::from_handle_string(isolate.factory().internalize_utf8_string(string_view::of(c"setup"))),
                DirectHandle::from_direct_handle_js_receiver(Utils::open_direct_handle_function(setup_fn.deref())),
                NONE,
            );
            JSObject::add_property(
                isolate,
                ffi,
                DirectHandle::from_handle_string(isolate.factory().internalize_utf8_string(string_view::of(c"env"))),
                DirectHandle::from_direct_handle_js_object(env),
                NONE,
            );
            let instance = get_wasm_engine()
                .sync_instantiate(
                    isolate,
                    thrower.p(),
                    module_object,
                    MaybeDirectHandle::from_direct_handle_js_object(ffi),
                    MaybeDirectHandle::new(),
                )
                .to_handle_checked();
            check!(!thrower.error(), c"!thrower.error()");
            let len = Regress577353387State::STRING_LEN;
            let two_byte_char: u16 = 0x0142;
            // Pre-internalize targets for ThinString setup and StringTable hits.
            let thin_target = isolate
                .factory()
                .internalize_string_direct_handle_seq_one_byte_string(make_old_one_byte_string(isolate, len, b'C'));
            check!(is_seq_one_byte_string_heap_object(thin_target.deref().base), c"IsSeqOneByteString(*thin_target)");
            isolate
                .factory()
                .internalize_string_direct_handle_seq_one_byte_string(make_old_one_byte_string(isolate, len, b'D'));
            isolate
                .factory()
                .internalize_string_direct_handle_seq_one_byte_string(make_old_one_byte_string(isolate, len, b'E'));
            let str_one_byte =
                <DirectHandle<crate::src::objects::string::String>>::from_direct_handle_seq_one_byte_string(
                    make_old_one_byte_string(isolate, len, b'A'),
                );
            let str_two_byte =
                <DirectHandle<crate::src::objects::string::String>>::from_direct_handle_seq_two_byte_string(
                    make_old_two_byte_string(isolate, len, two_byte_char),
                );
            let str_thin = <DirectHandle<crate::src::objects::string::String>>::from_direct_handle_seq_one_byte_string(
                make_old_one_byte_string(isolate, len, b'C'),
            );
            isolate.factory().internalize_string_direct_handle_string(str_thin);
            check!(is_thin_string_heap_object(str_thin.deref().base), c"IsThinString(*str_thin)");
            let str_seq_to_thin =
                <DirectHandle<crate::src::objects::string::String>>::from_direct_handle_seq_one_byte_string(
                    make_old_one_byte_string(isolate, len, b'D'),
                );
            state.ext_hit_disposed.assign_move(Ptr::to(&mut rt::scoped(make_shared_with_arg::<bool, _, _>(false)).0));
            rt::scoped!(unique_ptr<Regress577353387OneByteResource, default_delete<Regress577353387OneByteResource>>, res_ext_hit = make_unique_with_args_regress577353387_one_byte_resource(len, b'E' as i8, state.ext_hit_disposed));
            let v8_str_ext_to_thin =
                Ptr::to(&mut String::new_external_one_byte(v8_isolate, res_ext_hit.get().cast())).to_local_checked();
            res_ext_hit.release();
            state.ext_miss_disposed.assign_move(Ptr::to(&mut rt::scoped(make_shared_with_arg::<bool, _, _>(false)).0));
            // Use a two-byte external string with one-byte content ('F') not yet in
            // the StringTable so lookup_string takes the kCopy +
            // set_internalized_reference path on a table miss rather than internalizing
            // the external map in place.
            rt::scoped!(unique_ptr<Regress577353387TwoByteResource, default_delete<Regress577353387TwoByteResource>>, res_ext_miss = make_unique_with_args_regress577353387_two_byte_resource(len, b'F' as i8, state.ext_miss_disposed));
            let v8_str_ext_miss =
                Ptr::to(&mut String::new_external_two_byte(v8_isolate, res_ext_miss.get().cast())).to_local_checked();
            res_ext_miss.release();
            state.res_one_byte.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(make_unique_with_args_i32::<Regress577353387OneByteResource, _>(len, b'A' as i8)).0,
            ));
            state.res_two_byte.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(make_unique_with_args_i32::<Regress577353387TwoByteResource, _>(len, two_byte_char)).0,
            ));
            state.res_thin.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(make_unique_with_args_i32::<Regress577353387OneByteResource, _>(len, b'C' as i8)).0,
            ));
            let v8_str_one_byte = Utils::to_local_string(str_one_byte);
            let v8_str_two_byte = Utils::to_local_string(str_two_byte);
            let v8_str_thin = Utils::to_local_string(str_thin);
            let v8_str_seq_to_thin = Utils::to_local_string(str_seq_to_thin);
            check!(
                v8_str_one_byte.can_make_external(StringEncoding::ONE_BYTE_ENCODING),
                c"v8_str_one_byte->CanMakeExternal( v8::String::Encoding::ONE_BYTE_ENCODING)"
            );
            check!(
                v8_str_two_byte.can_make_external(StringEncoding::TWO_BYTE_ENCODING),
                c"v8_str_two_byte->CanMakeExternal( v8::String::Encoding::TWO_BYTE_ENCODING)"
            );
            check!(
                v8_str_thin.can_make_external(StringEncoding::ONE_BYTE_ENCODING),
                c"v8_str_thin->CanMakeExternal(v8::String::Encoding::ONE_BYTE_ENCODING)"
            );
            state.str_one_byte.reset_with_isolate(v8_isolate, v8_str_one_byte.p());
            state.str_two_byte.reset_with_isolate(v8_isolate, v8_str_two_byte.p());
            state.str_thin.reset_with_isolate(v8_isolate, v8_str_thin.p());
            state.str_seq_to_thin.reset_with_isolate(v8_isolate, v8_str_seq_to_thin.p());
            state.str_ext_to_thin.reset_with_isolate(v8_isolate, v8_str_ext_to_thin.p());
            state.str_ext_miss.reset_with_isolate(v8_isolate, v8_str_ext_miss.p());
            let mut args: [DirectHandle<Object, Handle<Object>>; 6] = [
                DirectHandle::<Object, Handle<Object>>::from_direct_handle(str_one_byte),
                DirectHandle::<Object, Handle<Object>>::from_direct_handle(str_two_byte),
                DirectHandle::<Object, Handle<Object>>::from_direct_handle(str_thin),
                DirectHandle::<Object, Handle<Object>>::from_direct_handle(str_seq_to_thin),
                DirectHandle::<Object, Handle<Object>>::from_direct_handle(Utils::open_direct_handle_string(
                    v8_str_ext_to_thin.deref(),
                )),
                DirectHandle::<Object, Handle<Object>>::from_direct_handle(Utils::open_direct_handle_string(
                    v8_str_ext_miss.deref(),
                )),
            ];
            let result = call_wasm_function_for_testing(
                isolate,
                instance,
                c"probe".p(),
                vector_of_2(args.p()).to_vector(),
                Ptr::null(),
            );
            check_eq!(1, state.interrupt_count, c"1 == state.interrupt_count");
            check_eq!(
                4 * (b'A' as i32 + 0x0142 + b'C' as i32 + b'D' as i32 + b'E' as i32 + b'F' as i32),
                result,
                c"4 * kExpectedIterSum == result"
            );
            check!(!isolate.is_executing_api_interrupt(), c"!isolate->is_executing_api_interrupt()");
            // Once `probe` has returned, both externalization and make_thin succeed.
            check!(
                v8_str_one_byte.can_make_external(StringEncoding::ONE_BYTE_ENCODING),
                c"v8_str_one_byte->CanMakeExternal( v8::String::Encoding::ONE_BYTE_ENCODING)"
            );
            check!(
                v8_str_one_byte.make_external_isolate_external_one_byte_string_resource(
                    v8_isolate,
                    state.res_one_byte.get().cast()
                ),
                c"v8_str_one_byte->MakeExternal(v8_isolate, state.res_one_byte.get())"
            );
            state.res_one_byte.release();
            check!(
                v8_str_two_byte.can_make_external(StringEncoding::TWO_BYTE_ENCODING),
                c"v8_str_two_byte->CanMakeExternal( v8::String::Encoding::TWO_BYTE_ENCODING)"
            );
            check!(
                v8_str_two_byte.make_external_isolate(v8_isolate, state.res_two_byte.get().cast()),
                c"v8_str_two_byte->MakeExternal(v8_isolate, state.res_two_byte.get())"
            );
            state.res_two_byte.release();
            check!(
                v8_str_thin.can_make_external(StringEncoding::ONE_BYTE_ENCODING),
                c"v8_str_thin->CanMakeExternal(v8::String::Encoding::ONE_BYTE_ENCODING)"
            );
            check!(
                v8_str_thin
                    .make_external_isolate_external_one_byte_string_resource(v8_isolate, state.res_thin.get().cast()),
                c"v8_str_thin->MakeExternal(v8_isolate, state.res_thin.get())"
            );
            state.res_thin.release();
            v8_str_seq_to_thin.internalize_string(v8_isolate);
            v8_str_ext_to_thin.internalize_string(v8_isolate);
            v8_str_ext_miss.internalize_string(v8_isolate);
            check!(is_thin_string_heap_object(str_seq_to_thin.deref().base), c"IsThinString(*str_seq_to_thin)");
            check!(
                is_thin_string_heap_object(Utils::open_direct_handle_string(v8_str_ext_to_thin.deref()).deref().base),
                c"IsThinString(*v8::Utils::OpenDirectHandle(*v8_str_ext_to_thin))"
            );
            check!(
                is_thin_string_heap_object(Utils::open_direct_handle_string(v8_str_ext_miss.deref()).deref().base),
                c"IsThinString(*v8::Utils::OpenDirectHandle(*v8_str_ext_miss))"
            );
            {
                rt::object!(
                    no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(isolate.heap_mut())
                );
                invoke_memory_reducing_major_gcs(isolate);
                isolate.heap_mut().ensure_sweeping_completed(
                    SweepingForcedFinalizationMode::UnifiedHeap,
                    CompleteSweepingReason::Testing,
                );
            }
            check!(*state.ext_hit_disposed.deref(), c"*state.ext_hit_disposed");
            check!(*state.ext_miss_disposed.deref(), c"*state.ext_miss_disposed");
        }
        cleanup(WasmExecutionTestBase::init_isolate_once());
    }
}

pub static RUN_WASM_MODULE_TEST_REGRESS577353387_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_module_test_regress577353387_test_test_info() {
    *RUN_WASM_MODULE_TEST_REGRESS577353387_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmModuleTest".p(), rt::zeroed!(allocator<i8>))).0), c"Regress577353387".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 535)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), 535), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), 535), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmModuleTestRegress577353387Test>(TestFactoryImpl::<RunWasmModuleTestRegress577353387Test>::new_run_wasm_module_test_regress577353387_test())).0).release().cast())
    };
}

impl RunWasmModuleTestRegress577353387Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_MODULE_TEST_REGRESS577353387_TEST_VTABLE));
        // Regression test for https://crbug.com/577353387: API interrupts firing at a
        // Wasm loop stack check must not externalize strings in place or transition
        // strings to ThinStrings while hoisted string_prepare_for_get_code_unit pointers
        // remain live across loop back edges.
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTestRegress577353387TestVtable {
    pub destroy: unsafe fn(*mut RunWasmModuleTestRegress577353387Test),
    pub delete: unsafe fn(*mut RunWasmModuleTestRegress577353387Test),
    pub set_up: unsafe fn(*mut RunWasmModuleTestRegress577353387Test),
    pub tear_down: unsafe fn(*mut RunWasmModuleTestRegress577353387Test),
    pub test_body: unsafe fn(*mut RunWasmModuleTestRegress577353387Test),
    pub setup: unsafe fn(*mut RunWasmModuleTestRegress577353387Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_MODULE_TEST_REGRESS577353387_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmModuleTestRegress577353387TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmModuleTestRegress577353387TestVtable {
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
pub struct RunWasmModuleTestRunWasmModuleMemoryGrowInIfTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmModuleTestRunWasmModuleMemoryGrowInIfTest, base: WasmExecutionTestBase);

impl RunWasmModuleTestRunWasmModuleMemoryGrowInIfTest {
    pub unsafe fn test_body(&self) {
        {
            let sigs = rt::room!(TestSignatures);
            rt::object!(allocator = AccountingAllocator::construct());
            rt::object!(zone = Zone::construct(allocator, c"TestBody".p()));
            let builder = zone.make_wasm_module_builder(zone);
            builder.add_memory(16);
            let f = builder.add_function(TestSignatures::i_v());
            export_as_main(f);
            let mut code: [u8; 24] = [
                EXPR_I32_CONST as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_IF as u8,
                I32_CODE,
                EXPR_I32_CONST as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_MEMORY_GROW as u8,
                0,
                EXPR_ELSE as u8,
                EXPR_I32_CONST as u8,
                (12 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((12i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((12i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((12i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((12i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_END as u8,
            ];
            emit_code_with_end!(f, code.p().cast(), code);
            test_module(zone, builder, 12);
        }
        cleanup(WasmExecutionTestBase::init_isolate_once());
    }
}

pub static RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_MEMORY_GROW_IN_IF_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_module_test_run_wasm_module_memory_grow_in_if_test_test_info() {
    *RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_MEMORY_GROW_IN_IF_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmModuleTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_WasmModule_MemoryGrowInIf".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 800)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), 800), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), 800), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmModuleTestRunWasmModuleMemoryGrowInIfTest>(TestFactoryImpl::<RunWasmModuleTestRunWasmModuleMemoryGrowInIfTest>::new_run_wasm_module_test_run_wasm_module_memory_grow_in_if_test())).0).release().cast())
    };
}

impl RunWasmModuleTestRunWasmModuleMemoryGrowInIfTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_MEMORY_GROW_IN_IF_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTestRunWasmModuleMemoryGrowInIfTestVtable {
    pub destroy: unsafe fn(*mut RunWasmModuleTestRunWasmModuleMemoryGrowInIfTest),
    pub delete: unsafe fn(*mut RunWasmModuleTestRunWasmModuleMemoryGrowInIfTest),
    pub set_up: unsafe fn(*mut RunWasmModuleTestRunWasmModuleMemoryGrowInIfTest),
    pub tear_down: unsafe fn(*mut RunWasmModuleTestRunWasmModuleMemoryGrowInIfTest),
    pub test_body: unsafe fn(*mut RunWasmModuleTestRunWasmModuleMemoryGrowInIfTest),
    pub setup: unsafe fn(*mut RunWasmModuleTestRunWasmModuleMemoryGrowInIfTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_MEMORY_GROW_IN_IF_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmModuleTestRunWasmModuleMemoryGrowInIfTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmModuleTestRunWasmModuleMemoryGrowInIfTestVtable {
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
pub struct RunWasmModuleTestRunWasmModuleGrowMemOobOffsetTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmModuleTestRunWasmModuleGrowMemOobOffsetTest, base: WasmExecutionTestBase);

impl RunWasmModuleTestRunWasmModuleGrowMemOobOffsetTest {
    pub unsafe fn test_body(&self) {
        {
            // Initial memory size = 16 + memory_grow(10)
            let value: i32 = 0xACED;
            let sigs = rt::room!(TestSignatures);
            rt::object!(allocator = AccountingAllocator::construct());
            rt::object!(zone = Zone::construct(allocator, c"TestBody".p()));
            let builder = zone.make_wasm_module_builder(zone);
            let f = builder.add_function(TestSignatures::i_v());
            export_as_main(f);
            let mut code: [u8; 19] = [
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
                EXPR_MEMORY_GROW as u8,
                0,
                EXPR_I32_CONST as u8,
                ((TEST_BODY_INDEX & ((1 << 7) - 1)) | 0x80) as u8,
                (((TEST_BODY_INDEX >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((TEST_BODY_INDEX >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((TEST_BODY_INDEX >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((TEST_BODY_INDEX >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                ((value & ((1 << 7) - 1)) | 0x80) as u8,
                (((value >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((value >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((value >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((value >> 28) & ((1 << 7) - 1)) as u8,
                load_store_opcode_of(MachineType::Int32(), true) as u8,
                0,
                0,
            ];
            emit_code_with_end!(f, code.p().cast(), code);
            test_module_exception(zone, builder);
        }
        cleanup(WasmExecutionTestBase::init_isolate_once());
    }
}

pub static RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GROW_MEM_OOB_OFFSET_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_module_test_run_wasm_module_grow_mem_oob_offset_test_test_info() {
    *RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GROW_MEM_OOB_OFFSET_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmModuleTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_WasmModule_GrowMemOobOffset".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 817)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), 817), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), 817), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmModuleTestRunWasmModuleGrowMemOobOffsetTest>(TestFactoryImpl::<RunWasmModuleTestRunWasmModuleGrowMemOobOffsetTest>::new_run_wasm_module_test_run_wasm_module_grow_mem_oob_offset_test())).0).release().cast())
    };
}

pub const PAGE_SIZE: i32 = 0x10000;

/// Initial memory size = 16 + memory_grow(10)
pub const TEST_BODY_INDEX: i32 = PAGE_SIZE * 17 + 4;

impl RunWasmModuleTestRunWasmModuleGrowMemOobOffsetTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GROW_MEM_OOB_OFFSET_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTestRunWasmModuleGrowMemOobOffsetTestVtable {
    pub destroy: unsafe fn(*mut RunWasmModuleTestRunWasmModuleGrowMemOobOffsetTest),
    pub delete: unsafe fn(*mut RunWasmModuleTestRunWasmModuleGrowMemOobOffsetTest),
    pub set_up: unsafe fn(*mut RunWasmModuleTestRunWasmModuleGrowMemOobOffsetTest),
    pub tear_down: unsafe fn(*mut RunWasmModuleTestRunWasmModuleGrowMemOobOffsetTest),
    pub test_body: unsafe fn(*mut RunWasmModuleTestRunWasmModuleGrowMemOobOffsetTest),
    pub setup: unsafe fn(*mut RunWasmModuleTestRunWasmModuleGrowMemOobOffsetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GROW_MEM_OOB_OFFSET_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmModuleTestRunWasmModuleGrowMemOobOffsetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmModuleTestRunWasmModuleGrowMemOobOffsetTestVtable {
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
pub struct RunWasmModuleTestRunWasmModuleGrowMemOobFixedIndexTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmModuleTestRunWasmModuleGrowMemOobFixedIndexTest, base: WasmExecutionTestBase);

impl RunWasmModuleTestRunWasmModuleGrowMemOobFixedIndexTest {
    pub unsafe fn test_body(&self) {
        {
            // Initial memory size = 16 + memory_grow(10)
            let value: i32 = 0xACED;
            let sigs = rt::room!(TestSignatures);
            let isolate = WasmExecutionTestBase::init_isolate_once();
            rt::object!(zone = Zone::construct(isolate.allocator(), c"TestBody".p()));
            let builder = zone.make_wasm_module_builder(zone);
            builder.add_memory(16);
            let f = builder.add_function(TestSignatures::i_i());
            export_as_main(f);
            let mut code: [u8; 29] = [
                EXPR_LOCAL_GET as u8,
                0,
                EXPR_MEMORY_GROW as u8,
                0,
                EXPR_DROP as u8,
                EXPR_I32_CONST as u8,
                ((RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GROW_MEM_OOB_FIXED_INDEX_TEST_TEST_BODY_INDEX & ((1 << 7) - 1))
                    | 0x80) as u8,
                (((RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GROW_MEM_OOB_FIXED_INDEX_TEST_TEST_BODY_INDEX >> 7)
                    & ((1 << 7) - 1))
                    | 0x80) as u8,
                (((RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GROW_MEM_OOB_FIXED_INDEX_TEST_TEST_BODY_INDEX >> 14)
                    & ((1 << 7) - 1))
                    | 0x80) as u8,
                (((RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GROW_MEM_OOB_FIXED_INDEX_TEST_TEST_BODY_INDEX >> 21)
                    & ((1 << 7) - 1))
                    | 0x80) as u8,
                ((RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GROW_MEM_OOB_FIXED_INDEX_TEST_TEST_BODY_INDEX >> 28)
                    & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                ((value & ((1 << 7) - 1)) | 0x80) as u8,
                (((value >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((value >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((value >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((value >> 28) & ((1 << 7) - 1)) as u8,
                load_store_opcode_of(MachineType::Int32(), true) as u8,
                0,
                0,
                EXPR_I32_CONST as u8,
                ((RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GROW_MEM_OOB_FIXED_INDEX_TEST_TEST_BODY_INDEX & ((1 << 7) - 1))
                    | 0x80) as u8,
                (((RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GROW_MEM_OOB_FIXED_INDEX_TEST_TEST_BODY_INDEX >> 7)
                    & ((1 << 7) - 1))
                    | 0x80) as u8,
                (((RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GROW_MEM_OOB_FIXED_INDEX_TEST_TEST_BODY_INDEX >> 14)
                    & ((1 << 7) - 1))
                    | 0x80) as u8,
                (((RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GROW_MEM_OOB_FIXED_INDEX_TEST_TEST_BODY_INDEX >> 21)
                    & ((1 << 7) - 1))
                    | 0x80) as u8,
                ((RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GROW_MEM_OOB_FIXED_INDEX_TEST_TEST_BODY_INDEX >> 28)
                    & ((1 << 7) - 1)) as u8,
                load_store_opcode_of(MachineType::Int32(), false) as u8,
                0,
                0,
            ];
            emit_code_with_end!(f, code.p().cast(), code);
            let _scope = rt::scoped(HandleScope::new(isolate));
            let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE);
            builder.write_to(buffer.p());
            rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(isolate, c"Test".p()));
            let instance = compile_and_instantiate_for_testing(isolate, thrower.p(), vector_of(buffer.p()).to_vector())
                .to_handle_checked();
            // Initial memory size is 16 pages, should trap till index > mem_size on
            // consecutive GrowMem calls
            for i in 1..5u32 {
                let mut params: [DirectHandle<Object, Handle<Object>>; 1] =
                    [DirectHandle::<Object, Handle<Object>>::from_direct_handle_smi(direct_handle_tagged(
                        Smi::from_int(i as i32),
                        isolate,
                    ))];
                rt::object!(try_catch = TryCatch::construct(isolate.cast()));
                call_wasm_function_for_testing(
                    isolate,
                    instance,
                    c"main".p(),
                    array_vector(params.p()).to_vector(),
                    Ptr::null(),
                );
                check!(try_catch.has_caught(), c"try_catch.HasCaught()");
                isolate.clear_exception();
            }
            let mut params: [DirectHandle<Object, Handle<Object>>; 1] =
                [DirectHandle::<Object, Handle<Object>>::from_direct_handle_smi(direct_handle_tagged(
                    Smi::from_int(1),
                    isolate,
                ))];
            let result = call_wasm_function_for_testing(
                isolate,
                instance,
                c"main".p(),
                array_vector(params.p()).to_vector(),
                Ptr::null(),
            );
            check_eq!(0xACED, result, c"0xACED == result");
        }
        cleanup(WasmExecutionTestBase::init_isolate_once());
    }
}

pub static RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GROW_MEM_OOB_FIXED_INDEX_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_module_test_run_wasm_module_grow_mem_oob_fixed_index_test_test_info() {
    *RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GROW_MEM_OOB_FIXED_INDEX_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmModuleTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_WasmModule_GrowMemOobFixedIndex".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 839)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), 839), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), 839), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmModuleTestRunWasmModuleGrowMemOobFixedIndexTest>(TestFactoryImpl::<RunWasmModuleTestRunWasmModuleGrowMemOobFixedIndexTest>::new_run_wasm_module_test_run_wasm_module_grow_mem_oob_fixed_index_test())).0).release().cast())
    };
}

pub const TEST_BODY_PAGE_SIZE: i32 = 0x10000;

/// Initial memory size = 16 + memory_grow(10)
pub const RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GROW_MEM_OOB_FIXED_INDEX_TEST_TEST_BODY_INDEX: i32 =
    TEST_BODY_PAGE_SIZE * 26 + 4;

impl RunWasmModuleTestRunWasmModuleGrowMemOobFixedIndexTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GROW_MEM_OOB_FIXED_INDEX_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTestRunWasmModuleGrowMemOobFixedIndexTestVtable {
    pub destroy: unsafe fn(*mut RunWasmModuleTestRunWasmModuleGrowMemOobFixedIndexTest),
    pub delete: unsafe fn(*mut RunWasmModuleTestRunWasmModuleGrowMemOobFixedIndexTest),
    pub set_up: unsafe fn(*mut RunWasmModuleTestRunWasmModuleGrowMemOobFixedIndexTest),
    pub tear_down: unsafe fn(*mut RunWasmModuleTestRunWasmModuleGrowMemOobFixedIndexTest),
    pub test_body: unsafe fn(*mut RunWasmModuleTestRunWasmModuleGrowMemOobFixedIndexTest),
    pub setup:
        unsafe fn(*mut RunWasmModuleTestRunWasmModuleGrowMemOobFixedIndexTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GROW_MEM_OOB_FIXED_INDEX_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmModuleTestRunWasmModuleGrowMemOobFixedIndexTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmModuleTestRunWasmModuleGrowMemOobFixedIndexTestVtable {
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
pub struct RunWasmModuleTestRunWasmModuleGrowMemOobVariableIndexTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmModuleTestRunWasmModuleGrowMemOobVariableIndexTest, base: WasmExecutionTestBase);

impl RunWasmModuleTestRunWasmModuleGrowMemOobVariableIndexTest {
    pub unsafe fn test_body(&self) {
        {
            let value: i32 = 0xACED;
            let sigs = rt::room!(TestSignatures);
            let isolate = WasmExecutionTestBase::init_isolate_once();
            rt::object!(allocator = AccountingAllocator::construct());
            rt::object!(zone = Zone::construct(allocator, c"TestBody".p()));
            let builder = zone.make_wasm_module_builder(zone);
            builder.add_memory(16);
            let f = builder.add_function(TestSignatures::i_i());
            export_as_main(f);
            let mut code: [u8; 21] = [
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
                EXPR_MEMORY_GROW as u8,
                0,
                EXPR_DROP as u8,
                EXPR_LOCAL_GET as u8,
                0,
                EXPR_I32_CONST as u8,
                ((value & ((1 << 7) - 1)) | 0x80) as u8,
                (((value >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((value >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((value >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((value >> 28) & ((1 << 7) - 1)) as u8,
                load_store_opcode_of(MachineType::Int32(), true) as u8,
                0,
                0,
                EXPR_LOCAL_GET as u8,
                0,
                load_store_opcode_of(MachineType::Int32(), false) as u8,
                0,
                0,
            ];
            emit_code_with_end!(f, code.p().cast(), code);
            let _scope = rt::scoped(HandleScope::new(isolate));
            let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE);
            builder.write_to(buffer.p());
            rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(isolate, c"Test".p()));
            let instance = compile_and_instantiate_for_testing(isolate, thrower.p(), vector_of(buffer.p()).to_vector())
                .to_handle_checked();
            // Initial memory size is 16 pages, should trap till index > mem_size on
            // consecutive GrowMem calls
            for i in 1..5i32 {
                let mut params: [DirectHandle<Object, Handle<Object>>; 1] = [DirectHandle::<Object, Handle<Object>>::from_direct_handle_smi(direct_handle_tagged(Smi::from_int((16 + i) * RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GROW_MEM_OOB_VARIABLE_INDEX_TEST_TEST_BODY_PAGE_SIZE - 3), isolate))];
                rt::object!(try_catch = TryCatch::construct(isolate.cast()));
                call_wasm_function_for_testing(
                    isolate,
                    instance,
                    c"main".p(),
                    array_vector(params.p()).to_vector(),
                    Ptr::null(),
                );
                check!(try_catch.has_caught(), c"try_catch.HasCaught()");
                isolate.clear_exception();
            }
            for i in 1..5i32 {
                let mut params: [DirectHandle<Object, Handle<Object>>; 1] = [DirectHandle::<Object, Handle<Object>>::from_direct_handle_smi(direct_handle_tagged(Smi::from_int((20 + i) * RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GROW_MEM_OOB_VARIABLE_INDEX_TEST_TEST_BODY_PAGE_SIZE - 4), isolate))];
                let result = call_wasm_function_for_testing(
                    isolate,
                    instance,
                    c"main".p(),
                    array_vector(params.p()).to_vector(),
                    Ptr::null(),
                );
                check_eq!(0xACED, result, c"0xACED == result");
            }
            rt::object!(try_catch = TryCatch::construct(isolate.cast()));
            let mut params: [DirectHandle<Object, Handle<Object>>; 1] =
                [DirectHandle::<Object, Handle<Object>>::from_direct_handle_smi(direct_handle_tagged(
                    Smi::from_int(
                        25 * RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GROW_MEM_OOB_VARIABLE_INDEX_TEST_TEST_BODY_PAGE_SIZE,
                    ),
                    isolate,
                ))];
            call_wasm_function_for_testing(
                isolate,
                instance,
                c"main".p(),
                array_vector(params.p()).to_vector(),
                Ptr::null(),
            );
            check!(try_catch.has_caught(), c"try_catch.HasCaught()");
            isolate.clear_exception();
        }
        cleanup(WasmExecutionTestBase::init_isolate_once());
    }
}

pub static RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GROW_MEM_OOB_VARIABLE_INDEX_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_module_test_run_wasm_module_grow_mem_oob_variable_index_test_test_info() {
    *RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GROW_MEM_OOB_VARIABLE_INDEX_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmModuleTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_WasmModule_GrowMemOobVariableIndex".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 889)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), 889), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), 889), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmModuleTestRunWasmModuleGrowMemOobVariableIndexTest>(TestFactoryImpl::<RunWasmModuleTestRunWasmModuleGrowMemOobVariableIndexTest>::new_run_wasm_module_test_run_wasm_module_grow_mem_oob_variable_index_test())).0).release().cast())
    };
}

pub const RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GROW_MEM_OOB_VARIABLE_INDEX_TEST_TEST_BODY_PAGE_SIZE: i32 = 0x10000;

impl RunWasmModuleTestRunWasmModuleGrowMemOobVariableIndexTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GROW_MEM_OOB_VARIABLE_INDEX_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTestRunWasmModuleGrowMemOobVariableIndexTestVtable {
    pub destroy: unsafe fn(*mut RunWasmModuleTestRunWasmModuleGrowMemOobVariableIndexTest),
    pub delete: unsafe fn(*mut RunWasmModuleTestRunWasmModuleGrowMemOobVariableIndexTest),
    pub set_up: unsafe fn(*mut RunWasmModuleTestRunWasmModuleGrowMemOobVariableIndexTest),
    pub tear_down: unsafe fn(*mut RunWasmModuleTestRunWasmModuleGrowMemOobVariableIndexTest),
    pub test_body: unsafe fn(*mut RunWasmModuleTestRunWasmModuleGrowMemOobVariableIndexTest),
    pub setup:
        unsafe fn(*mut RunWasmModuleTestRunWasmModuleGrowMemOobVariableIndexTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GROW_MEM_OOB_VARIABLE_INDEX_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmModuleTestRunWasmModuleGrowMemOobVariableIndexTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmModuleTestRunWasmModuleGrowMemOobVariableIndexTestVtable {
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
pub struct RunWasmModuleTestRunWasmModuleGlobalInitTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmModuleTestRunWasmModuleGlobalInitTest, base: WasmExecutionTestBase);

impl RunWasmModuleTestRunWasmModuleGlobalInitTest {
    pub unsafe fn test_body(&self) {
        {
            rt::object!(allocator = AccountingAllocator::construct());
            rt::object!(zone = Zone::construct(allocator, c"TestBody".p()));
            let sigs = rt::room!(TestSignatures);
            let builder = zone.make_wasm_module_builder(zone);
            let global1 = builder.add_global(WASM_I32.to_value_type(), false, WasmInitExpr::new(777777));
            let global2 = builder.add_global(WASM_I32.to_value_type(), false, WasmInitExpr::new(222222));
            let f1 = builder.add_function(TestSignatures::i_v());
            let mut code: [u8; 5] =
                [EXPR_GLOBAL_GET as u8, global1 as u8, EXPR_GLOBAL_GET as u8, global2 as u8, EXPR_I32_ADD as u8];
            emit_code_with_end!(f1, code.p().cast(), code);
            export_as_main(f1);
            test_module(zone, builder, 999999);
        }
        cleanup(WasmExecutionTestBase::init_isolate_once());
    }
}

pub static RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GLOBAL_INIT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_module_test_run_wasm_module_global_init_test_test_info() {
    *RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GLOBAL_INIT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmModuleTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_WasmModule_Global_init".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 949)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), 949), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), 949), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmModuleTestRunWasmModuleGlobalInitTest>(TestFactoryImpl::<RunWasmModuleTestRunWasmModuleGlobalInitTest>::new_run_wasm_module_test_run_wasm_module_global_init_test())).0).release().cast())
    };
}

impl RunWasmModuleTestRunWasmModuleGlobalInitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GLOBAL_INIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTestRunWasmModuleGlobalInitTestVtable {
    pub destroy: unsafe fn(*mut RunWasmModuleTestRunWasmModuleGlobalInitTest),
    pub delete: unsafe fn(*mut RunWasmModuleTestRunWasmModuleGlobalInitTest),
    pub set_up: unsafe fn(*mut RunWasmModuleTestRunWasmModuleGlobalInitTest),
    pub tear_down: unsafe fn(*mut RunWasmModuleTestRunWasmModuleGlobalInitTest),
    pub test_body: unsafe fn(*mut RunWasmModuleTestRunWasmModuleGlobalInitTest),
    pub setup: unsafe fn(*mut RunWasmModuleTestRunWasmModuleGlobalInitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GLOBAL_INIT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmModuleTestRunWasmModuleGlobalInitTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmModuleTestRunWasmModuleGlobalInitTestVtable {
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

pub unsafe fn run_wasm_module_global_init_test_f64(type_: ValueType, expected: f64) {
    {
        rt::object!(allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(allocator, c"RunWasmModuleGlobalInitTest".p()));
        let mut types: [ValueType; 1] = [type_];
        let mut sig = FunctionSig::new(1, 0, types.p().cast());
        for padding in 0..5i32 {
            // Test with a simple initializer
            let builder = zone.make_wasm_module_builder(zone);
            for i in 0..padding {
                // pad global before
                builder.add_global(WASM_I32.to_value_type(), false, WasmInitExpr::new(i + 20000));
            }
            let global = builder.add_global(type_, false, WasmInitExpr::from_f64(expected));
            for i in 0..padding {
                // pad global after
                builder.add_global(WASM_I32.to_value_type(), false, WasmInitExpr::new(i + 30000));
            }
            let f1 = builder.add_function(sig.p());
            let mut code: [u8; 2] = [EXPR_GLOBAL_GET as u8, global as u8];
            emit_code_with_end!(f1, code.p().cast(), code);
            export_as_main(f1);
            test_module(zone, builder, rt::f64_to_i32(expected));
        }
    }
    cleanup(WasmExecutionTestBase::init_isolate_once());
}

pub unsafe fn run_wasm_module_global_init_test_f32(type_: ValueType, expected: f32) {
    {
        rt::object!(allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(allocator, c"RunWasmModuleGlobalInitTest".p()));
        let mut types: [ValueType; 1] = [type_];
        let mut sig = FunctionSig::new(1, 0, types.p().cast());
        for padding in 0..5i32 {
            // Test with a simple initializer
            let builder = zone.make_wasm_module_builder(zone);
            for i in 0..padding {
                // pad global before
                builder.add_global(WASM_I32.to_value_type(), false, WasmInitExpr::new(i + 20000));
            }
            let global = builder.add_global(type_, false, WasmInitExpr::from_f32(expected));
            for i in 0..padding {
                // pad global after
                builder.add_global(WASM_I32.to_value_type(), false, WasmInitExpr::new(i + 30000));
            }
            let f1 = builder.add_function(sig.p());
            let mut code: [u8; 2] = [EXPR_GLOBAL_GET as u8, global as u8];
            emit_code_with_end!(f1, code.p().cast(), code);
            export_as_main(f1);
            test_module(zone, builder, rt::f32_to_i32(expected));
        }
    }
    cleanup(WasmExecutionTestBase::init_isolate_once());
}

pub unsafe fn run_wasm_module_global_init_test_i32(type_: ValueType, expected: i32) {
    {
        rt::object!(allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(allocator, c"RunWasmModuleGlobalInitTest".p()));
        let mut types: [ValueType; 1] = [type_];
        let mut sig = FunctionSig::new(1, 0, types.p().cast());
        for padding in 0..5i32 {
            // Test with a simple initializer
            let builder = zone.make_wasm_module_builder(zone);
            for i in 0..padding {
                // pad global before
                builder.add_global(WASM_I32.to_value_type(), false, WasmInitExpr::new(i + 20000));
            }
            let global = builder.add_global(type_, false, WasmInitExpr::new(expected));
            for i in 0..padding {
                // pad global after
                builder.add_global(WASM_I32.to_value_type(), false, WasmInitExpr::new(i + 30000));
            }
            let f1 = builder.add_function(sig.p());
            let mut code: [u8; 2] = [EXPR_GLOBAL_GET as u8, global as u8];
            emit_code_with_end!(f1, code.p().cast(), code);
            export_as_main(f1);
            test_module(zone, builder, expected);
        }
    }
    cleanup(WasmExecutionTestBase::init_isolate_once());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTestRunWasmModuleGlobalI32Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmModuleTestRunWasmModuleGlobalI32Test, base: WasmExecutionTestBase);

impl RunWasmModuleTestRunWasmModuleGlobalI32Test {
    pub unsafe fn test_body(&self) {
        run_wasm_module_global_init_test_i32(WASM_I32.to_value_type(), -983489);
        run_wasm_module_global_init_test_i32(WASM_I32.to_value_type(), 11223344);
    }
}

pub static RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GLOBAL_I32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_module_test_run_wasm_module_global_i32_test_test_info() {
    *RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GLOBAL_I32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmModuleTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_WasmModule_Global_i32".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1001)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), 1001), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), 1001), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmModuleTestRunWasmModuleGlobalI32Test>(TestFactoryImpl::<RunWasmModuleTestRunWasmModuleGlobalI32Test>::new_run_wasm_module_test_run_wasm_module_global_i32_test())).0).release().cast())
    };
}

impl RunWasmModuleTestRunWasmModuleGlobalI32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GLOBAL_I32_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTestRunWasmModuleGlobalI32TestVtable {
    pub destroy: unsafe fn(*mut RunWasmModuleTestRunWasmModuleGlobalI32Test),
    pub delete: unsafe fn(*mut RunWasmModuleTestRunWasmModuleGlobalI32Test),
    pub set_up: unsafe fn(*mut RunWasmModuleTestRunWasmModuleGlobalI32Test),
    pub tear_down: unsafe fn(*mut RunWasmModuleTestRunWasmModuleGlobalI32Test),
    pub test_body: unsafe fn(*mut RunWasmModuleTestRunWasmModuleGlobalI32Test),
    pub setup: unsafe fn(*mut RunWasmModuleTestRunWasmModuleGlobalI32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GLOBAL_I32_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmModuleTestRunWasmModuleGlobalI32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmModuleTestRunWasmModuleGlobalI32TestVtable {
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
pub struct RunWasmModuleTestRunWasmModuleGlobalF32Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmModuleTestRunWasmModuleGlobalF32Test, base: WasmExecutionTestBase);

impl RunWasmModuleTestRunWasmModuleGlobalF32Test {
    pub unsafe fn test_body(&self) {
        run_wasm_module_global_init_test_f32(WASM_F32.to_value_type(), -983.9);
        run_wasm_module_global_init_test_f32(WASM_F32.to_value_type(), 1122.99);
    }
}

pub static RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GLOBAL_F32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_module_test_run_wasm_module_global_f32_test_test_info() {
    *RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GLOBAL_F32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmModuleTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_WasmModule_Global_f32".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1006)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), 1006), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), 1006), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmModuleTestRunWasmModuleGlobalF32Test>(TestFactoryImpl::<RunWasmModuleTestRunWasmModuleGlobalF32Test>::new_run_wasm_module_test_run_wasm_module_global_f32_test())).0).release().cast())
    };
}

impl RunWasmModuleTestRunWasmModuleGlobalF32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GLOBAL_F32_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTestRunWasmModuleGlobalF32TestVtable {
    pub destroy: unsafe fn(*mut RunWasmModuleTestRunWasmModuleGlobalF32Test),
    pub delete: unsafe fn(*mut RunWasmModuleTestRunWasmModuleGlobalF32Test),
    pub set_up: unsafe fn(*mut RunWasmModuleTestRunWasmModuleGlobalF32Test),
    pub tear_down: unsafe fn(*mut RunWasmModuleTestRunWasmModuleGlobalF32Test),
    pub test_body: unsafe fn(*mut RunWasmModuleTestRunWasmModuleGlobalF32Test),
    pub setup: unsafe fn(*mut RunWasmModuleTestRunWasmModuleGlobalF32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GLOBAL_F32_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmModuleTestRunWasmModuleGlobalF32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmModuleTestRunWasmModuleGlobalF32TestVtable {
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
pub struct RunWasmModuleTestRunWasmModuleGlobalF64Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmModuleTestRunWasmModuleGlobalF64Test, base: WasmExecutionTestBase);

impl RunWasmModuleTestRunWasmModuleGlobalF64Test {
    pub unsafe fn test_body(&self) {
        run_wasm_module_global_init_test_f64(WASM_F64.to_value_type(), -833.9);
        run_wasm_module_global_init_test_f64(WASM_F64.to_value_type(), 86374.25);
    }
}

pub static RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GLOBAL_F64_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_module_test_run_wasm_module_global_f64_test_test_info() {
    *RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GLOBAL_F64_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmModuleTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_WasmModule_Global_f64".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1011)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), 1011), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), 1011), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmModuleTestRunWasmModuleGlobalF64Test>(TestFactoryImpl::<RunWasmModuleTestRunWasmModuleGlobalF64Test>::new_run_wasm_module_test_run_wasm_module_global_f64_test())).0).release().cast())
    };
}

impl RunWasmModuleTestRunWasmModuleGlobalF64Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GLOBAL_F64_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTestRunWasmModuleGlobalF64TestVtable {
    pub destroy: unsafe fn(*mut RunWasmModuleTestRunWasmModuleGlobalF64Test),
    pub delete: unsafe fn(*mut RunWasmModuleTestRunWasmModuleGlobalF64Test),
    pub set_up: unsafe fn(*mut RunWasmModuleTestRunWasmModuleGlobalF64Test),
    pub tear_down: unsafe fn(*mut RunWasmModuleTestRunWasmModuleGlobalF64Test),
    pub test_body: unsafe fn(*mut RunWasmModuleTestRunWasmModuleGlobalF64Test),
    pub setup: unsafe fn(*mut RunWasmModuleTestRunWasmModuleGlobalF64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GLOBAL_F64_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmModuleTestRunWasmModuleGlobalF64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmModuleTestRunWasmModuleGlobalF64TestVtable {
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
pub struct RunWasmModuleTestInitDataAtTheUpperLimitTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmModuleTestInitDataAtTheUpperLimitTest, base: WasmExecutionTestBase);

impl RunWasmModuleTestInitDataAtTheUpperLimitTest {
    pub unsafe fn test_body(&self) {
        {
            let isolate = WasmExecutionTestBase::init_isolate_once();
            let _scope = rt::scoped(HandleScope::new(isolate));
            rt::scoped!(
                ErrorThrower,
                thrower = ErrorThrower::new(isolate, c"Run_WasmModule_InitDataAtTheUpperLimit".p())
            );
            let data: [u8; 25] = [
                /* -- */ WASM_MAGIC as u8,
                (WASM_MAGIC >> 8) as u8,
                (WASM_MAGIC >> 16) as u8,
                (WASM_MAGIC >> 24) as u8,
                WASM_VERSION as u8,
                (WASM_VERSION >> 8) as u8,
                (WASM_VERSION >> 16) as u8,
                (WASM_VERSION >> 24) as u8,
                /* -- */ MEMORY_SECTION_CODE as u8,
                /* section size */ 4 & (1u8 << 7).wrapping_sub(1),
                entry_count_2!(),
                /* -- */ LimitsFlags::WithMaximum as u8,
                /* initial size */ 1,
                /* maximum size */ 2,
                /* -- */ DATA_SECTION_CODE as u8,
                /* section size */ 9 & (1u8 << 7).wrapping_sub(1),
                entry_count_2!(),
                /* linear memory index */ 0,
                /* destination offset */ EXPR_I32_CONST as u8,
                (255 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0xFFFFi32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0xFFFFi32 >> 14) & ((1 << 7) - 1)) as u8,
                EXPR_END as u8,
                /* source size */ 1 & (1u8 << 7).wrapping_sub(1),
                /* data bytes */ b'c',
            ];
            compile_and_instantiate_for_testing(isolate, thrower.p(), vector_of_2(data.p()));
            if thrower.error() {
                print(thrower.reify().deref().base.base);
                fatal!(c"compile or instantiate error");
            }
        }
        cleanup(WasmExecutionTestBase::init_isolate_once());
    }
}

pub static RUN_WASM_MODULE_TEST_INIT_DATA_AT_THE_UPPER_LIMIT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_module_test_init_data_at_the_upper_limit_test_test_info() {
    *RUN_WASM_MODULE_TEST_INIT_DATA_AT_THE_UPPER_LIMIT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmModuleTest".p(), rt::zeroed!(allocator<i8>))).0), c"InitDataAtTheUpperLimit".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1016)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), 1016), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), 1016), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmModuleTestInitDataAtTheUpperLimitTest>(TestFactoryImpl::<RunWasmModuleTestInitDataAtTheUpperLimitTest>::new_run_wasm_module_test_init_data_at_the_upper_limit_test())).0).release().cast())
    };
}

impl RunWasmModuleTestInitDataAtTheUpperLimitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_MODULE_TEST_INIT_DATA_AT_THE_UPPER_LIMIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTestInitDataAtTheUpperLimitTestVtable {
    pub destroy: unsafe fn(*mut RunWasmModuleTestInitDataAtTheUpperLimitTest),
    pub delete: unsafe fn(*mut RunWasmModuleTestInitDataAtTheUpperLimitTest),
    pub set_up: unsafe fn(*mut RunWasmModuleTestInitDataAtTheUpperLimitTest),
    pub tear_down: unsafe fn(*mut RunWasmModuleTestInitDataAtTheUpperLimitTest),
    pub test_body: unsafe fn(*mut RunWasmModuleTestInitDataAtTheUpperLimitTest),
    pub setup: unsafe fn(*mut RunWasmModuleTestInitDataAtTheUpperLimitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_MODULE_TEST_INIT_DATA_AT_THE_UPPER_LIMIT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmModuleTestInitDataAtTheUpperLimitTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmModuleTestInitDataAtTheUpperLimitTestVtable {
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
pub struct RunWasmModuleTestEmptyMemoryNonEmptyDataSegmentTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmModuleTestEmptyMemoryNonEmptyDataSegmentTest, base: WasmExecutionTestBase);

impl RunWasmModuleTestEmptyMemoryNonEmptyDataSegmentTest {
    pub unsafe fn test_body(&self) {
        {
            let isolate = WasmExecutionTestBase::init_isolate_once();
            let _scope = rt::scoped(HandleScope::new(isolate));
            rt::scoped!(
                ErrorThrower,
                thrower = ErrorThrower::new(isolate, c"Run_WasmModule_InitDataAtTheUpperLimit".p())
            );
            let data: [u8; 23] = [
                /* -- */ WASM_MAGIC as u8,
                (WASM_MAGIC >> 8) as u8,
                (WASM_MAGIC >> 16) as u8,
                (WASM_MAGIC >> 24) as u8,
                WASM_VERSION as u8,
                (WASM_VERSION >> 8) as u8,
                (WASM_VERSION >> 16) as u8,
                (WASM_VERSION >> 24) as u8,
                /* -- */ MEMORY_SECTION_CODE as u8,
                /* section size */ 4 & (1u8 << 7).wrapping_sub(1),
                entry_count_2!(),
                /* -- */ LimitsFlags::WithMaximum as u8,
                /* initial size */ 0,
                /* maximum size */ 0,
                /* -- */ DATA_SECTION_CODE as u8,
                /* section size */ 7 & (1u8 << 7).wrapping_sub(1),
                entry_count_2!(),
                /* linear memory index */ 0,
                /* destination offset */ EXPR_I32_CONST as u8,
                8 & (1u8 << 7).wrapping_sub(1),
                EXPR_END as u8,
                /* source size */ 1 & (1u8 << 7).wrapping_sub(1),
                /* data bytes */ b'c',
            ];
            compile_and_instantiate_for_testing(isolate, thrower.p(), vector_of_2(data.p()));
            // It should not be possible to instantiate this module.
            check!(thrower.error(), c"thrower.error()");
        }
        cleanup(WasmExecutionTestBase::init_isolate_once());
    }
}

pub static RUN_WASM_MODULE_TEST_EMPTY_MEMORY_NON_EMPTY_DATA_SEGMENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_module_test_empty_memory_non_empty_data_segment_test_test_info() {
    *RUN_WASM_MODULE_TEST_EMPTY_MEMORY_NON_EMPTY_DATA_SEGMENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmModuleTest".p(), rt::zeroed!(allocator<i8>))).0), c"EmptyMemoryNonEmptyDataSegment".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1050)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), 1050), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), 1050), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmModuleTestEmptyMemoryNonEmptyDataSegmentTest>(TestFactoryImpl::<RunWasmModuleTestEmptyMemoryNonEmptyDataSegmentTest>::new_run_wasm_module_test_empty_memory_non_empty_data_segment_test())).0).release().cast())
    };
}

impl RunWasmModuleTestEmptyMemoryNonEmptyDataSegmentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_MODULE_TEST_EMPTY_MEMORY_NON_EMPTY_DATA_SEGMENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTestEmptyMemoryNonEmptyDataSegmentTestVtable {
    pub destroy: unsafe fn(*mut RunWasmModuleTestEmptyMemoryNonEmptyDataSegmentTest),
    pub delete: unsafe fn(*mut RunWasmModuleTestEmptyMemoryNonEmptyDataSegmentTest),
    pub set_up: unsafe fn(*mut RunWasmModuleTestEmptyMemoryNonEmptyDataSegmentTest),
    pub tear_down: unsafe fn(*mut RunWasmModuleTestEmptyMemoryNonEmptyDataSegmentTest),
    pub test_body: unsafe fn(*mut RunWasmModuleTestEmptyMemoryNonEmptyDataSegmentTest),
    pub setup:
        unsafe fn(*mut RunWasmModuleTestEmptyMemoryNonEmptyDataSegmentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_MODULE_TEST_EMPTY_MEMORY_NON_EMPTY_DATA_SEGMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmModuleTestEmptyMemoryNonEmptyDataSegmentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmModuleTestEmptyMemoryNonEmptyDataSegmentTestVtable {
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
pub struct RunWasmModuleTestEmptyMemoryEmptyDataSegmentTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmModuleTestEmptyMemoryEmptyDataSegmentTest, base: WasmExecutionTestBase);

impl RunWasmModuleTestEmptyMemoryEmptyDataSegmentTest {
    pub unsafe fn test_body(&self) {
        {
            let isolate = WasmExecutionTestBase::init_isolate_once();
            let _scope = rt::scoped(HandleScope::new(isolate));
            rt::scoped!(
                ErrorThrower,
                thrower = ErrorThrower::new(isolate, c"Run_WasmModule_InitDataAtTheUpperLimit".p())
            );
            let data: [u8; 22] = [
                /* -- */ WASM_MAGIC as u8,
                (WASM_MAGIC >> 8) as u8,
                (WASM_MAGIC >> 16) as u8,
                (WASM_MAGIC >> 24) as u8,
                WASM_VERSION as u8,
                (WASM_VERSION >> 8) as u8,
                (WASM_VERSION >> 16) as u8,
                (WASM_VERSION >> 24) as u8,
                /* -- */ MEMORY_SECTION_CODE as u8,
                /* section size */ 4 & (1u8 << 7).wrapping_sub(1),
                entry_count_2!(),
                /* -- */ LimitsFlags::WithMaximum as u8,
                /* initial size */ 0,
                /* maximum size */ 0,
                /* -- */ DATA_SECTION_CODE as u8,
                /* section size */ 6 & (1u8 << 7).wrapping_sub(1),
                entry_count_2!(),
                /* linear memory index */ 0,
                /* destination offset */ EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_END as u8,
                /* source size */ 0 & (1u8 << 7).wrapping_sub(1),
            ];
            compile_and_instantiate_for_testing(isolate, thrower.p(), vector_of_2(data.p()));
            // It should be possible to instantiate this module.
            check!(!thrower.error(), c"!thrower.error()");
        }
        cleanup(WasmExecutionTestBase::init_isolate_once());
    }
}

pub static RUN_WASM_MODULE_TEST_EMPTY_MEMORY_EMPTY_DATA_SEGMENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_module_test_empty_memory_empty_data_segment_test_test_info() {
    *RUN_WASM_MODULE_TEST_EMPTY_MEMORY_EMPTY_DATA_SEGMENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmModuleTest".p(), rt::zeroed!(allocator<i8>))).0), c"EmptyMemoryEmptyDataSegment".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1082)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), 1082), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), 1082), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmModuleTestEmptyMemoryEmptyDataSegmentTest>(TestFactoryImpl::<RunWasmModuleTestEmptyMemoryEmptyDataSegmentTest>::new_run_wasm_module_test_empty_memory_empty_data_segment_test())).0).release().cast())
    };
}

impl RunWasmModuleTestEmptyMemoryEmptyDataSegmentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_MODULE_TEST_EMPTY_MEMORY_EMPTY_DATA_SEGMENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTestEmptyMemoryEmptyDataSegmentTestVtable {
    pub destroy: unsafe fn(*mut RunWasmModuleTestEmptyMemoryEmptyDataSegmentTest),
    pub delete: unsafe fn(*mut RunWasmModuleTestEmptyMemoryEmptyDataSegmentTest),
    pub set_up: unsafe fn(*mut RunWasmModuleTestEmptyMemoryEmptyDataSegmentTest),
    pub tear_down: unsafe fn(*mut RunWasmModuleTestEmptyMemoryEmptyDataSegmentTest),
    pub test_body: unsafe fn(*mut RunWasmModuleTestEmptyMemoryEmptyDataSegmentTest),
    pub setup: unsafe fn(*mut RunWasmModuleTestEmptyMemoryEmptyDataSegmentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_MODULE_TEST_EMPTY_MEMORY_EMPTY_DATA_SEGMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmModuleTestEmptyMemoryEmptyDataSegmentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmModuleTestEmptyMemoryEmptyDataSegmentTestVtable {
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

pub unsafe fn test_failed_instantiation(module_bytes: Vector<u8>, scenario: Ptr<i8>) {
    let isolate = WasmExecutionTestBase::current_i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(isolate, scenario));
    let module_object = compile_for_testing(isolate, thrower.p(), module_bytes).to_handle_checked();
    let memory_object = WasmMemoryObject::make_i32(
        isolate,
        1,
        WasmMemoryObject::NO_MAXIMUM,
        SharedFlag::new(false),
        AddressType::I32,
        MaybeDirectHandle::new(),
    )
    .to_handle_checked();
    let ffi = <DirectHandle<JSObject>>::from_handle(isolate.factory().new_js_object(
        DirectHandle::from_handle(isolate.object_function()),
        AllocationType::Young,
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    ));
    let mod_ = <DirectHandle<JSObject>>::from_handle(isolate.factory().new_js_object(
        DirectHandle::from_handle(isolate.object_function()),
        AllocationType::Young,
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    ));
    let m = <DirectHandle<crate::src::objects::string::String>>::from_handle(
        isolate.factory().internalize_utf8_string(string_view::of(c"m")),
    );
    JSObject::add_property(
        isolate,
        mod_,
        DirectHandle::from_direct_handle(m),
        DirectHandle::from_direct_handle_wasm_memory_object(memory_object),
        NONE,
    );
    JSObject::add_property(
        isolate,
        ffi,
        DirectHandle::from_direct_handle(m),
        DirectHandle::from_direct_handle_js_object(mod_),
        NONE,
    );
    let maybe_instance = get_wasm_engine().sync_instantiate(
        isolate,
        thrower.p(),
        module_object,
        MaybeDirectHandle::from_direct_handle_js_object(ffi),
        MaybeDirectHandle::new(),
    );
    check!(maybe_instance.is_null(), c"maybe_instance.is_null()");
    check!(thrower.error(), c"thrower.error()");
    // Failed instantiation in build_phase1 must not register the instance in
    // any lists.
    check_eq!(
        0,
        *Ptr::to(&mut module_object.script().wasm_weak_instance_list().length()).value_move(),
        c"0u == module_object->script()->wasm_weak_instance_list()->length().value()"
    );
    check_eq!(
        0,
        *Ptr::to(&mut memory_object.instances().length()).value_move(),
        c"0u == memory_object->instances()->length().value()"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTestFailedInitGlobalsAndTablesUnpublishesInstanceTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmModuleTestFailedInitGlobalsAndTablesUnpublishesInstanceTest, base: WasmExecutionTestBase);

impl RunWasmModuleTestFailedInitGlobalsAndTablesUnpublishesInstanceTest {
    pub unsafe fn test_body(&self) {
        WasmExecutionTestBase::init_isolate_once();
        // 1. Trapping constant expression in InitGlobals() (global 0 traps with
        // WasmTrapArrayTooLarge, leaving global 1 uninitialized).
        test_failed_instantiation(vector_of_2::<_, 45>(TEST_BODY_DATA1.p()), c"FailedInitGlobals".p());
        // 2. Trapping constant expression in SetTableInitialValues() (table 0 traps
        // with WasmTrapArrayTooLarge, leaving non-nullable table 1 uninitialized).
        test_failed_instantiation(vector_of_2::<_, 61>(TEST_BODY_DATA2.p()), c"FailedSetTableInitialValues".p());
        cleanup(WasmExecutionTestBase::init_isolate_once());
    }
}

pub static RUN_WASM_MODULE_TEST_FAILED_INIT_GLOBALS_AND_TABLES_UNPUBLISHES_INSTANCE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_module_test_failed_init_globals_and_tables_unpublishes_instance_test_test_info() {
    *RUN_WASM_MODULE_TEST_FAILED_INIT_GLOBALS_AND_TABLES_UNPUBLISHES_INSTANCE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmModuleTest".p(), rt::zeroed!(allocator<i8>))).0), c"FailedInitGlobalsAndTablesUnpublishesInstance".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1145)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), 1145), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-module-unittest.cc".p(), 1145), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmModuleTestFailedInitGlobalsAndTablesUnpublishesInstanceTest>(TestFactoryImpl::<RunWasmModuleTestFailedInitGlobalsAndTablesUnpublishesInstanceTest>::new_run_wasm_module_test_failed_init_globals_and_tables_unpublishes_instance_test())).0).release().cast())
    };
}

/// 1. Trapping constant expression in InitGlobals() (global 0 traps with
/// WasmTrapArrayTooLarge, leaving global 1 uninitialized).
pub static TEST_BODY_DATA1: rt::Const<[u8; 45]> = rt::Const::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
    TYPE_SECTION_CODE as u8,
    4,
    1 & ((1 << 7) - 1),
    WASM_ARRAY_TYPE_CODE,
    I64_CODE,
    1,
    IMPORT_SECTION_CODE as u8,
    8,
    1 & ((1 << 7) - 1),
    1,
    b'm',
    1,
    b'm',
    EXTERNAL_MEMORY,
    LimitsFlags::NoMaximum as u8,
    1,
    GLOBAL_SECTION_CODE as u8,
    19,
    2 & ((1 << 7) - 1),
    REF_CODE,
    0,
    0,
    EXPR_I32_CONST as u8,
    0x7f,
    GC_PREFIX as u8,
    EXPR_ARRAY_NEW_DEFAULT as u8,
    0,
    EXPR_END as u8,
    REF_CODE,
    0,
    0,
    EXPR_I32_CONST as u8,
    0,
    GC_PREFIX as u8,
    EXPR_ARRAY_NEW_DEFAULT as u8,
    0,
    EXPR_END as u8,
]);

/// 2. Trapping constant expression in SetTableInitialValues() (table 0 traps
/// with WasmTrapArrayTooLarge, leaving non-nullable table 1 uninitialized).
pub static TEST_BODY_DATA2: rt::Const<[u8; 61]> = rt::Const::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
    TYPE_SECTION_CODE as u8,
    7,
    2 & ((1 << 7) - 1),
    WASM_FUNCTION_TYPE_CODE,
    0,
    0,
    WASM_ARRAY_TYPE_CODE,
    I64_CODE,
    1,
    IMPORT_SECTION_CODE as u8,
    8,
    1 & ((1 << 7) - 1),
    1,
    b'm',
    1,
    b'm',
    EXTERNAL_MEMORY,
    LimitsFlags::NoMaximum as u8,
    1,
    FUNCTION_SECTION_CODE as u8,
    2,
    1 & ((1 << 7) - 1),
    0,
    TABLE_SECTION_CODE as u8,
    22,
    2 & ((1 << 7) - 1),
    0x40,
    0,
    REF_CODE,
    1,
    LimitsFlags::NoMaximum as u8,
    1,
    EXPR_I32_CONST as u8,
    0x7f,
    GC_PREFIX as u8,
    EXPR_ARRAY_NEW_DEFAULT as u8,
    1,
    EXPR_END as u8,
    0x40,
    0,
    REF_CODE,
    0,
    LimitsFlags::NoMaximum as u8,
    1,
    EXPR_REF_FUNC as u8,
    0,
    EXPR_END as u8,
    CODE_SECTION_CODE as u8,
    4,
    1 & ((1 << 7) - 1),
    2,
    0,
    EXPR_END as u8,
]);

impl RunWasmModuleTestFailedInitGlobalsAndTablesUnpublishesInstanceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_MODULE_TEST_FAILED_INIT_GLOBALS_AND_TABLES_UNPUBLISHES_INSTANCE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTestFailedInitGlobalsAndTablesUnpublishesInstanceTestVtable {
    pub destroy: unsafe fn(*mut RunWasmModuleTestFailedInitGlobalsAndTablesUnpublishesInstanceTest),
    pub delete: unsafe fn(*mut RunWasmModuleTestFailedInitGlobalsAndTablesUnpublishesInstanceTest),
    pub set_up: unsafe fn(*mut RunWasmModuleTestFailedInitGlobalsAndTablesUnpublishesInstanceTest),
    pub tear_down: unsafe fn(*mut RunWasmModuleTestFailedInitGlobalsAndTablesUnpublishesInstanceTest),
    pub test_body: unsafe fn(*mut RunWasmModuleTestFailedInitGlobalsAndTablesUnpublishesInstanceTest),
    pub setup: unsafe fn(
        *mut RunWasmModuleTestFailedInitGlobalsAndTablesUnpublishesInstanceTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_MODULE_TEST_FAILED_INIT_GLOBALS_AND_TABLES_UNPUBLISHES_INSTANCE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmModuleTestFailedInitGlobalsAndTablesUnpublishesInstanceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmModuleTestFailedInitGlobalsAndTablesUnpublishesInstanceTestVtable {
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
