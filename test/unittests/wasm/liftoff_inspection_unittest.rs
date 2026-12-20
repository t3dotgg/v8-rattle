// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/liftoff-inspection-unittest.cc

use crate::lib::__algorithm::copy::__Cr_copy_T_T_T_128_abaf9;
use crate::lib::__algorithm::equal::equal_T_T_T_T_fn_290;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_2bc9_12bc9, __Cr_unique_ptr_a417_ca417, make_unique_T_712, unique_ptr_18a4, unique_ptr_21d3,
    unique_ptr_25c2, unique_ptr_3269, unique_ptr_4d37, unique_ptr_8696, unique_ptr_98fc, unique_ptr_9c89,
    unique_ptr_DebugSideTable, unique_ptr_afac, unique_ptr_b325, unique_ptr_bb3b, unique_ptr_d9ee,
};
use crate::lib::__vector::vector::{__Cr_vector_Value_ee7f6, vector_DebugSideTableEntry, vector_WasmFunction, vector_i32};
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::basic_string;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::base::vector::{
    VectorOf_265, base_VectorOf_T_256_c0fd9, base_VectorOf_T_usize_249_a1b3f, base_Vector_d161b,
};
use crate::src::codegen::signature::Signature;
use crate::src::copies::base::logging::CmpEQImpl_isize_isize;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::HandleScope;
use crate::src::wasm::baseline::liftoff_compiler::{
    ExecuteLiftoffCompilation, GenerateLiftoffDebugSideTable, LiftoffOptions, location_kind_for_deopt,
};
use crate::src::wasm::compilation_environment::CompilationEnv;
use crate::src::wasm::function_body_decoder::FunctionBody;
use crate::src::wasm::function_compiler::WasmCompilationResult;
use crate::src::wasm::value_type::{ValueType, ValueTypeBase, kWasmAnyRef, kWasmFuncRef, kWasmI32, kWasmI32_};
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode, WasmCodeRefScope};
use crate::src::wasm::wasm_constants::kVoidCode;
use crate::src::wasm::wasm_debug::{DebugSideTable, DebugSideTable_Entry, DebugSideTable_Entry_Value};
use crate::src::wasm::wasm_features::WasmDetectedFeatures;
use crate::src::wasm::wasm_objects::WasmTrustedInstanceData;
use crate::src::wasm::wasm_opcodes::{
    kExprBrIf, kExprCallFunction, kExprCallIndirect, kExprCatchAll, kExprDrop, kExprEnd, kExprI32Add, kExprI32Const,
    kExprI32DivS, kExprLocalGet, kExprLocalSet, kExprLoop, kExprThrow, kExprTry,
};
use crate::src::wasm::wasm_tier::{kForDebugging, kNotForDebugging};
use crate::src::zone::zone::Zone;
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::common::wasm::wasm_macro_gen::ToByte;
use crate::test_::common::wasm::wasm_run_utils::{
    ManuallyImportedJSFunction, TestingModuleBuilder, WasmFunctionCompiler, WasmRunnerBase, test_execution_tier,
};
use crate::test_::unittests::copies::src::base::logging::{
    CmpEQImpl_4c22, CmpEQImpl_9569, CmpEQImpl_Vector_u8_ref_Vector_u8_ref, CmpEQImpl_acac,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_WasmExecutionTestBase;
use crate::test_::unittests::wasm::wasm_runner::WasmExecutionTestBase;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffCompileEnvironment {
    pub isolate_: *mut Isolate,
    pub handle_scope_: HandleScope,
    pub zone_: Zone,
    /// wasm_runner_ is used to build actual code objects needed to request lazy
    /// generation of debug side tables.
    pub wasm_runner_: WasmRunnerBase,
    pub code_ref_scope_: WasmCodeRefScope,
}

impl rt::Destroy for LiftoffCompileEnvironment {
    #[inline(always)]
    unsafe fn destroy(this: *mut LiftoffCompileEnvironment) { LiftoffCompileEnvironment::dtor(this) }
}

impl LiftoffCompileEnvironment {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WasmCodeRefScope::dtor(&raw mut (*this).code_ref_scope_);
        WasmRunnerBase::dtor(&raw mut (*this).wasm_runner_);
        Zone::dtor(&raw mut (*this).zone_);
        HandleScope::dtor(&raw mut (*this).handle_scope_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).isolate_ = WasmExecutionTestBase::InitIsolateOnce();
        (*this).handle_scope_ = HandleScope::new((*this).isolate_);
        Zone::ctor(&raw mut (*this).zone_, Isolate::allocator((*this).isolate_), c"LiftoffCompileEnvironment".as_ptr());
        WasmRunnerBase::ctor(
            &raw mut (*this).wasm_runner_,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            test_execution_tier::kLiftoff,
            0,
            (*this).isolate_,
        );
        WasmCodeRefScope::ctor(&raw mut (*this).code_ref_scope_);
        // Add a table of length 1, for indirect calls.
        TestingModuleBuilder::AddIndirectFunctionTable(
            WasmRunnerBase::builder(&raw mut (*this).wasm_runner_),
            std::ptr::null::<u16>(),
            1,
            kWasmFuncRef.base.to_ValueType(),
        );
        // Set tiered down such that we generate debugging code.
        TestingModuleBuilder::SetDebugState(WasmRunnerBase::builder(&raw mut (*this).wasm_runner_));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffCompileEnvironment_TestFunction {
    pub code: *mut WasmCode,
    pub body: FunctionBody,
}

impl LiftoffCompileEnvironment {
    #[inline]
    pub unsafe fn CheckDeterministicCompilation(
        this: *mut Self,
        return_types: initializer_list<ValueType>,
        param_types: initializer_list<ValueType>,
        raw_function_bytes: initializer_list<u8>,
    ) {
        let test_func = Self::AddFunction(this, return_types, param_types, raw_function_bytes);
        // Now compile the function with Liftoff two times.
        let native_module = WasmTrustedInstanceData::native_module(
            TestingModuleBuilder::trusted_instance_data(WasmRunnerBase::builder(&raw mut (*this).wasm_runner_))
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow(),
        );
        let mut env = CompilationEnv::ForModule(native_module);
        let _env = rt::guard(&raw mut env);
        let mut detected1 = WasmDetectedFeatures::new();
        let mut detected2 = WasmDetectedFeatures::new();
        rt::local!(result1, WasmCompilationResult);
        ExecuteLiftoffCompilation(
            result1,
            &raw mut env,
            &raw const test_func.body,
            &LiftoffOptions {
                func_index: WasmCode::index(test_func.code),
                for_debugging: kNotForDebugging,
                counter_updates: NativeModule::counter_updates(native_module),
                detected_features: &raw mut detected1,
                breakpoints: base_Vector_d161b::<i32>::new(),
                dead_breakpoints: base_Vector_d161b::<i32>::new(),
                debug_sidetable: std::ptr::null_mut::<unique_ptr_DebugSideTable>(),
                max_steps: std::ptr::null_mut::<i32>(),
                deopt_info_bytecode_offset: u32::MAX,
                deopt_location_kind: location_kind_for_deopt::kNone,
            },
        );
        let _result1 = rt::guard(result1);
        rt::local!(result2, WasmCompilationResult);
        ExecuteLiftoffCompilation(
            result2,
            &raw mut env,
            &raw const test_func.body,
            &LiftoffOptions {
                func_index: WasmCode::index(test_func.code),
                for_debugging: kNotForDebugging,
                counter_updates: NativeModule::counter_updates(native_module),
                detected_features: &raw mut detected2,
                breakpoints: base_Vector_d161b::<i32>::new(),
                dead_breakpoints: base_Vector_d161b::<i32>::new(),
                debug_sidetable: std::ptr::null_mut::<unique_ptr_DebugSideTable>(),
                max_steps: std::ptr::null_mut::<i32>(),
                deopt_info_bytecode_offset: u32::MAX,
                deopt_location_kind: location_kind_for_deopt::kNone,
            },
        );
        let _result2 = rt::guard(result2);
        rt::check!(WasmCompilationResult::succeeded(result1), V8_Fatal, c"result1.succeeded()");
        rt::check!(WasmCompilationResult::succeeded(result2), V8_Fatal, c"result2.succeeded()");
        // Check that the generated code matches.
        let code1 = base_VectorOf_T_usize_249_a1b3f::<u8>(
            (*result1).code_desc.buffer,
            (*result1).code_desc.instr_size as usize,
        );
        let code2 = base_VectorOf_T_usize_249_a1b3f::<u8>(
            (*result2).code_desc.buffer,
            (*result2).code_desc.instr_size as usize,
        );
        let _cmp = CmpEQImpl_Vector_u8_ref_Vector_u8_ref(code1, code2);
        rt::check!(_cmp, V8_Fatal, c"code1 == code2");
        let _cmp = CmpEQImpl_9569(detected1, detected2);
        rt::check!(_cmp, V8_Fatal, c"detected1 == detected2");
    }

    #[inline]
    pub unsafe fn GenerateDebugSideTable(
        this: *mut Self,
        return_types: initializer_list<ValueType>,
        param_types: initializer_list<ValueType>,
        raw_function_bytes: initializer_list<u8>,
        breakpoints: *mut vector_i32,
    ) -> unique_ptr_DebugSideTable {
        let test_func = Self::AddFunction(this, return_types, param_types, raw_function_bytes);
        let native_module = WasmTrustedInstanceData::native_module(
            TestingModuleBuilder::trusted_instance_data(WasmRunnerBase::builder(&raw mut (*this).wasm_runner_))
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow(),
        );
        let mut env = CompilationEnv::ForModule(native_module);
        let _env = rt::guard(&raw mut env);
        let mut debug_side_table_via_compilation = unique_ptr_DebugSideTable::new_157();
        let _debug_side_table_via_compilation = rt::guard(&raw mut debug_side_table_via_compilation);
        rt::local!(result, WasmCompilationResult);
        ExecuteLiftoffCompilation(
            result,
            &raw mut env,
            &raw const test_func.body,
            &LiftoffOptions {
                func_index: 0,
                for_debugging: kForDebugging,
                counter_updates: NativeModule::counter_updates(native_module),
                detected_features: std::ptr::null_mut::<WasmDetectedFeatures>(),
                breakpoints: base_VectorOf_T_256_c0fd9::<i32>(breakpoints).to_Vector_const_i32_i32(),
                dead_breakpoints: base_Vector_d161b::<i32>::new(),
                debug_sidetable: &raw mut debug_side_table_via_compilation,
                max_steps: std::ptr::null_mut::<i32>(),
                deopt_info_bytecode_offset: u32::MAX,
                deopt_location_kind: location_kind_for_deopt::kNone,
            },
        );
        let _result = rt::guard(result);
        rt::check!(WasmCompilationResult::succeeded(result), V8_Fatal, c"result.succeeded()");
        // If there are no breakpoint, then {ExecuteLiftoffCompilation} should
        // provide the same debug side table.
        if vector_i32::empty(breakpoints) {
            let mut debug_side_table = GenerateLiftoffDebugSideTable(test_func.code);
            let _debug_side_table = rt::guard(&raw mut debug_side_table);
            Self::CheckTableEquals(debug_side_table.op_deref(), debug_side_table_via_compilation.op_deref());
        }
        core::mem::forget(_debug_side_table_via_compilation);
        debug_side_table_via_compilation
    }

    #[inline]
    pub unsafe fn builder(this: *mut Self) -> *mut TestingModuleBuilder {
        WasmRunnerBase::builder(&raw mut (*this).wasm_runner_)
    }

    #[inline]
    pub unsafe fn CheckTableEquals(a: *const DebugSideTable, b: *const DebugSideTable) {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(DebugSideTable::num_locals(a), DebugSideTable::num_locals(b));
        rt::check!(_cmp, V8_Fatal, c"a.num_locals() == b.num_locals()");
        let _cmp = CmpEQImpl_isize_isize(
            DebugSideTable::entries(a).base_size_const_75224(),
            DebugSideTable::entries(b).base_size_const_75224(),
        );
        rt::check!(_cmp, V8_Fatal, c"a.entries().size() == b.entries().size()");
        rt::check!(equal_T_T_T_T_fn_290::<DebugSideTable_Entry>(DebugSideTable::entries(a).base_begin_const_9c209(), DebugSideTable::entries(a).base_end_const_3780d(), DebugSideTable::entries(b).base_begin_const_9c209(), DebugSideTable::entries(b).base_end_const_3780d(), Some(Self::CheckEntryEquals)), V8_Fatal, c"std::equal(a.entries().begin(), a.entries().end(), b.entries().begin(), b.entries().end(), &CheckEntryEquals)");
    }

    #[inline]
    pub unsafe fn CheckEntryEquals(a: *const DebugSideTable_Entry, b: *const DebugSideTable_Entry) -> bool {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(DebugSideTable_Entry::pc_offset(a), DebugSideTable_Entry::pc_offset(b));
        rt::check!(_cmp, V8_Fatal, c"a.pc_offset() == b.pc_offset()");
        let _cmp =
            base_CmpEQImpl_T_T_424_52daf(DebugSideTable_Entry::stack_height(a), DebugSideTable_Entry::stack_height(b));
        rt::check!(_cmp, V8_Fatal, c"a.stack_height() == b.stack_height()");
        let _cmp = CmpEQImpl_acac(DebugSideTable_Entry::changed_values(a), DebugSideTable_Entry::changed_values(b));
        rt::check!(_cmp, V8_Fatal, c"a.changed_values() == b.changed_values()");
        true
    }

    #[inline]
    pub unsafe fn AddSig(
        this: *mut Self,
        return_types: initializer_list<ValueType>,
        param_types: initializer_list<ValueType>,
    ) -> *mut Signature<ValueType> {
        let storage = Zone::internal_AllocateArray_usize_115_76b27::<ValueType>(
            &raw mut (*this).zone_,
            return_types.size().wrapping_add(param_types.size()),
        );
        __Cr_copy_T_T_T_128_abaf9::<ValueType>(return_types.begin(), return_types.end(), storage);
        __Cr_copy_T_T_T_128_abaf9::<ValueType>(
            param_types.begin(),
            param_types.end(),
            storage.add(return_types.size()),
        );
        let sig = Zone::internal_New_T_102_41a51::<Signature<ValueType>>(
            &raw mut (*this).zone_,
            Signature::<ValueType>::new(return_types.size(), param_types.size(), storage),
        );
        sig
    }

    #[inline]
    pub unsafe fn AddFunction(
        this: *mut Self,
        return_types: initializer_list<ValueType>,
        param_types: initializer_list<ValueType>,
        function_bytes: initializer_list<u8>,
    ) -> LiftoffCompileEnvironment_TestFunction {
        let sig = Self::AddSig(this, return_types, param_types);
        // Compile the function so we can get the WasmCode* which is later used to
        // generate the debug side table lazily.
        let func_compiler = WasmRunnerBase::NewFunction(&raw mut (*this).wasm_runner_, sig, c"f".as_ptr());
        WasmFunctionCompiler::Build(func_compiler, VectorOf_265::<u8>(function_bytes));
        let code = TestingModuleBuilder::GetFunctionCode(
            WasmRunnerBase::builder(&raw mut (*this).wasm_runner_),
            WasmFunctionCompiler::function_index(func_compiler),
        );
        // Get the wire bytes created by the function compiler (including locals
        // declaration and the trailing "end" opcode).
        let native_module = WasmCode::native_module(code);
        let function = vector_WasmFunction::op_index_const(
            &raw const (*NativeModule::module(native_module)).functions,
            WasmCode::index(code) as usize,
        );
        let function_wire_bytes = NativeModule::wire_bytes(native_module)
            .SubVector((*function).code.offset() as usize, (*function).code.end_offset() as usize);
        let body = FunctionBody::new(sig, 0, function_wire_bytes.begin(), function_wire_bytes.end());
        LiftoffCompileEnvironment_TestFunction { code, body }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugSideTableEntry {
    pub stack_height: i32,
    pub changed_values: __Cr_vector_Value_ee7f6,
}

impl rt::Destroy for DebugSideTableEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut DebugSideTableEntry) { DebugSideTableEntry::dtor(this) }
}

impl DebugSideTableEntry {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            stack_height: (*p1).stack_height,
            changed_values: __Cr_vector_Value_ee7f6::__Cr_new_T_8c437(&raw mut (*p1).changed_values),
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        (*this).stack_height = (*p1).stack_height;
        __Cr_vector_Value_ee7f6::__Cr_ctor_T_b7b0f(&raw mut (*this).changed_values, &raw const (*p1).changed_values);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_vector_Value_ee7f6::__Cr_dtor_6810b(&raw mut (*this).changed_values); }

    /// Construct via vector or implicitly via initializer list.
    #[inline]
    pub unsafe fn new_i32(stack_height: i32, changed_values: *mut __Cr_vector_Value_ee7f6) -> Self {
        Self { stack_height, changed_values: __Cr_vector_Value_ee7f6::__Cr_new_T_8c437(changed_values) }
    }

    #[inline]
    pub unsafe fn ctor_i32(
        this: *mut Self,
        stack_height: i32,
        changed_values: initializer_list<DebugSideTable_Entry_Value>,
    ) {
        (*this).stack_height = stack_height;
        __Cr_vector_Value_ee7f6::__Cr_ctor_T_494ed(&raw mut (*this).changed_values, changed_values);
    }

    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        (*this).stack_height == (*other).stack_height
            && equal_T_T_T_T_fn_290::<DebugSideTable_Entry_Value>(
                __Cr_vector_Value_ee7f6::begin_const(&raw const (*this).changed_values),
                __Cr_vector_Value_ee7f6::end_const(&raw const (*this).changed_values),
                __Cr_vector_Value_ee7f6::begin_const(&raw const (*other).changed_values),
                __Cr_vector_Value_ee7f6::end_const(&raw const (*other).changed_values),
                Some(Self::CheckValueEquals),
            )
    }

    /// Check for equality, but ignore exact register and stack offset.
    #[inline]
    pub unsafe fn CheckValueEquals(a: *const DebugSideTable_Entry_Value, b: *const DebugSideTable_Entry_Value) -> bool {
        (*a).index == (*b).index
            && (*a).type_.op_eq((*b).type_)
            && (*a).storage == (*b).storage
            && ((*a).storage != DebugSideTable_Entry::kConstant || (*a).i32_const == (*b).i32_const)
    }
}

/// Named constructors to make the tests more readable.
pub unsafe fn Constant(index: i32, type_: ValueType, constant: i32) -> DebugSideTable_Entry_Value {
    let mut value = DebugSideTable_Entry_Value::new();
    value.index = index;
    value.type_ = type_;
    value.storage = DebugSideTable_Entry::kConstant;
    value.i32_const = constant;
    value
}

pub unsafe fn Register(index: i32, type_: ValueType) -> DebugSideTable_Entry_Value {
    let mut value = DebugSideTable_Entry_Value::new();
    value.index = index;
    value.type_ = type_;
    value.storage = DebugSideTable_Entry::kRegister;
    value
}

pub unsafe fn Stack(index: i32, type_: ValueType) -> DebugSideTable_Entry_Value {
    let mut value = DebugSideTable_Entry_Value::new();
    value.index = index;
    value.type_ = type_;
    value.storage = DebugSideTable_Entry::kStack;
    value
}

pub unsafe fn CheckDebugSideTable(
    expected_entries: *mut vector_DebugSideTableEntry,
    debug_side_table: *const DebugSideTable,
) {
    let mut entries = vector_DebugSideTableEntry::new();
    let _entries = rt::guard(&raw mut entries);
    let range_1 = DebugSideTable::entries(debug_side_table);
    for entry in rt::each(range_1.base_begin_const_9c209().__i_, range_1.base_end_const_3780d().__i_) {
        {
            rt::temp!(t_1, __Cr_vector_Value_ee7f6);
            vector_DebugSideTableEntry::emplace_back_i32_vector_Value(
                &raw mut entries,
                &mut DebugSideTable_Entry::stack_height(entry),
                {
                    __Cr_vector_Value_ee7f6::__Cr_ctor_T_T_211_ffbdf(
                        t_1.p(),
                        DebugSideTable_Entry::changed_values(entry).begin(),
                        DebugSideTable_Entry::changed_values(entry).end(),
                    );
                    t_1.live()
                },
            );
        }
    }
    let _cmp = CmpEQImpl_4c22(expected_entries, &raw const entries);
    rt::check!(_cmp, V8_Fatal, c"expected_entries == entries");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTest_Liftoff_deterministic_simple_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTest_Liftoff_deterministic_simple_Test_vtable {
    pub destroy: unsafe fn(*mut LiftoffInspectionTest_Liftoff_deterministic_simple_Test),
    pub delete: unsafe fn(*mut LiftoffInspectionTest_Liftoff_deterministic_simple_Test),
    pub SetUp: unsafe fn(*mut LiftoffInspectionTest_Liftoff_deterministic_simple_Test),
    pub TearDown: unsafe fn(*mut LiftoffInspectionTest_Liftoff_deterministic_simple_Test),
    pub TestBody: unsafe fn(*mut LiftoffInspectionTest_Liftoff_deterministic_simple_Test),
    pub Setup: unsafe fn(
        *mut LiftoffInspectionTest_Liftoff_deterministic_simple_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LiftoffInspectionTest_Liftoff_deterministic_simple_Test_VTABLE: rt::Const<(
    rt::VTable<LiftoffInspectionTest_Liftoff_deterministic_simple_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiftoffInspectionTest_Liftoff_deterministic_simple_Test_vtable {
        destroy: LiftoffInspectionTest_Liftoff_deterministic_simple_Test::dtor,
        delete: |p0| unsafe {
            LiftoffInspectionTest_Liftoff_deterministic_simple_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LiftoffInspectionTest_Liftoff_deterministic_simple_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LiftoffInspectionTest_Liftoff_deterministic_simple_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const LiftoffInspectionTest_Liftoff_deterministic_simple_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(env, LiftoffCompileEnvironment);
        LiftoffCompileEnvironment::ctor(env);
        let _env = rt::guard(env);
        LiftoffCompileEnvironment::CheckDeterministicCompilation(
            env,
            initializer_list::<ValueType> {
                __begin_: &[kWasmI32.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
                __size_: 1,
            },
            initializer_list::<ValueType> {
                __begin_: &[kWasmI32.to_ValueType(), kWasmI32.to_ValueType()] as *const [ValueType; 2]
                    as *const ValueType,
                __size_: 2,
            },
            initializer_list::<u8> {
                __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, kExprI32Add as u8] as *const [u8; 5]
                    as *const u8,
                __size_: 5,
            },
        );
    }
}

pub static LiftoffInspectionTest_Liftoff_deterministic_simple_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LiftoffInspectionTest_Liftoff_deterministic_simple_Test_test_info_() {
    *LiftoffInspectionTest_Liftoff_deterministic_simple_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d9ee);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LiftoffInspectionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Liftoff_deterministic_simple".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    268,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                268,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                268,
            ),
            unique_ptr_d9ee::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LiftoffInspectionTest_Liftoff_deterministic_simple_Test>>(
                    TestFactoryImpl::<LiftoffInspectionTest_Liftoff_deterministic_simple_Test>::internal_new_35df6(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiftoffInspectionTest_Liftoff_deterministic_simple_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTest_Liftoff_deterministic_call_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTest_Liftoff_deterministic_call_Test_vtable {
    pub destroy: unsafe fn(*mut LiftoffInspectionTest_Liftoff_deterministic_call_Test),
    pub delete: unsafe fn(*mut LiftoffInspectionTest_Liftoff_deterministic_call_Test),
    pub SetUp: unsafe fn(*mut LiftoffInspectionTest_Liftoff_deterministic_call_Test),
    pub TearDown: unsafe fn(*mut LiftoffInspectionTest_Liftoff_deterministic_call_Test),
    pub TestBody: unsafe fn(*mut LiftoffInspectionTest_Liftoff_deterministic_call_Test),
    pub Setup: unsafe fn(
        *mut LiftoffInspectionTest_Liftoff_deterministic_call_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LiftoffInspectionTest_Liftoff_deterministic_call_Test_VTABLE: rt::Const<(
    rt::VTable<LiftoffInspectionTest_Liftoff_deterministic_call_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiftoffInspectionTest_Liftoff_deterministic_call_Test_vtable {
        destroy: LiftoffInspectionTest_Liftoff_deterministic_call_Test::dtor,
        delete: |p0| unsafe {
            LiftoffInspectionTest_Liftoff_deterministic_call_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LiftoffInspectionTest_Liftoff_deterministic_call_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LiftoffInspectionTest_Liftoff_deterministic_call_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const LiftoffInspectionTest_Liftoff_deterministic_call_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(env, LiftoffCompileEnvironment);
        LiftoffCompileEnvironment::ctor(env);
        let _env = rt::guard(env);
        LiftoffCompileEnvironment::CheckDeterministicCompilation(
            env,
            initializer_list::<ValueType> {
                __begin_: &[kWasmI32.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
                __size_: 1,
            },
            initializer_list::<ValueType> {
                __begin_: &[kWasmI32.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
                __size_: 1,
            },
            initializer_list::<u8> {
                __begin_: &[
                    kExprLocalGet as u8,
                    0,
                    kExprCallFunction as u8,
                    0,
                    kExprLocalGet as u8,
                    0,
                    kExprI32Add as u8,
                ] as *const [u8; 7] as *const u8,
                __size_: 7,
            },
        );
    }
}

pub static LiftoffInspectionTest_Liftoff_deterministic_call_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LiftoffInspectionTest_Liftoff_deterministic_call_Test_test_info_() {
    *LiftoffInspectionTest_Liftoff_deterministic_call_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_2bc9_12bc9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LiftoffInspectionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Liftoff_deterministic_call".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    275,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                275,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                275,
            ),
            __Cr_unique_ptr_2bc9_12bc9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LiftoffInspectionTest_Liftoff_deterministic_call_Test>>(
                    TestFactoryImpl::<LiftoffInspectionTest_Liftoff_deterministic_call_Test>::internal_new_2b7dd(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiftoffInspectionTest_Liftoff_deterministic_call_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTest_Liftoff_deterministic_indirect_call_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTest_Liftoff_deterministic_indirect_call_Test_vtable {
    pub destroy: unsafe fn(*mut LiftoffInspectionTest_Liftoff_deterministic_indirect_call_Test),
    pub delete: unsafe fn(*mut LiftoffInspectionTest_Liftoff_deterministic_indirect_call_Test),
    pub SetUp: unsafe fn(*mut LiftoffInspectionTest_Liftoff_deterministic_indirect_call_Test),
    pub TearDown: unsafe fn(*mut LiftoffInspectionTest_Liftoff_deterministic_indirect_call_Test),
    pub TestBody: unsafe fn(*mut LiftoffInspectionTest_Liftoff_deterministic_indirect_call_Test),
    pub Setup: unsafe fn(
        *mut LiftoffInspectionTest_Liftoff_deterministic_indirect_call_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LiftoffInspectionTest_Liftoff_deterministic_indirect_call_Test_VTABLE: rt::Const<(
    rt::VTable<LiftoffInspectionTest_Liftoff_deterministic_indirect_call_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiftoffInspectionTest_Liftoff_deterministic_indirect_call_Test_vtable {
        destroy: LiftoffInspectionTest_Liftoff_deterministic_indirect_call_Test::dtor,
        delete: |p0| unsafe {
            LiftoffInspectionTest_Liftoff_deterministic_indirect_call_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LiftoffInspectionTest_Liftoff_deterministic_indirect_call_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LiftoffInspectionTest_Liftoff_deterministic_indirect_call_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const LiftoffInspectionTest_Liftoff_deterministic_indirect_call_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(env, LiftoffCompileEnvironment);
        LiftoffCompileEnvironment::ctor(env);
        let _env = rt::guard(env);
        LiftoffCompileEnvironment::CheckDeterministicCompilation(
            env,
            initializer_list::<ValueType> {
                __begin_: &[kWasmI32.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
                __size_: 1,
            },
            initializer_list::<ValueType> {
                __begin_: &[kWasmI32.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
                __size_: 1,
            },
            initializer_list::<u8> {
                __begin_: &[
                    kExprLocalGet as u8,
                    0,
                    kExprI32Const as u8,
                    47 & (1u8 << 7).wrapping_sub(1),
                    kExprCallIndirect as u8,
                    ToByte(0),
                    0,
                    kExprLocalGet as u8,
                    0,
                    kExprI32Add as u8,
                ] as *const [u8; 10] as *const u8,
                __size_: 10,
            },
        );
    }
}

pub static LiftoffInspectionTest_Liftoff_deterministic_indirect_call_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LiftoffInspectionTest_Liftoff_deterministic_indirect_call_Test_test_info_() {
    *LiftoffInspectionTest_Liftoff_deterministic_indirect_call_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_afac);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LiftoffInspectionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Liftoff_deterministic_indirect_call".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    283,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                283,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                283,
            ),
            unique_ptr_afac::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<LiftoffInspectionTest_Liftoff_deterministic_indirect_call_Test>,
                >(TestFactoryImpl::<
                    LiftoffInspectionTest_Liftoff_deterministic_indirect_call_Test,
                >::internal_new_b0123());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiftoffInspectionTest_Liftoff_deterministic_indirect_call_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTest_Liftoff_deterministic_loop_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTest_Liftoff_deterministic_loop_Test_vtable {
    pub destroy: unsafe fn(*mut LiftoffInspectionTest_Liftoff_deterministic_loop_Test),
    pub delete: unsafe fn(*mut LiftoffInspectionTest_Liftoff_deterministic_loop_Test),
    pub SetUp: unsafe fn(*mut LiftoffInspectionTest_Liftoff_deterministic_loop_Test),
    pub TearDown: unsafe fn(*mut LiftoffInspectionTest_Liftoff_deterministic_loop_Test),
    pub TestBody: unsafe fn(*mut LiftoffInspectionTest_Liftoff_deterministic_loop_Test),
    pub Setup: unsafe fn(
        *mut LiftoffInspectionTest_Liftoff_deterministic_loop_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LiftoffInspectionTest_Liftoff_deterministic_loop_Test_VTABLE: rt::Const<(
    rt::VTable<LiftoffInspectionTest_Liftoff_deterministic_loop_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiftoffInspectionTest_Liftoff_deterministic_loop_Test_vtable {
        destroy: LiftoffInspectionTest_Liftoff_deterministic_loop_Test::dtor,
        delete: |p0| unsafe {
            LiftoffInspectionTest_Liftoff_deterministic_loop_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LiftoffInspectionTest_Liftoff_deterministic_loop_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LiftoffInspectionTest_Liftoff_deterministic_loop_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const LiftoffInspectionTest_Liftoff_deterministic_loop_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(env, LiftoffCompileEnvironment);
        LiftoffCompileEnvironment::ctor(env);
        let _env = rt::guard(env);
        LiftoffCompileEnvironment::CheckDeterministicCompilation(
            env,
            initializer_list::<ValueType> {
                __begin_: &[kWasmI32.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
                __size_: 1,
            },
            initializer_list::<ValueType> {
                __begin_: &[kWasmI32.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
                __size_: 1,
            },
            initializer_list::<u8> {
                __begin_: &[
                    kExprLoop as u8,
                    kVoidCode,
                    kExprLocalGet as u8,
                    0,
                    kExprBrIf as u8,
                    0,
                    kExprEnd as u8,
                    kExprLocalGet as u8,
                    0,
                ] as *const [u8; 9] as *const u8,
                __size_: 9,
            },
        );
    }
}

pub static LiftoffInspectionTest_Liftoff_deterministic_loop_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LiftoffInspectionTest_Liftoff_deterministic_loop_Test_test_info_() {
    *LiftoffInspectionTest_Liftoff_deterministic_loop_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_a417_ca417);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LiftoffInspectionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Liftoff_deterministic_loop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    291,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                291,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                291,
            ),
            __Cr_unique_ptr_a417_ca417::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LiftoffInspectionTest_Liftoff_deterministic_loop_Test>>(
                    TestFactoryImpl::<LiftoffInspectionTest_Liftoff_deterministic_loop_Test>::internal_new_2c70a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiftoffInspectionTest_Liftoff_deterministic_loop_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTest_Liftoff_deterministic_trap_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTest_Liftoff_deterministic_trap_Test_vtable {
    pub destroy: unsafe fn(*mut LiftoffInspectionTest_Liftoff_deterministic_trap_Test),
    pub delete: unsafe fn(*mut LiftoffInspectionTest_Liftoff_deterministic_trap_Test),
    pub SetUp: unsafe fn(*mut LiftoffInspectionTest_Liftoff_deterministic_trap_Test),
    pub TearDown: unsafe fn(*mut LiftoffInspectionTest_Liftoff_deterministic_trap_Test),
    pub TestBody: unsafe fn(*mut LiftoffInspectionTest_Liftoff_deterministic_trap_Test),
    pub Setup: unsafe fn(
        *mut LiftoffInspectionTest_Liftoff_deterministic_trap_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LiftoffInspectionTest_Liftoff_deterministic_trap_Test_VTABLE: rt::Const<(
    rt::VTable<LiftoffInspectionTest_Liftoff_deterministic_trap_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiftoffInspectionTest_Liftoff_deterministic_trap_Test_vtable {
        destroy: LiftoffInspectionTest_Liftoff_deterministic_trap_Test::dtor,
        delete: |p0| unsafe {
            LiftoffInspectionTest_Liftoff_deterministic_trap_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LiftoffInspectionTest_Liftoff_deterministic_trap_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LiftoffInspectionTest_Liftoff_deterministic_trap_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const LiftoffInspectionTest_Liftoff_deterministic_trap_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(env, LiftoffCompileEnvironment);
        LiftoffCompileEnvironment::ctor(env);
        let _env = rt::guard(env);
        LiftoffCompileEnvironment::CheckDeterministicCompilation(
            env,
            initializer_list::<ValueType> {
                __begin_: &[kWasmI32.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
                __size_: 1,
            },
            initializer_list::<ValueType> {
                __begin_: &[kWasmI32.to_ValueType(), kWasmI32.to_ValueType()] as *const [ValueType; 2]
                    as *const ValueType,
                __size_: 2,
            },
            initializer_list::<u8> {
                __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, kExprI32DivS as u8] as *const [u8; 5]
                    as *const u8,
                __size_: 5,
            },
        );
    }
}

pub static LiftoffInspectionTest_Liftoff_deterministic_trap_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LiftoffInspectionTest_Liftoff_deterministic_trap_Test_test_info_() {
    *LiftoffInspectionTest_Liftoff_deterministic_trap_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_25c2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LiftoffInspectionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Liftoff_deterministic_trap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    298,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                298,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                298,
            ),
            unique_ptr_25c2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LiftoffInspectionTest_Liftoff_deterministic_trap_Test>>(
                    TestFactoryImpl::<LiftoffInspectionTest_Liftoff_deterministic_trap_Test>::internal_new_cb850(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiftoffInspectionTest_Liftoff_deterministic_trap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTest_Liftoff_debug_side_table_simple_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTest_Liftoff_debug_side_table_simple_Test_vtable {
    pub destroy: unsafe fn(*mut LiftoffInspectionTest_Liftoff_debug_side_table_simple_Test),
    pub delete: unsafe fn(*mut LiftoffInspectionTest_Liftoff_debug_side_table_simple_Test),
    pub SetUp: unsafe fn(*mut LiftoffInspectionTest_Liftoff_debug_side_table_simple_Test),
    pub TearDown: unsafe fn(*mut LiftoffInspectionTest_Liftoff_debug_side_table_simple_Test),
    pub TestBody: unsafe fn(*mut LiftoffInspectionTest_Liftoff_debug_side_table_simple_Test),
    pub Setup: unsafe fn(
        *mut LiftoffInspectionTest_Liftoff_debug_side_table_simple_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LiftoffInspectionTest_Liftoff_debug_side_table_simple_Test_VTABLE: rt::Const<(
    rt::VTable<LiftoffInspectionTest_Liftoff_debug_side_table_simple_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiftoffInspectionTest_Liftoff_debug_side_table_simple_Test_vtable {
        destroy: LiftoffInspectionTest_Liftoff_debug_side_table_simple_Test::dtor,
        delete: |p0| unsafe {
            LiftoffInspectionTest_Liftoff_debug_side_table_simple_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LiftoffInspectionTest_Liftoff_debug_side_table_simple_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LiftoffInspectionTest_Liftoff_debug_side_table_simple_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const LiftoffInspectionTest_Liftoff_debug_side_table_simple_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(env, LiftoffCompileEnvironment);
        LiftoffCompileEnvironment::ctor(env);
        let _env = rt::guard(env);
        let mut debug_side_table = LiftoffCompileEnvironment::GenerateDebugSideTable(
            env,
            initializer_list::<ValueType> {
                __begin_: &[kWasmI32.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
                __size_: 1,
            },
            initializer_list::<ValueType> {
                __begin_: &[kWasmI32.to_ValueType(), kWasmI32.to_ValueType()] as *const [ValueType; 2]
                    as *const ValueType,
                __size_: 2,
            },
            initializer_list::<u8> {
                __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, kExprI32Add as u8] as *const [u8; 5]
                    as *const u8,
                __size_: 5,
            },
            &mut rt::scoped(vector_i32::new()).0,
        );
        let _debug_side_table = rt::guard(&raw mut debug_side_table);
        // function entry, locals in registers.
        // OOL stack check, locals spilled, stack still empty.
        {
            let mut t_4 = rt::room!([DebugSideTable_Entry_Value; 2]);
            let mut t_5 = rt::room!([DebugSideTable_Entry_Value; 2]);
            rt::temp!(t_2, [DebugSideTableEntry; 2]);
            rt::temp!(t_1, vector_DebugSideTableEntry);
            vector_DebugSideTableEntry::ctor_initializer_list_DebugSideTableEntry(
                t_1.p(),
                initializer_list::<DebugSideTableEntry> {
                    __begin_: {
                        let a_3 = t_2.p() as *mut DebugSideTableEntry;
                        t_4 = [Register(0, kWasmI32.to_ValueType()), Register(1, kWasmI32.to_ValueType())];
                        DebugSideTableEntry::ctor_i32(
                            a_3,
                            2,
                            initializer_list::<DebugSideTable_Entry_Value> {
                                __begin_: &raw const t_4 as *const DebugSideTable_Entry_Value,
                                __size_: 2,
                            },
                        );
                        DebugSideTableEntry::ctor_i32(
                            a_3.add(1),
                            2,
                            initializer_list::<DebugSideTable_Entry_Value> {
                                __begin_: {
                                    t_5 = [Stack(0, kWasmI32.to_ValueType()), Stack(1, kWasmI32.to_ValueType())];
                                    &raw const t_5
                                } as *const DebugSideTable_Entry_Value,
                                __size_: 2,
                            },
                        );
                        t_2.live()
                    } as *const DebugSideTableEntry,
                    __size_: 2,
                },
            );
            CheckDebugSideTable(t_1.live(), debug_side_table.get());
        }
    }
}

pub static LiftoffInspectionTest_Liftoff_debug_side_table_simple_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LiftoffInspectionTest_Liftoff_debug_side_table_simple_Test_test_info_() {
    *LiftoffInspectionTest_Liftoff_debug_side_table_simple_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9c89);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LiftoffInspectionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Liftoff_debug_side_table_simple".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    305,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                305,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                305,
            ),
            unique_ptr_9c89::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<LiftoffInspectionTest_Liftoff_debug_side_table_simple_Test>,
                >(TestFactoryImpl::<
                    LiftoffInspectionTest_Liftoff_debug_side_table_simple_Test,
                >::internal_new_bf530());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiftoffInspectionTest_Liftoff_debug_side_table_simple_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTest_Liftoff_debug_side_table_call_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTest_Liftoff_debug_side_table_call_Test_vtable {
    pub destroy: unsafe fn(*mut LiftoffInspectionTest_Liftoff_debug_side_table_call_Test),
    pub delete: unsafe fn(*mut LiftoffInspectionTest_Liftoff_debug_side_table_call_Test),
    pub SetUp: unsafe fn(*mut LiftoffInspectionTest_Liftoff_debug_side_table_call_Test),
    pub TearDown: unsafe fn(*mut LiftoffInspectionTest_Liftoff_debug_side_table_call_Test),
    pub TestBody: unsafe fn(*mut LiftoffInspectionTest_Liftoff_debug_side_table_call_Test),
    pub Setup: unsafe fn(
        *mut LiftoffInspectionTest_Liftoff_debug_side_table_call_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LiftoffInspectionTest_Liftoff_debug_side_table_call_Test_VTABLE: rt::Const<(
    rt::VTable<LiftoffInspectionTest_Liftoff_debug_side_table_call_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiftoffInspectionTest_Liftoff_debug_side_table_call_Test_vtable {
        destroy: LiftoffInspectionTest_Liftoff_debug_side_table_call_Test::dtor,
        delete: |p0| unsafe {
            LiftoffInspectionTest_Liftoff_debug_side_table_call_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LiftoffInspectionTest_Liftoff_debug_side_table_call_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LiftoffInspectionTest_Liftoff_debug_side_table_call_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const LiftoffInspectionTest_Liftoff_debug_side_table_call_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(env, LiftoffCompileEnvironment);
        LiftoffCompileEnvironment::ctor(env);
        let _env = rt::guard(env);
        let mut debug_side_table = LiftoffCompileEnvironment::GenerateDebugSideTable(
            env,
            initializer_list::<ValueType> {
                __begin_: &[kWasmI32.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
                __size_: 1,
            },
            initializer_list::<ValueType> {
                __begin_: &[kWasmI32.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
                __size_: 1,
            },
            initializer_list::<u8> {
                __begin_: &[
                    kExprLocalGet as u8,
                    0,
                    kExprCallFunction as u8,
                    0,
                    kExprLocalGet as u8,
                    0,
                    kExprI32Add as u8,
                ] as *const [u8; 7] as *const u8,
                __size_: 7,
            },
            &mut rt::scoped(vector_i32::new()).0,
        );
        let _debug_side_table = rt::guard(&raw mut debug_side_table);
        // function entry, local in register.
        // call, local spilled, stack empty.
        // OOL stack check, local spilled as before, stack empty.
        {
            let mut t_4 = rt::room!([DebugSideTable_Entry_Value; 1]);
            let mut t_5 = rt::room!([DebugSideTable_Entry_Value; 1]);
            rt::temp!(t_2, [DebugSideTableEntry; 3]);
            rt::temp!(t_1, vector_DebugSideTableEntry);
            vector_DebugSideTableEntry::ctor_initializer_list_DebugSideTableEntry(
                t_1.p(),
                initializer_list::<DebugSideTableEntry> {
                    __begin_: {
                        let a_3 = t_2.p() as *mut DebugSideTableEntry;
                        t_4 = [Register(0, kWasmI32.to_ValueType())];
                        DebugSideTableEntry::ctor_i32(
                            a_3,
                            1,
                            initializer_list::<DebugSideTable_Entry_Value> {
                                __begin_: &raw const t_4 as *const DebugSideTable_Entry_Value,
                                __size_: 1,
                            },
                        );
                        DebugSideTableEntry::ctor_i32(
                            a_3.add(1),
                            1,
                            initializer_list::<DebugSideTable_Entry_Value> {
                                __begin_: {
                                    t_5 = [Stack(0, kWasmI32.to_ValueType())];
                                    &raw const t_5
                                } as *const DebugSideTable_Entry_Value,
                                __size_: 1,
                            },
                        );
                        DebugSideTableEntry::ctor_i32(
                            a_3.add(2),
                            1,
                            initializer_list::<DebugSideTable_Entry_Value>::new(),
                        );
                        t_2.live()
                    } as *const DebugSideTableEntry,
                    __size_: 3,
                },
            );
            CheckDebugSideTable(t_1.live(), debug_side_table.get());
        }
    }
}

pub static LiftoffInspectionTest_Liftoff_debug_side_table_call_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LiftoffInspectionTest_Liftoff_debug_side_table_call_Test_test_info_() {
    *LiftoffInspectionTest_Liftoff_debug_side_table_call_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_18a4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LiftoffInspectionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Liftoff_debug_side_table_call".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    320,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                320,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                320,
            ),
            unique_ptr_18a4::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LiftoffInspectionTest_Liftoff_debug_side_table_call_Test>>(
                    TestFactoryImpl::<LiftoffInspectionTest_Liftoff_debug_side_table_call_Test>::internal_new_7bd3b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiftoffInspectionTest_Liftoff_debug_side_table_call_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTest_Liftoff_debug_side_table_call_const_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTest_Liftoff_debug_side_table_call_const_Test_vtable {
    pub destroy: unsafe fn(*mut LiftoffInspectionTest_Liftoff_debug_side_table_call_const_Test),
    pub delete: unsafe fn(*mut LiftoffInspectionTest_Liftoff_debug_side_table_call_const_Test),
    pub SetUp: unsafe fn(*mut LiftoffInspectionTest_Liftoff_debug_side_table_call_const_Test),
    pub TearDown: unsafe fn(*mut LiftoffInspectionTest_Liftoff_debug_side_table_call_const_Test),
    pub TestBody: unsafe fn(*mut LiftoffInspectionTest_Liftoff_debug_side_table_call_const_Test),
    pub Setup: unsafe fn(
        *mut LiftoffInspectionTest_Liftoff_debug_side_table_call_const_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LiftoffInspectionTest_Liftoff_debug_side_table_call_const_Test_VTABLE: rt::Const<(
    rt::VTable<LiftoffInspectionTest_Liftoff_debug_side_table_call_const_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiftoffInspectionTest_Liftoff_debug_side_table_call_const_Test_vtable {
        destroy: LiftoffInspectionTest_Liftoff_debug_side_table_call_const_Test::dtor,
        delete: |p0| unsafe {
            LiftoffInspectionTest_Liftoff_debug_side_table_call_const_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LiftoffInspectionTest_Liftoff_debug_side_table_call_const_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LiftoffInspectionTest_Liftoff_debug_side_table_call_const_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const LiftoffInspectionTest_Liftoff_debug_side_table_call_const_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(env, LiftoffCompileEnvironment);
        LiftoffCompileEnvironment::ctor(env);
        let _env = rt::guard(env);
        let kConst: i32 = 13;
        let mut debug_side_table = LiftoffCompileEnvironment::GenerateDebugSideTable(
            env,
            initializer_list::<ValueType> {
                __begin_: &[kWasmI32.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
                __size_: 1,
            },
            initializer_list::<ValueType> {
                __begin_: &[kWasmI32.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
                __size_: 1,
            },
            initializer_list::<u8> {
                __begin_: &[
                    kExprI32Const as u8,
                    13 & (1u8 << 7).wrapping_sub(1),
                    kExprLocalSet as u8,
                    0,
                    kExprLocalGet as u8,
                    0,
                    kExprCallFunction as u8,
                    0,
                    kExprLocalGet as u8,
                    0,
                    kExprI32Add as u8,
                ] as *const [u8; 11] as *const u8,
                __size_: 11,
            },
            &mut rt::scoped(vector_i32::new()).0,
        );
        let _debug_side_table = rt::guard(&raw mut debug_side_table);
        // function entry, local in register.
        // call, local is kConst.
        // OOL stack check, local spilled.
        {
            let mut t_4 = rt::room!([DebugSideTable_Entry_Value; 1]);
            let mut t_5 = rt::room!([DebugSideTable_Entry_Value; 1]);
            let mut t_6 = rt::room!([DebugSideTable_Entry_Value; 1]);
            rt::temp!(t_2, [DebugSideTableEntry; 3]);
            rt::temp!(t_1, vector_DebugSideTableEntry);
            vector_DebugSideTableEntry::ctor_initializer_list_DebugSideTableEntry(
                t_1.p(),
                initializer_list::<DebugSideTableEntry> {
                    __begin_: {
                        let a_3 = t_2.p() as *mut DebugSideTableEntry;
                        t_4 = [Register(0, kWasmI32.to_ValueType())];
                        DebugSideTableEntry::ctor_i32(
                            a_3,
                            1,
                            initializer_list::<DebugSideTable_Entry_Value> {
                                __begin_: &raw const t_4 as *const DebugSideTable_Entry_Value,
                                __size_: 1,
                            },
                        );
                        DebugSideTableEntry::ctor_i32(
                            a_3.add(1),
                            1,
                            initializer_list::<DebugSideTable_Entry_Value> {
                                __begin_: {
                                    t_5 = [Constant(0, kWasmI32.to_ValueType(), kConst)];
                                    &raw const t_5
                                } as *const DebugSideTable_Entry_Value,
                                __size_: 1,
                            },
                        );
                        DebugSideTableEntry::ctor_i32(
                            a_3.add(2),
                            1,
                            initializer_list::<DebugSideTable_Entry_Value> {
                                __begin_: {
                                    t_6 = [Stack(0, kWasmI32.to_ValueType())];
                                    &raw const t_6
                                } as *const DebugSideTable_Entry_Value,
                                __size_: 1,
                            },
                        );
                        t_2.live()
                    } as *const DebugSideTableEntry,
                    __size_: 3,
                },
            );
            CheckDebugSideTable(t_1.live(), debug_side_table.get());
        }
    }
}

pub static LiftoffInspectionTest_Liftoff_debug_side_table_call_const_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LiftoffInspectionTest_Liftoff_debug_side_table_call_const_Test_test_info_() {
    *LiftoffInspectionTest_Liftoff_debug_side_table_call_const_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b325);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LiftoffInspectionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Liftoff_debug_side_table_call_const".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    338,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                338,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                338,
            ),
            unique_ptr_b325::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<LiftoffInspectionTest_Liftoff_debug_side_table_call_const_Test>,
                >(TestFactoryImpl::<
                    LiftoffInspectionTest_Liftoff_debug_side_table_call_const_Test,
                >::internal_new_3749f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiftoffInspectionTest_Liftoff_debug_side_table_call_const_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTest_Liftoff_debug_side_table_indirect_call_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTest_Liftoff_debug_side_table_indirect_call_Test_vtable {
    pub destroy: unsafe fn(*mut LiftoffInspectionTest_Liftoff_debug_side_table_indirect_call_Test),
    pub delete: unsafe fn(*mut LiftoffInspectionTest_Liftoff_debug_side_table_indirect_call_Test),
    pub SetUp: unsafe fn(*mut LiftoffInspectionTest_Liftoff_debug_side_table_indirect_call_Test),
    pub TearDown: unsafe fn(*mut LiftoffInspectionTest_Liftoff_debug_side_table_indirect_call_Test),
    pub TestBody: unsafe fn(*mut LiftoffInspectionTest_Liftoff_debug_side_table_indirect_call_Test),
    pub Setup: unsafe fn(
        *mut LiftoffInspectionTest_Liftoff_debug_side_table_indirect_call_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LiftoffInspectionTest_Liftoff_debug_side_table_indirect_call_Test_VTABLE: rt::Const<(
    rt::VTable<LiftoffInspectionTest_Liftoff_debug_side_table_indirect_call_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiftoffInspectionTest_Liftoff_debug_side_table_indirect_call_Test_vtable {
        destroy: LiftoffInspectionTest_Liftoff_debug_side_table_indirect_call_Test::dtor,
        delete: |p0| unsafe {
            LiftoffInspectionTest_Liftoff_debug_side_table_indirect_call_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LiftoffInspectionTest_Liftoff_debug_side_table_indirect_call_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LiftoffInspectionTest_Liftoff_debug_side_table_indirect_call_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const LiftoffInspectionTest_Liftoff_debug_side_table_indirect_call_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(env, LiftoffCompileEnvironment);
        LiftoffCompileEnvironment::ctor(env);
        let _env = rt::guard(env);
        let kConst: i32 = 47;
        let mut debug_side_table = LiftoffCompileEnvironment::GenerateDebugSideTable(
            env,
            initializer_list::<ValueType> {
                __begin_: &[kWasmI32.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
                __size_: 1,
            },
            initializer_list::<ValueType> {
                __begin_: &[kWasmI32.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
                __size_: 1,
            },
            initializer_list::<u8> {
                __begin_: &[
                    kExprI32Const as u8,
                    47 & (1u8 << 7).wrapping_sub(1),
                    kExprLocalGet as u8,
                    0,
                    kExprCallIndirect as u8,
                    ToByte(0),
                    0,
                    kExprLocalGet as u8,
                    0,
                    kExprI32Add as u8,
                ] as *const [u8; 10] as *const u8,
                __size_: 10,
            },
            &mut rt::scoped(vector_i32::new()).0,
        );
        let _debug_side_table = rt::guard(&raw mut debug_side_table);
        // function entry, local in register.
        // indirect call, local spilled, stack empty.
        // OOL stack check, local still spilled.
        // OOL trap (invalid index), local 0 and stack slot 2 are in
        // registers.
        // OOL trap (null func), stack unmodified.
        // OOL trap (sig mismatch), stack unmodified.
        {
            let mut t_4 = rt::room!([DebugSideTable_Entry_Value; 1]);
            let mut t_5 = rt::room!([DebugSideTable_Entry_Value; 1]);
            let mut t_6 = rt::room!([DebugSideTable_Entry_Value; 3]);
            rt::temp!(t_2, [DebugSideTableEntry; 6]);
            rt::temp!(t_1, vector_DebugSideTableEntry);
            vector_DebugSideTableEntry::ctor_initializer_list_DebugSideTableEntry(
                t_1.p(),
                initializer_list::<DebugSideTableEntry> {
                    __begin_: {
                        let a_3 = t_2.p() as *mut DebugSideTableEntry;
                        t_4 = [Register(0, kWasmI32.to_ValueType())];
                        DebugSideTableEntry::ctor_i32(
                            a_3,
                            1,
                            initializer_list::<DebugSideTable_Entry_Value> {
                                __begin_: &raw const t_4 as *const DebugSideTable_Entry_Value,
                                __size_: 1,
                            },
                        );
                        DebugSideTableEntry::ctor_i32(
                            a_3.add(1),
                            1,
                            initializer_list::<DebugSideTable_Entry_Value> {
                                __begin_: {
                                    t_5 = [Stack(0, kWasmI32.to_ValueType())];
                                    &raw const t_5
                                } as *const DebugSideTable_Entry_Value,
                                __size_: 1,
                            },
                        );
                        DebugSideTableEntry::ctor_i32(
                            a_3.add(2),
                            1,
                            initializer_list::<DebugSideTable_Entry_Value>::new(),
                        );
                        DebugSideTableEntry::ctor_i32(
                            a_3.add(3),
                            3,
                            initializer_list::<DebugSideTable_Entry_Value> {
                                __begin_: {
                                    t_6 = [
                                        Register(0, kWasmI32.to_ValueType()),
                                        Constant(1, kWasmI32.to_ValueType(), kConst),
                                        Register(2, kWasmI32.to_ValueType()),
                                    ];
                                    &raw const t_6
                                } as *const DebugSideTable_Entry_Value,
                                __size_: 3,
                            },
                        );
                        DebugSideTableEntry::ctor_i32(
                            a_3.add(4),
                            3,
                            initializer_list::<DebugSideTable_Entry_Value>::new(),
                        );
                        DebugSideTableEntry::ctor_i32(
                            a_3.add(5),
                            3,
                            initializer_list::<DebugSideTable_Entry_Value>::new(),
                        );
                        t_2.live()
                    } as *const DebugSideTableEntry,
                    __size_: 6,
                },
            );
            CheckDebugSideTable(t_1.live(), debug_side_table.get());
        }
    }
}

pub static LiftoffInspectionTest_Liftoff_debug_side_table_indirect_call_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LiftoffInspectionTest_Liftoff_debug_side_table_indirect_call_Test_test_info_() {
    *LiftoffInspectionTest_Liftoff_debug_side_table_indirect_call_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8696);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LiftoffInspectionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Liftoff_debug_side_table_indirect_call".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    358,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                358,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                358,
            ),
            unique_ptr_8696::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<LiftoffInspectionTest_Liftoff_debug_side_table_indirect_call_Test>,
                >(TestFactoryImpl::<
                    LiftoffInspectionTest_Liftoff_debug_side_table_indirect_call_Test,
                >::internal_new_2d630());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiftoffInspectionTest_Liftoff_debug_side_table_indirect_call_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTest_Liftoff_debug_side_table_loop_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTest_Liftoff_debug_side_table_loop_Test_vtable {
    pub destroy: unsafe fn(*mut LiftoffInspectionTest_Liftoff_debug_side_table_loop_Test),
    pub delete: unsafe fn(*mut LiftoffInspectionTest_Liftoff_debug_side_table_loop_Test),
    pub SetUp: unsafe fn(*mut LiftoffInspectionTest_Liftoff_debug_side_table_loop_Test),
    pub TearDown: unsafe fn(*mut LiftoffInspectionTest_Liftoff_debug_side_table_loop_Test),
    pub TestBody: unsafe fn(*mut LiftoffInspectionTest_Liftoff_debug_side_table_loop_Test),
    pub Setup: unsafe fn(
        *mut LiftoffInspectionTest_Liftoff_debug_side_table_loop_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LiftoffInspectionTest_Liftoff_debug_side_table_loop_Test_VTABLE: rt::Const<(
    rt::VTable<LiftoffInspectionTest_Liftoff_debug_side_table_loop_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiftoffInspectionTest_Liftoff_debug_side_table_loop_Test_vtable {
        destroy: LiftoffInspectionTest_Liftoff_debug_side_table_loop_Test::dtor,
        delete: |p0| unsafe {
            LiftoffInspectionTest_Liftoff_debug_side_table_loop_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LiftoffInspectionTest_Liftoff_debug_side_table_loop_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LiftoffInspectionTest_Liftoff_debug_side_table_loop_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const LiftoffInspectionTest_Liftoff_debug_side_table_loop_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(env, LiftoffCompileEnvironment);
        LiftoffCompileEnvironment::ctor(env);
        let _env = rt::guard(env);
        let kConst: i32 = 42;
        let mut debug_side_table = LiftoffCompileEnvironment::GenerateDebugSideTable(
            env,
            initializer_list::<ValueType> {
                __begin_: &[kWasmI32.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
                __size_: 1,
            },
            initializer_list::<ValueType> {
                __begin_: &[kWasmI32.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
                __size_: 1,
            },
            initializer_list::<u8> {
                __begin_: &[
                    kExprI32Const as u8,
                    42 & (1u8 << 7).wrapping_sub(1),
                    kExprLoop as u8,
                    kVoidCode,
                    kExprLocalGet as u8,
                    0,
                    kExprBrIf as u8,
                    0,
                    kExprEnd as u8,
                ] as *const [u8; 9] as *const u8,
                __size_: 9,
            },
            &mut rt::scoped(vector_i32::new()).0,
        );
        let _debug_side_table = rt::guard(&raw mut debug_side_table);
        // function entry, local in register.
        // OOL stack check, local spilled, stack empty.
        // OOL loop stack check, local still spilled, stack has {kConst}.
        {
            let mut t_4 = rt::room!([DebugSideTable_Entry_Value; 1]);
            let mut t_5 = rt::room!([DebugSideTable_Entry_Value; 1]);
            let mut t_6 = rt::room!([DebugSideTable_Entry_Value; 1]);
            rt::temp!(t_2, [DebugSideTableEntry; 3]);
            rt::temp!(t_1, vector_DebugSideTableEntry);
            vector_DebugSideTableEntry::ctor_initializer_list_DebugSideTableEntry(
                t_1.p(),
                initializer_list::<DebugSideTableEntry> {
                    __begin_: {
                        let a_3 = t_2.p() as *mut DebugSideTableEntry;
                        t_4 = [Register(0, kWasmI32.to_ValueType())];
                        DebugSideTableEntry::ctor_i32(
                            a_3,
                            1,
                            initializer_list::<DebugSideTable_Entry_Value> {
                                __begin_: &raw const t_4 as *const DebugSideTable_Entry_Value,
                                __size_: 1,
                            },
                        );
                        DebugSideTableEntry::ctor_i32(
                            a_3.add(1),
                            1,
                            initializer_list::<DebugSideTable_Entry_Value> {
                                __begin_: {
                                    t_5 = [Stack(0, kWasmI32.to_ValueType())];
                                    &raw const t_5
                                } as *const DebugSideTable_Entry_Value,
                                __size_: 1,
                            },
                        );
                        DebugSideTableEntry::ctor_i32(
                            a_3.add(2),
                            2,
                            initializer_list::<DebugSideTable_Entry_Value> {
                                __begin_: {
                                    t_6 = [Constant(1, kWasmI32.to_ValueType(), kConst)];
                                    &raw const t_6
                                } as *const DebugSideTable_Entry_Value,
                                __size_: 1,
                            },
                        );
                        t_2.live()
                    } as *const DebugSideTableEntry,
                    __size_: 3,
                },
            );
            CheckDebugSideTable(t_1.live(), debug_side_table.get());
        }
    }
}

pub static LiftoffInspectionTest_Liftoff_debug_side_table_loop_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LiftoffInspectionTest_Liftoff_debug_side_table_loop_Test_test_info_() {
    *LiftoffInspectionTest_Liftoff_debug_side_table_loop_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3269);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LiftoffInspectionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Liftoff_debug_side_table_loop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    387,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                387,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                387,
            ),
            unique_ptr_3269::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LiftoffInspectionTest_Liftoff_debug_side_table_loop_Test>>(
                    TestFactoryImpl::<LiftoffInspectionTest_Liftoff_debug_side_table_loop_Test>::internal_new_c69d8(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiftoffInspectionTest_Liftoff_debug_side_table_loop_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTest_Liftoff_debug_side_table_trap_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTest_Liftoff_debug_side_table_trap_Test_vtable {
    pub destroy: unsafe fn(*mut LiftoffInspectionTest_Liftoff_debug_side_table_trap_Test),
    pub delete: unsafe fn(*mut LiftoffInspectionTest_Liftoff_debug_side_table_trap_Test),
    pub SetUp: unsafe fn(*mut LiftoffInspectionTest_Liftoff_debug_side_table_trap_Test),
    pub TearDown: unsafe fn(*mut LiftoffInspectionTest_Liftoff_debug_side_table_trap_Test),
    pub TestBody: unsafe fn(*mut LiftoffInspectionTest_Liftoff_debug_side_table_trap_Test),
    pub Setup: unsafe fn(
        *mut LiftoffInspectionTest_Liftoff_debug_side_table_trap_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LiftoffInspectionTest_Liftoff_debug_side_table_trap_Test_VTABLE: rt::Const<(
    rt::VTable<LiftoffInspectionTest_Liftoff_debug_side_table_trap_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiftoffInspectionTest_Liftoff_debug_side_table_trap_Test_vtable {
        destroy: LiftoffInspectionTest_Liftoff_debug_side_table_trap_Test::dtor,
        delete: |p0| unsafe {
            LiftoffInspectionTest_Liftoff_debug_side_table_trap_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LiftoffInspectionTest_Liftoff_debug_side_table_trap_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LiftoffInspectionTest_Liftoff_debug_side_table_trap_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const LiftoffInspectionTest_Liftoff_debug_side_table_trap_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(env, LiftoffCompileEnvironment);
        LiftoffCompileEnvironment::ctor(env);
        let _env = rt::guard(env);
        let mut debug_side_table = LiftoffCompileEnvironment::GenerateDebugSideTable(
            env,
            initializer_list::<ValueType> {
                __begin_: &[kWasmI32.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
                __size_: 1,
            },
            initializer_list::<ValueType> {
                __begin_: &[kWasmI32.to_ValueType(), kWasmI32.to_ValueType()] as *const [ValueType; 2]
                    as *const ValueType,
                __size_: 2,
            },
            initializer_list::<u8> {
                __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, kExprI32DivS as u8] as *const [u8; 5]
                    as *const u8,
                __size_: 5,
            },
            &mut rt::scoped(vector_i32::new()).0,
        );
        let _debug_side_table = rt::guard(&raw mut debug_side_table);
        // function entry, locals in registers.
        // OOL stack check, local spilled, stack empty.
        // OOL trap (div by zero), locals are spilled because of
        // SpillDivRegisters on x64 and ia32.
        // OOL trap (div by zero), locals back in registers.
        // OOL trap (unrepresentable), stack as before.
        {
            let mut t_4 = rt::room!([DebugSideTable_Entry_Value; 2]);
            let mut t_5 = rt::room!([DebugSideTable_Entry_Value; 2]);
            rt::temp!(t_2, [DebugSideTableEntry; 4]);
            rt::temp!(t_1, vector_DebugSideTableEntry);
            vector_DebugSideTableEntry::ctor_initializer_list_DebugSideTableEntry(
                t_1.p(),
                initializer_list::<DebugSideTableEntry> {
                    __begin_: {
                        let a_3 = t_2.p() as *mut DebugSideTableEntry;
                        t_4 = [Register(0, kWasmI32.to_ValueType()), Register(1, kWasmI32.to_ValueType())];
                        DebugSideTableEntry::ctor_i32(
                            a_3,
                            2,
                            initializer_list::<DebugSideTable_Entry_Value> {
                                __begin_: &raw const t_4 as *const DebugSideTable_Entry_Value,
                                __size_: 2,
                            },
                        );
                        DebugSideTableEntry::ctor_i32(
                            a_3.add(1),
                            2,
                            initializer_list::<DebugSideTable_Entry_Value> {
                                __begin_: {
                                    t_5 = [Stack(0, kWasmI32.to_ValueType()), Stack(1, kWasmI32.to_ValueType())];
                                    &raw const t_5
                                } as *const DebugSideTable_Entry_Value,
                                __size_: 2,
                            },
                        );
                        DebugSideTableEntry::ctor_i32(
                            a_3.add(2),
                            2,
                            initializer_list::<DebugSideTable_Entry_Value>::new(),
                        );
                        DebugSideTableEntry::ctor_i32(
                            a_3.add(3),
                            2,
                            initializer_list::<DebugSideTable_Entry_Value>::new(),
                        );
                        t_2.live()
                    } as *const DebugSideTableEntry,
                    __size_: 4,
                },
            );
            CheckDebugSideTable(t_1.live(), debug_side_table.get());
        }
    }
}

pub static LiftoffInspectionTest_Liftoff_debug_side_table_trap_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LiftoffInspectionTest_Liftoff_debug_side_table_trap_Test_test_info_() {
    *LiftoffInspectionTest_Liftoff_debug_side_table_trap_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bb3b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LiftoffInspectionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Liftoff_debug_side_table_trap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    405,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                405,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                405,
            ),
            unique_ptr_bb3b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LiftoffInspectionTest_Liftoff_debug_side_table_trap_Test>>(
                    TestFactoryImpl::<LiftoffInspectionTest_Liftoff_debug_side_table_trap_Test>::internal_new_d0d1d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiftoffInspectionTest_Liftoff_debug_side_table_trap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTest_Liftoff_breakpoint_simple_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTest_Liftoff_breakpoint_simple_Test_vtable {
    pub destroy: unsafe fn(*mut LiftoffInspectionTest_Liftoff_breakpoint_simple_Test),
    pub delete: unsafe fn(*mut LiftoffInspectionTest_Liftoff_breakpoint_simple_Test),
    pub SetUp: unsafe fn(*mut LiftoffInspectionTest_Liftoff_breakpoint_simple_Test),
    pub TearDown: unsafe fn(*mut LiftoffInspectionTest_Liftoff_breakpoint_simple_Test),
    pub TestBody: unsafe fn(*mut LiftoffInspectionTest_Liftoff_breakpoint_simple_Test),
    pub Setup:
        unsafe fn(*mut LiftoffInspectionTest_Liftoff_breakpoint_simple_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LiftoffInspectionTest_Liftoff_breakpoint_simple_Test_VTABLE: rt::Const<(
    rt::VTable<LiftoffInspectionTest_Liftoff_breakpoint_simple_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiftoffInspectionTest_Liftoff_breakpoint_simple_Test_vtable {
        destroy: LiftoffInspectionTest_Liftoff_breakpoint_simple_Test::dtor,
        delete: |p0| unsafe {
            LiftoffInspectionTest_Liftoff_breakpoint_simple_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LiftoffInspectionTest_Liftoff_breakpoint_simple_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LiftoffInspectionTest_Liftoff_breakpoint_simple_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const LiftoffInspectionTest_Liftoff_breakpoint_simple_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(env, LiftoffCompileEnvironment);
        LiftoffCompileEnvironment::ctor(env);
        let _env = rt::guard(env);
        // Set two breakpoints. At both locations, values are live in registers.
        let mut debug_side_table: unique_ptr_DebugSideTable = {
            let mut t_2 = rt::room!([i32; 2]);
            rt::temp!(t_1, vector_i32);
            LiftoffCompileEnvironment::GenerateDebugSideTable(
                env,
                initializer_list::<ValueType> {
                    __begin_: &[kWasmI32.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
                    __size_: 1,
                },
                initializer_list::<ValueType> {
                    __begin_: &[kWasmI32.to_ValueType(), kWasmI32.to_ValueType()] as *const [ValueType; 2]
                        as *const ValueType,
                    __size_: 2,
                },
                initializer_list::<u8> {
                    __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, kExprI32Add as u8] as *const [u8; 5]
                        as *const u8,
                    __size_: 5,
                },
                {
                    vector_i32::__Cr_ctor_T_494ed(
                        t_1.p(),
                        initializer_list::<i32> {
                            __begin_: {
                                t_2 = [
                                    /* break at beginning of function (first local.get) */ 1,
                                    /* break at i32.add */ 5,
                                ];
                                &raw const t_2
                            } as *const i32,
                            __size_: 2,
                        },
                    );
                    t_1.live()
                },
            )
        };
        let _debug_side_table = rt::guard(&raw mut debug_side_table);
        // First break point, locals in registers.
        // Second break point, locals unchanged, two register stack values.
        // OOL stack check, locals spilled, stack empty.
        {
            let mut t_6 = rt::room!([DebugSideTable_Entry_Value; 2]);
            let mut t_7 = rt::room!([DebugSideTable_Entry_Value; 2]);
            let mut t_8 = rt::room!([DebugSideTable_Entry_Value; 2]);
            rt::temp!(t_4, [DebugSideTableEntry; 3]);
            rt::temp!(t_3, vector_DebugSideTableEntry);
            vector_DebugSideTableEntry::ctor_initializer_list_DebugSideTableEntry(
                t_3.p(),
                initializer_list::<DebugSideTableEntry> {
                    __begin_: {
                        let a_5 = t_4.p() as *mut DebugSideTableEntry;
                        t_6 = [Register(0, kWasmI32.to_ValueType()), Register(1, kWasmI32.to_ValueType())];
                        DebugSideTableEntry::ctor_i32(
                            a_5,
                            2,
                            initializer_list::<DebugSideTable_Entry_Value> {
                                __begin_: &raw const t_6 as *const DebugSideTable_Entry_Value,
                                __size_: 2,
                            },
                        );
                        DebugSideTableEntry::ctor_i32(
                            a_5.add(1),
                            4,
                            initializer_list::<DebugSideTable_Entry_Value> {
                                __begin_: {
                                    t_7 = [Register(2, kWasmI32.to_ValueType()), Register(3, kWasmI32.to_ValueType())];
                                    &raw const t_7
                                } as *const DebugSideTable_Entry_Value,
                                __size_: 2,
                            },
                        );
                        DebugSideTableEntry::ctor_i32(
                            a_5.add(2),
                            2,
                            initializer_list::<DebugSideTable_Entry_Value> {
                                __begin_: {
                                    t_8 = [Stack(0, kWasmI32.to_ValueType()), Stack(1, kWasmI32.to_ValueType())];
                                    &raw const t_8
                                } as *const DebugSideTable_Entry_Value,
                                __size_: 2,
                            },
                        );
                        t_4.live()
                    } as *const DebugSideTableEntry,
                    __size_: 3,
                },
            );
            CheckDebugSideTable(t_3.live(), debug_side_table.get());
        }
    }
}

pub static LiftoffInspectionTest_Liftoff_breakpoint_simple_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LiftoffInspectionTest_Liftoff_breakpoint_simple_Test_test_info_() {
    *LiftoffInspectionTest_Liftoff_breakpoint_simple_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_98fc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LiftoffInspectionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Liftoff_breakpoint_simple".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    430,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                430,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                430,
            ),
            unique_ptr_98fc::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LiftoffInspectionTest_Liftoff_breakpoint_simple_Test>>(
                    TestFactoryImpl::<LiftoffInspectionTest_Liftoff_breakpoint_simple_Test>::internal_new_a2adf(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiftoffInspectionTest_Liftoff_breakpoint_simple_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTest_Liftoff_debug_side_table_catch_all_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTest_Liftoff_debug_side_table_catch_all_Test_vtable {
    pub destroy: unsafe fn(*mut LiftoffInspectionTest_Liftoff_debug_side_table_catch_all_Test),
    pub delete: unsafe fn(*mut LiftoffInspectionTest_Liftoff_debug_side_table_catch_all_Test),
    pub SetUp: unsafe fn(*mut LiftoffInspectionTest_Liftoff_debug_side_table_catch_all_Test),
    pub TearDown: unsafe fn(*mut LiftoffInspectionTest_Liftoff_debug_side_table_catch_all_Test),
    pub TestBody: unsafe fn(*mut LiftoffInspectionTest_Liftoff_debug_side_table_catch_all_Test),
    pub Setup: unsafe fn(
        *mut LiftoffInspectionTest_Liftoff_debug_side_table_catch_all_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LiftoffInspectionTest_Liftoff_debug_side_table_catch_all_Test_VTABLE: rt::Const<(
    rt::VTable<LiftoffInspectionTest_Liftoff_debug_side_table_catch_all_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiftoffInspectionTest_Liftoff_debug_side_table_catch_all_Test_vtable {
        destroy: LiftoffInspectionTest_Liftoff_debug_side_table_catch_all_Test::dtor,
        delete: |p0| unsafe {
            LiftoffInspectionTest_Liftoff_debug_side_table_catch_all_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LiftoffInspectionTest_Liftoff_debug_side_table_catch_all_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LiftoffInspectionTest_Liftoff_debug_side_table_catch_all_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const LiftoffInspectionTest_Liftoff_debug_side_table_catch_all_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(env, LiftoffCompileEnvironment);
        LiftoffCompileEnvironment::ctor(env);
        let _env = rt::guard(env);
        let sigs = rt::room!(TestSignatures);
        let ex =
            TestingModuleBuilder::AddException(LiftoffCompileEnvironment::builder(env), TestSignatures::v_v()) as i32;
        let exception_type = kWasmAnyRef.AsNonNull().base.to_ValueType();
        let mut debug_side_table: unique_ptr_DebugSideTable = {
            let mut t_2 = rt::room!([i32; 1]);
            rt::temp!(t_1, vector_i32);
            LiftoffCompileEnvironment::GenerateDebugSideTable(
                env,
                initializer_list::<ValueType>::new(),
                initializer_list::<ValueType> {
                    __begin_: &[kWasmI32.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
                    __size_: 1,
                },
                initializer_list::<u8> {
                    __begin_: &[
                        kExprTry as u8,
                        ValueTypeBase::value_type_code(kWasmI32_.p() as *const ValueTypeBase),
                        kExprI32Const as u8,
                        (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                        (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                        ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                        kExprThrow as u8,
                        ex as u8,
                        kExprCatchAll as u8,
                        kExprI32Const as u8,
                        (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                        (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                        ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                        kExprEnd as u8,
                        kExprDrop as u8,
                    ] as *const [u8; 19] as *const u8,
                    __size_: 19,
                },
                {
                    vector_i32::__Cr_ctor_T_494ed(
                        t_1.p(),
                        initializer_list::<i32> {
                            __begin_: {
                                t_2 = [/* Break at the end of the try block. */ 18];
                                &raw const t_2
                            } as *const i32,
                            __size_: 1,
                        },
                    );
                    t_1.live()
                },
            )
        };
        let _debug_side_table = rt::guard(&raw mut debug_side_table);
        // function entry.
        // throw.
        // breakpoint.
        {
            let mut t_6 = rt::room!([DebugSideTable_Entry_Value; 1]);
            let mut t_7 = rt::room!([DebugSideTable_Entry_Value; 2]);
            let mut t_8 = rt::room!([DebugSideTable_Entry_Value; 2]);
            rt::temp!(t_4, [DebugSideTableEntry; 4]);
            rt::temp!(t_3, vector_DebugSideTableEntry);
            vector_DebugSideTableEntry::ctor_initializer_list_DebugSideTableEntry(
                t_3.p(),
                initializer_list::<DebugSideTableEntry> {
                    __begin_: {
                        let a_5 = t_4.p() as *mut DebugSideTableEntry;
                        t_6 = [Register(0, kWasmI32.to_ValueType())];
                        DebugSideTableEntry::ctor_i32(
                            a_5,
                            1,
                            initializer_list::<DebugSideTable_Entry_Value> {
                                __begin_: &raw const t_6 as *const DebugSideTable_Entry_Value,
                                __size_: 1,
                            },
                        );
                        DebugSideTableEntry::ctor_i32(
                            a_5.add(1),
                            2,
                            initializer_list::<DebugSideTable_Entry_Value> {
                                __begin_: {
                                    t_7 = [Stack(0, kWasmI32.to_ValueType()), Constant(1, kWasmI32.to_ValueType(), 0)];
                                    &raw const t_7
                                } as *const DebugSideTable_Entry_Value,
                                __size_: 2,
                            },
                        );
                        DebugSideTableEntry::ctor_i32(
                            a_5.add(2),
                            3,
                            initializer_list::<DebugSideTable_Entry_Value> {
                                __begin_: {
                                    t_8 = [Register(1, exception_type), Constant(2, kWasmI32.to_ValueType(), 1)];
                                    &raw const t_8
                                } as *const DebugSideTable_Entry_Value,
                                __size_: 2,
                            },
                        );
                        DebugSideTableEntry::ctor_i32(
                            a_5.add(3),
                            1,
                            initializer_list::<DebugSideTable_Entry_Value>::new(),
                        );
                        t_4.live()
                    } as *const DebugSideTableEntry,
                    __size_: 4,
                },
            );
            CheckDebugSideTable(t_3.live(), debug_side_table.get());
        }
    }
}

pub static LiftoffInspectionTest_Liftoff_debug_side_table_catch_all_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LiftoffInspectionTest_Liftoff_debug_side_table_catch_all_Test_test_info_() {
    *LiftoffInspectionTest_Liftoff_debug_side_table_catch_all_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4d37);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LiftoffInspectionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Liftoff_debug_side_table_catch_all".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    452,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                452,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                452,
            ),
            unique_ptr_4d37::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<LiftoffInspectionTest_Liftoff_debug_side_table_catch_all_Test>,
                >(TestFactoryImpl::<
                    LiftoffInspectionTest_Liftoff_debug_side_table_catch_all_Test,
                >::internal_new_36fb3());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiftoffInspectionTest_Liftoff_debug_side_table_catch_all_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTest_Regress1199526_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTest_Regress1199526_Test_vtable {
    pub destroy: unsafe fn(*mut LiftoffInspectionTest_Regress1199526_Test),
    pub delete: unsafe fn(*mut LiftoffInspectionTest_Regress1199526_Test),
    pub SetUp: unsafe fn(*mut LiftoffInspectionTest_Regress1199526_Test),
    pub TearDown: unsafe fn(*mut LiftoffInspectionTest_Regress1199526_Test),
    pub TestBody: unsafe fn(*mut LiftoffInspectionTest_Regress1199526_Test),
    pub Setup: unsafe fn(*mut LiftoffInspectionTest_Regress1199526_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LiftoffInspectionTest_Regress1199526_Test_VTABLE: rt::Const<(
    rt::VTable<LiftoffInspectionTest_Regress1199526_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiftoffInspectionTest_Regress1199526_Test_vtable {
        destroy: LiftoffInspectionTest_Regress1199526_Test::dtor,
        delete: |p0| unsafe {
            LiftoffInspectionTest_Regress1199526_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LiftoffInspectionTest_Regress1199526_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LiftoffInspectionTest_Regress1199526_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const LiftoffInspectionTest_Regress1199526_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(env, LiftoffCompileEnvironment);
        LiftoffCompileEnvironment::ctor(env);
        let _env = rt::guard(env);
        let exception_type = kWasmAnyRef.AsNonNull().base.to_ValueType();
        let mut debug_side_table = LiftoffCompileEnvironment::GenerateDebugSideTable(
            env,
            initializer_list::<ValueType>::new(),
            initializer_list::<ValueType>::new(),
            initializer_list::<u8> {
                __begin_: &[
                    kExprTry as u8,
                    kVoidCode,
                    kExprCallFunction as u8,
                    0,
                    kExprCatchAll as u8,
                    kExprLoop as u8,
                    kVoidCode,
                    kExprEnd as u8,
                    kExprEnd as u8,
                ] as *const [u8; 9] as *const u8,
                __size_: 9,
            },
            &mut rt::scoped(vector_i32::new()).0,
        );
        let _debug_side_table = rt::guard(&raw mut debug_side_table);
        // function entry.
        // break on entry.
        // function call.
        // loop stack check.
        {
            let mut t_4 = rt::room!([DebugSideTable_Entry_Value; 1]);
            rt::temp!(t_2, [DebugSideTableEntry; 4]);
            rt::temp!(t_1, vector_DebugSideTableEntry);
            vector_DebugSideTableEntry::ctor_initializer_list_DebugSideTableEntry(
                t_1.p(),
                initializer_list::<DebugSideTableEntry> {
                    __begin_: {
                        let a_3 = t_2.p() as *mut DebugSideTableEntry;
                        DebugSideTableEntry::ctor_i32(a_3, 0, initializer_list::<DebugSideTable_Entry_Value>::new());
                        DebugSideTableEntry::ctor_i32(
                            a_3.add(1),
                            0,
                            initializer_list::<DebugSideTable_Entry_Value>::new(),
                        );
                        DebugSideTableEntry::ctor_i32(
                            a_3.add(2),
                            0,
                            initializer_list::<DebugSideTable_Entry_Value>::new(),
                        );
                        DebugSideTableEntry::ctor_i32(
                            a_3.add(3),
                            1,
                            initializer_list::<DebugSideTable_Entry_Value> {
                                __begin_: {
                                    t_4 = [Stack(0, exception_type)];
                                    &raw const t_4
                                } as *const DebugSideTable_Entry_Value,
                                __size_: 1,
                            },
                        );
                        t_2.live()
                    } as *const DebugSideTableEntry,
                    __size_: 4,
                },
            );
            CheckDebugSideTable(t_1.live(), debug_side_table.get());
        }
    }
}

pub static LiftoffInspectionTest_Regress1199526_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LiftoffInspectionTest_Regress1199526_Test_test_info_() {
    *LiftoffInspectionTest_Regress1199526_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_21d3);
            <basic_string<i8>>::ctor_0(t_1.p(), c"LiftoffInspectionTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"Regress1199526".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        478,
                    );
                    t_2.live()
                },
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                    478,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                    478,
                ),
                unique_ptr_21d3::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<LiftoffInspectionTest_Regress1199526_Test>>(
                        TestFactoryImpl::<LiftoffInspectionTest_Regress1199526_Test>::internal_new_075c3(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl LiftoffInspectionTest_Regress1199526_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}
