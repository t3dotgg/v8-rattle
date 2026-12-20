// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/multiple-return-unittest.cc

use crate::builtin_definitions::builtin;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__memory::shared_ptr::{make_shared_WasmModule_0, shared_ptr_NativeModule, shared_ptr_const_WasmModule};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::logging::{CmpEQImpl_i32_i32, V8_Fatal};
use crate::src::base::unique_array::UniqueArray_const_u8;
use crate::src::codegen::assembler::AssemblerOptions;
use crate::src::codegen::machine_type::{MachineReprToString, MachineType, machine_representation};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::codegen::signature::SignatureBuilder_FunctionSig_ValueType;
use crate::src::compiler::backend::instruction_selector::InstructionSelector;
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::machine_operator::{MachineOperatorBuilder_AlignmentRequirements, truncate_kind};
use crate::src::compiler::node::Node;
use crate::src::compiler::pipeline::Pipeline;
use crate::src::compiler::raw_machine_assembler::RawMachineAssembler;
use crate::src::compiler::wasm_compiler_definitions::{GetWasmCallDescriptor_ValueType, kWasmIndirectFunction};
use crate::src::copies::base::logging::CmpEQImpl_u32_i32;
use crate::src::copies::lib::initializer_list::initializer_list_i32;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::HandleScope;
use crate::src::objects::code_kind::code_kind;
use crate::src::wasm::function_compiler::WasmCompilationResult;
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode, WasmCodeRefScope};
use crate::src::wasm::wasm_code_pointer_table::{GetProcessWideWasmCodePointerTable, WasmCodePointerTable};
use crate::src::wasm::wasm_engine::{GetWasmEngine, WasmEngine};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::common::call_tester::CallHelper_i32;
use crate::test_::common::copies::lib::__memory::unique_ptr::unique_ptr_Node_ptr_array;
use crate::test_::unittests::compiler::codegen_tester::RawMachineAssemblerTester_i32;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_0932_712_10932, __Cr_make_unique_f4ed_712_7f4ed, make_unique_0d47, make_unique_1bc0,
    make_unique_3ad6, make_unique_597c, make_unique_6a8e, make_unique_7ef6, make_unique_8257, make_unique_994d,
    make_unique_9fe1, make_unique_d286, make_unique_ed97, unique_ptr_00ca, unique_ptr_407b, unique_ptr_4dd1,
    unique_ptr_59f4, unique_ptr_5a48, unique_ptr_5f14, unique_ptr_6045, unique_ptr_7660, unique_ptr_871b,
    unique_ptr_a0f4, unique_ptr_a75d, unique_ptr_cf00, unique_ptr_ee57,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_MultipleReturnTest, SuiteApiResolver_MultipleReturnTest,
};
use crate::test_::unittests::test_utils::{internal_TestWithIsolate, v8_TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub unsafe fn CreateCallDescriptor(
    zone: *mut Zone,
    return_count: i32,
    param_count: i32,
    type_: MachineType,
) -> *mut CallDescriptor {
    let mut builder =
        SignatureBuilder_FunctionSig_ValueType::new_Zone(zone, return_count as usize, param_count as usize);
    for _ in 0..param_count {
        SignatureBuilder_FunctionSig_ValueType::AddParam(&raw mut builder, ValueType::For(type_));
    }
    for _ in 0..return_count {
        SignatureBuilder_FunctionSig_ValueType::AddReturn(&raw mut builder, ValueType::For(type_));
    }
    GetWasmCallDescriptor_ValueType(
        zone,
        SignatureBuilder_FunctionSig_ValueType::Get(&raw const builder),
        kWasmIndirectFunction,
        false,
    )
}

pub unsafe fn MakeConstant(m: *mut RawMachineAssembler, type_: MachineType, value: i32) -> *mut Node {
    match type_.representation() {
        machine_representation::kWord32 => RawMachineAssembler::Int32Constant(m, value),
        machine_representation::kWord64 => RawMachineAssembler::Int64Constant(m, value as isize),
        machine_representation::kFloat32 => RawMachineAssembler::Float32Constant(m, value as f32),
        machine_representation::kFloat64 => RawMachineAssembler::Float64Constant(m, value as f64),
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

pub unsafe fn Add(m: *mut RawMachineAssembler, type_: MachineType, a: *mut Node, b: *mut Node) -> *mut Node {
    match type_.representation() {
        machine_representation::kWord32 => RawMachineAssembler::Int32Add(m, a, b),
        machine_representation::kWord64 => RawMachineAssembler::Int64Add(m, a, b),
        machine_representation::kFloat32 => RawMachineAssembler::Float32Add(m, a, b),
        machine_representation::kFloat64 => RawMachineAssembler::Float64Add(m, a, b),
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

pub unsafe fn Sub(m: *mut RawMachineAssembler, type_: MachineType, a: *mut Node, b: *mut Node) -> *mut Node {
    match type_.representation() {
        machine_representation::kWord32 => RawMachineAssembler::Int32Sub(m, a, b),
        machine_representation::kWord64 => RawMachineAssembler::Int64Sub(m, a, b),
        machine_representation::kFloat32 => RawMachineAssembler::Float32Sub(m, a, b),
        machine_representation::kFloat64 => RawMachineAssembler::Float64Sub(m, a, b),
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

pub unsafe fn Mul(m: *mut RawMachineAssembler, type_: MachineType, a: *mut Node, b: *mut Node) -> *mut Node {
    match type_.representation() {
        machine_representation::kWord32 => RawMachineAssembler::Int32Mul(m, a, b),
        machine_representation::kWord64 => RawMachineAssembler::Int64Mul(m, a, b),
        machine_representation::kFloat32 => RawMachineAssembler::Float32Mul(m, a, b),
        machine_representation::kFloat64 => RawMachineAssembler::Float64Mul(m, a, b),
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

pub unsafe fn ToInt32(m: *mut RawMachineAssembler, type_: MachineType, a: *mut Node) -> *mut Node {
    match type_.representation() {
        machine_representation::kWord32 => a,
        machine_representation::kWord64 => RawMachineAssembler::TruncateInt64ToInt32(m, a),
        machine_representation::kFloat32 => {
            RawMachineAssembler::TruncateFloat32ToInt32(m, a, truncate_kind::kArchitectureDefault)
        }
        machine_representation::kFloat64 => RawMachineAssembler::RoundFloat64ToInt32(m, a),
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

pub unsafe fn AllocateNativeModule(isolate: *mut Isolate, code_size: usize) -> shared_ptr_NativeModule {
    let mut module = make_shared_WasmModule_0();
    let _module = rt::guard(&raw mut module);
    (*module.op_arrow()).num_declared_functions = 1;
    // We have to add the code object to a NativeModule, because the
    // WasmCallDescriptor assumes that code is on the native heap and not
    // within a code object.
    let mut native_module: shared_ptr_NativeModule = {
        rt::temp!(t_1, CompileTimeImports);
        WasmEngine::NewNativeModule(
            GetWasmEngine(),
            isolate,
            WasmEnabledFeatures::All(),
            WasmDetectedFeatures::new(),
            {
                CompileTimeImports::ctor(t_1.p());
                t_1.live()
            },
            shared_ptr_const_WasmModule::new_WasmModule_0_418(&raw mut module),
            code_size,
        )
    };
    let _native_module = rt::guard(&raw mut native_module);
    NativeModule::SetWireBytes(native_module.op_arrow(), &mut rt::scoped(UniqueArray_const_u8::new()).0);
    _native_module.forget();
    native_module
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTest {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTest_vtable {
    pub destroy: unsafe fn(*mut MultipleReturnTest),
    pub delete: unsafe fn(*mut MultipleReturnTest),
    pub SetUp: unsafe fn(*mut MultipleReturnTest),
    pub TearDown: unsafe fn(*mut MultipleReturnTest),
    pub TestBody: unsafe fn(*mut MultipleReturnTest),
    pub Setup: unsafe fn(*mut MultipleReturnTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MultipleReturnTest_VTABLE: rt::Const<(rt::VTable<MultipleReturnTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MultipleReturnTest_vtable {
            destroy: MultipleReturnTest::dtor,
            delete: |p0| unsafe {
                MultipleReturnTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl MultipleReturnTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) = &raw const MultipleReturnTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }

    #[inline]
    pub unsafe fn TestReturnMultipleValues_1000_1000(
        this: *mut Self,
        type_: MachineType,
        min_count: i32,
        max_count: i32,
    ) {
        {
            let mut t_1 = rt::room!([i32; 2]);
            *(&raw mut t_1 as *mut i32) = 1000;
            *(&raw mut t_1 as *mut i32).add(1) = 1000;
            let range_1 = initializer_list_i32 { __begin_: &raw mut t_1 as *const i32, __size_: 2 };
            for param_count in rt::values(range_1.begin(), range_1.end()) {
                for count in min_count..max_count {
                    rt::printf(
                        c"\n==== type = %s, parameter_count = %d, count = %d ====\n\n\n".as_ptr(),
                        rt::va!(MachineReprToString(type_.representation()), param_count, count),
                    );
                    let mut allocator = rt::room!(AccountingAllocator);
                    AccountingAllocator::ctor(&raw mut allocator);
                    let _allocator = rt::guard(&raw mut allocator);
                    let mut zone = rt::room!(Zone);
                    Zone::ctor(&raw mut zone, &raw mut allocator, c"TestReturnMultipleValues".as_ptr());
                    let _zone = rt::guard(&raw mut zone);
                    let desc = CreateCallDescriptor(&raw mut zone, count, param_count, type_);
                    let _handles =
                        rt::scoped(HandleScope::new(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)));
                    let mut main_zone = rt::room!(Zone);
                    Zone::ctor(&raw mut main_zone, &raw mut allocator, c"TestReturnMultipleValues".as_ptr());
                    let _main_zone = rt::guard(&raw mut main_zone);
                    rt::large!(m, RawMachineAssembler);
                    RawMachineAssembler::ctor(
                        m,
                        v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                        Zone::New_TFGraph_Zone_ptr(&raw mut main_zone, &mut &raw mut main_zone),
                        desc,
                        MachineType::PointerRepresentation(),
                        InstructionSelector::SupportedMachineOperatorFlags(),
                        MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
                    );
                    // m.Parameter(0) is the WasmContext.
                    let p0 = RawMachineAssembler::Parameter(m, 1);
                    let p1 = RawMachineAssembler::Parameter(m, 2);
                    let mut returns = unique_ptr_Node_ptr_array::new_Node_ptr_ptr_33a1(rt::operator_new(
                        rt::array_size::<*mut Node>(count as usize, 0),
                    )
                        as *mut *mut Node);
                    let _returns = rt::guard(&raw mut returns);
                    for i in 0..count {
                        if i % 3 == 0 {
                            *returns.op_index(i as usize) = Add(m, type_, p0, p1);
                        }
                        if i % 3 == 1 {
                            *returns.op_index(i as usize) = Sub(m, type_, p0, p1);
                        }
                        if i % 3 == 2 {
                            *returns.op_index(i as usize) = Mul(m, type_, p0, p1);
                        }
                    }
                    RawMachineAssembler::Return_i32(m, count, returns.get());
                    rt::large!(info, OptimizedCompilationInfo);
                    OptimizedCompilationInfo::ctor(
                        info,
                        string_view { __data_: c"testing".as_ptr(), __size_: 7 },
                        &raw mut main_zone,
                        code_kind::WASM_FUNCTION,
                        builtin::NoBuiltinId,
                    );
                    let _info = rt::guard(info);
                    rt::large!(wasm_result, WasmCompilationResult);
                    Pipeline::GenerateWasmCodeForTesting(
                        wasm_result,
                        info,
                        v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                        desc,
                        RawMachineAssembler::graph(m),
                        AssemblerOptions::Default_(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)),
                        RawMachineAssembler::ExportForTest(m),
                    );
                    let _wasm_result = rt::guard(wasm_result);
                    rt::check!(WasmCompilationResult::succeeded(wasm_result), V8_Fatal, c"wasm_result.succeeded()");
                    let a: i32 = 47;
                    let b: i32 = 12;
                    let mut expect: i32 = 0;
                    let mut i: i32 = 0;
                    let mut sign: i32 = 1;
                    while i < count {
                        if i % 3 == 0 {
                            expect = expect.wrapping_add(sign.wrapping_mul(a.wrapping_add(b)));
                        }
                        if i % 3 == 1 {
                            expect = expect.wrapping_add(sign.wrapping_mul(a.wrapping_sub(b)));
                        }
                        if i % 3 == 2 {
                            expect = expect.wrapping_add(sign.wrapping_mul(a.wrapping_mul(b)));
                        }
                        if i % 4 == 0 {
                            sign = sign.wrapping_neg();
                        }
                        i = i.wrapping_add(1);
                    }
                    let mut module = AllocateNativeModule(
                        v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                        (*wasm_result).code_desc.instr_size as usize,
                    );
                    let _module = rt::guard(&raw mut module);
                    let mut wasm_code_ref_scope = rt::room!(WasmCodeRefScope);
                    WasmCodeRefScope::ctor(&raw mut wasm_code_ref_scope);
                    let _wasm_code_ref_scope = rt::guard(&raw mut wasm_code_ref_scope);
                    let wasm_code = NativeModule::AddCodeForTesting(
                        module.op_arrow(),
                        wasm_result,
                        CallDescriptor::signature_hash(desc),
                    );
                    let code_pointer = WasmCodePointerTable::AllocateAndInitializeEntry(
                        GetProcessWideWasmCodePointerTable(),
                        WasmCode::instruction_start(wasm_code),
                        WasmCode::signature_hash(wasm_code),
                    );
                    let mut caller_zone = rt::room!(Zone);
                    Zone::ctor(&raw mut caller_zone, &raw mut allocator, c"TestReturnMultipleValues".as_ptr());
                    let _caller_zone = rt::guard(&raw mut caller_zone);
                    rt::large!(mt, RawMachineAssemblerTester_i32);
                    RawMachineAssemblerTester_i32::ctor(
                        mt,
                        v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                        &raw mut caller_zone,
                    );
                    let _mt = rt::guard(mt);
                    let input_count: i32 = 2i32.wrapping_add(param_count);
                    rt::large!(call_inputs, [*mut Node; 1002]);
                    (*call_inputs)[0] = RawMachineAssembler::IntPtrConstant(
                        &raw mut (*mt).base_RawMachineAssembler,
                        code_pointer.value() as isize,
                    );
                    // WasmContext dummy
                    (*call_inputs)[1] = RawMachineAssembler::PointerConstant(
                        &raw mut (*mt).base_RawMachineAssembler,
                        std::ptr::null_mut::<rt::c_void>(),
                    );
                    // Special inputs for the test.
                    (*call_inputs)[2] = MakeConstant(&raw mut (*mt).base_RawMachineAssembler, type_, a);
                    (*call_inputs)[3] = MakeConstant(&raw mut (*mt).base_RawMachineAssembler, type_, b);
                    for i in 2..param_count {
                        *(call_inputs as *mut *mut Node).offset(2i32.wrapping_add(i) as isize) =
                            MakeConstant(&raw mut (*mt).base_RawMachineAssembler, type_, i);
                    }
                    let ret_multi = RawMachineAssembler::AddNode_i32(
                        &raw mut (*mt).base_RawMachineAssembler,
                        CommonOperatorBuilder::Call(
                            RawMachineAssembler::common(&raw mut (*mt).base_RawMachineAssembler),
                            desc,
                        ),
                        input_count,
                        call_inputs as *const *mut Node,
                    );
                    let mut ret_ = MakeConstant(&raw mut (*mt).base_RawMachineAssembler, type_, 0);
                    let mut sign: bool = false;
                    for i in 0..count {
                        let x: *mut Node = if count == 1 {
                            ret_multi
                        } else {
                            RawMachineAssembler::AddNode_Operator_ptr_Node_ptr_1166(
                                &raw mut (*mt).base_RawMachineAssembler,
                                CommonOperatorBuilder::Projection(
                                    RawMachineAssembler::common(&raw mut (*mt).base_RawMachineAssembler),
                                    i as usize,
                                ),
                                ret_multi,
                            )
                        };
                        ret_ = if sign {
                            Sub(&raw mut (*mt).base_RawMachineAssembler, type_, ret_, x)
                        } else {
                            Add(&raw mut (*mt).base_RawMachineAssembler, type_, ret_, x)
                        };
                        if i % 4 == 0 {
                            sign = !sign;
                        }
                    }
                    RawMachineAssembler::Return(
                        &raw mut (*mt).base_RawMachineAssembler,
                        ToInt32(&raw mut (*mt).base_RawMachineAssembler, type_, ret_),
                    );
                    let _cmp = CmpEQImpl_i32_i32(expect, CallHelper_i32::Call(mt as *mut CallHelper_i32));
                    rt::check!(_cmp, V8_Fatal, c"expect == mt.Call()");
                    WasmCodePointerTable::FreeEntry(GetProcessWideWasmCodePointerTable(), code_pointer);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn TestReturnMultipleValues_2_9(this: *mut Self, type_: MachineType, min_count: i32, max_count: i32) {
        {
            let mut t_1 = rt::room!([i32; 2]);
            *(&raw mut t_1 as *mut i32) = 2;
            *(&raw mut t_1 as *mut i32).add(1) = 9;
            let range_1 = initializer_list_i32 { __begin_: &raw mut t_1 as *const i32, __size_: 2 };
            for param_count in rt::values(range_1.begin(), range_1.end()) {
                for count in min_count..max_count {
                    rt::printf(
                        c"\n==== type = %s, parameter_count = %d, count = %d ====\n\n\n".as_ptr(),
                        rt::va!(MachineReprToString(type_.representation()), param_count, count),
                    );
                    let mut allocator = rt::room!(AccountingAllocator);
                    AccountingAllocator::ctor(&raw mut allocator);
                    let _allocator = rt::guard(&raw mut allocator);
                    let mut zone = rt::room!(Zone);
                    Zone::ctor(&raw mut zone, &raw mut allocator, c"TestReturnMultipleValues".as_ptr());
                    let _zone = rt::guard(&raw mut zone);
                    let desc = CreateCallDescriptor(&raw mut zone, count, param_count, type_);
                    let _handles =
                        rt::scoped(HandleScope::new(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)));
                    let mut main_zone = rt::room!(Zone);
                    Zone::ctor(&raw mut main_zone, &raw mut allocator, c"TestReturnMultipleValues".as_ptr());
                    let _main_zone = rt::guard(&raw mut main_zone);
                    rt::large!(m, RawMachineAssembler);
                    RawMachineAssembler::ctor(
                        m,
                        v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                        Zone::New_TFGraph_Zone_ptr(&raw mut main_zone, &mut &raw mut main_zone),
                        desc,
                        MachineType::PointerRepresentation(),
                        InstructionSelector::SupportedMachineOperatorFlags(),
                        MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
                    );
                    // m.Parameter(0) is the WasmContext.
                    let p0 = RawMachineAssembler::Parameter(m, 1);
                    let p1 = RawMachineAssembler::Parameter(m, 2);
                    let mut returns = unique_ptr_Node_ptr_array::new_Node_ptr_ptr_33a1(rt::operator_new(
                        rt::array_size::<*mut Node>(count as usize, 0),
                    )
                        as *mut *mut Node);
                    let _returns = rt::guard(&raw mut returns);
                    for i in 0..count {
                        if i % 3 == 0 {
                            *returns.op_index(i as usize) = Add(m, type_, p0, p1);
                        }
                        if i % 3 == 1 {
                            *returns.op_index(i as usize) = Sub(m, type_, p0, p1);
                        }
                        if i % 3 == 2 {
                            *returns.op_index(i as usize) = Mul(m, type_, p0, p1);
                        }
                    }
                    RawMachineAssembler::Return_i32(m, count, returns.get());
                    rt::large!(info, OptimizedCompilationInfo);
                    OptimizedCompilationInfo::ctor(
                        info,
                        string_view { __data_: c"testing".as_ptr(), __size_: 7 },
                        &raw mut main_zone,
                        code_kind::WASM_FUNCTION,
                        builtin::NoBuiltinId,
                    );
                    let _info = rt::guard(info);
                    rt::large!(wasm_result, WasmCompilationResult);
                    Pipeline::GenerateWasmCodeForTesting(
                        wasm_result,
                        info,
                        v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                        desc,
                        RawMachineAssembler::graph(m),
                        AssemblerOptions::Default_(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)),
                        RawMachineAssembler::ExportForTest(m),
                    );
                    let _wasm_result = rt::guard(wasm_result);
                    rt::check!(WasmCompilationResult::succeeded(wasm_result), V8_Fatal, c"wasm_result.succeeded()");
                    let a: i32 = 47;
                    let b: i32 = 12;
                    let mut expect: i32 = 0;
                    let mut i: i32 = 0;
                    let mut sign: i32 = 1;
                    while i < count {
                        if i % 3 == 0 {
                            expect = expect.wrapping_add(sign.wrapping_mul(a.wrapping_add(b)));
                        }
                        if i % 3 == 1 {
                            expect = expect.wrapping_add(sign.wrapping_mul(a.wrapping_sub(b)));
                        }
                        if i % 3 == 2 {
                            expect = expect.wrapping_add(sign.wrapping_mul(a.wrapping_mul(b)));
                        }
                        if i % 4 == 0 {
                            sign = sign.wrapping_neg();
                        }
                        i = i.wrapping_add(1);
                    }
                    let mut module = AllocateNativeModule(
                        v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                        (*wasm_result).code_desc.instr_size as usize,
                    );
                    let _module = rt::guard(&raw mut module);
                    let mut wasm_code_ref_scope = rt::room!(WasmCodeRefScope);
                    WasmCodeRefScope::ctor(&raw mut wasm_code_ref_scope);
                    let _wasm_code_ref_scope = rt::guard(&raw mut wasm_code_ref_scope);
                    let wasm_code = NativeModule::AddCodeForTesting(
                        module.op_arrow(),
                        wasm_result,
                        CallDescriptor::signature_hash(desc),
                    );
                    let code_pointer = WasmCodePointerTable::AllocateAndInitializeEntry(
                        GetProcessWideWasmCodePointerTable(),
                        WasmCode::instruction_start(wasm_code),
                        WasmCode::signature_hash(wasm_code),
                    );
                    let mut caller_zone = rt::room!(Zone);
                    Zone::ctor(&raw mut caller_zone, &raw mut allocator, c"TestReturnMultipleValues".as_ptr());
                    let _caller_zone = rt::guard(&raw mut caller_zone);
                    rt::large!(mt, RawMachineAssemblerTester_i32);
                    RawMachineAssemblerTester_i32::ctor(
                        mt,
                        v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                        &raw mut caller_zone,
                    );
                    let _mt = rt::guard(mt);
                    let input_count: i32 = 2i32.wrapping_add(param_count);
                    rt::large!(call_inputs, [*mut Node; 11]);
                    (*call_inputs)[0] = RawMachineAssembler::IntPtrConstant(
                        &raw mut (*mt).base_RawMachineAssembler,
                        code_pointer.value() as isize,
                    );
                    // WasmContext dummy
                    (*call_inputs)[1] = RawMachineAssembler::PointerConstant(
                        &raw mut (*mt).base_RawMachineAssembler,
                        std::ptr::null_mut::<rt::c_void>(),
                    );
                    // Special inputs for the test.
                    (*call_inputs)[2] = MakeConstant(&raw mut (*mt).base_RawMachineAssembler, type_, a);
                    (*call_inputs)[3] = MakeConstant(&raw mut (*mt).base_RawMachineAssembler, type_, b);
                    for i in 2..param_count {
                        *(call_inputs as *mut *mut Node).offset(2i32.wrapping_add(i) as isize) =
                            MakeConstant(&raw mut (*mt).base_RawMachineAssembler, type_, i);
                    }
                    let ret_multi = RawMachineAssembler::AddNode_i32(
                        &raw mut (*mt).base_RawMachineAssembler,
                        CommonOperatorBuilder::Call(
                            RawMachineAssembler::common(&raw mut (*mt).base_RawMachineAssembler),
                            desc,
                        ),
                        input_count,
                        call_inputs as *const *mut Node,
                    );
                    let mut ret_ = MakeConstant(&raw mut (*mt).base_RawMachineAssembler, type_, 0);
                    let mut sign: bool = false;
                    for i in 0..count {
                        let x: *mut Node = if count == 1 {
                            ret_multi
                        } else {
                            RawMachineAssembler::AddNode_Operator_ptr_Node_ptr_1166(
                                &raw mut (*mt).base_RawMachineAssembler,
                                CommonOperatorBuilder::Projection(
                                    RawMachineAssembler::common(&raw mut (*mt).base_RawMachineAssembler),
                                    i as usize,
                                ),
                                ret_multi,
                            )
                        };
                        ret_ = if sign {
                            Sub(&raw mut (*mt).base_RawMachineAssembler, type_, ret_, x)
                        } else {
                            Add(&raw mut (*mt).base_RawMachineAssembler, type_, ret_, x)
                        };
                        if i % 4 == 0 {
                            sign = !sign;
                        }
                    }
                    RawMachineAssembler::Return(
                        &raw mut (*mt).base_RawMachineAssembler,
                        ToInt32(&raw mut (*mt).base_RawMachineAssembler, type_, ret_),
                    );
                    let _cmp = CmpEQImpl_i32_i32(expect, CallHelper_i32::Call(mt as *mut CallHelper_i32));
                    rt::check!(_cmp, V8_Fatal, c"expect == mt.Call()");
                    WasmCodePointerTable::FreeEntry(GetProcessWideWasmCodePointerTable(), code_pointer);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ReturnLastValue(this: *mut Self, type_: MachineType) {
        let slot_counts: [i32; 4] = [1, 2, 3, 600];
        for slot_count in rt::values_in(&raw const slot_counts) {
            let mut allocator = rt::room!(AccountingAllocator);
            AccountingAllocator::ctor(&raw mut allocator);
            let _allocator = rt::guard(&raw mut allocator);
            let mut zone = rt::room!(Zone);
            Zone::ctor(&raw mut zone, &raw mut allocator, c"ReturnLastValue".as_ptr());
            let _zone = rt::guard(&raw mut zone);
            // The wasm-linkage provides 2 return registers at the moment, on all
            // platforms.
            let return_count: i32 = 2i32.wrapping_add(slot_count);
            let desc = CreateCallDescriptor(&raw mut zone, return_count, 0, type_);
            let _handles =
                rt::scoped(HandleScope::new(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)));
            let mut main_zone = rt::room!(Zone);
            Zone::ctor(&raw mut main_zone, &raw mut allocator, c"ReturnLastValue".as_ptr());
            let _main_zone = rt::guard(&raw mut main_zone);
            rt::large!(m, RawMachineAssembler);
            RawMachineAssembler::ctor(
                m,
                v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                Zone::New_TFGraph_Zone_ptr(&raw mut main_zone, &mut &raw mut main_zone),
                desc,
                MachineType::PointerRepresentation(),
                InstructionSelector::SupportedMachineOperatorFlags(),
                MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
            );
            let mut returns =
                unique_ptr_Node_ptr_array::new_Node_ptr_ptr_33a1(rt::operator_new(rt::array_size::<*mut Node>(
                    return_count as usize,
                    0,
                )) as *mut *mut Node);
            let _returns = rt::guard(&raw mut returns);
            for i in 0..return_count {
                *returns.op_index(i as usize) = MakeConstant(m, type_, i);
            }
            RawMachineAssembler::Return_i32(m, return_count, returns.get());
            rt::large!(info, OptimizedCompilationInfo);
            OptimizedCompilationInfo::ctor(
                info,
                string_view { __data_: c"testing".as_ptr(), __size_: 7 },
                &raw mut main_zone,
                code_kind::WASM_FUNCTION,
                builtin::NoBuiltinId,
            );
            let _info = rt::guard(info);
            rt::large!(wasm_result, WasmCompilationResult);
            Pipeline::GenerateWasmCodeForTesting(
                wasm_result,
                info,
                v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                desc,
                RawMachineAssembler::graph(m),
                AssemblerOptions::Default_(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)),
                RawMachineAssembler::ExportForTest(m),
            );
            let _wasm_result = rt::guard(wasm_result);
            rt::check!(WasmCompilationResult::succeeded(wasm_result), V8_Fatal, c"wasm_result.succeeded()");
            let mut module = AllocateNativeModule(
                v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                (*wasm_result).code_desc.instr_size as usize,
            );
            let _module = rt::guard(&raw mut module);
            let mut wasm_code_ref_scope = rt::room!(WasmCodeRefScope);
            WasmCodeRefScope::ctor(&raw mut wasm_code_ref_scope);
            let _wasm_code_ref_scope = rt::guard(&raw mut wasm_code_ref_scope);
            let wasm_code =
                NativeModule::AddCodeForTesting(module.op_arrow(), wasm_result, CallDescriptor::signature_hash(desc));
            let code_pointer = WasmCodePointerTable::AllocateAndInitializeEntry(
                GetProcessWideWasmCodePointerTable(),
                WasmCode::instruction_start(wasm_code),
                WasmCode::signature_hash(wasm_code),
            );
            // Generate caller.
            let expect: i32 = return_count.wrapping_sub(1);
            let mut caller_zone = rt::room!(Zone);
            Zone::ctor(&raw mut caller_zone, &raw mut allocator, c"ReturnLastValue".as_ptr());
            let _caller_zone = rt::guard(&raw mut caller_zone);
            rt::large!(mt, RawMachineAssemblerTester_i32);
            RawMachineAssemblerTester_i32::ctor(
                mt,
                v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                &raw mut caller_zone,
            );
            let _mt = rt::guard(mt);
            let mut inputs: [*mut Node; 2] = [
                RawMachineAssembler::IntPtrConstant(
                    &raw mut (*mt).base_RawMachineAssembler,
                    code_pointer.value() as isize,
                ),
                RawMachineAssembler::PointerConstant(
                    &raw mut (*mt).base_RawMachineAssembler,
                    std::ptr::null_mut::<rt::c_void>(),
                ),
            ];
            let call = RawMachineAssembler::AddNode_i32(
                &raw mut (*mt).base_RawMachineAssembler,
                CommonOperatorBuilder::Call(RawMachineAssembler::common(&raw mut (*mt).base_RawMachineAssembler), desc),
                2,
                &raw mut inputs as *const *mut Node,
            );
            RawMachineAssembler::Return(
                &raw mut (*mt).base_RawMachineAssembler,
                ToInt32(
                    &raw mut (*mt).base_RawMachineAssembler,
                    type_,
                    RawMachineAssembler::AddNode_Operator_ptr_Node_ptr_1166(
                        &raw mut (*mt).base_RawMachineAssembler,
                        CommonOperatorBuilder::Projection(
                            RawMachineAssembler::common(&raw mut (*mt).base_RawMachineAssembler),
                            return_count.wrapping_sub(1) as usize,
                        ),
                        call,
                    ),
                ),
            );
            let _cmp = CmpEQImpl_i32_i32(expect, CallHelper_i32::Call(mt as *mut CallHelper_i32));
            rt::check!(_cmp, V8_Fatal, c"expect == mt.Call()");
            WasmCodePointerTable::FreeEntry(GetProcessWideWasmCodePointerTable(), code_pointer);
        }
    }

    #[inline]
    pub unsafe fn ReturnSumOfReturns(this: *mut Self, type_: MachineType) {
        let mut unused_stack_slots: i32 = 0;
        while unused_stack_slots <= 2 {
            {
                let mut allocator = rt::room!(AccountingAllocator);
                AccountingAllocator::ctor(&raw mut allocator);
                let _allocator = rt::guard(&raw mut allocator);
                let mut zone = rt::room!(Zone);
                Zone::ctor(&raw mut zone, &raw mut allocator, c"ReturnSumOfReturns".as_ptr());
                let _zone = rt::guard(&raw mut zone);
                // Let {unused_stack_slots + 1} returns be on the stack.
                // The wasm-linkage provides 2 return registers at the moment, on all
                // platforms.
                let return_count: i32 = 2i32.wrapping_add(unused_stack_slots).wrapping_add(1);
                let desc = CreateCallDescriptor(&raw mut zone, return_count, 0, type_);
                let _handles =
                    rt::scoped(HandleScope::new(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)));
                let mut main_zone = rt::room!(Zone);
                Zone::ctor(&raw mut main_zone, &raw mut allocator, c"ReturnSumOfReturns".as_ptr());
                let _main_zone = rt::guard(&raw mut main_zone);
                rt::large!(m, RawMachineAssembler);
                RawMachineAssembler::ctor(
                    m,
                    v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                    Zone::New_TFGraph_Zone_ptr(&raw mut main_zone, &mut &raw mut main_zone),
                    desc,
                    MachineType::PointerRepresentation(),
                    InstructionSelector::SupportedMachineOperatorFlags(),
                    MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
                );
                let mut returns =
                    unique_ptr_Node_ptr_array::new_Node_ptr_ptr_33a1(rt::operator_new(rt::array_size::<*mut Node>(
                        return_count as usize,
                        0,
                    )) as *mut *mut Node);
                let _returns = rt::guard(&raw mut returns);
                for i in 0..return_count {
                    *returns.op_index(i as usize) = MakeConstant(m, type_, i);
                }
                RawMachineAssembler::Return_i32(m, return_count, returns.get());
                rt::large!(info, OptimizedCompilationInfo);
                OptimizedCompilationInfo::ctor(
                    info,
                    string_view { __data_: c"testing".as_ptr(), __size_: 7 },
                    &raw mut main_zone,
                    code_kind::WASM_FUNCTION,
                    builtin::NoBuiltinId,
                );
                let _info = rt::guard(info);
                rt::large!(wasm_result, WasmCompilationResult);
                Pipeline::GenerateWasmCodeForTesting(
                    wasm_result,
                    info,
                    v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                    desc,
                    RawMachineAssembler::graph(m),
                    AssemblerOptions::Default_(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)),
                    RawMachineAssembler::ExportForTest(m),
                );
                let _wasm_result = rt::guard(wasm_result);
                rt::check!(WasmCompilationResult::succeeded(wasm_result), V8_Fatal, c"wasm_result.succeeded()");
                let mut module = AllocateNativeModule(
                    v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                    (*wasm_result).code_desc.instr_size as usize,
                );
                let _module = rt::guard(&raw mut module);
                let mut wasm_code_ref_scope = rt::room!(WasmCodeRefScope);
                WasmCodeRefScope::ctor(&raw mut wasm_code_ref_scope);
                let _wasm_code_ref_scope = rt::guard(&raw mut wasm_code_ref_scope);
                let wasm_code = NativeModule::AddCodeForTesting(
                    module.op_arrow(),
                    wasm_result,
                    CallDescriptor::signature_hash(desc),
                );
                let code_pointer = WasmCodePointerTable::AllocateAndInitializeEntry(
                    GetProcessWideWasmCodePointerTable(),
                    WasmCode::instruction_start(wasm_code),
                    WasmCode::signature_hash(wasm_code),
                );
                // Generate caller.
                let mut caller_zone = rt::room!(Zone);
                Zone::ctor(&raw mut caller_zone, &raw mut allocator, c"ReturnSumOfReturns".as_ptr());
                let _caller_zone = rt::guard(&raw mut caller_zone);
                rt::large!(mt, RawMachineAssemblerTester_i32);
                RawMachineAssemblerTester_i32::ctor(
                    mt,
                    v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                    &raw mut caller_zone,
                );
                let _mt = rt::guard(mt);
                let mut call_inputs: [*mut Node; 2] = [
                    RawMachineAssembler::IntPtrConstant(
                        &raw mut (*mt).base_RawMachineAssembler,
                        code_pointer.value() as isize,
                    ),
                    RawMachineAssembler::PointerConstant(
                        &raw mut (*mt).base_RawMachineAssembler,
                        std::ptr::null_mut::<rt::c_void>(),
                    ),
                ];
                let call = RawMachineAssembler::AddNode_i32(
                    &raw mut (*mt).base_RawMachineAssembler,
                    CommonOperatorBuilder::Call(
                        RawMachineAssembler::common(&raw mut (*mt).base_RawMachineAssembler),
                        desc,
                    ),
                    2,
                    &raw mut call_inputs as *const *mut Node,
                );
                let mut expect: u32 = 0;
                let mut result = RawMachineAssembler::Int32Constant(&raw mut (*mt).base_RawMachineAssembler, 0);
                for i in 0..return_count {
                    expect = expect.wrapping_add(i as u32);
                    result = RawMachineAssembler::Int32Add(
                        &raw mut (*mt).base_RawMachineAssembler,
                        result,
                        ToInt32(
                            &raw mut (*mt).base_RawMachineAssembler,
                            type_,
                            RawMachineAssembler::AddNode_Operator_ptr_Node_ptr_1166(
                                &raw mut (*mt).base_RawMachineAssembler,
                                CommonOperatorBuilder::Projection(
                                    RawMachineAssembler::common(&raw mut (*mt).base_RawMachineAssembler),
                                    i as usize,
                                ),
                                call,
                            ),
                        ),
                    );
                }
                RawMachineAssembler::Return(&raw mut (*mt).base_RawMachineAssembler, result);
                let _cmp = CmpEQImpl_u32_i32(expect, CallHelper_i32::Call(mt as *mut CallHelper_i32));
                rt::check!(_cmp, V8_Fatal, c"expect == mt.Call()");
                WasmCodePointerTable::FreeEntry(GetProcessWideWasmCodePointerTable(), code_pointer);
            }
            unused_stack_slots = unused_stack_slots.wrapping_add(1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTest_TestReturnMultipleValuesLargeFrame_Test {
    pub base: MultipleReturnTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTest_TestReturnMultipleValuesLargeFrame_Test_vtable {
    pub destroy: unsafe fn(*mut MultipleReturnTest_TestReturnMultipleValuesLargeFrame_Test),
    pub delete: unsafe fn(*mut MultipleReturnTest_TestReturnMultipleValuesLargeFrame_Test),
    pub SetUp: unsafe fn(*mut MultipleReturnTest_TestReturnMultipleValuesLargeFrame_Test),
    pub TearDown: unsafe fn(*mut MultipleReturnTest_TestReturnMultipleValuesLargeFrame_Test),
    pub TestBody: unsafe fn(*mut MultipleReturnTest_TestReturnMultipleValuesLargeFrame_Test),
    pub Setup: unsafe fn(
        *mut MultipleReturnTest_TestReturnMultipleValuesLargeFrame_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MultipleReturnTest_TestReturnMultipleValuesLargeFrame_Test_VTABLE: rt::Const<(
    rt::VTable<MultipleReturnTest_TestReturnMultipleValuesLargeFrame_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MultipleReturnTest_TestReturnMultipleValuesLargeFrame_Test_vtable {
        destroy: MultipleReturnTest_TestReturnMultipleValuesLargeFrame_Test::dtor,
        delete: |p0| unsafe {
            MultipleReturnTest_TestReturnMultipleValuesLargeFrame_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MultipleReturnTest_TestReturnMultipleValuesLargeFrame_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MultipleReturnTest_TestReturnMultipleValuesLargeFrame_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MultipleReturnTest::ctor(this as *mut MultipleReturnTest);
        *(this as *mut *const rt::Table) =
            &raw const MultipleReturnTest_TestReturnMultipleValuesLargeFrame_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MultipleReturnTest::TestReturnMultipleValues_1000_1000(
            this as *mut MultipleReturnTest,
            MachineType::Int32(),
            2,
            3,
        );
    }
}

pub static MultipleReturnTest_TestReturnMultipleValuesLargeFrame_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MultipleReturnTest_TestReturnMultipleValuesLargeFrame_Test_test_info_() {
    *MultipleReturnTest_TestReturnMultipleValuesLargeFrame_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ee57);
        string::ctor_0(t_1.p(), c"MultipleReturnTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestReturnMultipleValuesLargeFrame".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    389,
                );
                t_2.live()
            },
            GetTypeId_MultipleReturnTest(),
            SuiteApiResolver_MultipleReturnTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                389,
            ),
            SuiteApiResolver_MultipleReturnTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                389,
            ),
            unique_ptr_ee57::release({
                *t_4.p() = make_unique_1bc0();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MultipleReturnTest_TestReturnMultipleValuesLargeFrame_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MultipleReturnTest::dtor(this as *mut MultipleReturnTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTest_ReturnMultipleInt32_Test {
    pub base: MultipleReturnTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTest_ReturnMultipleInt32_Test_vtable {
    pub destroy: unsafe fn(*mut MultipleReturnTest_ReturnMultipleInt32_Test),
    pub delete: unsafe fn(*mut MultipleReturnTest_ReturnMultipleInt32_Test),
    pub SetUp: unsafe fn(*mut MultipleReturnTest_ReturnMultipleInt32_Test),
    pub TearDown: unsafe fn(*mut MultipleReturnTest_ReturnMultipleInt32_Test),
    pub TestBody: unsafe fn(*mut MultipleReturnTest_ReturnMultipleInt32_Test),
    pub Setup: unsafe fn(*mut MultipleReturnTest_ReturnMultipleInt32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MultipleReturnTest_ReturnMultipleInt32_Test_VTABLE: rt::Const<(
    rt::VTable<MultipleReturnTest_ReturnMultipleInt32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MultipleReturnTest_ReturnMultipleInt32_Test_vtable {
        destroy: MultipleReturnTest_ReturnMultipleInt32_Test::dtor,
        delete: |p0| unsafe {
            MultipleReturnTest_ReturnMultipleInt32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MultipleReturnTest_ReturnMultipleInt32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MultipleReturnTest_ReturnMultipleInt32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MultipleReturnTest::ctor(this as *mut MultipleReturnTest);
        *(this as *mut *const rt::Table) =
            &raw const MultipleReturnTest_ReturnMultipleInt32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MultipleReturnTest::TestReturnMultipleValues_2_9(this as *mut MultipleReturnTest, MachineType::Int32(), 0, 20);
    }
}

pub static MultipleReturnTest_ReturnMultipleInt32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MultipleReturnTest_ReturnMultipleInt32_Test_test_info_() {
    *MultipleReturnTest_ReturnMultipleInt32_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a0f4);
        string::ctor_0(t_1.p(), c"MultipleReturnTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReturnMultipleInt32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    395,
                );
                t_2.live()
            },
            GetTypeId_MultipleReturnTest(),
            SuiteApiResolver_MultipleReturnTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                395,
            ),
            SuiteApiResolver_MultipleReturnTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                395,
            ),
            unique_ptr_a0f4::release({
                *t_4.p() = __Cr_make_unique_0932_712_10932();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MultipleReturnTest_ReturnMultipleInt32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MultipleReturnTest::dtor(this as *mut MultipleReturnTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTest_ReturnMultipleInt64_Test {
    pub base: MultipleReturnTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTest_ReturnMultipleInt64_Test_vtable {
    pub destroy: unsafe fn(*mut MultipleReturnTest_ReturnMultipleInt64_Test),
    pub delete: unsafe fn(*mut MultipleReturnTest_ReturnMultipleInt64_Test),
    pub SetUp: unsafe fn(*mut MultipleReturnTest_ReturnMultipleInt64_Test),
    pub TearDown: unsafe fn(*mut MultipleReturnTest_ReturnMultipleInt64_Test),
    pub TestBody: unsafe fn(*mut MultipleReturnTest_ReturnMultipleInt64_Test),
    pub Setup: unsafe fn(*mut MultipleReturnTest_ReturnMultipleInt64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MultipleReturnTest_ReturnMultipleInt64_Test_VTABLE: rt::Const<(
    rt::VTable<MultipleReturnTest_ReturnMultipleInt64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MultipleReturnTest_ReturnMultipleInt64_Test_vtable {
        destroy: MultipleReturnTest_ReturnMultipleInt64_Test::dtor,
        delete: |p0| unsafe {
            MultipleReturnTest_ReturnMultipleInt64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MultipleReturnTest_ReturnMultipleInt64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MultipleReturnTest_ReturnMultipleInt64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MultipleReturnTest::ctor(this as *mut MultipleReturnTest);
        *(this as *mut *const rt::Table) =
            &raw const MultipleReturnTest_ReturnMultipleInt64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MultipleReturnTest::TestReturnMultipleValues_2_9(this as *mut MultipleReturnTest, MachineType::Int64(), 0, 20);
    }
}

pub static MultipleReturnTest_ReturnMultipleInt64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MultipleReturnTest_ReturnMultipleInt64_Test_test_info_() {
    *MultipleReturnTest_ReturnMultipleInt64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a75d);
        string::ctor_0(t_1.p(), c"MultipleReturnTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReturnMultipleInt64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    397,
                );
                t_2.live()
            },
            GetTypeId_MultipleReturnTest(),
            SuiteApiResolver_MultipleReturnTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                397,
            ),
            SuiteApiResolver_MultipleReturnTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                397,
            ),
            unique_ptr_a75d::release({
                *t_4.p() = make_unique_597c();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MultipleReturnTest_ReturnMultipleInt64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MultipleReturnTest::dtor(this as *mut MultipleReturnTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTest_ReturnMultipleFloat32_Test {
    pub base: MultipleReturnTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTest_ReturnMultipleFloat32_Test_vtable {
    pub destroy: unsafe fn(*mut MultipleReturnTest_ReturnMultipleFloat32_Test),
    pub delete: unsafe fn(*mut MultipleReturnTest_ReturnMultipleFloat32_Test),
    pub SetUp: unsafe fn(*mut MultipleReturnTest_ReturnMultipleFloat32_Test),
    pub TearDown: unsafe fn(*mut MultipleReturnTest_ReturnMultipleFloat32_Test),
    pub TestBody: unsafe fn(*mut MultipleReturnTest_ReturnMultipleFloat32_Test),
    pub Setup: unsafe fn(*mut MultipleReturnTest_ReturnMultipleFloat32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MultipleReturnTest_ReturnMultipleFloat32_Test_VTABLE: rt::Const<(
    rt::VTable<MultipleReturnTest_ReturnMultipleFloat32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MultipleReturnTest_ReturnMultipleFloat32_Test_vtable {
        destroy: MultipleReturnTest_ReturnMultipleFloat32_Test::dtor,
        delete: |p0| unsafe {
            MultipleReturnTest_ReturnMultipleFloat32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MultipleReturnTest_ReturnMultipleFloat32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MultipleReturnTest_ReturnMultipleFloat32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MultipleReturnTest::ctor(this as *mut MultipleReturnTest);
        *(this as *mut *const rt::Table) =
            &raw const MultipleReturnTest_ReturnMultipleFloat32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MultipleReturnTest::TestReturnMultipleValues_2_9(
            this as *mut MultipleReturnTest,
            MachineType::Float32(),
            0,
            20,
        );
    }
}

pub static MultipleReturnTest_ReturnMultipleFloat32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MultipleReturnTest_ReturnMultipleFloat32_Test_test_info_() {
    *MultipleReturnTest_ReturnMultipleFloat32_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_00ca);
        string::ctor_0(t_1.p(), c"MultipleReturnTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReturnMultipleFloat32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    399,
                );
                t_2.live()
            },
            GetTypeId_MultipleReturnTest(),
            SuiteApiResolver_MultipleReturnTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                399,
            ),
            SuiteApiResolver_MultipleReturnTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                399,
            ),
            unique_ptr_00ca::release({
                *t_4.p() = make_unique_7ef6();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MultipleReturnTest_ReturnMultipleFloat32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MultipleReturnTest::dtor(this as *mut MultipleReturnTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTest_ReturnMultipleFloat64_Test {
    pub base: MultipleReturnTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTest_ReturnMultipleFloat64_Test_vtable {
    pub destroy: unsafe fn(*mut MultipleReturnTest_ReturnMultipleFloat64_Test),
    pub delete: unsafe fn(*mut MultipleReturnTest_ReturnMultipleFloat64_Test),
    pub SetUp: unsafe fn(*mut MultipleReturnTest_ReturnMultipleFloat64_Test),
    pub TearDown: unsafe fn(*mut MultipleReturnTest_ReturnMultipleFloat64_Test),
    pub TestBody: unsafe fn(*mut MultipleReturnTest_ReturnMultipleFloat64_Test),
    pub Setup: unsafe fn(*mut MultipleReturnTest_ReturnMultipleFloat64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MultipleReturnTest_ReturnMultipleFloat64_Test_VTABLE: rt::Const<(
    rt::VTable<MultipleReturnTest_ReturnMultipleFloat64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MultipleReturnTest_ReturnMultipleFloat64_Test_vtable {
        destroy: MultipleReturnTest_ReturnMultipleFloat64_Test::dtor,
        delete: |p0| unsafe {
            MultipleReturnTest_ReturnMultipleFloat64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MultipleReturnTest_ReturnMultipleFloat64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MultipleReturnTest_ReturnMultipleFloat64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MultipleReturnTest::ctor(this as *mut MultipleReturnTest);
        *(this as *mut *const rt::Table) =
            &raw const MultipleReturnTest_ReturnMultipleFloat64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MultipleReturnTest::TestReturnMultipleValues_2_9(
            this as *mut MultipleReturnTest,
            MachineType::Float64(),
            0,
            20,
        );
    }
}

pub static MultipleReturnTest_ReturnMultipleFloat64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MultipleReturnTest_ReturnMultipleFloat64_Test_test_info_() {
    *MultipleReturnTest_ReturnMultipleFloat64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7660);
        string::ctor_0(t_1.p(), c"MultipleReturnTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReturnMultipleFloat64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    400,
                );
                t_2.live()
            },
            GetTypeId_MultipleReturnTest(),
            SuiteApiResolver_MultipleReturnTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                400,
            ),
            SuiteApiResolver_MultipleReturnTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                400,
            ),
            unique_ptr_7660::release({
                *t_4.p() = make_unique_8257();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MultipleReturnTest_ReturnMultipleFloat64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MultipleReturnTest::dtor(this as *mut MultipleReturnTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTest_ReturnLastValueInt32_Test {
    pub base: MultipleReturnTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTest_ReturnLastValueInt32_Test_vtable {
    pub destroy: unsafe fn(*mut MultipleReturnTest_ReturnLastValueInt32_Test),
    pub delete: unsafe fn(*mut MultipleReturnTest_ReturnLastValueInt32_Test),
    pub SetUp: unsafe fn(*mut MultipleReturnTest_ReturnLastValueInt32_Test),
    pub TearDown: unsafe fn(*mut MultipleReturnTest_ReturnLastValueInt32_Test),
    pub TestBody: unsafe fn(*mut MultipleReturnTest_ReturnLastValueInt32_Test),
    pub Setup: unsafe fn(*mut MultipleReturnTest_ReturnLastValueInt32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MultipleReturnTest_ReturnLastValueInt32_Test_VTABLE: rt::Const<(
    rt::VTable<MultipleReturnTest_ReturnLastValueInt32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MultipleReturnTest_ReturnLastValueInt32_Test_vtable {
        destroy: MultipleReturnTest_ReturnLastValueInt32_Test::dtor,
        delete: |p0| unsafe {
            MultipleReturnTest_ReturnLastValueInt32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MultipleReturnTest_ReturnLastValueInt32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MultipleReturnTest_ReturnLastValueInt32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MultipleReturnTest::ctor(this as *mut MultipleReturnTest);
        *(this as *mut *const rt::Table) =
            &raw const MultipleReturnTest_ReturnLastValueInt32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MultipleReturnTest::ReturnLastValue(this as *mut MultipleReturnTest, MachineType::Int32());
    }
}

pub static MultipleReturnTest_ReturnLastValueInt32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MultipleReturnTest_ReturnLastValueInt32_Test_test_info_() {
    *MultipleReturnTest_ReturnLastValueInt32_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5f14);
        string::ctor_0(t_1.p(), c"MultipleReturnTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReturnLastValueInt32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    404,
                );
                t_2.live()
            },
            GetTypeId_MultipleReturnTest(),
            SuiteApiResolver_MultipleReturnTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                404,
            ),
            SuiteApiResolver_MultipleReturnTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                404,
            ),
            unique_ptr_5f14::release({
                *t_4.p() = make_unique_d286();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MultipleReturnTest_ReturnLastValueInt32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MultipleReturnTest::dtor(this as *mut MultipleReturnTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTest_ReturnLastValueInt64_Test {
    pub base: MultipleReturnTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTest_ReturnLastValueInt64_Test_vtable {
    pub destroy: unsafe fn(*mut MultipleReturnTest_ReturnLastValueInt64_Test),
    pub delete: unsafe fn(*mut MultipleReturnTest_ReturnLastValueInt64_Test),
    pub SetUp: unsafe fn(*mut MultipleReturnTest_ReturnLastValueInt64_Test),
    pub TearDown: unsafe fn(*mut MultipleReturnTest_ReturnLastValueInt64_Test),
    pub TestBody: unsafe fn(*mut MultipleReturnTest_ReturnLastValueInt64_Test),
    pub Setup: unsafe fn(*mut MultipleReturnTest_ReturnLastValueInt64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MultipleReturnTest_ReturnLastValueInt64_Test_VTABLE: rt::Const<(
    rt::VTable<MultipleReturnTest_ReturnLastValueInt64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MultipleReturnTest_ReturnLastValueInt64_Test_vtable {
        destroy: MultipleReturnTest_ReturnLastValueInt64_Test::dtor,
        delete: |p0| unsafe {
            MultipleReturnTest_ReturnLastValueInt64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MultipleReturnTest_ReturnLastValueInt64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MultipleReturnTest_ReturnLastValueInt64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MultipleReturnTest::ctor(this as *mut MultipleReturnTest);
        *(this as *mut *const rt::Table) =
            &raw const MultipleReturnTest_ReturnLastValueInt64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MultipleReturnTest::ReturnLastValue(this as *mut MultipleReturnTest, MachineType::Int64());
    }
}

pub static MultipleReturnTest_ReturnLastValueInt64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MultipleReturnTest_ReturnLastValueInt64_Test_test_info_() {
    *MultipleReturnTest_ReturnLastValueInt64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4dd1);
        string::ctor_0(t_1.p(), c"MultipleReturnTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReturnLastValueInt64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    408,
                );
                t_2.live()
            },
            GetTypeId_MultipleReturnTest(),
            SuiteApiResolver_MultipleReturnTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                408,
            ),
            SuiteApiResolver_MultipleReturnTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                408,
            ),
            unique_ptr_4dd1::release({
                *t_4.p() = make_unique_6a8e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MultipleReturnTest_ReturnLastValueInt64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MultipleReturnTest::dtor(this as *mut MultipleReturnTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTest_ReturnLastValueFloat32_Test {
    pub base: MultipleReturnTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTest_ReturnLastValueFloat32_Test_vtable {
    pub destroy: unsafe fn(*mut MultipleReturnTest_ReturnLastValueFloat32_Test),
    pub delete: unsafe fn(*mut MultipleReturnTest_ReturnLastValueFloat32_Test),
    pub SetUp: unsafe fn(*mut MultipleReturnTest_ReturnLastValueFloat32_Test),
    pub TearDown: unsafe fn(*mut MultipleReturnTest_ReturnLastValueFloat32_Test),
    pub TestBody: unsafe fn(*mut MultipleReturnTest_ReturnLastValueFloat32_Test),
    pub Setup:
        unsafe fn(*mut MultipleReturnTest_ReturnLastValueFloat32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MultipleReturnTest_ReturnLastValueFloat32_Test_VTABLE: rt::Const<(
    rt::VTable<MultipleReturnTest_ReturnLastValueFloat32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MultipleReturnTest_ReturnLastValueFloat32_Test_vtable {
        destroy: MultipleReturnTest_ReturnLastValueFloat32_Test::dtor,
        delete: |p0| unsafe {
            MultipleReturnTest_ReturnLastValueFloat32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MultipleReturnTest_ReturnLastValueFloat32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MultipleReturnTest_ReturnLastValueFloat32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MultipleReturnTest::ctor(this as *mut MultipleReturnTest);
        *(this as *mut *const rt::Table) =
            &raw const MultipleReturnTest_ReturnLastValueFloat32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MultipleReturnTest::ReturnLastValue(this as *mut MultipleReturnTest, MachineType::Float32());
    }
}

pub static MultipleReturnTest_ReturnLastValueFloat32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MultipleReturnTest_ReturnLastValueFloat32_Test_test_info_() {
    *MultipleReturnTest_ReturnLastValueFloat32_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5a48);
        string::ctor_0(t_1.p(), c"MultipleReturnTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReturnLastValueFloat32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    412,
                );
                t_2.live()
            },
            GetTypeId_MultipleReturnTest(),
            SuiteApiResolver_MultipleReturnTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                412,
            ),
            SuiteApiResolver_MultipleReturnTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                412,
            ),
            unique_ptr_5a48::release({
                *t_4.p() = make_unique_994d();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MultipleReturnTest_ReturnLastValueFloat32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MultipleReturnTest::dtor(this as *mut MultipleReturnTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTest_ReturnLastValueFloat64_Test {
    pub base: MultipleReturnTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTest_ReturnLastValueFloat64_Test_vtable {
    pub destroy: unsafe fn(*mut MultipleReturnTest_ReturnLastValueFloat64_Test),
    pub delete: unsafe fn(*mut MultipleReturnTest_ReturnLastValueFloat64_Test),
    pub SetUp: unsafe fn(*mut MultipleReturnTest_ReturnLastValueFloat64_Test),
    pub TearDown: unsafe fn(*mut MultipleReturnTest_ReturnLastValueFloat64_Test),
    pub TestBody: unsafe fn(*mut MultipleReturnTest_ReturnLastValueFloat64_Test),
    pub Setup:
        unsafe fn(*mut MultipleReturnTest_ReturnLastValueFloat64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MultipleReturnTest_ReturnLastValueFloat64_Test_VTABLE: rt::Const<(
    rt::VTable<MultipleReturnTest_ReturnLastValueFloat64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MultipleReturnTest_ReturnLastValueFloat64_Test_vtable {
        destroy: MultipleReturnTest_ReturnLastValueFloat64_Test::dtor,
        delete: |p0| unsafe {
            MultipleReturnTest_ReturnLastValueFloat64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MultipleReturnTest_ReturnLastValueFloat64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MultipleReturnTest_ReturnLastValueFloat64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MultipleReturnTest::ctor(this as *mut MultipleReturnTest);
        *(this as *mut *const rt::Table) =
            &raw const MultipleReturnTest_ReturnLastValueFloat64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MultipleReturnTest::ReturnLastValue(this as *mut MultipleReturnTest, MachineType::Float64());
    }
}

pub static MultipleReturnTest_ReturnLastValueFloat64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MultipleReturnTest_ReturnLastValueFloat64_Test_test_info_() {
    *MultipleReturnTest_ReturnLastValueFloat64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_871b);
        string::ctor_0(t_1.p(), c"MultipleReturnTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReturnLastValueFloat64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    415,
                );
                t_2.live()
            },
            GetTypeId_MultipleReturnTest(),
            SuiteApiResolver_MultipleReturnTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                415,
            ),
            SuiteApiResolver_MultipleReturnTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                415,
            ),
            unique_ptr_871b::release({
                *t_4.p() = make_unique_3ad6();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MultipleReturnTest_ReturnLastValueFloat64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MultipleReturnTest::dtor(this as *mut MultipleReturnTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTest_ReturnSumOfReturnsInt32_Test {
    pub base: MultipleReturnTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTest_ReturnSumOfReturnsInt32_Test_vtable {
    pub destroy: unsafe fn(*mut MultipleReturnTest_ReturnSumOfReturnsInt32_Test),
    pub delete: unsafe fn(*mut MultipleReturnTest_ReturnSumOfReturnsInt32_Test),
    pub SetUp: unsafe fn(*mut MultipleReturnTest_ReturnSumOfReturnsInt32_Test),
    pub TearDown: unsafe fn(*mut MultipleReturnTest_ReturnSumOfReturnsInt32_Test),
    pub TestBody: unsafe fn(*mut MultipleReturnTest_ReturnSumOfReturnsInt32_Test),
    pub Setup:
        unsafe fn(*mut MultipleReturnTest_ReturnSumOfReturnsInt32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MultipleReturnTest_ReturnSumOfReturnsInt32_Test_VTABLE: rt::Const<(
    rt::VTable<MultipleReturnTest_ReturnSumOfReturnsInt32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MultipleReturnTest_ReturnSumOfReturnsInt32_Test_vtable {
        destroy: MultipleReturnTest_ReturnSumOfReturnsInt32_Test::dtor,
        delete: |p0| unsafe {
            MultipleReturnTest_ReturnSumOfReturnsInt32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MultipleReturnTest_ReturnSumOfReturnsInt32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MultipleReturnTest_ReturnSumOfReturnsInt32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MultipleReturnTest::ctor(this as *mut MultipleReturnTest);
        *(this as *mut *const rt::Table) =
            &raw const MultipleReturnTest_ReturnSumOfReturnsInt32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MultipleReturnTest::ReturnSumOfReturns(this as *mut MultipleReturnTest, MachineType::Int32());
    }
}

pub static MultipleReturnTest_ReturnSumOfReturnsInt32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MultipleReturnTest_ReturnSumOfReturnsInt32_Test_test_info_() {
    *MultipleReturnTest_ReturnSumOfReturnsInt32_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_407b);
        string::ctor_0(t_1.p(), c"MultipleReturnTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReturnSumOfReturnsInt32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    419,
                );
                t_2.live()
            },
            GetTypeId_MultipleReturnTest(),
            SuiteApiResolver_MultipleReturnTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                419,
            ),
            SuiteApiResolver_MultipleReturnTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                419,
            ),
            unique_ptr_407b::release({
                *t_4.p() = make_unique_0d47();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MultipleReturnTest_ReturnSumOfReturnsInt32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MultipleReturnTest::dtor(this as *mut MultipleReturnTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTest_ReturnSumOfReturnsInt64_Test {
    pub base: MultipleReturnTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTest_ReturnSumOfReturnsInt64_Test_vtable {
    pub destroy: unsafe fn(*mut MultipleReturnTest_ReturnSumOfReturnsInt64_Test),
    pub delete: unsafe fn(*mut MultipleReturnTest_ReturnSumOfReturnsInt64_Test),
    pub SetUp: unsafe fn(*mut MultipleReturnTest_ReturnSumOfReturnsInt64_Test),
    pub TearDown: unsafe fn(*mut MultipleReturnTest_ReturnSumOfReturnsInt64_Test),
    pub TestBody: unsafe fn(*mut MultipleReturnTest_ReturnSumOfReturnsInt64_Test),
    pub Setup:
        unsafe fn(*mut MultipleReturnTest_ReturnSumOfReturnsInt64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MultipleReturnTest_ReturnSumOfReturnsInt64_Test_VTABLE: rt::Const<(
    rt::VTable<MultipleReturnTest_ReturnSumOfReturnsInt64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MultipleReturnTest_ReturnSumOfReturnsInt64_Test_vtable {
        destroy: MultipleReturnTest_ReturnSumOfReturnsInt64_Test::dtor,
        delete: |p0| unsafe {
            MultipleReturnTest_ReturnSumOfReturnsInt64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MultipleReturnTest_ReturnSumOfReturnsInt64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MultipleReturnTest_ReturnSumOfReturnsInt64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MultipleReturnTest::ctor(this as *mut MultipleReturnTest);
        *(this as *mut *const rt::Table) =
            &raw const MultipleReturnTest_ReturnSumOfReturnsInt64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MultipleReturnTest::ReturnSumOfReturns(this as *mut MultipleReturnTest, MachineType::Int64());
    }
}

pub static MultipleReturnTest_ReturnSumOfReturnsInt64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MultipleReturnTest_ReturnSumOfReturnsInt64_Test_test_info_() {
    *MultipleReturnTest_ReturnSumOfReturnsInt64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cf00);
        string::ctor_0(t_1.p(), c"MultipleReturnTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReturnSumOfReturnsInt64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    423,
                );
                t_2.live()
            },
            GetTypeId_MultipleReturnTest(),
            SuiteApiResolver_MultipleReturnTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                423,
            ),
            SuiteApiResolver_MultipleReturnTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                423,
            ),
            unique_ptr_cf00::release({
                *t_4.p() = make_unique_9fe1();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MultipleReturnTest_ReturnSumOfReturnsInt64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MultipleReturnTest::dtor(this as *mut MultipleReturnTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTest_ReturnSumOfReturnsFloat32_Test {
    pub base: MultipleReturnTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTest_ReturnSumOfReturnsFloat32_Test_vtable {
    pub destroy: unsafe fn(*mut MultipleReturnTest_ReturnSumOfReturnsFloat32_Test),
    pub delete: unsafe fn(*mut MultipleReturnTest_ReturnSumOfReturnsFloat32_Test),
    pub SetUp: unsafe fn(*mut MultipleReturnTest_ReturnSumOfReturnsFloat32_Test),
    pub TearDown: unsafe fn(*mut MultipleReturnTest_ReturnSumOfReturnsFloat32_Test),
    pub TestBody: unsafe fn(*mut MultipleReturnTest_ReturnSumOfReturnsFloat32_Test),
    pub Setup:
        unsafe fn(*mut MultipleReturnTest_ReturnSumOfReturnsFloat32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MultipleReturnTest_ReturnSumOfReturnsFloat32_Test_VTABLE: rt::Const<(
    rt::VTable<MultipleReturnTest_ReturnSumOfReturnsFloat32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MultipleReturnTest_ReturnSumOfReturnsFloat32_Test_vtable {
        destroy: MultipleReturnTest_ReturnSumOfReturnsFloat32_Test::dtor,
        delete: |p0| unsafe {
            MultipleReturnTest_ReturnSumOfReturnsFloat32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MultipleReturnTest_ReturnSumOfReturnsFloat32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MultipleReturnTest_ReturnSumOfReturnsFloat32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MultipleReturnTest::ctor(this as *mut MultipleReturnTest);
        *(this as *mut *const rt::Table) =
            &raw const MultipleReturnTest_ReturnSumOfReturnsFloat32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MultipleReturnTest::ReturnSumOfReturns(this as *mut MultipleReturnTest, MachineType::Float32());
    }
}

pub static MultipleReturnTest_ReturnSumOfReturnsFloat32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MultipleReturnTest_ReturnSumOfReturnsFloat32_Test_test_info_() {
    *MultipleReturnTest_ReturnSumOfReturnsFloat32_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6045);
        string::ctor_0(t_1.p(), c"MultipleReturnTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReturnSumOfReturnsFloat32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    427,
                );
                t_2.live()
            },
            GetTypeId_MultipleReturnTest(),
            SuiteApiResolver_MultipleReturnTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                427,
            ),
            SuiteApiResolver_MultipleReturnTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                427,
            ),
            unique_ptr_6045::release({
                *t_4.p() = __Cr_make_unique_f4ed_712_7f4ed();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MultipleReturnTest_ReturnSumOfReturnsFloat32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MultipleReturnTest::dtor(this as *mut MultipleReturnTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTest_ReturnSumOfReturnsFloat64_Test {
    pub base: MultipleReturnTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTest_ReturnSumOfReturnsFloat64_Test_vtable {
    pub destroy: unsafe fn(*mut MultipleReturnTest_ReturnSumOfReturnsFloat64_Test),
    pub delete: unsafe fn(*mut MultipleReturnTest_ReturnSumOfReturnsFloat64_Test),
    pub SetUp: unsafe fn(*mut MultipleReturnTest_ReturnSumOfReturnsFloat64_Test),
    pub TearDown: unsafe fn(*mut MultipleReturnTest_ReturnSumOfReturnsFloat64_Test),
    pub TestBody: unsafe fn(*mut MultipleReturnTest_ReturnSumOfReturnsFloat64_Test),
    pub Setup:
        unsafe fn(*mut MultipleReturnTest_ReturnSumOfReturnsFloat64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MultipleReturnTest_ReturnSumOfReturnsFloat64_Test_VTABLE: rt::Const<(
    rt::VTable<MultipleReturnTest_ReturnSumOfReturnsFloat64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MultipleReturnTest_ReturnSumOfReturnsFloat64_Test_vtable {
        destroy: MultipleReturnTest_ReturnSumOfReturnsFloat64_Test::dtor,
        delete: |p0| unsafe {
            MultipleReturnTest_ReturnSumOfReturnsFloat64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MultipleReturnTest_ReturnSumOfReturnsFloat64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MultipleReturnTest_ReturnSumOfReturnsFloat64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MultipleReturnTest::ctor(this as *mut MultipleReturnTest);
        *(this as *mut *const rt::Table) =
            &raw const MultipleReturnTest_ReturnSumOfReturnsFloat64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MultipleReturnTest::ReturnSumOfReturns(this as *mut MultipleReturnTest, MachineType::Float64());
    }
}

pub static MultipleReturnTest_ReturnSumOfReturnsFloat64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MultipleReturnTest_ReturnSumOfReturnsFloat64_Test_test_info_() {
    *MultipleReturnTest_ReturnSumOfReturnsFloat64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_59f4);
        string::ctor_0(t_1.p(), c"MultipleReturnTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReturnSumOfReturnsFloat64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    430,
                );
                t_2.live()
            },
            GetTypeId_MultipleReturnTest(),
            SuiteApiResolver_MultipleReturnTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                430,
            ),
            SuiteApiResolver_MultipleReturnTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                430,
            ),
            unique_ptr_59f4::release({
                *t_4.p() = make_unique_ed97();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MultipleReturnTest_ReturnSumOfReturnsFloat64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MultipleReturnTest::dtor(this as *mut MultipleReturnTest); }
}
