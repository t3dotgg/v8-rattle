// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/fuzzer/multi-return.cc

use crate::builtin_definitions::builtin;
use crate::include::v8_context::Context_Scope;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::Isolate_Scope;
use crate::include::v8_local_handle::HandleScope;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{unique_ptr_Node_ptr_array, unique_ptr_i32_array};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::basic_string_view;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::base::memory::ReadLittleEndianValue_usize;
use crate::src::base::unique_array::UniqueArray;
use crate::src::codegen::assembler::AssemblerOptions;
use crate::src::codegen::machine_type::{MachineReprToString, MachineType, machine_representation, machine_semantic};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::codegen::signature::{
    SignatureBuilder_FunctionSig_ValueType, SignatureBuilder_MachineSignature_MachineType,
};
use crate::src::compiler::backend::instruction_selector::InstructionSelector;
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::machine_operator::{MachineOperatorBuilder_AlignmentRequirements, truncate_kind};
use crate::src::compiler::node::Node;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::pipeline::Pipeline;
use crate::src::compiler::raw_machine_assembler::RawMachineAssembler;
use crate::src::compiler::wasm_compiler_definitions::{GetWasmCallDescriptor_ValueType, kWasmIndirectFunction};
use crate::src::copies::lib::__memory::shared_ptr::make_shared_WasmModule_0;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::simulator::internal_GeneratedCode_f6563;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::code_kind;
use crate::src::wasm::function_compiler::WasmCompilationResult;
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode, WasmCodeRefScope};
use crate::src::wasm::wasm_code_pointer_table::{GetProcessWideWasmCodePointerTable, WasmCodePointerTable};
use crate::src::wasm::wasm_engine::{GetWasmEngine, WasmEngine};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_limits::{kV8MaxWasmFunctionParams, kV8MaxWasmFunctionReturns};
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::fuzzer::fuzzer_support::FuzzerSupport;

pub static kTypes: rt::Const<[MachineType; 5]> = rt::Const::new([
    MachineType { representation_: machine_representation::kNone, semantic_: machine_semantic::kNone },
    MachineType { representation_: machine_representation::kWord64, semantic_: machine_semantic::kInt64 },
    MachineType { representation_: machine_representation::kWord32, semantic_: machine_semantic::kInt32 },
    MachineType { representation_: machine_representation::kFloat32, semantic_: machine_semantic::kNumber },
    MachineType { representation_: machine_representation::kFloat64, semantic_: machine_semantic::kNumber },
]);

pub const kNumTypes: i32 = size_of::<[i8; 5]>() as i32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InputProvider {
    pub current_: *const u8,
    pub end_: *const u8,
}

impl InputProvider {
    #[inline]
    pub unsafe fn new(data: *const u8, size: usize) -> Self { Self { current_: data, end_: data.add(size) } }

    #[inline]
    pub unsafe fn NumNonZeroBytes(this: *mut Self, offset: usize, limit: i32) -> usize {
        let mut p = (*this).current_.add(offset);
        while p < (*this).end_ {
            if rt::rem(*p as i32, limit) == 0 {
                break;
            }
            p = p.add(1);
        }
        (rt::ptr_diff(p, (*this).current_) as usize).wrapping_sub(offset)
    }

    #[inline]
    pub unsafe fn NextInt8(this: *mut Self, limit: i32) -> i32 {
        if (*this).current_ == (*this).end_ {
            return 0;
        }
        let result = *(*this).current_;
        (*this).current_ = (*this).current_.add(1);
        rt::rem(result as i32, limit)
    }

    #[inline]
    pub unsafe fn NextInt32(this: *mut Self, limit: i32) -> i32 {
        if (*this).current_.add(size_of::<u32>()) > (*this).end_ {
            return 0;
        }
        let result = ReadLittleEndianValue_usize::<i32>((*this).current_ as usize);
        (*this).current_ = (*this).current_.add(size_of::<u32>());
        rt::rem(result, limit)
    }
}

pub unsafe fn RandomType(input: *mut InputProvider) -> MachineType {
    *(kTypes.p() as *const MachineType).offset(InputProvider::NextInt8(input, kNumTypes) as isize)
}

pub unsafe fn index(type_: MachineType) -> i32 { type_.representation() as i32 }

pub unsafe fn Constant(m: *mut RawMachineAssembler, type_: MachineType, value: i32) -> *mut Node {
    match type_.representation() {
        machine_representation::kWord32 => RawMachineAssembler::Int32Constant(m, value),
        machine_representation::kWord64 => RawMachineAssembler::Int64Constant(m, value as isize),
        machine_representation::kFloat32 => RawMachineAssembler::Float32Constant(m, value as f32),
        machine_representation::kFloat64 => RawMachineAssembler::Float64Constant(m, value as f64),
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

pub unsafe fn CreateRandomCallDescriptor(
    zone: *mut Zone,
    return_count: usize,
    param_count: usize,
    input: *mut InputProvider,
) -> *mut CallDescriptor {
    let mut builder = SignatureBuilder_FunctionSig_ValueType::new(zone, return_count, param_count);
    for _ in 0..param_count {
        let type_ = RandomType(input);
        SignatureBuilder_FunctionSig_ValueType::AddParam(&raw mut builder, ValueType::For(type_));
    }
    // Read the end byte of the parameters.
    InputProvider::NextInt8(input, 1);
    for _ in 0..return_count {
        let type_ = RandomType(input);
        SignatureBuilder_FunctionSig_ValueType::AddReturn(&raw mut builder, ValueType::For(type_));
    }
    GetWasmCallDescriptor_ValueType(
        zone,
        SignatureBuilder_FunctionSig_ValueType::Get(&raw const builder),
        kWasmIndirectFunction,
        false,
    )
}

pub unsafe fn AllocateNativeModule(
    isolate: *mut Isolate,
    code_size: usize,
) -> shared_ptr<NativeModule, *mut NativeModule> {
    let mut module = make_shared_WasmModule_0();
    let _module = rt::guard(&raw mut module);
    (*module.op_arrow()).num_declared_functions = 1;
    // We have to add the code object to a NativeModule, because the
    // WasmCallDescriptor assumes that code is on the native heap and not
    // within a code object.
    let mut native_module: shared_ptr<NativeModule, *mut NativeModule> = {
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
            shared_ptr::<WasmModule, *const WasmModule>::__Cr_new_T_418_96f2b(&raw mut module),
            code_size,
        )
    };
    let _native_module = rt::guard(&raw mut native_module);
    NativeModule::SetWireBytes(
        native_module.op_arrow(),
        &mut rt::scoped(UniqueArray::<u8, *const u8>::base_new_b2129()).0,
    );
    core::mem::forget(_native_module);
    native_module
}

#[cfg(feature = "v8_simple_multi_return_fuzzer")]
pub unsafe fn LLVMFuzzerInitialize(argc: *mut i32, argv: *mut *mut *mut i8) -> i32 {
    FuzzerSupport::InitializeFuzzerSupport(argc, argv);
    0
}

#[cfg(feature = "v8_simple_multi_return_fuzzer")]
pub unsafe fn LLVMFuzzerTestOneInput(data: *const u8, size: usize) -> i32 {
    let support = FuzzerSupport::Get();
    let isolate = FuzzerSupport::GetIsolate(support);
    let i_isolate = isolate as *mut Isolate;
    let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate));
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(context_scope, Context_Scope);
    Context_Scope::ctor(context_scope, FuzzerSupport::GetContext(support));
    let _context_scope = rt::guard(context_scope);
    rt::local!(try_catch, TryCatch);
    TryCatch::ctor(try_catch, isolate);
    let _try_catch = rt::guard(try_catch);
    rt::local!(allocator, AccountingAllocator);
    AccountingAllocator::ctor(allocator);
    let _allocator = rt::guard(allocator);
    rt::local!(zone, Zone);
    Zone::ctor(zone, allocator, c"LLVMFuzzerTestOneInput".as_ptr());
    let _zone = rt::guard(zone);
    let mut input = InputProvider::new(data, size);
    // Create randomized descriptor.
    let param_count = InputProvider::NumNonZeroBytes(&raw mut input, 0, kNumTypes);
    if param_count > kV8MaxWasmFunctionParams {
        return 0;
    }
    let return_count = InputProvider::NumNonZeroBytes(&raw mut input, param_count.wrapping_add(1), kNumTypes);
    if return_count > kV8MaxWasmFunctionReturns {
        return 0;
    }
    let desc = CreateRandomCallDescriptor(zone, return_count, param_count, &raw mut input);
    if (*v8_flags.p()).wasm_fuzzer_gen_test.to_bool() {
        // Print some debugging output which describes the produced signature.
        rt::printf(c"[".as_ptr(), rt::va!());
        for j in 0..param_count {
            // Parameter 0 is the WasmContext.
            rt::printf(
                c" %s".as_ptr(),
                rt::va!(MachineReprToString(
                    CallDescriptor::GetParameterType(desc, j.wrapping_add(1)).representation()
                )),
            );
        }
        rt::printf(c" ] -> [".as_ptr(), rt::va!());
        let mut j: usize = 0;
        while j < CallDescriptor::ReturnCount(desc) {
            rt::printf(
                c" %s".as_ptr(),
                rt::va!(MachineReprToString(CallDescriptor::GetReturnType(desc, j).representation())),
            );
            j = j.wrapping_add(1);
        }
        rt::printf(c" ]\n\n".as_ptr(), rt::va!());
    }
    // Count parameters of each type.
    // Trivial hash table for the number of occurrences of parameter types. The
    // MachineRepresentation of the parameter types is used as hash code.
    let mut counts: [i32; machine_representation::kLastRepresentation as usize + 1] =
        [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    for i in 0..param_count {
        // Parameter 0 is the WasmContext.
        let p_1 = (&raw mut counts as *mut i32)
            .offset(index(CallDescriptor::GetParameterType(desc, i.wrapping_add(1))) as isize);
        *p_1 = (*p_1).wrapping_add(1);
    }
    // Generate random inputs.
    let mut inputs = unique_ptr_i32_array::new_445(rt::operator_new(rt::array_size::<i32>(param_count, 0)) as *mut i32);
    let _inputs = rt::guard(&raw mut inputs);
    let n_3 = CallDescriptor::ReturnCount(desc);
    let mut outputs = unique_ptr_i32_array::new_445(rt::operator_new(rt::array_size::<i32>(n_3, 0)) as *mut i32);
    let _outputs = rt::guard(&raw mut outputs);
    for i in 0..param_count {
        *inputs.__Cr_op_index_usize_const_49957(i) = InputProvider::NextInt32(&raw mut input, 10000);
    }
    rt::local!(callee, RawMachineAssembler);
    RawMachineAssembler::ctor(
        callee,
        i_isolate,
        Zone::New_TFGraph(zone, zone),
        desc,
        MachineType::PointerRepresentation(),
        InstructionSelector::SupportedMachineOperatorFlags(),
        MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
    );
    // Generate callee, returning random picks of its parameters.
    let n_5 = CallDescriptor::ParameterCount(desc).wrapping_add(2);
    let mut params =
        unique_ptr_Node_ptr_array::new_445(rt::operator_new(rt::array_size::<*mut Node>(n_5, 0)) as *mut *mut Node);
    let _params = rt::guard(&raw mut params);
    // The first input of a return is the number of stack slots that should be
    // popped before returning.
    let n_7 = CallDescriptor::ReturnCount(desc).wrapping_add(1);
    let mut returns =
        unique_ptr_Node_ptr_array::new_445(rt::operator_new(rt::array_size::<*mut Node>(n_7, 0)) as *mut *mut Node);
    let _returns = rt::guard(&raw mut returns);
    for i in 0..param_count {
        // Parameter(0) is the WasmContext.
        *params.__Cr_op_index_usize_const_49957(i) = RawMachineAssembler::Parameter(callee, i.wrapping_add(1));
    }
    let mut i: usize = 0;
    while i < CallDescriptor::ReturnCount(desc) {
        let type_ = CallDescriptor::GetReturnType(desc, i);
        // Find a random same-type parameter to return. Use a constant if none.
        if *(&raw mut counts as *mut i32).offset(index(type_) as isize) == 0 {
            *returns.__Cr_op_index_usize_const_49957(i) = Constant(callee, type_, 42);
            *outputs.__Cr_op_index_usize_const_49957(i) = 42;
        } else {
            let mut n =
                InputProvider::NextInt32(&raw mut input, *(&raw mut counts as *mut i32).offset(index(type_) as isize));
            let mut k: i32 = 0;
            while CallDescriptor::GetParameterType(desc, k.wrapping_add(1) as usize)
                .op_ne(CallDescriptor::GetReturnType(desc, i))
                || {
                    n = n.wrapping_sub(1);
                    n
                } > 0
            {
                k = k.wrapping_add(1);
            }
            *returns.__Cr_op_index_usize_const_49957(i) = *params.__Cr_op_index_usize_const_49957(k as usize);
            *outputs.__Cr_op_index_usize_const_49957(i) = *inputs.__Cr_op_index_usize_const_49957(k as usize);
        }
        i = i.wrapping_add(1);
    }
    RawMachineAssembler::Return_i32(callee, CallDescriptor::ReturnCount(desc) as i32, returns.get());
    rt::local!(info, OptimizedCompilationInfo);
    OptimizedCompilationInfo::ctor(
        info,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"testing".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        zone,
        code_kind::WASM_FUNCTION,
        builtin::NoBuiltinId,
    );
    let _info = rt::guard(info);
    rt::local!(wasm_result, WasmCompilationResult);
    Pipeline::GenerateWasmCodeForTesting(
        wasm_result,
        info,
        i_isolate,
        desc,
        RawMachineAssembler::graph(callee),
        AssemblerOptions::Default_(i_isolate),
        RawMachineAssembler::ExportForTest(callee),
    );
    let _wasm_result = rt::guard(wasm_result);
    rt::check!(WasmCompilationResult::succeeded(wasm_result), V8_Fatal, c"wasm_result.succeeded()");
    let mut module = AllocateNativeModule(i_isolate, (*wasm_result).code_desc.instr_size as usize);
    let _module = rt::guard(&raw mut module);
    rt::local!(wasm_code_ref_scope, WasmCodeRefScope);
    WasmCodeRefScope::ctor(wasm_code_ref_scope);
    let _wasm_code_ref_scope = rt::guard(wasm_code_ref_scope);
    let wasm_code =
        NativeModule::AddCodeForTesting(module.op_arrow(), wasm_result, CallDescriptor::signature_hash(desc));
    let code_pointer = WasmCodePointerTable::AllocateAndInitializeEntry(
        GetProcessWideWasmCodePointerTable(),
        WasmCode::instruction_start(wasm_code),
        WasmCode::signature_hash(wasm_code),
    );
    // Generate wrapper.
    let mut expect: i32 = 0;
    let mut sig_builder = SignatureBuilder_MachineSignature_MachineType::new(zone, 1, 0);
    SignatureBuilder_MachineSignature_MachineType::AddReturn(&raw mut sig_builder, MachineType::Int32());
    // The wrapper is called from C++ and calls an off-heap WasmCode function.
    // Initialize the root register so runtime calls or traps can access the
    // isolate.
    let wrapper_desc = Linkage::GetSimplifiedCDescriptor(
        zone,
        SignatureBuilder_MachineSignature_MachineType::Get(&raw const sig_builder),
        Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister),
        Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
    );
    rt::local!(caller, RawMachineAssembler);
    RawMachineAssembler::ctor(
        caller,
        i_isolate,
        Zone::New_TFGraph(zone, zone),
        wrapper_desc,
        MachineType::PointerRepresentation(),
        InstructionSelector::SupportedMachineOperatorFlags(),
        MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
    );
    *params.__Cr_op_index_usize_const_49957(0) =
        RawMachineAssembler::IntPtrConstant(caller, code_pointer.value() as isize);
    // WasmContext dummy.
    *params.__Cr_op_index_usize_const_49957(1) =
        RawMachineAssembler::PointerConstant(caller, std::ptr::null_mut::<rt::c_void>());
    for i in 0..param_count {
        *params.__Cr_op_index_usize_const_49957(i.wrapping_add(2)) = Constant(
            caller,
            CallDescriptor::GetParameterType(desc, i.wrapping_add(1)),
            *inputs.__Cr_op_index_usize_const_49957(i),
        );
    }
    let call = RawMachineAssembler::AddNode_i32(
        caller,
        CommonOperatorBuilder::Call(RawMachineAssembler::common(caller), desc),
        param_count.wrapping_add(2) as i32,
        params.get(),
    );
    let mut ret_ = Constant(caller, MachineType::Int32(), 0);
    let mut i: usize = 0;
    while i < CallDescriptor::ReturnCount(desc) {
        'next: {
            // Skip roughly one third of the outputs.
            if InputProvider::NextInt8(&raw mut input, 3) == 0 {
                break 'next;
            }
            let ret_i: *mut Node = if CallDescriptor::ReturnCount(desc) == 1 {
                call
            } else {
                RawMachineAssembler::AddNode_Operator_ptr_Node_ptr_1166(
                    caller,
                    CommonOperatorBuilder::Projection(RawMachineAssembler::common(caller), i),
                    call,
                )
            };
            ret_ = RawMachineAssembler::Int32Add(
                caller,
                ret_,
                ToInt32(caller, CallDescriptor::GetReturnType(desc, i), ret_i),
            );
            expect = expect.wrapping_add(*outputs.__Cr_op_index_usize_const_49957(i));
        }
        i = i.wrapping_add(1);
    }
    RawMachineAssembler::Return(caller, ret_);
    // Call the wrapper.
    rt::local!(wrapper_info, OptimizedCompilationInfo);
    OptimizedCompilationInfo::ctor(
        wrapper_info,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"wrapper".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        zone,
        code_kind::FOR_TESTING,
        builtin::NoBuiltinId,
    );
    let _wrapper_info = rt::guard(wrapper_info);
    let wrapper_code = DirectHandle::<Code>::internal_new_T_674_f08ef(
        Pipeline::GenerateCodeForTesting_CallDescriptor_ptr(
            wrapper_info,
            i_isolate,
            wrapper_desc,
            RawMachineAssembler::graph(caller),
            &AssemblerOptions::Default_(i_isolate),
            RawMachineAssembler::ExportForTest(caller),
        )
        .ToHandleChecked(),
    );
    let mut fn_ =
        internal_GeneratedCode_f6563::<i32, unsafe fn() -> i32>::internal_FromCode_Isolate_ptr_Tagged_Code_be08f(
            i_isolate,
            wrapper_code.internal_op_deref_const_6bcd5(),
        );
    let result = internal_GeneratedCode_f6563::<i32, unsafe fn() -> i32>::internal_Call_4eda5(&raw mut fn_);
    WasmCodePointerTable::FreeEntry(GetProcessWideWasmCodePointerTable(), code_pointer);
    let _cmp = base_CmpEQImpl_T_T_424_52daf(expect, result);
    rt::check!(_cmp, V8_Fatal, c"expect == result");
    0
}
