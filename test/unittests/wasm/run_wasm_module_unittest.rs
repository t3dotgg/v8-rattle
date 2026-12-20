// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/run-wasm-module-unittest.cc

use crate::include::{v8_isolate, v8_local_handle, v8_template};
use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_external::{EXTERNAL_POINTER_TYPE_TAG_DEFAULT, External};
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_object::SideEffectType;
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_primitive::{
    ExternalOneByteStringResource, ExternalStringResource, ExternalStringResourceBase, SharedMemoryUsageRecorder,
    String, StringEncoding, WriteFlags,
};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate};
use crate::include::v8_value::Value;
use crate::lib::algorithm::{fill, fill_n};
use crate::lib::atomic::{AtomicBaseI32, AtomicI32, MEMORY_ORDER_RELAXED};
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{
    UniquePtrI8ArrayConst, UniquePtrRegress577353387OneByteResource, UniquePtrRegress577353387TwoByteResource,
    UniquePtrRunWasmModuleTestEmptyMemoryEmptyDataSegmentTest,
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
    make_shared, make_unique, make_unique_with_args_i32, shared_ptr,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::VectorU16Allocator;
use crate::opaque::{HeapObjectSizeTag, SharedFlagTag};
use crate::src::api::api::{Utils, validate_callback_info_value};
use crate::src::base::logging::{check, check_eq, check_eq_2, cmp_eq_impl_i32, fatal, v8_fatal};
use crate::src::base::memory::{read_little_endian_value, write_little_endian_value};
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::unique_array::{UniqueArray, unique_copy_of_2};
use crate::src::base::vector::{ConstVector, Vector, array_vector, vector_of_array_2, vector_of_array_ref, vector_of_ref};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::signature::Signature;
use crate::src::common::assert_scope::PerThreadAssertScopeEmpty;
use crate::src::common::globals::{AllocationHint, AllocationType, NewJSObjectType};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, HandleScope, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::{
    CompleteSweepingReason, DisableConservativeStackScanningScopeForTesting, Heap, SweepingForcedFinalizationMode,
};
use crate::src::objects::string;
use crate::src::objects::backing_store::BackingStore;
use crate::src::objects::fixed_array::WeakArrayList;
use crate::src::objects::heap_object::{
    is_internalized_string_heap_object, is_seq_one_byte_string_heap_object, is_thin_string_heap_object,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::managed::CppGCManagedPtr;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::property_details::NONE;
use crate::src::objects::script::Script;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{SeqOneByteString, SeqTwoByteString};
use crate::src::objects::tagged::TaggedSmi;
use crate::src::objects::tagged_impl::print;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::wasm::value_type::{ValueType, WASM_EXTERN_REF, WASM_F32, WASM_F64, WASM_I32};
use crate::src::wasm::wasm_constants::{
    CODE_SECTION_CODE, DATA_SECTION_CODE, EXTERNAL_MEMORY, FUNCTION_SECTION_CODE, GLOBAL_SECTION_CODE, I32_CODE,
    I64_CODE, IMPORT_SECTION_CODE, LimitsFlags, MEMORY_SECTION_CODE, REF_CODE, TABLE_SECTION_CODE, TYPE_SECTION_CODE,
    VOID_CODE, WASM_ARRAY_TYPE_CODE, WASM_FUNCTION_TYPE_CODE, WASM_MAGIC, WASM_VERSION,
};
use crate::src::wasm::wasm_engine::{WasmEngine, get_wasm_engine};
use crate::src::wasm::wasm_features::{CompileTimeImport, CompileTimeImports, WasmEnabledFeatures};
use crate::src::wasm::wasm_init_expr::WasmInitExpr;
use crate::src::wasm::wasm_module::AddressType;
use crate::src::wasm::wasm_module_builder::{ImportEncoding, WasmFunctionBuilder, WasmModuleBuilder, ZoneBuffer};
use crate::src::wasm::wasm_objects::{WasmInstanceObject, WasmMemoryObject, WasmModuleObject, WasmTrustedInstanceData};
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
    make_unique_regress577353387_one_byte_resource, make_unique_regress577353387_two_byte_resource,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_execution_test_base;
use crate::test_::unittests::heap::heap_utils::invoke_memory_reducing_major_gcs;
use crate::test_::unittests::wasm::wasm_runner::WasmExecutionTestBase;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

pub unsafe fn cleanup(isolate: *mut Isolate) {
    // By sending a low memory notifications, we will try hard to collect all
    // garbage and will therefore also invoke all weak callbacks of actually
    // unreachable persistent handles.
    v8_isolate::Isolate::low_memory_notification(isolate as *mut v8_isolate::Isolate);
}

pub unsafe fn test_module(zone: *mut Zone, builder: *mut WasmModuleBuilder, expected_result: i32) {
    let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE);
    WasmModuleBuilder::write_to(builder, &raw mut buffer);
    let isolate = WasmExecutionTestBase::init_isolate_once();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let result =
        compile_and_run_wasm_module(isolate, ZoneBuffer::begin(&raw const buffer), ZoneBuffer::end(&raw const buffer));
    check_eq!(expected_result, result, c"expected_result == result");
}

pub unsafe fn test_module_exception(zone: *mut Zone, builder: *mut WasmModuleBuilder) {
    let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE);
    WasmModuleBuilder::write_to(builder, &raw mut buffer);
    let isolate = WasmExecutionTestBase::init_isolate_once();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(try_catch = TryCatch::construct(isolate as *mut v8_isolate::Isolate));
    compile_and_run_wasm_module(isolate, ZoneBuffer::begin(&raw const buffer), ZoneBuffer::end(&raw const buffer));
    check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
    Isolate::clear_exception(isolate);
}

pub unsafe fn export_as_main(f: *mut WasmFunctionBuilder) {
    WasmModuleBuilder::add_export(
        WasmFunctionBuilder::builder(f),
        basic_string_view::<i8, CharTraitsI8> { __data: c"main".as_ptr(), __size: 4, _of: std::marker::PhantomData },
        f,
    );
}

macro_rules! emit_code_with_end {
    ($f:expr, $code:expr) => {
        crate::src::wasm::wasm_module_builder::WasmFunctionBuilder::emit_code_str(
            $f,
            $code,
            size_of::<[u8; 2]>() as u32,
        );
        crate::src::wasm::wasm_module_builder::WasmFunctionBuilder::emit($f, crate::src::wasm::wasm_opcodes::EXPR_END);
    };
}
pub(crate) use emit_code_with_end;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTestRunWasmModuleReturn114Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmModuleTestRunWasmModuleReturn114Test {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let sigs = rt::room!(TestSignatures);
            rt::object!(allocator = AccountingAllocator::construct());
            rt::object!(zone = Zone::construct(allocator, c"TestBody".as_ptr()));
            let builder = Zone::make_zone::<WasmModuleBuilder>(zone, zone);
            let f = WasmModuleBuilder::add_function(builder, TestSignatures::i_v());
            export_as_main(f);
            let mut code: [u8; 3] = [
                EXPR_I32_CONST as u8,
                ((RETURN_VALUE & ((1 << 7) - 1)) | 0x80) as u8,
                ((RETURN_VALUE >> 7) & ((1 << 7) - 1)) as u8,
            ];
            WasmFunctionBuilder::emit_code_str(f, &raw mut code as *const u8, size_of::<[u8; 3]>() as u32);
            WasmFunctionBuilder::emit(f, EXPR_END);
            test_module(zone, builder, RETURN_VALUE);
        }
        cleanup(WasmExecutionTestBase::init_isolate_once());
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmModuleTestRunWasmModuleReturn114Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmModuleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_WasmModule_Return114".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    89,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                89,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                89,
            ),
            UniquePtrRunWasmModuleTestRunWasmModuleReturn114Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmModuleTestRunWasmModuleReturn114Test>>(TestFactoryImplVtable::<RunWasmModuleTestRunWasmModuleReturn114Test>::new_run_wasm_module_test_run_wasm_module_return114_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const RETURN_VALUE: i32 = 114;

impl RunWasmModuleTestRunWasmModuleReturn114Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_RETURN114_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: RunWasmModuleTestRunWasmModuleReturn114TestVtable {
        destroy: RunWasmModuleTestRunWasmModuleReturn114Test::destroy,
        delete: |p0| unsafe {
            RunWasmModuleTestRunWasmModuleReturn114Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmModuleTestRunWasmModuleReturn114Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTestRunWasmModuleCallAddTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmModuleTestRunWasmModuleCallAddTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::object!(allocator = AccountingAllocator::construct());
            rt::object!(zone = Zone::construct(allocator, c"TestBody".as_ptr()));
            let sigs = rt::room!(TestSignatures);
            let builder = Zone::make_zone::<WasmModuleBuilder>(zone, zone);
            let f1 = WasmModuleBuilder::add_function(builder, TestSignatures::i_ii());
            let param1: u16 = 0;
            let param2: u16 = 1;
            let mut code1: [u8; 5] =
                [EXPR_LOCAL_GET as u8, param1 as u8, EXPR_LOCAL_GET as u8, param2 as u8, EXPR_I32_ADD as u8];
            WasmFunctionBuilder::emit_code_str(f1, &raw mut code1 as *const u8, size_of::<[u8; 5]>() as u32);
            WasmFunctionBuilder::emit(f1, EXPR_END);
            let f2 = WasmModuleBuilder::add_function(builder, TestSignatures::i_v());
            export_as_main(f2);
            let mut code2: [u8; 7] = [
                EXPR_I32_CONST as u8,
                (77 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((77i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                22 & (1u8 << 7).wrapping_sub(1),
                EXPR_CALL_FUNCTION as u8,
                WasmFunctionBuilder::func_index(f1) as u8,
            ];
            WasmFunctionBuilder::emit_code_str(f2, &raw mut code2 as *const u8, size_of::<[u8; 7]>() as u32);
            WasmFunctionBuilder::emit(f2, EXPR_END);
            test_module(zone, builder, 99);
        }
        cleanup(WasmExecutionTestBase::init_isolate_once());
    }
}

pub static RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_CALL_ADD_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_module_test_run_wasm_module_call_add_test_test_info() {
    *RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_CALL_ADD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmModuleTestRunWasmModuleCallAddTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmModuleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_WasmModule_CallAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    106,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                106,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                106,
            ),
            UniquePtrRunWasmModuleTestRunWasmModuleCallAddTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmModuleTestRunWasmModuleCallAddTest>>(TestFactoryImplVtable::<RunWasmModuleTestRunWasmModuleCallAddTest>::new_run_wasm_module_test_run_wasm_module_call_add_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmModuleTestRunWasmModuleCallAddTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_CALL_ADD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: RunWasmModuleTestRunWasmModuleCallAddTestVtable {
        destroy: RunWasmModuleTestRunWasmModuleCallAddTest::destroy,
        delete: |p0| unsafe {
            RunWasmModuleTestRunWasmModuleCallAddTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmModuleTestRunWasmModuleCallAddTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTestRunWasmModuleReadLoadedDataSegmentTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmModuleTestRunWasmModuleReadLoadedDataSegmentTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::object!(allocator = AccountingAllocator::construct());
            rt::object!(zone = Zone::construct(allocator, c"TestBody".as_ptr()));
            let sigs = rt::room!(TestSignatures);
            let builder = Zone::make_zone::<WasmModuleBuilder>(zone, zone);
            WasmModuleBuilder::add_memory(builder, 16);
            let f = WasmModuleBuilder::add_function(builder, TestSignatures::i_v());
            export_as_main(f);
            let mut code: [u8; 5] = [
                EXPR_I32_CONST as u8,
                DATA_SEGMENT_DEST0 & (1u8 << 7).wrapping_sub(1),
                load_store_opcode_of(MachineType::Int32(), false) as u8,
                0,
                0,
            ];
            WasmFunctionBuilder::emit_code_str(f, &raw mut code as *const u8, size_of::<[u8; 5]>() as u32);
            WasmFunctionBuilder::emit(f, EXPR_END);
            let mut data: [u8; 4] = [0xAA, 0xBB, 0xCC, 0xDD];
            WasmModuleBuilder::add_data_segment(
                builder,
                &raw mut data as *const u8,
                size_of::<[u8; 4]>() as u32,
                DATA_SEGMENT_DEST0 as u32,
            );
            test_module(zone, builder, -573785174);
        }
        cleanup(WasmExecutionTestBase::init_isolate_once());
    }
}

pub static RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_READ_LOADED_DATA_SEGMENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_module_test_run_wasm_module_read_loaded_data_segment_test_test_info() {
    *RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_READ_LOADED_DATA_SEGMENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmModuleTestRunWasmModuleReadLoadedDataSegmentTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmModuleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_WasmModule_ReadLoadedDataSegment".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    132,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                132,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                132,
            ),
            UniquePtrRunWasmModuleTestRunWasmModuleReadLoadedDataSegmentTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmModuleTestRunWasmModuleReadLoadedDataSegmentTest>>(TestFactoryImplVtable::<RunWasmModuleTestRunWasmModuleReadLoadedDataSegmentTest>::new_run_wasm_module_test_run_wasm_module_read_loaded_data_segment_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const DATA_SEGMENT_DEST0: u8 = 12;

impl RunWasmModuleTestRunWasmModuleReadLoadedDataSegmentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_READ_LOADED_DATA_SEGMENT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: RunWasmModuleTestRunWasmModuleReadLoadedDataSegmentTestVtable {
        destroy: RunWasmModuleTestRunWasmModuleReadLoadedDataSegmentTest::destroy,
        delete: |p0| unsafe {
            RunWasmModuleTestRunWasmModuleReadLoadedDataSegmentTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmModuleTestRunWasmModuleReadLoadedDataSegmentTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTestRunWasmModuleCheckMemoryIsZeroTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmModuleTestRunWasmModuleCheckMemoryIsZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::object!(allocator = AccountingAllocator::construct());
            rt::object!(zone = Zone::construct(allocator, c"TestBody".as_ptr()));
            let sigs = rt::room!(TestSignatures);
            let builder = Zone::make_zone::<WasmModuleBuilder>(zone, zone);
            WasmModuleBuilder::add_memory(builder, 16);
            let f = WasmModuleBuilder::add_function(builder, TestSignatures::i_v());
            let local_index = WasmFunctionBuilder::add_local(f, WASM_I32.to_value_type()) as u16;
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
            WasmFunctionBuilder::emit_code_str(f, &raw mut code as *const u8, size_of::<[u8; 40]>() as u32);
            WasmFunctionBuilder::emit(f, EXPR_END);
            test_module(zone, builder, 11);
        }
        cleanup(WasmExecutionTestBase::init_isolate_once());
    }
}

pub static RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_CHECK_MEMORY_IS_ZERO_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_module_test_run_wasm_module_check_memory_is_zero_test_test_info() {
    *RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_CHECK_MEMORY_IS_ZERO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmModuleTestRunWasmModuleCheckMemoryIsZeroTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmModuleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_WasmModule_CheckMemoryIsZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    154,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                154,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                154,
            ),
            UniquePtrRunWasmModuleTestRunWasmModuleCheckMemoryIsZeroTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmModuleTestRunWasmModuleCheckMemoryIsZeroTest>>(TestFactoryImplVtable::<RunWasmModuleTestRunWasmModuleCheckMemoryIsZeroTest>::new_run_wasm_module_test_run_wasm_module_check_memory_is_zero_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const CHECK_SIZE: i32 = 16 * 1024;

impl RunWasmModuleTestRunWasmModuleCheckMemoryIsZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_CHECK_MEMORY_IS_ZERO_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: RunWasmModuleTestRunWasmModuleCheckMemoryIsZeroTestVtable {
        destroy: RunWasmModuleTestRunWasmModuleCheckMemoryIsZeroTest::destroy,
        delete: |p0| unsafe {
            RunWasmModuleTestRunWasmModuleCheckMemoryIsZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmModuleTestRunWasmModuleCheckMemoryIsZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTestRunWasmModuleCallMainRecursiveTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmModuleTestRunWasmModuleCallMainRecursiveTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::object!(allocator = AccountingAllocator::construct());
            rt::object!(zone = Zone::construct(allocator, c"TestBody".as_ptr()));
            let sigs = rt::room!(TestSignatures);
            let builder = Zone::make_zone::<WasmModuleBuilder>(zone, zone);
            WasmModuleBuilder::add_memory(builder, 16);
            let f = WasmModuleBuilder::add_function(builder, TestSignatures::i_v());
            let local_index = WasmFunctionBuilder::add_local(f, WASM_I32.to_value_type()) as u16;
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
            WasmFunctionBuilder::emit_code_str(f, &raw mut code as *const u8, size_of::<[u8; 32]>() as u32);
            WasmFunctionBuilder::emit(f, EXPR_END);
            test_module(zone, builder, 55);
        }
        cleanup(WasmExecutionTestBase::init_isolate_once());
    }
}

pub static RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_CALL_MAIN_RECURSIVE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_module_test_run_wasm_module_call_main_recursive_test_test_info() {
    *RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_CALL_MAIN_RECURSIVE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmModuleTestRunWasmModuleCallMainRecursiveTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmModuleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_WasmModule_CallMain_recursive".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    181,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                181,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                181,
            ),
            UniquePtrRunWasmModuleTestRunWasmModuleCallMainRecursiveTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmModuleTestRunWasmModuleCallMainRecursiveTest>>(TestFactoryImplVtable::<RunWasmModuleTestRunWasmModuleCallMainRecursiveTest>::new_run_wasm_module_test_run_wasm_module_call_main_recursive_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmModuleTestRunWasmModuleCallMainRecursiveTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_CALL_MAIN_RECURSIVE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: RunWasmModuleTestRunWasmModuleCallMainRecursiveTestVtable {
        destroy: RunWasmModuleTestRunWasmModuleCallMainRecursiveTest::destroy,
        delete: |p0| unsafe {
            RunWasmModuleTestRunWasmModuleCallMainRecursiveTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmModuleTestRunWasmModuleCallMainRecursiveTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTestRunWasmModuleGlobalTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmModuleTestRunWasmModuleGlobalTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::object!(allocator = AccountingAllocator::construct());
            rt::object!(zone = Zone::construct(allocator, c"TestBody".as_ptr()));
            let sigs = rt::room!(TestSignatures);
            let builder = Zone::make_zone::<WasmModuleBuilder>(zone, zone);
            let global1 = WasmModuleBuilder::add_global(builder, WASM_I32.to_value_type(), true, WasmInitExpr::new(0));
            let global2 = WasmModuleBuilder::add_global(builder, WASM_I32.to_value_type(), true, WasmInitExpr::new(0));
            let f1 = WasmModuleBuilder::add_function(builder, TestSignatures::i_v());
            let mut code1: [u8; 5] =
                [EXPR_GLOBAL_GET as u8, global1 as u8, EXPR_GLOBAL_GET as u8, global2 as u8, EXPR_I32_ADD as u8];
            WasmFunctionBuilder::emit_code_str(f1, &raw mut code1 as *const u8, size_of::<[u8; 5]>() as u32);
            WasmFunctionBuilder::emit(f1, EXPR_END);
            let f2 = WasmModuleBuilder::add_function(builder, TestSignatures::i_v());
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
                WasmFunctionBuilder::func_index(f1) as u8,
                EXPR_RETURN as u8,
            ];
            WasmFunctionBuilder::emit_code_str(f2, &raw mut code2 as *const u8, size_of::<[u8; 11]>() as u32);
            WasmFunctionBuilder::emit(f2, EXPR_END);
            test_module(zone, builder, 97);
        }
        cleanup(WasmExecutionTestBase::init_isolate_once());
    }
}

pub static RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GLOBAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_module_test_run_wasm_module_global_test_test_info() {
    *RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GLOBAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmModuleTestRunWasmModuleGlobalTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmModuleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_WasmModule_Global".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    207,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                207,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                207,
            ),
            UniquePtrRunWasmModuleTestRunWasmModuleGlobalTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmModuleTestRunWasmModuleGlobalTest>>(TestFactoryImplVtable::<RunWasmModuleTestRunWasmModuleGlobalTest>::new_run_wasm_module_test_run_wasm_module_global_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmModuleTestRunWasmModuleGlobalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GLOBAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: RunWasmModuleTestRunWasmModuleGlobalTestVtable {
        destroy: RunWasmModuleTestRunWasmModuleGlobalTest::destroy,
        delete: |p0| unsafe {
            RunWasmModuleTestRunWasmModuleGlobalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmModuleTestRunWasmModuleGlobalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTestMemorySizeTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmModuleTestMemorySizeTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            // Initial memory size is 16, see wasm-module-builder.cc
            let sigs = rt::room!(TestSignatures);
            rt::object!(allocator = AccountingAllocator::construct());
            rt::object!(zone = Zone::construct(allocator, c"TestBody".as_ptr()));
            let builder = Zone::make_zone::<WasmModuleBuilder>(zone, zone);
            WasmModuleBuilder::add_memory(builder, 16);
            let f = WasmModuleBuilder::add_function(builder, TestSignatures::i_v());
            export_as_main(f);
            let mut code: [u8; 2] = [EXPR_MEMORY_SIZE as u8, 0];
            emit_code_with_end!(f, &raw mut code as *const u8);
            test_module(zone, builder, EXPECTED_VALUE);
        }
        cleanup(WasmExecutionTestBase::init_isolate_once());
    }
}

pub static RUN_WASM_MODULE_TEST_MEMORY_SIZE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_module_test_memory_size_test_test_info() {
    *RUN_WASM_MODULE_TEST_MEMORY_SIZE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmModuleTestMemorySizeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmModuleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MemorySize".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    231,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                231,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                231,
            ),
            UniquePtrRunWasmModuleTestMemorySizeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmModuleTestMemorySizeTest>>(
                    TestFactoryImplVtable::<RunWasmModuleTestMemorySizeTest>::new_run_wasm_module_test_memory_size_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

/// Initial memory size is 16, see wasm-module-builder.cc
pub const EXPECTED_VALUE: i32 = 16;

impl RunWasmModuleTestMemorySizeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_MODULE_TEST_MEMORY_SIZE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: RunWasmModuleTestMemorySizeTestVtable {
        destroy: RunWasmModuleTestMemorySizeTest::destroy,
        delete: |p0| unsafe {
            RunWasmModuleTestMemorySizeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmModuleTestMemorySizeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTestRunWasmModuleMemSizeGrowMemTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmModuleTestRunWasmModuleMemSizeGrowMemTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            // Initial memory size = 16 + memory_grow(10)
            let sigs = rt::room!(TestSignatures);
            rt::object!(allocator = AccountingAllocator::construct());
            rt::object!(zone = Zone::construct(allocator, c"TestBody".as_ptr()));
            let builder = Zone::make_zone::<WasmModuleBuilder>(zone, zone);
            WasmModuleBuilder::add_memory(builder, 16);
            let f = WasmModuleBuilder::add_function(builder, TestSignatures::i_v());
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
            WasmFunctionBuilder::emit_code_str(f, &raw mut code as *const u8, size_of::<[u8; 7]>() as u32);
            WasmFunctionBuilder::emit(f, EXPR_END);
            test_module(zone, builder, TEST_BODY_EXPECTED_VALUE);
        }
        cleanup(WasmExecutionTestBase::init_isolate_once());
    }
}

pub static RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_MEM_SIZE_GROW_MEM_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_module_test_run_wasm_module_mem_size_grow_mem_test_test_info() {
    *RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_MEM_SIZE_GROW_MEM_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmModuleTestRunWasmModuleMemSizeGrowMemTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmModuleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_WasmModule_MemSize_GrowMem".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    250,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                250,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                250,
            ),
            UniquePtrRunWasmModuleTestRunWasmModuleMemSizeGrowMemTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmModuleTestRunWasmModuleMemSizeGrowMemTest>>(TestFactoryImplVtable::<RunWasmModuleTestRunWasmModuleMemSizeGrowMemTest>::new_run_wasm_module_test_run_wasm_module_mem_size_grow_mem_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

/// Initial memory size = 16 + memory_grow(10)
pub const TEST_BODY_EXPECTED_VALUE: i32 = 26;

impl RunWasmModuleTestRunWasmModuleMemSizeGrowMemTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_MEM_SIZE_GROW_MEM_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: RunWasmModuleTestRunWasmModuleMemSizeGrowMemTestVtable {
        destroy: RunWasmModuleTestRunWasmModuleMemSizeGrowMemTest::destroy,
        delete: |p0| unsafe {
            RunWasmModuleTestRunWasmModuleMemSizeGrowMemTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmModuleTestRunWasmModuleMemSizeGrowMemTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTestMemoryGrowZeroTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmModuleTestMemoryGrowZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            // Initial memory size is 16, see wasm-module-builder.cc
            let sigs = rt::room!(TestSignatures);
            rt::object!(allocator = AccountingAllocator::construct());
            rt::object!(zone = Zone::construct(allocator, c"TestBody".as_ptr()));
            let builder = Zone::make_zone::<WasmModuleBuilder>(zone, zone);
            WasmModuleBuilder::add_memory(builder, 16);
            let f = WasmModuleBuilder::add_function(builder, TestSignatures::i_v());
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
            WasmFunctionBuilder::emit_code_str(f, &raw mut code as *const u8, size_of::<[u8; 8]>() as u32);
            WasmFunctionBuilder::emit(f, EXPR_END);
            test_module(zone, builder, RUN_WASM_MODULE_TEST_MEMORY_GROW_ZERO_TEST_TEST_BODY_EXPECTED_VALUE);
        }
        cleanup(WasmExecutionTestBase::init_isolate_once());
    }
}

pub static RUN_WASM_MODULE_TEST_MEMORY_GROW_ZERO_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_module_test_memory_grow_zero_test_test_info() {
    *RUN_WASM_MODULE_TEST_MEMORY_GROW_ZERO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmModuleTestMemoryGrowZeroTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmModuleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MemoryGrowZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    270,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                270,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                270,
            ),
            UniquePtrRunWasmModuleTestMemoryGrowZeroTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmModuleTestMemoryGrowZeroTest>>(TestFactoryImplVtable::<RunWasmModuleTestMemoryGrowZeroTest>::new_run_wasm_module_test_memory_grow_zero_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

/// Initial memory size is 16, see wasm-module-builder.cc
pub const RUN_WASM_MODULE_TEST_MEMORY_GROW_ZERO_TEST_TEST_BODY_EXPECTED_VALUE: i32 = 16;

impl RunWasmModuleTestMemoryGrowZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_MODULE_TEST_MEMORY_GROW_ZERO_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: RunWasmModuleTestMemoryGrowZeroTestVtable {
        destroy: RunWasmModuleTestMemoryGrowZeroTest::destroy,
        delete: |p0| unsafe {
            RunWasmModuleTestMemoryGrowZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmModuleTestMemoryGrowZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterruptThread {
    pub base: Thread,
    pub isolate: *mut Isolate,
    pub memory: *mut AtomicI32,
}

impl InterruptThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, memory: *mut AtomicI32) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"TestInterruptLoop".as_ptr(), 0));
        (*this).base.vptr = &raw const INTERRUPT_THREAD_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate = isolate;
        (*this).memory = memory;
    }

    #[inline]
    pub unsafe fn on_interrupt(isolate: *mut v8_isolate::Isolate, data: *mut rt::c_void) {
        let m = data as *mut i32;
        // Set the interrupt location to 0 to break the loop in {TestInterruptLoop}.
        let ptr = m.offset(Self::INTERRUPT_LOCATION as isize) as usize;
        write_little_endian_value::<i32>(ptr, Self::INTERRUPT_VALUE);
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        // Wait for the main thread to write the signal value.
        let mut val: i32 = 0;
        loop {
            val = AtomicBaseI32::load(&raw const (*(*this).memory.add(0)).base.base, MEMORY_ORDER_RELAXED);
            val = read_little_endian_value::<i32>(&raw mut val as usize);
            if val == Self::SIGNAL_VALUE {
                break;
            }
        }
        Isolate::request_interrupt((*this).isolate, Some(Self::on_interrupt), (*this).memory as *mut rt::c_void);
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
    unsafe fn destroy(this: *mut InterruptThread) { InterruptThread::destroy(this) }
}

pub static INTERRUPT_THREAD_VTABLE: rt::Const<(rt::VTable<InterruptThreadVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InterruptThreadVtable {
        destroy: InterruptThread::destroy,
        delete: |p0| unsafe {
            InterruptThread::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: InterruptThread::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTestTestInterruptLoopTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmModuleTestTestInterruptLoopTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            // Do not dump the module of this test because it contains an infinite loop.
            if FlagValues::DUMP_WASM_MODULE.to_bool() {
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
            rt::object!(zone = Zone::construct(allocator, c"TestBody".as_ptr()));
            let builder = Zone::make_zone::<WasmModuleBuilder>(zone, zone);
            WasmModuleBuilder::add_memory(builder, 16);
            let f = WasmModuleBuilder::add_function(builder, TestSignatures::i_v());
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
            WasmFunctionBuilder::emit_code_str(f, &raw mut code as *const u8, size_of::<[u8; 35]>() as u32);
            WasmFunctionBuilder::emit(f, EXPR_END);
            let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE);
            WasmModuleBuilder::write_to(builder, &raw mut buffer);
            let _scope = rt::scoped(HandleScope::new(isolate));
            rt::object!(thrower = ErrorThrower::construct(isolate, c"Test".as_ptr()));
            let instance = compile_and_instantiate_for_testing(
                isolate,
                thrower,
                vector_of_ref::<ZoneBuffer, Vector<u8>, *mut u8>(&raw mut buffer).to_u8_vector(),
            )
            .to_handle_checked();
            rt::scoped!(
                CppGCManagedPtr<BackingStore>,
                backing_store = WasmMemoryObject::backing_store(
                    WasmTrustedInstanceData::memory_object(
                        WasmInstanceObject::trusted_data(
                            instance.arrow().arrow().arrow(),
                            IsolateForSandbox::new::<Isolate>(isolate)
                        )
                        .arrow(),
                        0
                    )
                    .arrow()
                )
            );
            let memory_array =
                BackingStore::buffer_start(CppGCManagedPtr::<BackingStore>::arrow(&raw mut backing_store))
                    as *mut AtomicI32;
            rt::object!(thread = InterruptThread::construct(isolate, memory_array));
            check!(Thread::start(thread as *mut Thread), c"thread.Start()");
            call_wasm_function_for_testing(
                isolate,
                instance,
                c"main".as_ptr(),
                ConstVector::<DirectHandle<Object>>::new(),
                std::ptr::null_mut::<UniquePtrI8ArrayConst>(),
            );
            let address = memory_array.offset(InterruptThread::INTERRUPT_LOCATION as isize) as usize;
            let _cmp = cmp_eq_impl_i32(InterruptThread::INTERRUPT_VALUE, read_little_endian_value::<i32>(address));
            rt::check!(_cmp, v8_fatal, c"InterruptThread::interrupt_value_ == ReadLittleEndianValue<int32_t>(address)");
        }
        cleanup(WasmExecutionTestBase::init_isolate_once());
    }
}

pub static RUN_WASM_MODULE_TEST_TEST_INTERRUPT_LOOP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_module_test_test_interrupt_loop_test_test_info() {
    *RUN_WASM_MODULE_TEST_TEST_INTERRUPT_LOOP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmModuleTestTestInterruptLoopTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmModuleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestInterruptLoop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    320,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                320,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                320,
            ),
            UniquePtrRunWasmModuleTestTestInterruptLoopTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmModuleTestTestInterruptLoopTest>>(TestFactoryImplVtable::<RunWasmModuleTestTestInterruptLoopTest>::new_run_wasm_module_test_test_interrupt_loop_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmModuleTestTestInterruptLoopTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_MODULE_TEST_TEST_INTERRUPT_LOOP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: RunWasmModuleTestTestInterruptLoopTestVtable {
        destroy: RunWasmModuleTestTestInterruptLoopTest::destroy,
        delete: |p0| unsafe {
            RunWasmModuleTestTestInterruptLoopTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmModuleTestTestInterruptLoopTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Regress577353387OneByteResource {
    pub base: ExternalOneByteStringResource,
    pub data: basic_string<i8>,
    pub disposed: shared_ptr<bool>,
}

impl Regress577353387OneByteResource {
    #[inline]
    pub unsafe fn construct(this: *mut Self, length: usize, ch: i8, mut disposed: shared_ptr<bool>) {
        let _disposed = rt::guard(&raw mut disposed);
        *(this as *mut ExternalOneByteStringResource) = ExternalOneByteStringResource::new();
        (*this).base.base.vptr = &raw const REGRESS577353387_ONE_BYTE_RESOURCE_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::construct_with_n(&raw mut (*this).data, length, ch, rt::zeroed!(allocator<i8>));
        (*this).disposed = <shared_ptr<bool>>::new_move(&raw mut disposed);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const REGRESS577353387_ONE_BYTE_RESOURCE_VTABLE.0.0.slots as *const rt::Table;
        fill::<__wrap_iter<*mut i8>, i8>(
            <basic_string<i8>>::begin(&raw mut (*this).data),
            <basic_string<i8>>::end(&raw mut (*this).data),
            &(b'X' as i8),
        );
        if (*this).disposed.to_bool() {
            *(*this).disposed.deref() = true;
        }
        <shared_ptr<bool>>::destroy(&raw mut (*this).disposed);
        <basic_string<i8>>::destroy(&raw mut (*this).data);
        ExternalOneByteStringResource::destroy(this as *mut ExternalOneByteStringResource);
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const i8 { <basic_string<i8>>::data(&raw const (*this).data) }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { <basic_string<i8>>::size(&raw const (*this).data) }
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
        type_info: std::ptr::null(),
        slots: Regress577353387OneByteResourceVtable {
            destroy: Regress577353387OneByteResource::destroy,
            delete: |p0| unsafe {
                Regress577353387OneByteResource::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            is_cacheable: |p0| unsafe {
                ExternalStringResourceBase::is_cacheable(p0 as *const ExternalStringResourceBase)
            },
            unaccount: |p0, p1| unsafe {
                ExternalStringResourceBase::unaccount(p0 as *mut ExternalStringResourceBase, p1)
            },
            estimate_memory_usage: |p0| unsafe {
                ExternalStringResourceBase::estimate_memory_usage(p0 as *const ExternalStringResourceBase)
            },
            estimate_shared_memory_usage: |p0, p1| unsafe {
                ExternalStringResourceBase::estimate_shared_memory_usage(p0 as *const ExternalStringResourceBase, p1)
            },
            dispose: |p0| unsafe { ExternalStringResourceBase::dispose(p0 as *mut ExternalStringResourceBase) },
            lock: |p0| unsafe { ExternalStringResourceBase::lock(p0 as *const ExternalStringResourceBase) },
            unlock: |p0| unsafe { ExternalStringResourceBase::unlock(p0 as *const ExternalStringResourceBase) },
            data: Regress577353387OneByteResource::data,
            length: Regress577353387OneByteResource::length,
        },
    },));

pub trait Construct<T>: Sized {
    unsafe fn construct(this: *mut Self, length: usize, ch: T, disposed: shared_ptr<bool>);
}

impl Construct<i8> for Regress577353387OneByteResource {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, length: usize, ch: i8, disposed: shared_ptr<bool>) {
        Regress577353387OneByteResource::construct(this, length, ch, disposed)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Regress577353387TwoByteResource {
    pub base: ExternalStringResource,
    pub data: VectorU16Allocator,
    pub disposed: shared_ptr<bool>,
}

impl Regress577353387TwoByteResource {
    #[inline]
    pub unsafe fn construct(this: *mut Self, length: usize, ch: u16, mut disposed: shared_ptr<bool>) {
        let _disposed = rt::guard(&raw mut disposed);
        *(this as *mut ExternalStringResource) = ExternalStringResource::new();
        (*this).base.base.vptr = &raw const REGRESS577353387_TWO_BYTE_RESOURCE_VTABLE.0.0.slots as *const rt::Table;
        VectorU16Allocator::construct_with_x(&raw mut (*this).data, length, &raw const ch);
        (*this).disposed = <shared_ptr<bool>>::new_move(&raw mut disposed);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const REGRESS577353387_TWO_BYTE_RESOURCE_VTABLE.0.0.slots as *const rt::Table;
        fill::<__wrap_iter<*mut u16>, u16>(
            VectorU16Allocator::begin(&raw mut (*this).data),
            VectorU16Allocator::end(&raw mut (*this).data),
            &(b'X' as u16),
        );
        if (*this).disposed.to_bool() {
            *(*this).disposed.deref() = true;
        }
        <shared_ptr<bool>>::destroy(&raw mut (*this).disposed);
        VectorU16Allocator::destroy(&raw mut (*this).data);
        ExternalStringResource::destroy(this as *mut ExternalStringResource);
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u16 { VectorU16Allocator::data_const(&raw const (*this).data) }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { VectorU16Allocator::size(&raw const (*this).data) }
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
        type_info: std::ptr::null(),
        slots: Regress577353387TwoByteResourceVtable {
            destroy: Regress577353387TwoByteResource::destroy,
            delete: |p0| unsafe {
                Regress577353387TwoByteResource::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            is_cacheable: |p0| unsafe {
                ExternalStringResourceBase::is_cacheable(p0 as *const ExternalStringResourceBase)
            },
            unaccount: |p0, p1| unsafe {
                ExternalStringResourceBase::unaccount(p0 as *mut ExternalStringResourceBase, p1)
            },
            estimate_memory_usage: |p0| unsafe {
                ExternalStringResourceBase::estimate_memory_usage(p0 as *const ExternalStringResourceBase)
            },
            estimate_shared_memory_usage: |p0, p1| unsafe {
                ExternalStringResourceBase::estimate_shared_memory_usage(p0 as *const ExternalStringResourceBase, p1)
            },
            dispose: |p0| unsafe { ExternalStringResourceBase::dispose(p0 as *mut ExternalStringResourceBase) },
            lock: |p0| unsafe { ExternalStringResourceBase::lock(p0 as *const ExternalStringResourceBase) },
            unlock: |p0| unsafe { ExternalStringResourceBase::unlock(p0 as *const ExternalStringResourceBase) },
            data: Regress577353387TwoByteResource::data,
            length: Regress577353387TwoByteResource::length,
        },
    },));

impl Construct<u16> for Regress577353387TwoByteResource {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, length: usize, ch: u16, disposed: shared_ptr<bool>) {
        Regress577353387TwoByteResource::construct(this, length, ch, disposed)
    }
}

pub unsafe fn make_old_one_byte_string(isolate: *mut Isolate, length: i32, ch: u8) -> DirectHandle<SeqOneByteString> {
    let str_ = DirectHandle::<SeqOneByteString>::from_handle(
        FactoryBase::<Factory>::new_raw_one_byte_string(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            length as u32,
            AllocationType::Old,
            AllocationHint::new(),
        )
        .to_handle_checked(),
    );
    let no_gc = PerThreadAssertScopeEmpty::<false>::new();
    fill_n::<*mut u8, i32, u8>(SeqOneByteString::get_chars(str_.arrow().arrow().arrow(), no_gc), length, &raw const ch);
    str_
}

pub unsafe fn make_old_two_byte_string(isolate: *mut Isolate, length: i32, ch: u16) -> DirectHandle<SeqTwoByteString> {
    let str_ = DirectHandle::<SeqTwoByteString>::from_handle(
        FactoryBase::<Factory>::new_raw_two_byte_string(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            length as u32,
            AllocationType::Old,
            AllocationHint::new(),
        )
        .to_handle_checked(),
    );
    let no_gc = PerThreadAssertScopeEmpty::<false>::new();
    fill_n::<*mut u16, i32, u16>(
        SeqTwoByteString::get_chars(str_.arrow().arrow().arrow(), no_gc),
        length,
        &raw const ch,
    );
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
    pub res_one_byte: UniquePtrRegress577353387OneByteResource,
    pub res_two_byte: UniquePtrRegress577353387TwoByteResource,
    pub res_thin: UniquePtrRegress577353387OneByteResource,
    pub ext_hit_disposed: shared_ptr<bool>,
    pub ext_miss_disposed: shared_ptr<bool>,
    pub interrupt_count: i32,
}

impl Regress577353387State {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            str_one_byte: Global::<String>::new(),
            str_two_byte: Global::<String>::new(),
            str_thin: Global::<String>::new(),
            str_seq_to_thin: Global::<String>::new(),
            str_ext_to_thin: Global::<String>::new(),
            str_ext_miss: Global::<String>::new(),
            res_one_byte: UniquePtrRegress577353387OneByteResource::new(),
            res_two_byte: UniquePtrRegress577353387TwoByteResource::new(),
            res_thin: UniquePtrRegress577353387OneByteResource::new(),
            ext_hit_disposed: <shared_ptr<bool>>::new(),
            ext_miss_disposed: <shared_ptr<bool>>::new(),
            interrupt_count: 0,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <shared_ptr<bool>>::destroy(&raw mut (*this).ext_miss_disposed);
        <shared_ptr<bool>>::destroy(&raw mut (*this).ext_hit_disposed);
        UniquePtrRegress577353387OneByteResource::destroy::<(), (), ()>(&raw mut (*this).res_thin);
        UniquePtrRegress577353387TwoByteResource::destroy::<(), (), ()>(&raw mut (*this).res_two_byte);
        UniquePtrRegress577353387OneByteResource::destroy::<(), (), ()>(&raw mut (*this).res_one_byte);
        Global::<String>::destroy(&raw mut (*this).str_ext_miss);
        Global::<String>::destroy(&raw mut (*this).str_ext_to_thin);
        Global::<String>::destroy(&raw mut (*this).str_seq_to_thin);
        Global::<String>::destroy(&raw mut (*this).str_thin);
        Global::<String>::destroy(&raw mut (*this).str_two_byte);
        Global::<String>::destroy(&raw mut (*this).str_one_byte);
    }

    pub const STRING_LEN: i32 = 64;

    #[inline]
    pub unsafe fn setup_callback(info: *const FunctionCallbackInfo<Value>) {
        check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
        let state = External::value(
            Local::<External>::arrow(&FunctionCallbackInfo::<Value>::data_v2(info).as_external()),
            EXTERNAL_POINTER_TYPE_TAG_DEFAULT,
        ) as *mut Self;
        v8_isolate::Isolate::request_interrupt(
            FunctionCallbackInfo::<Value>::get_isolate(info),
            Some(Self::on_interrupt),
            state as *mut rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn on_interrupt(v8_isolate: *mut v8_isolate::Isolate, data: *mut rt::c_void) {
        let state = data as *mut Self;
        let isolate = v8_isolate as *mut Isolate;
        check!(Isolate::is_executing_api_interrupt(isolate), c"isolate->is_executing_api_interrupt()");
        let _scope = rt::scoped(v8_local_handle::HandleScope::new(v8_isolate));
        (*state).interrupt_count = (*state).interrupt_count.wrapping_add(1);
        let s_one_byte = PersistentBase::<String>::get(&raw const (*state).str_one_byte.base, v8_isolate);
        let s_two_byte = PersistentBase::<String>::get(&raw const (*state).str_two_byte.base, v8_isolate);
        let s_thin = PersistentBase::<String>::get(&raw const (*state).str_thin.base, v8_isolate);
        let s_seq_to_thin = PersistentBase::<String>::get(&raw const (*state).str_seq_to_thin.base, v8_isolate);
        let s_ext_to_thin = PersistentBase::<String>::get(&raw const (*state).str_ext_to_thin.base, v8_isolate);
        let s_ext_miss = PersistentBase::<String>::get(&raw const (*state).str_ext_miss.base, v8_isolate);
        check!(
            is_thin_string_heap_object(
                Utils::open_direct_handle_string(Local::<String>::deref(&raw const s_thin)).deref().base
            ),
            c"IsThinString(*v8::Utils::OpenDirectHandle(*s_thin))"
        );
        // 1. In-place externalization must be disallowed during API interrupts.
        check!(
            !String::can_make_external(
                Local::<String>::arrow(&raw const s_one_byte),
                StringEncoding::ONE_BYTE_ENCODING
            ),
            c"!s_one_byte->CanMakeExternal(v8::String::Encoding::ONE_BYTE_ENCODING)"
        );
        check!(
            !String::make_external_isolate_external_one_byte_string_resource(
                Local::<String>::arrow(&raw const s_one_byte),
                v8_isolate,
                (*state).res_one_byte.get() as *mut ExternalOneByteStringResource
            ),
            c"!s_one_byte->MakeExternal(v8_isolate, state->res_one_byte.get())"
        );
        check!(
            !String::can_make_external(
                Local::<String>::arrow(&raw const s_two_byte),
                StringEncoding::TWO_BYTE_ENCODING
            ),
            c"!s_two_byte->CanMakeExternal(v8::String::Encoding::TWO_BYTE_ENCODING)"
        );
        check!(
            !String::make_external_isolate(
                Local::<String>::arrow(&raw const s_two_byte),
                v8_isolate,
                (*state).res_two_byte.get() as *mut ExternalStringResource
            ),
            c"!s_two_byte->MakeExternal(v8_isolate, state->res_two_byte.get())"
        );
        check!(
            !String::can_make_external(Local::<String>::arrow(&raw const s_thin), StringEncoding::ONE_BYTE_ENCODING),
            c"!s_thin->CanMakeExternal(v8::String::Encoding::ONE_BYTE_ENCODING)"
        );
        check!(
            !String::make_external_isolate_external_one_byte_string_resource(
                Local::<String>::arrow(&raw const s_thin),
                v8_isolate,
                (*state).res_thin.get() as *mut ExternalOneByteStringResource
            ),
            c"!s_thin->MakeExternal(v8_isolate, state->res_thin.get())"
        );
        // 2. Internalizing strings (on both StringTable hits and kCopy misses) must
        // skip MakeThin during API interrupts.
        let int_seq = String::internalize_string(Local::<String>::arrow(&raw const s_seq_to_thin), v8_isolate);
        let int_ext_hit = String::internalize_string(Local::<String>::arrow(&raw const s_ext_to_thin), v8_isolate);
        let int_ext_miss = String::internalize_string(Local::<String>::arrow(&raw const s_ext_miss), v8_isolate);
        check!(
            is_internalized_string_heap_object(
                Utils::open_direct_handle_string(Local::<String>::deref(&raw const int_seq)).deref().base
            ),
            c"IsInternalizedString(*v8::Utils::OpenDirectHandle(*int_seq))"
        );
        check!(
            is_internalized_string_heap_object(
                Utils::open_direct_handle_string(Local::<String>::deref(&raw const int_ext_hit)).deref().base
            ),
            c"IsInternalizedString(*v8::Utils::OpenDirectHandle(*int_ext_hit))"
        );
        check!(
            is_internalized_string_heap_object(
                Utils::open_direct_handle_string(Local::<String>::deref(&raw const int_ext_miss)).deref().base
            ),
            c"IsInternalizedString(*v8::Utils::OpenDirectHandle(*int_ext_miss))"
        );
        check!(
            !is_thin_string_heap_object(
                Utils::open_direct_handle_string(Local::<String>::deref(&raw const s_seq_to_thin)).deref().base
            ),
            c"!IsThinString(*v8::Utils::OpenDirectHandle(*s_seq_to_thin))"
        );
        check!(
            !is_thin_string_heap_object(
                Utils::open_direct_handle_string(Local::<String>::deref(&raw const s_ext_to_thin)).deref().base
            ),
            c"!IsThinString(*v8::Utils::OpenDirectHandle(*s_ext_to_thin))"
        );
        check!(
            !is_thin_string_heap_object(
                Utils::open_direct_handle_string(Local::<String>::deref(&raw const s_ext_miss)).deref().base
            ),
            c"!IsThinString(*v8::Utils::OpenDirectHandle(*s_ext_miss))"
        );
        check!(!*(*state).ext_hit_disposed.deref(), c"!*state->ext_hit_disposed");
        check!(!*(*state).ext_miss_disposed.deref(), c"!*state->ext_miss_disposed");
        rt::local!(buf, [u16; Self::STRING_LEN as usize]);
        String::write(
            Local::<String>::arrow(&raw const int_ext_miss),
            v8_isolate,
            0,
            Self::STRING_LEN as u32,
            buf as *mut u16,
            WriteFlags::NONE as i32,
        );
        let _cmp = cmp_eq_impl_i8(b'F' as i8, (*buf)[4]);
        rt::check!(_cmp, v8_fatal, c"'F' == buf[4]");
        invoke_memory_reducing_major_gcs(isolate);
        Heap::ensure_sweeping_completed(
            Isolate::heap(isolate),
            SweepingForcedFinalizationMode::UnifiedHeap,
            CompleteSweepingReason::Testing,
        );
        check!(!*(*state).ext_hit_disposed.deref(), c"!*state->ext_hit_disposed");
        check!(!*(*state).ext_miss_disposed.deref(), c"!*state->ext_miss_disposed");
    }
}

impl rt::Destroy for Regress577353387State {
    #[inline(always)]
    unsafe fn destroy(this: *mut Regress577353387State) { Regress577353387State::destroy(this) }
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

impl RunWasmModuleTestRegress577353387Test {
    pub unsafe fn test_body(this: *mut Self) {
        if (*V8_FLAGS.p()).jitless.to_bool() {
            return;
        }
        rt::object!(no_liftoff = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).liftoff, false));
        rt::object!(no_liftoff_only = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).liftoff_only, false));
        rt::object!(no_wasm_deopt = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_deopt, false));
        {
            let isolate = WasmExecutionTestBase::init_isolate_once();
            let v8_isolate = isolate as *mut v8_isolate::Isolate;
            let _scope = rt::scoped(HandleScope::new(isolate));
            let context = v8_isolate::Isolate::get_current_context(v8_isolate);
            rt::object!(allocator = AccountingAllocator::construct());
            rt::object!(zone = Zone::construct(allocator, c"TestBody".as_ptr()));
            let sigs = rt::room!(TestSignatures);
            let builder = Zone::make_zone::<WasmModuleBuilder>(zone, zone);
            let setup_idx = WasmModuleBuilder::add_import_function_sig(
                builder,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"setup".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
                TestSignatures::v_v(),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"env".as_ptr(),
                    __size: 3,
                    _of: std::marker::PhantomData,
                },
                false,
                ImportEncoding::Regular,
            );
            let mut char_code_at_types: [ValueType; 3] =
                [WASM_I32.to_value_type(), WASM_EXTERN_REF.base.to_value_type(), WASM_I32.to_value_type()];
            let char_code_at_sig = Signature::<ValueType>::new(1, 2, &raw mut char_code_at_types as *const ValueType);
            let char_code_at_idx = WasmModuleBuilder::add_import_function_sig(
                builder,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"charCodeAt".as_ptr(),
                    __size: 10,
                    _of: std::marker::PhantomData,
                },
                &raw const char_code_at_sig,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"wasm:js-string".as_ptr(),
                    __size: 14,
                    _of: std::marker::PhantomData,
                },
                false,
                ImportEncoding::Regular,
            );
            let mut probe_types: [ValueType; 7] = [
                WASM_I32.to_value_type(),
                WASM_EXTERN_REF.base.to_value_type(),
                WASM_EXTERN_REF.base.to_value_type(),
                WASM_EXTERN_REF.base.to_value_type(),
                WASM_EXTERN_REF.base.to_value_type(),
                WASM_EXTERN_REF.base.to_value_type(),
                WASM_EXTERN_REF.base.to_value_type(),
            ];
            let probe_sig = Signature::<ValueType>::new(1, 6, &raw mut probe_types as *const ValueType);
            let probe = WasmModuleBuilder::add_function(builder, &raw const probe_sig);
            WasmModuleBuilder::add_export(
                builder,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"probe".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
                probe,
            );
            let loop_i = WasmFunctionBuilder::add_local(probe, WASM_I32.to_value_type()) as u16;
            let sum = WasmFunctionBuilder::add_local(probe, WASM_I32.to_value_type()) as u16;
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
            WasmFunctionBuilder::emit_code_str(probe, &raw mut code as *const u8, size_of::<[u8; 110]>() as u32);
            WasmFunctionBuilder::emit(probe, EXPR_END);
            let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE);
            WasmModuleBuilder::write_to(builder, &raw mut buffer);
            rt::object!(thrower = ErrorThrower::construct(isolate, c"Regress577353387".as_ptr()));
            rt::object!(compile_imports = CompileTimeImports::construct());
            CompileTimeImports::add(compile_imports, CompileTimeImport::JsString);
            let module_object: DirectHandle<WasmModuleObject> = {
                rt::temp!(t, CompileTimeImports);
                rt::temp!(t_3, UniqueArray<u8>);
                rt::temp!(t_2, UniqueArray<u8, *const u8>);
                WasmEngine::sync_compile(
                    get_wasm_engine(),
                    isolate,
                    WasmEnabledFeatures::from_isolate(isolate),
                    {
                        CompileTimeImports::construct_move(t.p(), compile_imports);
                        t.live()
                    },
                    thrower,
                    {
                        UniqueArray::<u8, *const u8>::construct_2(t_2.p(), {
                            unique_copy_of_2::<u8, Vector<u8>, Vector<u8>>(
                                t_3.p(),
                                vector_of_ref::<ZoneBuffer, Vector<u8>, *mut u8>(&raw mut buffer),
                            );
                            t_3.live()
                        });
                        t_2.live()
                    },
                    basic_string_view::<i8, CharTraitsI8>::new(),
                    MaybeDirectHandle::<Map>::new(),
                )
                .to_handle_checked()
            };
            check!(!ErrorThrower::error(thrower), c"!thrower.error()");
            rt::scoped!(Regress577353387State, state = Regress577353387State::new());
            let setup_fn = MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&FunctionTemplate::make(
                    v8_isolate,
                    Some(Regress577353387State::setup_callback),
                    Local::<Data>::from_local_external(External::make(
                        v8_isolate,
                        &raw mut state as *mut rt::c_void,
                        EXTERNAL_POINTER_TYPE_TAG_DEFAULT,
                    )),
                    Local::<v8_template::Signature>::new(),
                    0,
                    ConstructorBehavior::Allow,
                    SideEffectType::HasSideEffect,
                    std::ptr::null::<CFunction>(),
                    0,
                    0,
                    0,
                )),
                context,
            ));
            let ffi = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
                Isolate::factory(isolate),
                DirectHandle::<JSFunction>::from_handle(Isolate::object_function(isolate)),
                AllocationType::Young,
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            ));
            let env = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
                Isolate::factory(isolate),
                DirectHandle::<JSFunction>::from_handle(Isolate::object_function(isolate)),
                AllocationType::Young,
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            ));
            JSObject::add_property(
                isolate,
                env,
                DirectHandle::<Name>::from_handle_string(Factory::internalize_utf8_string(
                    Isolate::factory(isolate),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"setup".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                )),
                DirectHandle::<Object>::from_direct_handle_js_receiver(Utils::open_direct_handle_function(Local::<
                    Function,
                >::deref(
                    &raw const setup_fn,
                ))),
                NONE,
            );
            JSObject::add_property(
                isolate,
                ffi,
                DirectHandle::<Name>::from_handle_string(Factory::internalize_utf8_string(
                    Isolate::factory(isolate),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"env".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                )),
                DirectHandle::<Object>::from_direct_handle_js_object(env),
                NONE,
            );
            let instance = WasmEngine::sync_instantiate(
                get_wasm_engine(),
                isolate,
                thrower,
                module_object,
                MaybeDirectHandle::<JSReceiver>::from_direct_handle_js_object(ffi),
                MaybeDirectHandle::<Map>::new(),
            )
            .to_handle_checked();
            check!(!ErrorThrower::error(thrower), c"!thrower.error()");
            let len = Regress577353387State::STRING_LEN;
            let two_byte_char: u16 = 0x0142;
            // Pre-internalize targets for ThinString setup and StringTable hits.
            let thin_target = Factory::internalize_string_direct_handle::<SeqOneByteString>(
                Isolate::factory(isolate),
                make_old_one_byte_string(isolate, len, b'C'),
            );
            check!(is_seq_one_byte_string_heap_object(thin_target.deref().base), c"IsSeqOneByteString(*thin_target)");
            Factory::internalize_string_direct_handle::<SeqOneByteString>(
                Isolate::factory(isolate),
                make_old_one_byte_string(isolate, len, b'D'),
            );
            Factory::internalize_string_direct_handle::<SeqOneByteString>(
                Isolate::factory(isolate),
                make_old_one_byte_string(isolate, len, b'E'),
            );
            let str_one_byte = DirectHandle::<string::String>::from_direct_handle_seq_one_byte_string(
                make_old_one_byte_string(isolate, len, b'A'),
            );
            let str_two_byte = DirectHandle::<string::String>::from_direct_handle_seq_two_byte_string(
                make_old_two_byte_string(isolate, len, two_byte_char),
            );
            let str_thin = DirectHandle::<string::String>::from_direct_handle_seq_one_byte_string(
                make_old_one_byte_string(isolate, len, b'C'),
            );
            Factory::internalize_string_direct_handle_string(Isolate::factory(isolate), str_thin);
            check!(is_thin_string_heap_object(str_thin.deref().base), c"IsThinString(*str_thin)");
            let str_seq_to_thin = DirectHandle::<string::String>::from_direct_handle_seq_one_byte_string(
                make_old_one_byte_string(isolate, len, b'D'),
            );
            <shared_ptr<bool>>::assign_move(
                &raw mut state.ext_hit_disposed,
                &mut rt::scoped(make_shared::<bool, bool, bool>(false)).0,
            );
            rt::scoped!(
                UniquePtrRegress577353387OneByteResource,
                res_ext_hit = make_unique_regress577353387_one_byte_resource(len, b'E' as i8, state.ext_hit_disposed)
            );
            let v8_str_ext_to_thin = MaybeLocal::<String>::to_local_checked(&mut String::new_external_one_byte(
                v8_isolate,
                res_ext_hit.get() as *mut ExternalOneByteStringResource,
            ));
            UniquePtrRegress577353387OneByteResource::release(&raw mut res_ext_hit);
            <shared_ptr<bool>>::assign_move(
                &raw mut state.ext_miss_disposed,
                &mut rt::scoped(make_shared::<bool, bool, bool>(false)).0,
            );
            // Use a two-byte external string with one-byte content ('F') not yet in
            // the StringTable so lookup_string takes the kCopy +
            // set_internalized_reference path on a table miss rather than internalizing
            // the external map in place.
            rt::scoped!(
                UniquePtrRegress577353387TwoByteResource,
                res_ext_miss = make_unique_regress577353387_two_byte_resource(len, b'F' as i8, state.ext_miss_disposed)
            );
            let v8_str_ext_miss = MaybeLocal::<String>::to_local_checked(&mut String::new_external_two_byte(
                v8_isolate,
                res_ext_miss.get() as *mut ExternalStringResource,
            ));
            UniquePtrRegress577353387TwoByteResource::release(&raw mut res_ext_miss);
            UniquePtrRegress577353387OneByteResource::assign_move::<(), ()>(
                &raw mut state.res_one_byte,
                &mut rt::scoped(make_unique_with_args_i32::<i8, Regress577353387OneByteResource>(len, b'A' as i8)).0,
            );
            UniquePtrRegress577353387TwoByteResource::assign_move::<(), ()>(
                &raw mut state.res_two_byte,
                &mut rt::scoped(make_unique_with_args_i32::<u16, Regress577353387TwoByteResource>(len, two_byte_char))
                    .0,
            );
            UniquePtrRegress577353387OneByteResource::assign_move::<(), ()>(
                &raw mut state.res_thin,
                &mut rt::scoped(make_unique_with_args_i32::<i8, Regress577353387OneByteResource>(len, b'C' as i8)).0,
            );
            let v8_str_one_byte = Utils::to_local_string(str_one_byte);
            let v8_str_two_byte = Utils::to_local_string(str_two_byte);
            let v8_str_thin = Utils::to_local_string(str_thin);
            let v8_str_seq_to_thin = Utils::to_local_string(str_seq_to_thin);
            check!(
                String::can_make_external(
                    Local::<String>::arrow(&raw const v8_str_one_byte),
                    StringEncoding::ONE_BYTE_ENCODING
                ),
                c"v8_str_one_byte->CanMakeExternal( v8::String::Encoding::ONE_BYTE_ENCODING)"
            );
            check!(
                String::can_make_external(
                    Local::<String>::arrow(&raw const v8_str_two_byte),
                    StringEncoding::TWO_BYTE_ENCODING
                ),
                c"v8_str_two_byte->CanMakeExternal( v8::String::Encoding::TWO_BYTE_ENCODING)"
            );
            check!(
                String::can_make_external(
                    Local::<String>::arrow(&raw const v8_str_thin),
                    StringEncoding::ONE_BYTE_ENCODING
                ),
                c"v8_str_thin->CanMakeExternal(v8::String::Encoding::ONE_BYTE_ENCODING)"
            );
            PersistentBase::<String>::reset_with_isolate(
                &raw mut state.str_one_byte.base,
                v8_isolate,
                &raw const v8_str_one_byte,
            );
            PersistentBase::<String>::reset_with_isolate(
                &raw mut state.str_two_byte.base,
                v8_isolate,
                &raw const v8_str_two_byte,
            );
            PersistentBase::<String>::reset_with_isolate(
                &raw mut state.str_thin.base,
                v8_isolate,
                &raw const v8_str_thin,
            );
            PersistentBase::<String>::reset_with_isolate(
                &raw mut state.str_seq_to_thin.base,
                v8_isolate,
                &raw const v8_str_seq_to_thin,
            );
            PersistentBase::<String>::reset_with_isolate(
                &raw mut state.str_ext_to_thin.base,
                v8_isolate,
                &raw const v8_str_ext_to_thin,
            );
            PersistentBase::<String>::reset_with_isolate(
                &raw mut state.str_ext_miss.base,
                v8_isolate,
                &raw const v8_str_ext_miss,
            );
            let mut args: [DirectHandle<Object>; 6] = [
                DirectHandle::<Object>::from_direct_handle(str_one_byte),
                DirectHandle::<Object>::from_direct_handle(str_two_byte),
                DirectHandle::<Object>::from_direct_handle(str_thin),
                DirectHandle::<Object>::from_direct_handle(str_seq_to_thin),
                DirectHandle::<Object>::from_direct_handle(Utils::open_direct_handle_string(Local::<String>::deref(
                    &raw const v8_str_ext_to_thin,
                ))),
                DirectHandle::<Object>::from_direct_handle(Utils::open_direct_handle_string(Local::<String>::deref(
                    &raw const v8_str_ext_miss,
                ))),
            ];
            let result = call_wasm_function_for_testing(
                isolate,
                instance,
                c"probe".as_ptr(),
                vector_of_array_ref::<DirectHandle<Object>, 6>(&raw mut args).to_object_direct_handle_vector(),
                std::ptr::null_mut::<UniquePtrI8ArrayConst>(),
            );
            check_eq!(1, state.interrupt_count, c"1 == state.interrupt_count");
            check_eq!(
                4 * (b'A' as i32 + 0x0142 + b'C' as i32 + b'D' as i32 + b'E' as i32 + b'F' as i32),
                result,
                c"4 * kExpectedIterSum == result"
            );
            check!(!Isolate::is_executing_api_interrupt(isolate), c"!isolate->is_executing_api_interrupt()");
            // Once `probe` has returned, both externalization and MakeThin succeed.
            check!(
                String::can_make_external(
                    Local::<String>::arrow(&raw const v8_str_one_byte),
                    StringEncoding::ONE_BYTE_ENCODING
                ),
                c"v8_str_one_byte->CanMakeExternal( v8::String::Encoding::ONE_BYTE_ENCODING)"
            );
            check!(
                String::make_external_isolate_external_one_byte_string_resource(
                    Local::<String>::arrow(&raw const v8_str_one_byte),
                    v8_isolate,
                    state.res_one_byte.get() as *mut ExternalOneByteStringResource
                ),
                c"v8_str_one_byte->MakeExternal(v8_isolate, state.res_one_byte.get())"
            );
            UniquePtrRegress577353387OneByteResource::release(&raw mut state.res_one_byte);
            check!(
                String::can_make_external(
                    Local::<String>::arrow(&raw const v8_str_two_byte),
                    StringEncoding::TWO_BYTE_ENCODING
                ),
                c"v8_str_two_byte->CanMakeExternal( v8::String::Encoding::TWO_BYTE_ENCODING)"
            );
            check!(
                String::make_external_isolate(
                    Local::<String>::arrow(&raw const v8_str_two_byte),
                    v8_isolate,
                    state.res_two_byte.get() as *mut ExternalStringResource
                ),
                c"v8_str_two_byte->MakeExternal(v8_isolate, state.res_two_byte.get())"
            );
            UniquePtrRegress577353387TwoByteResource::release(&raw mut state.res_two_byte);
            check!(
                String::can_make_external(
                    Local::<String>::arrow(&raw const v8_str_thin),
                    StringEncoding::ONE_BYTE_ENCODING
                ),
                c"v8_str_thin->CanMakeExternal(v8::String::Encoding::ONE_BYTE_ENCODING)"
            );
            check!(
                String::make_external_isolate_external_one_byte_string_resource(
                    Local::<String>::arrow(&raw const v8_str_thin),
                    v8_isolate,
                    state.res_thin.get() as *mut ExternalOneByteStringResource
                ),
                c"v8_str_thin->MakeExternal(v8_isolate, state.res_thin.get())"
            );
            UniquePtrRegress577353387OneByteResource::release(&raw mut state.res_thin);
            String::internalize_string(Local::<String>::arrow(&raw const v8_str_seq_to_thin), v8_isolate);
            String::internalize_string(Local::<String>::arrow(&raw const v8_str_ext_to_thin), v8_isolate);
            String::internalize_string(Local::<String>::arrow(&raw const v8_str_ext_miss), v8_isolate);
            check!(is_thin_string_heap_object(str_seq_to_thin.deref().base), c"IsThinString(*str_seq_to_thin)");
            check!(
                is_thin_string_heap_object(
                    Utils::open_direct_handle_string(Local::<String>::deref(&raw const v8_str_ext_to_thin))
                        .deref()
                        .base
                ),
                c"IsThinString(*v8::Utils::OpenDirectHandle(*v8_str_ext_to_thin))"
            );
            check!(
                is_thin_string_heap_object(
                    Utils::open_direct_handle_string(Local::<String>::deref(&raw const v8_str_ext_miss)).deref().base
                ),
                c"IsThinString(*v8::Utils::OpenDirectHandle(*v8_str_ext_miss))"
            );
            {
                rt::object!(
                    no_stack_scanning =
                        DisableConservativeStackScanningScopeForTesting::construct(Isolate::heap(isolate))
                );
                invoke_memory_reducing_major_gcs(isolate);
                Heap::ensure_sweeping_completed(
                    Isolate::heap(isolate),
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

pub static RUN_WASM_MODULE_TEST_REGRESS577353387_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_module_test_regress577353387_test_test_info() {
    *RUN_WASM_MODULE_TEST_REGRESS577353387_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmModuleTestRegress577353387Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmModuleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Regress577353387".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    535,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                535,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                535,
            ),
            UniquePtrRunWasmModuleTestRegress577353387Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmModuleTestRegress577353387Test>>(TestFactoryImplVtable::<RunWasmModuleTestRegress577353387Test>::new_run_wasm_module_test_regress577353387_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmModuleTestRegress577353387Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_MODULE_TEST_REGRESS577353387_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Regression test for https://crbug.com/577353387: API interrupts firing at a
        // Wasm loop stack check must not externalize strings in place or transition
        // strings to ThinStrings while hoisted string_prepare_for_get_code_unit pointers
        // remain live across loop back edges.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: RunWasmModuleTestRegress577353387TestVtable {
        destroy: RunWasmModuleTestRegress577353387Test::destroy,
        delete: |p0| unsafe {
            RunWasmModuleTestRegress577353387Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmModuleTestRegress577353387Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTestRunWasmModuleMemoryGrowInIfTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmModuleTestRunWasmModuleMemoryGrowInIfTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let sigs = rt::room!(TestSignatures);
            rt::object!(allocator = AccountingAllocator::construct());
            rt::object!(zone = Zone::construct(allocator, c"TestBody".as_ptr()));
            let builder = Zone::make_zone::<WasmModuleBuilder>(zone, zone);
            WasmModuleBuilder::add_memory(builder, 16);
            let f = WasmModuleBuilder::add_function(builder, TestSignatures::i_v());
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
            WasmFunctionBuilder::emit_code_str(f, &raw mut code as *const u8, size_of::<[u8; 24]>() as u32);
            WasmFunctionBuilder::emit(f, EXPR_END);
            test_module(zone, builder, 12);
        }
        cleanup(WasmExecutionTestBase::init_isolate_once());
    }
}

pub static RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_MEMORY_GROW_IN_IF_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_module_test_run_wasm_module_memory_grow_in_if_test_test_info() {
    *RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_MEMORY_GROW_IN_IF_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmModuleTestRunWasmModuleMemoryGrowInIfTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmModuleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_WasmModule_MemoryGrowInIf".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    800,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                800,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                800,
            ),
            UniquePtrRunWasmModuleTestRunWasmModuleMemoryGrowInIfTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmModuleTestRunWasmModuleMemoryGrowInIfTest>>(TestFactoryImplVtable::<RunWasmModuleTestRunWasmModuleMemoryGrowInIfTest>::new_run_wasm_module_test_run_wasm_module_memory_grow_in_if_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmModuleTestRunWasmModuleMemoryGrowInIfTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_MEMORY_GROW_IN_IF_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: RunWasmModuleTestRunWasmModuleMemoryGrowInIfTestVtable {
        destroy: RunWasmModuleTestRunWasmModuleMemoryGrowInIfTest::destroy,
        delete: |p0| unsafe {
            RunWasmModuleTestRunWasmModuleMemoryGrowInIfTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmModuleTestRunWasmModuleMemoryGrowInIfTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTestRunWasmModuleGrowMemOobOffsetTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmModuleTestRunWasmModuleGrowMemOobOffsetTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            // Initial memory size = 16 + memory_grow(10)
            let value: i32 = 0xACED;
            let sigs = rt::room!(TestSignatures);
            rt::object!(allocator = AccountingAllocator::construct());
            rt::object!(zone = Zone::construct(allocator, c"TestBody".as_ptr()));
            let builder = Zone::make_zone::<WasmModuleBuilder>(zone, zone);
            let f = WasmModuleBuilder::add_function(builder, TestSignatures::i_v());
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
            WasmFunctionBuilder::emit_code_str(f, &raw mut code as *const u8, size_of::<[u8; 19]>() as u32);
            WasmFunctionBuilder::emit(f, EXPR_END);
            test_module_exception(zone, builder);
        }
        cleanup(WasmExecutionTestBase::init_isolate_once());
    }
}

pub static RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GROW_MEM_OOB_OFFSET_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_module_test_run_wasm_module_grow_mem_oob_offset_test_test_info() {
    *RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GROW_MEM_OOB_OFFSET_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmModuleTestRunWasmModuleGrowMemOobOffsetTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmModuleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_WasmModule_GrowMemOobOffset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    817,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                817,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                817,
            ),
            UniquePtrRunWasmModuleTestRunWasmModuleGrowMemOobOffsetTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmModuleTestRunWasmModuleGrowMemOobOffsetTest>>(TestFactoryImplVtable::<RunWasmModuleTestRunWasmModuleGrowMemOobOffsetTest>::new_run_wasm_module_test_run_wasm_module_grow_mem_oob_offset_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const PAGE_SIZE: i32 = 0x10000;

/// Initial memory size = 16 + memory_grow(10)
pub const TEST_BODY_INDEX: i32 = PAGE_SIZE * 17 + 4;

impl RunWasmModuleTestRunWasmModuleGrowMemOobOffsetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GROW_MEM_OOB_OFFSET_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: RunWasmModuleTestRunWasmModuleGrowMemOobOffsetTestVtable {
        destroy: RunWasmModuleTestRunWasmModuleGrowMemOobOffsetTest::destroy,
        delete: |p0| unsafe {
            RunWasmModuleTestRunWasmModuleGrowMemOobOffsetTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmModuleTestRunWasmModuleGrowMemOobOffsetTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTestRunWasmModuleGrowMemOobFixedIndexTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmModuleTestRunWasmModuleGrowMemOobFixedIndexTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            // Initial memory size = 16 + memory_grow(10)
            let value: i32 = 0xACED;
            let sigs = rt::room!(TestSignatures);
            let isolate = WasmExecutionTestBase::init_isolate_once();
            rt::object!(zone = Zone::construct(Isolate::allocator(isolate), c"TestBody".as_ptr()));
            let builder = Zone::make_zone::<WasmModuleBuilder>(zone, zone);
            WasmModuleBuilder::add_memory(builder, 16);
            let f = WasmModuleBuilder::add_function(builder, TestSignatures::i_i());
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
            WasmFunctionBuilder::emit_code_str(f, &raw mut code as *const u8, size_of::<[u8; 29]>() as u32);
            WasmFunctionBuilder::emit(f, EXPR_END);
            let _scope = rt::scoped(HandleScope::new(isolate));
            let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE);
            WasmModuleBuilder::write_to(builder, &raw mut buffer);
            rt::object!(thrower = ErrorThrower::construct(isolate, c"Test".as_ptr()));
            let instance = compile_and_instantiate_for_testing(
                isolate,
                thrower,
                vector_of_ref::<ZoneBuffer, Vector<u8>, *mut u8>(&raw mut buffer).to_u8_vector(),
            )
            .to_handle_checked();
            // Initial memory size is 16 pages, should trap till index > mem_size on
            // consecutive GrowMem calls
            for i in 1..5u32 {
                let mut params: [DirectHandle<Object>; 1] = [DirectHandle::<Object>::from_direct_handle_smi(
                    direct_handle_tagged::<TaggedSmi, Smi>(Smi::from_int(i as i32), isolate),
                )];
                rt::object!(try_catch = TryCatch::construct(isolate as *mut v8_isolate::Isolate));
                call_wasm_function_for_testing(
                    isolate,
                    instance,
                    c"main".as_ptr(),
                    array_vector::<DirectHandle<Object>, 1>(&raw mut params).to_object_direct_handle_vector(),
                    std::ptr::null_mut::<UniquePtrI8ArrayConst>(),
                );
                check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
                Isolate::clear_exception(isolate);
            }
            let mut params: [DirectHandle<Object>; 1] = [DirectHandle::<Object>::from_direct_handle_smi(
                direct_handle_tagged::<TaggedSmi, Smi>(Smi::from_int(1), isolate),
            )];
            let result = call_wasm_function_for_testing(
                isolate,
                instance,
                c"main".as_ptr(),
                array_vector::<DirectHandle<Object>, 1>(&raw mut params).to_object_direct_handle_vector(),
                std::ptr::null_mut::<UniquePtrI8ArrayConst>(),
            );
            check_eq!(0xACED, result, c"0xACED == result");
        }
        cleanup(WasmExecutionTestBase::init_isolate_once());
    }
}

pub static RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GROW_MEM_OOB_FIXED_INDEX_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_module_test_run_wasm_module_grow_mem_oob_fixed_index_test_test_info() {
    *RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GROW_MEM_OOB_FIXED_INDEX_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmModuleTestRunWasmModuleGrowMemOobFixedIndexTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmModuleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_WasmModule_GrowMemOobFixedIndex".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    839,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                839,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                839,
            ),
            UniquePtrRunWasmModuleTestRunWasmModuleGrowMemOobFixedIndexTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmModuleTestRunWasmModuleGrowMemOobFixedIndexTest>>(TestFactoryImplVtable::<RunWasmModuleTestRunWasmModuleGrowMemOobFixedIndexTest>::new_run_wasm_module_test_run_wasm_module_grow_mem_oob_fixed_index_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const TEST_BODY_PAGE_SIZE: i32 = 0x10000;

/// Initial memory size = 16 + memory_grow(10)
pub const RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GROW_MEM_OOB_FIXED_INDEX_TEST_TEST_BODY_INDEX: i32 =
    TEST_BODY_PAGE_SIZE * 26 + 4;

impl RunWasmModuleTestRunWasmModuleGrowMemOobFixedIndexTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GROW_MEM_OOB_FIXED_INDEX_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: RunWasmModuleTestRunWasmModuleGrowMemOobFixedIndexTestVtable {
        destroy: RunWasmModuleTestRunWasmModuleGrowMemOobFixedIndexTest::destroy,
        delete: |p0| unsafe {
            RunWasmModuleTestRunWasmModuleGrowMemOobFixedIndexTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmModuleTestRunWasmModuleGrowMemOobFixedIndexTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTestRunWasmModuleGrowMemOobVariableIndexTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmModuleTestRunWasmModuleGrowMemOobVariableIndexTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let value: i32 = 0xACED;
            let sigs = rt::room!(TestSignatures);
            let isolate = WasmExecutionTestBase::init_isolate_once();
            rt::object!(allocator = AccountingAllocator::construct());
            rt::object!(zone = Zone::construct(allocator, c"TestBody".as_ptr()));
            let builder = Zone::make_zone::<WasmModuleBuilder>(zone, zone);
            WasmModuleBuilder::add_memory(builder, 16);
            let f = WasmModuleBuilder::add_function(builder, TestSignatures::i_i());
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
            WasmFunctionBuilder::emit_code_str(f, &raw mut code as *const u8, size_of::<[u8; 21]>() as u32);
            WasmFunctionBuilder::emit(f, EXPR_END);
            let _scope = rt::scoped(HandleScope::new(isolate));
            let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE);
            WasmModuleBuilder::write_to(builder, &raw mut buffer);
            rt::object!(thrower = ErrorThrower::construct(isolate, c"Test".as_ptr()));
            let instance = compile_and_instantiate_for_testing(
                isolate,
                thrower,
                vector_of_ref::<ZoneBuffer, Vector<u8>, *mut u8>(&raw mut buffer).to_u8_vector(),
            )
            .to_handle_checked();
            // Initial memory size is 16 pages, should trap till index > mem_size on
            // consecutive GrowMem calls
            for i in 1..5i32 {
                let mut params: [DirectHandle<Object>; 1] = [DirectHandle::<Object>::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(Smi::from_int((16 + i) * RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GROW_MEM_OOB_VARIABLE_INDEX_TEST_TEST_BODY_PAGE_SIZE - 3), isolate))];
                rt::object!(try_catch = TryCatch::construct(isolate as *mut v8_isolate::Isolate));
                call_wasm_function_for_testing(
                    isolate,
                    instance,
                    c"main".as_ptr(),
                    array_vector::<DirectHandle<Object>, 1>(&raw mut params).to_object_direct_handle_vector(),
                    std::ptr::null_mut::<UniquePtrI8ArrayConst>(),
                );
                check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
                Isolate::clear_exception(isolate);
            }
            for i in 1..5i32 {
                let mut params: [DirectHandle<Object>; 1] = [DirectHandle::<Object>::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(Smi::from_int((20 + i) * RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GROW_MEM_OOB_VARIABLE_INDEX_TEST_TEST_BODY_PAGE_SIZE - 4), isolate))];
                let result = call_wasm_function_for_testing(
                    isolate,
                    instance,
                    c"main".as_ptr(),
                    array_vector::<DirectHandle<Object>, 1>(&raw mut params).to_object_direct_handle_vector(),
                    std::ptr::null_mut::<UniquePtrI8ArrayConst>(),
                );
                check_eq!(0xACED, result, c"0xACED == result");
            }
            rt::object!(try_catch = TryCatch::construct(isolate as *mut v8_isolate::Isolate));
            let mut params: [DirectHandle<Object>; 1] =
                [DirectHandle::<Object>::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(
                    Smi::from_int(
                        25 * RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GROW_MEM_OOB_VARIABLE_INDEX_TEST_TEST_BODY_PAGE_SIZE,
                    ),
                    isolate,
                ))];
            call_wasm_function_for_testing(
                isolate,
                instance,
                c"main".as_ptr(),
                array_vector::<DirectHandle<Object>, 1>(&raw mut params).to_object_direct_handle_vector(),
                std::ptr::null_mut::<UniquePtrI8ArrayConst>(),
            );
            check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
            Isolate::clear_exception(isolate);
        }
        cleanup(WasmExecutionTestBase::init_isolate_once());
    }
}

pub static RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GROW_MEM_OOB_VARIABLE_INDEX_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_module_test_run_wasm_module_grow_mem_oob_variable_index_test_test_info() {
    *RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GROW_MEM_OOB_VARIABLE_INDEX_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmModuleTestRunWasmModuleGrowMemOobVariableIndexTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmModuleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_WasmModule_GrowMemOobVariableIndex".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    889,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                889,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                889,
            ),
            UniquePtrRunWasmModuleTestRunWasmModuleGrowMemOobVariableIndexTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RunWasmModuleTestRunWasmModuleGrowMemOobVariableIndexTest>,
                >(TestFactoryImplVtable::<
                    RunWasmModuleTestRunWasmModuleGrowMemOobVariableIndexTest,
                >::new_run_wasm_module_test_run_wasm_module_grow_mem_oob_variable_index_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GROW_MEM_OOB_VARIABLE_INDEX_TEST_TEST_BODY_PAGE_SIZE: i32 = 0x10000;

impl RunWasmModuleTestRunWasmModuleGrowMemOobVariableIndexTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GROW_MEM_OOB_VARIABLE_INDEX_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: RunWasmModuleTestRunWasmModuleGrowMemOobVariableIndexTestVtable {
        destroy: RunWasmModuleTestRunWasmModuleGrowMemOobVariableIndexTest::destroy,
        delete: |p0| unsafe {
            RunWasmModuleTestRunWasmModuleGrowMemOobVariableIndexTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmModuleTestRunWasmModuleGrowMemOobVariableIndexTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTestRunWasmModuleGlobalInitTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmModuleTestRunWasmModuleGlobalInitTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::object!(allocator = AccountingAllocator::construct());
            rt::object!(zone = Zone::construct(allocator, c"TestBody".as_ptr()));
            let sigs = rt::room!(TestSignatures);
            let builder = Zone::make_zone::<WasmModuleBuilder>(zone, zone);
            let global1 =
                WasmModuleBuilder::add_global(builder, WASM_I32.to_value_type(), false, WasmInitExpr::new(777777));
            let global2 =
                WasmModuleBuilder::add_global(builder, WASM_I32.to_value_type(), false, WasmInitExpr::new(222222));
            let f1 = WasmModuleBuilder::add_function(builder, TestSignatures::i_v());
            let mut code: [u8; 5] =
                [EXPR_GLOBAL_GET as u8, global1 as u8, EXPR_GLOBAL_GET as u8, global2 as u8, EXPR_I32_ADD as u8];
            WasmFunctionBuilder::emit_code_str(f1, &raw mut code as *const u8, size_of::<[u8; 5]>() as u32);
            WasmFunctionBuilder::emit(f1, EXPR_END);
            export_as_main(f1);
            test_module(zone, builder, 999999);
        }
        cleanup(WasmExecutionTestBase::init_isolate_once());
    }
}

pub static RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GLOBAL_INIT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_module_test_run_wasm_module_global_init_test_test_info() {
    *RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GLOBAL_INIT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmModuleTestRunWasmModuleGlobalInitTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmModuleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_WasmModule_Global_init".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    949,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                949,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                949,
            ),
            UniquePtrRunWasmModuleTestRunWasmModuleGlobalInitTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmModuleTestRunWasmModuleGlobalInitTest>>(TestFactoryImplVtable::<RunWasmModuleTestRunWasmModuleGlobalInitTest>::new_run_wasm_module_test_run_wasm_module_global_init_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmModuleTestRunWasmModuleGlobalInitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GLOBAL_INIT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: RunWasmModuleTestRunWasmModuleGlobalInitTestVtable {
        destroy: RunWasmModuleTestRunWasmModuleGlobalInitTest::destroy,
        delete: |p0| unsafe {
            RunWasmModuleTestRunWasmModuleGlobalInitTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmModuleTestRunWasmModuleGlobalInitTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_wasm_module_global_init_test_f64(type_: ValueType, expected: f64) {
    {
        rt::object!(allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(allocator, c"RunWasmModuleGlobalInitTest".as_ptr()));
        let mut types: [ValueType; 1] = [type_];
        let sig = Signature::<ValueType>::new(1, 0, &raw mut types as *const ValueType);
        for padding in 0..5i32 {
            // Test with a simple initializer
            let builder = Zone::make_zone::<WasmModuleBuilder>(zone, zone);
            for i in 0..padding {
                // pad global before
                WasmModuleBuilder::add_global(builder, WASM_I32.to_value_type(), false, WasmInitExpr::new(i + 20000));
            }
            let global = WasmModuleBuilder::add_global(builder, type_, false, WasmInitExpr::from_f64(expected));
            for i in 0..padding {
                // pad global after
                WasmModuleBuilder::add_global(builder, WASM_I32.to_value_type(), false, WasmInitExpr::new(i + 30000));
            }
            let f1 = WasmModuleBuilder::add_function(builder, &raw const sig);
            let mut code: [u8; 2] = [EXPR_GLOBAL_GET as u8, global as u8];
            emit_code_with_end!(f1, &raw mut code as *const u8);
            export_as_main(f1);
            test_module(zone, builder, rt::f64_to_i32(expected));
        }
    }
    cleanup(WasmExecutionTestBase::init_isolate_once());
}

pub unsafe fn run_wasm_module_global_init_test_f32(type_: ValueType, expected: f32) {
    {
        rt::object!(allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(allocator, c"RunWasmModuleGlobalInitTest".as_ptr()));
        let mut types: [ValueType; 1] = [type_];
        let sig = Signature::<ValueType>::new(1, 0, &raw mut types as *const ValueType);
        for padding in 0..5i32 {
            // Test with a simple initializer
            let builder = Zone::make_zone::<WasmModuleBuilder>(zone, zone);
            for i in 0..padding {
                // pad global before
                WasmModuleBuilder::add_global(builder, WASM_I32.to_value_type(), false, WasmInitExpr::new(i + 20000));
            }
            let global = WasmModuleBuilder::add_global(builder, type_, false, WasmInitExpr::from_f32(expected));
            for i in 0..padding {
                // pad global after
                WasmModuleBuilder::add_global(builder, WASM_I32.to_value_type(), false, WasmInitExpr::new(i + 30000));
            }
            let f1 = WasmModuleBuilder::add_function(builder, &raw const sig);
            let mut code: [u8; 2] = [EXPR_GLOBAL_GET as u8, global as u8];
            emit_code_with_end!(f1, &raw mut code as *const u8);
            export_as_main(f1);
            test_module(zone, builder, rt::f32_to_i32(expected));
        }
    }
    cleanup(WasmExecutionTestBase::init_isolate_once());
}

pub unsafe fn run_wasm_module_global_init_test_i32(type_: ValueType, expected: i32) {
    {
        rt::object!(allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(allocator, c"RunWasmModuleGlobalInitTest".as_ptr()));
        let mut types: [ValueType; 1] = [type_];
        let sig = Signature::<ValueType>::new(1, 0, &raw mut types as *const ValueType);
        for padding in 0..5i32 {
            // Test with a simple initializer
            let builder = Zone::make_zone::<WasmModuleBuilder>(zone, zone);
            for i in 0..padding {
                // pad global before
                WasmModuleBuilder::add_global(builder, WASM_I32.to_value_type(), false, WasmInitExpr::new(i + 20000));
            }
            let global = WasmModuleBuilder::add_global(builder, type_, false, WasmInitExpr::new(expected));
            for i in 0..padding {
                // pad global after
                WasmModuleBuilder::add_global(builder, WASM_I32.to_value_type(), false, WasmInitExpr::new(i + 30000));
            }
            let f1 = WasmModuleBuilder::add_function(builder, &raw const sig);
            let mut code: [u8; 2] = [EXPR_GLOBAL_GET as u8, global as u8];
            emit_code_with_end!(f1, &raw mut code as *const u8);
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

impl RunWasmModuleTestRunWasmModuleGlobalI32Test {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_module_global_init_test_i32(WASM_I32.to_value_type(), -983489);
        run_wasm_module_global_init_test_i32(WASM_I32.to_value_type(), 11223344);
    }
}

pub static RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GLOBAL_I32_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_module_test_run_wasm_module_global_i32_test_test_info() {
    *RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GLOBAL_I32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmModuleTestRunWasmModuleGlobalI32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmModuleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_WasmModule_Global_i32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1001,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                1001,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                1001,
            ),
            UniquePtrRunWasmModuleTestRunWasmModuleGlobalI32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmModuleTestRunWasmModuleGlobalI32Test>>(TestFactoryImplVtable::<RunWasmModuleTestRunWasmModuleGlobalI32Test>::new_run_wasm_module_test_run_wasm_module_global_i32_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmModuleTestRunWasmModuleGlobalI32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GLOBAL_I32_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: RunWasmModuleTestRunWasmModuleGlobalI32TestVtable {
        destroy: RunWasmModuleTestRunWasmModuleGlobalI32Test::destroy,
        delete: |p0| unsafe {
            RunWasmModuleTestRunWasmModuleGlobalI32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmModuleTestRunWasmModuleGlobalI32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTestRunWasmModuleGlobalF32Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmModuleTestRunWasmModuleGlobalF32Test {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_module_global_init_test_f32(WASM_F32.to_value_type(), -983.9);
        run_wasm_module_global_init_test_f32(WASM_F32.to_value_type(), 1122.99);
    }
}

pub static RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GLOBAL_F32_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_module_test_run_wasm_module_global_f32_test_test_info() {
    *RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GLOBAL_F32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmModuleTestRunWasmModuleGlobalF32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmModuleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_WasmModule_Global_f32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1006,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                1006,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                1006,
            ),
            UniquePtrRunWasmModuleTestRunWasmModuleGlobalF32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmModuleTestRunWasmModuleGlobalF32Test>>(TestFactoryImplVtable::<RunWasmModuleTestRunWasmModuleGlobalF32Test>::new_run_wasm_module_test_run_wasm_module_global_f32_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmModuleTestRunWasmModuleGlobalF32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GLOBAL_F32_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: RunWasmModuleTestRunWasmModuleGlobalF32TestVtable {
        destroy: RunWasmModuleTestRunWasmModuleGlobalF32Test::destroy,
        delete: |p0| unsafe {
            RunWasmModuleTestRunWasmModuleGlobalF32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmModuleTestRunWasmModuleGlobalF32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTestRunWasmModuleGlobalF64Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmModuleTestRunWasmModuleGlobalF64Test {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_module_global_init_test_f64(WASM_F64.to_value_type(), -833.9);
        run_wasm_module_global_init_test_f64(WASM_F64.to_value_type(), 86374.25);
    }
}

pub static RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GLOBAL_F64_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_module_test_run_wasm_module_global_f64_test_test_info() {
    *RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GLOBAL_F64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmModuleTestRunWasmModuleGlobalF64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmModuleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Run_WasmModule_Global_f64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1011,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                1011,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                1011,
            ),
            UniquePtrRunWasmModuleTestRunWasmModuleGlobalF64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmModuleTestRunWasmModuleGlobalF64Test>>(TestFactoryImplVtable::<RunWasmModuleTestRunWasmModuleGlobalF64Test>::new_run_wasm_module_test_run_wasm_module_global_f64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmModuleTestRunWasmModuleGlobalF64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_MODULE_TEST_RUN_WASM_MODULE_GLOBAL_F64_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: RunWasmModuleTestRunWasmModuleGlobalF64TestVtable {
        destroy: RunWasmModuleTestRunWasmModuleGlobalF64Test::destroy,
        delete: |p0| unsafe {
            RunWasmModuleTestRunWasmModuleGlobalF64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmModuleTestRunWasmModuleGlobalF64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTestInitDataAtTheUpperLimitTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmModuleTestInitDataAtTheUpperLimitTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let isolate = WasmExecutionTestBase::init_isolate_once();
            let _scope = rt::scoped(HandleScope::new(isolate));
            rt::object!(thrower = ErrorThrower::construct(isolate, c"Run_WasmModule_InitDataAtTheUpperLimit".as_ptr()));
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
            compile_and_instantiate_for_testing(isolate, thrower, vector_of_array_2::<u8, 25>(&raw const data));
            if ErrorThrower::error(thrower) {
                print(ErrorThrower::reify(thrower).deref().base.base);
                fatal!(c"compile or instantiate error");
            }
        }
        cleanup(WasmExecutionTestBase::init_isolate_once());
    }
}

pub static RUN_WASM_MODULE_TEST_INIT_DATA_AT_THE_UPPER_LIMIT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_module_test_init_data_at_the_upper_limit_test_test_info() {
    *RUN_WASM_MODULE_TEST_INIT_DATA_AT_THE_UPPER_LIMIT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmModuleTestInitDataAtTheUpperLimitTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmModuleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InitDataAtTheUpperLimit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1016,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                1016,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                1016,
            ),
            UniquePtrRunWasmModuleTestInitDataAtTheUpperLimitTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmModuleTestInitDataAtTheUpperLimitTest>>(TestFactoryImplVtable::<RunWasmModuleTestInitDataAtTheUpperLimitTest>::new_run_wasm_module_test_init_data_at_the_upper_limit_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmModuleTestInitDataAtTheUpperLimitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_MODULE_TEST_INIT_DATA_AT_THE_UPPER_LIMIT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: RunWasmModuleTestInitDataAtTheUpperLimitTestVtable {
        destroy: RunWasmModuleTestInitDataAtTheUpperLimitTest::destroy,
        delete: |p0| unsafe {
            RunWasmModuleTestInitDataAtTheUpperLimitTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmModuleTestInitDataAtTheUpperLimitTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTestEmptyMemoryNonEmptyDataSegmentTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmModuleTestEmptyMemoryNonEmptyDataSegmentTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let isolate = WasmExecutionTestBase::init_isolate_once();
            let _scope = rt::scoped(HandleScope::new(isolate));
            rt::object!(thrower = ErrorThrower::construct(isolate, c"Run_WasmModule_InitDataAtTheUpperLimit".as_ptr()));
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
            compile_and_instantiate_for_testing(isolate, thrower, vector_of_array_2::<u8, 23>(&raw const data));
            // It should not be possible to instantiate this module.
            check!(ErrorThrower::error(thrower), c"thrower.error()");
        }
        cleanup(WasmExecutionTestBase::init_isolate_once());
    }
}

pub static RUN_WASM_MODULE_TEST_EMPTY_MEMORY_NON_EMPTY_DATA_SEGMENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_module_test_empty_memory_non_empty_data_segment_test_test_info() {
    *RUN_WASM_MODULE_TEST_EMPTY_MEMORY_NON_EMPTY_DATA_SEGMENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmModuleTestEmptyMemoryNonEmptyDataSegmentTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmModuleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EmptyMemoryNonEmptyDataSegment".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1050,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                1050,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                1050,
            ),
            UniquePtrRunWasmModuleTestEmptyMemoryNonEmptyDataSegmentTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmModuleTestEmptyMemoryNonEmptyDataSegmentTest>>(TestFactoryImplVtable::<RunWasmModuleTestEmptyMemoryNonEmptyDataSegmentTest>::new_run_wasm_module_test_empty_memory_non_empty_data_segment_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmModuleTestEmptyMemoryNonEmptyDataSegmentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_MODULE_TEST_EMPTY_MEMORY_NON_EMPTY_DATA_SEGMENT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: RunWasmModuleTestEmptyMemoryNonEmptyDataSegmentTestVtable {
        destroy: RunWasmModuleTestEmptyMemoryNonEmptyDataSegmentTest::destroy,
        delete: |p0| unsafe {
            RunWasmModuleTestEmptyMemoryNonEmptyDataSegmentTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmModuleTestEmptyMemoryNonEmptyDataSegmentTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTestEmptyMemoryEmptyDataSegmentTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmModuleTestEmptyMemoryEmptyDataSegmentTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let isolate = WasmExecutionTestBase::init_isolate_once();
            let _scope = rt::scoped(HandleScope::new(isolate));
            rt::object!(thrower = ErrorThrower::construct(isolate, c"Run_WasmModule_InitDataAtTheUpperLimit".as_ptr()));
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
            compile_and_instantiate_for_testing(isolate, thrower, vector_of_array_2::<u8, 22>(&raw const data));
            // It should be possible to instantiate this module.
            check!(!ErrorThrower::error(thrower), c"!thrower.error()");
        }
        cleanup(WasmExecutionTestBase::init_isolate_once());
    }
}

pub static RUN_WASM_MODULE_TEST_EMPTY_MEMORY_EMPTY_DATA_SEGMENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_module_test_empty_memory_empty_data_segment_test_test_info() {
    *RUN_WASM_MODULE_TEST_EMPTY_MEMORY_EMPTY_DATA_SEGMENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmModuleTestEmptyMemoryEmptyDataSegmentTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmModuleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EmptyMemoryEmptyDataSegment".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1082,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                1082,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                1082,
            ),
            UniquePtrRunWasmModuleTestEmptyMemoryEmptyDataSegmentTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmModuleTestEmptyMemoryEmptyDataSegmentTest>>(TestFactoryImplVtable::<RunWasmModuleTestEmptyMemoryEmptyDataSegmentTest>::new_run_wasm_module_test_empty_memory_empty_data_segment_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmModuleTestEmptyMemoryEmptyDataSegmentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_MODULE_TEST_EMPTY_MEMORY_EMPTY_DATA_SEGMENT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: RunWasmModuleTestEmptyMemoryEmptyDataSegmentTestVtable {
        destroy: RunWasmModuleTestEmptyMemoryEmptyDataSegmentTest::destroy,
        delete: |p0| unsafe {
            RunWasmModuleTestEmptyMemoryEmptyDataSegmentTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmModuleTestEmptyMemoryEmptyDataSegmentTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn test_failed_instantiation(module_bytes: ConstVector<u8>, scenario: *const i8) {
    let isolate = WasmExecutionTestBase::current_i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(thrower = ErrorThrower::construct(isolate, scenario));
    let module_object = compile_for_testing(isolate, thrower, module_bytes).to_handle_checked();
    let memory_object = WasmMemoryObject::make_i32(
        isolate,
        1,
        WasmMemoryObject::NO_MAXIMUM,
        StrongAlias::<SharedFlagTag, bool>::from_move(false),
        AddressType::I32,
        MaybeDirectHandle::<Map>::new(),
    )
    .to_handle_checked();
    let ffi = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
        Isolate::factory(isolate),
        DirectHandle::<JSFunction>::from_handle(Isolate::object_function(isolate)),
        AllocationType::Young,
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    ));
    let mod_ = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
        Isolate::factory(isolate),
        DirectHandle::<JSFunction>::from_handle(Isolate::object_function(isolate)),
        AllocationType::Young,
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    ));
    let m = DirectHandle::<string::String>::from_handle(Factory::internalize_utf8_string(
        Isolate::factory(isolate),
        basic_string_view::<i8, CharTraitsI8> { __data: c"m".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    ));
    JSObject::add_property(
        isolate,
        mod_,
        DirectHandle::<Name>::from_direct_handle(m),
        DirectHandle::<Object>::from_direct_handle_wasm_memory_object(memory_object),
        NONE,
    );
    JSObject::add_property(
        isolate,
        ffi,
        DirectHandle::<Name>::from_direct_handle(m),
        DirectHandle::<Object>::from_direct_handle_js_object(mod_),
        NONE,
    );
    let maybe_instance = WasmEngine::sync_instantiate(
        get_wasm_engine(),
        isolate,
        thrower,
        module_object,
        MaybeDirectHandle::<JSReceiver>::from_direct_handle_js_object(ffi),
        MaybeDirectHandle::<Map>::new(),
    );
    check!(maybe_instance.is_null(), c"maybe_instance.is_null()");
    check!(ErrorThrower::error(thrower), c"thrower.error()");
    // Failed instantiation in build_phase1 must not register the instance in
    // any lists.
    check_eq_2!(
        0,
        *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::length(
            Script::wasm_weak_instance_list(WasmModuleObject::script(module_object.arrow().arrow().arrow()).arrow())
                .arrow()
        )),
        c"0u == module_object->script()->wasm_weak_instance_list()->length().value()"
    );
    check_eq_2!(
        0,
        *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::length(
            WasmMemoryObject::instances(memory_object.arrow().arrow().arrow()).arrow()
        )),
        c"0u == memory_object->instances()->length().value()"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmModuleTestFailedInitGlobalsAndTablesUnpublishesInstanceTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmModuleTestFailedInitGlobalsAndTablesUnpublishesInstanceTest {
    pub unsafe fn test_body(this: *mut Self) {
        WasmExecutionTestBase::init_isolate_once();
        // 1. Trapping constant expression in InitGlobals() (global 0 traps with
        // WasmTrapArrayTooLarge, leaving global 1 uninitialized).
        test_failed_instantiation(vector_of_array_2::<u8, 45>(TEST_BODY_DATA1.p()), c"FailedInitGlobals".as_ptr());
        // 2. Trapping constant expression in SetTableInitialValues() (table 0 traps
        // with WasmTrapArrayTooLarge, leaving non-nullable table 1 uninitialized).
        test_failed_instantiation(
            vector_of_array_2::<u8, 61>(TEST_BODY_DATA2.p()),
            c"FailedSetTableInitialValues".as_ptr(),
        );
        cleanup(WasmExecutionTestBase::init_isolate_once());
    }
}

pub static RUN_WASM_MODULE_TEST_FAILED_INIT_GLOBALS_AND_TABLES_UNPUBLISHES_INSTANCE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_module_test_failed_init_globals_and_tables_unpublishes_instance_test_test_info() {
    *RUN_WASM_MODULE_TEST_FAILED_INIT_GLOBALS_AND_TABLES_UNPUBLISHES_INSTANCE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmModuleTestFailedInitGlobalsAndTablesUnpublishesInstanceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmModuleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FailedInitGlobalsAndTablesUnpublishesInstance".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1145,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                1145,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-module-unittest.cc".as_ptr(),
                1145,
            ),
            UniquePtrRunWasmModuleTestFailedInitGlobalsAndTablesUnpublishesInstanceTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmModuleTestFailedInitGlobalsAndTablesUnpublishesInstanceTest>>(TestFactoryImplVtable::<RunWasmModuleTestFailedInitGlobalsAndTablesUnpublishesInstanceTest>::new_run_wasm_module_test_failed_init_globals_and_tables_unpublishes_instance_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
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
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_MODULE_TEST_FAILED_INIT_GLOBALS_AND_TABLES_UNPUBLISHES_INSTANCE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: RunWasmModuleTestFailedInitGlobalsAndTablesUnpublishesInstanceTestVtable {
        destroy: RunWasmModuleTestFailedInitGlobalsAndTablesUnpublishesInstanceTest::destroy,
        delete: |p0| unsafe {
            RunWasmModuleTestFailedInitGlobalsAndTablesUnpublishesInstanceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmModuleTestFailedInitGlobalsAndTablesUnpublishesInstanceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
