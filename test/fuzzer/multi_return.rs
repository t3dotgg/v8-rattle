// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/fuzzer/multi-return.cc

use crate::builtin_definitions::builtin;
use crate::include::v8_context::ContextScope;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::IsolateScope;
use crate::include::v8_local_handle::HandleScope;
use crate::lib::memory::{UniquePtrI32ArrayI32, UniquePtrNodePtrArray, make_shared_2, shared_ptr};
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{check, check_eq, unreachable};
use crate::src::base::memory::read_little_endian_value;
use crate::src::base::unique_array::UniqueArray;
use crate::src::codegen::assembler::AssemblerOptions;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineSemantic, MachineType, machine_repr_to_string};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::codegen::signature::{SignatureBuilderFunctionSig, SignatureBuilderMachineSignature};
use crate::src::compiler::backend::instruction_selector::InstructionSelector;
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::linkage::{CallDescriptor, CallDescriptorFlag, Linkage};
use crate::src::compiler::machine_operator::{AlignmentRequirements, TruncateKind};
use crate::src::compiler::node::Node;
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::pipeline::Pipeline;
use crate::src::compiler::raw_machine_assembler::RawMachineAssembler;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::wasm_compiler_definitions::{WasmCallKind, get_wasm_call_descriptor};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::simulator::GeneratedCode_3;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::wasm::function_compiler::WasmCompilationResult;
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode, WasmCodeRefScope};
use crate::src::wasm::wasm_code_pointer_table::{WasmCodePointerTable, get_process_wide_wasm_code_pointer_table};
use crate::src::wasm::wasm_engine::{WasmEngine, get_wasm_engine};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_limits::{V8_MAX_WASM_FUNCTION_PARAMS, V8_MAX_WASM_FUNCTION_RETURNS};
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::fuzzer::fuzzer_support::FuzzerSupport;

pub static TYPES: rt::Const<[MachineType; 5]> = rt::Const::new([
    MachineType { representation: MachineRepresentation::None, semantic: MachineSemantic::None },
    MachineType { representation: MachineRepresentation::Word64, semantic: MachineSemantic::Int64 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Float32, semantic: MachineSemantic::Number },
    MachineType { representation: MachineRepresentation::Float64, semantic: MachineSemantic::Number },
]);

pub const NUM_TYPES: i32 = rt::len(TYPES.p()) as i32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InputProvider {
    pub current: *const u8,
    pub end: *const u8,
}

impl InputProvider {
    #[inline]
    pub unsafe fn new(data: *const u8, size: usize) -> Self { Self { current: data, end: data.add(size) } }

    #[inline]
    pub unsafe fn num_non_zero_bytes(this: *mut Self, offset: usize, limit: i32) -> usize {
        let mut p = (*this).current.add(offset);
        while p < (*this).end {
            if rt::rem(*p as i32, limit) == 0 {
                break;
            }
            p = p.add(1);
        }
        (rt::ptr_diff(p, (*this).current) as usize).wrapping_sub(offset)
    }

    #[inline]
    pub unsafe fn next_int8(this: *mut Self, limit: i32) -> i32 {
        if (*this).current == (*this).end {
            return 0;
        }
        let result = *(*this).current;
        (*this).current = (*this).current.add(1);
        rt::rem(result as i32, limit)
    }

    #[inline]
    pub unsafe fn next_int32(this: *mut Self, limit: i32) -> i32 {
        if (*this).current.add(size_of::<u32>()) > (*this).end {
            return 0;
        }
        let result = read_little_endian_value::<i32>((*this).current as usize);
        (*this).current = (*this).current.add(size_of::<u32>());
        rt::rem(result, limit)
    }
}

pub unsafe fn random_type(input: *mut InputProvider) -> MachineType {
    *(TYPES.p() as *const MachineType).offset(InputProvider::next_int8(input, NUM_TYPES) as isize)
}

pub unsafe fn index(type_: MachineType) -> i32 { type_.representation() as i32 }

pub unsafe fn constant(m: *mut RawMachineAssembler, type_: MachineType, value: i32) -> *mut Node {
    match type_.representation() {
        MachineRepresentation::Word32 => RawMachineAssembler::int32_constant(m, value),
        MachineRepresentation::Word64 => RawMachineAssembler::int64_constant(m, value as isize),
        MachineRepresentation::Float32 => RawMachineAssembler::float32_constant(m, value as f32),
        MachineRepresentation::Float64 => RawMachineAssembler::float64_constant(m, value as f64),
        _ => unreachable!(),
    }
}

pub unsafe fn to_int32(m: *mut RawMachineAssembler, type_: MachineType, a: *mut Node) -> *mut Node {
    match type_.representation() {
        MachineRepresentation::Word32 => a,
        MachineRepresentation::Word64 => RawMachineAssembler::truncate_int64_to_int32(m, a),
        MachineRepresentation::Float32 => {
            RawMachineAssembler::truncate_float32_to_int32(m, a, TruncateKind::ArchitectureDefault)
        }
        MachineRepresentation::Float64 => RawMachineAssembler::round_float64_to_int32(m, a),
        _ => unreachable!(),
    }
}

pub unsafe fn create_random_call_descriptor(
    zone: *mut Zone,
    return_count: usize,
    param_count: usize,
    input: *mut InputProvider,
) -> *mut CallDescriptor {
    let mut builder = SignatureBuilderFunctionSig::new(zone, return_count, param_count);
    for _ in 0..param_count {
        let type_ = random_type(input);
        SignatureBuilderFunctionSig::add_param(&raw mut builder, ValueType::for_(type_));
    }
    // Read the end byte of the parameters.
    InputProvider::next_int8(input, 1);
    for _ in 0..return_count {
        let type_ = random_type(input);
        SignatureBuilderFunctionSig::add_return(&raw mut builder, ValueType::for_(type_));
    }
    get_wasm_call_descriptor::<ValueType>(
        zone,
        SignatureBuilderFunctionSig::get(&raw const builder),
        WasmCallKind::WasmIndirectFunction,
        false,
    )
}

pub unsafe fn allocate_native_module(isolate: *mut Isolate, code_size: usize) -> shared_ptr<NativeModule> {
    rt::scoped!(shared_ptr<WasmModule>, module = make_shared_2::<WasmModule>());
    (*module.arrow()).num_declared_functions = 1;
    // We have to add the code object to a NativeModule, because the
    // WasmCallDescriptor assumes that code is on the native heap and not
    // within a code object.
    let mut native_module: shared_ptr<NativeModule> = {
        rt::temp!(t, CompileTimeImports);
        WasmEngine::new_native_module(
            get_wasm_engine(),
            isolate,
            WasmEnabledFeatures::all(),
            WasmDetectedFeatures::new(),
            {
                CompileTimeImports::construct(t.p());
                t.live()
            },
            shared_ptr::<WasmModule, *const WasmModule>::from_shared_ptr_move(&raw mut module),
            code_size,
        )
    };
    let _native_module = rt::guard(&raw mut native_module);
    NativeModule::set_wire_bytes(native_module.arrow(), &mut rt::scoped(UniqueArray::<u8, *const u8>::new()).0);
    core::mem::forget(_native_module);
    native_module
}

#[cfg(feature = "v8_simple_multi_return_fuzzer")]
pub unsafe fn llvm_fuzzer_initialize(argc: *mut i32, argv: *mut *mut *mut i8) -> i32 {
    FuzzerSupport::initialize_fuzzer_support(argc, argv);
    0
}

#[cfg(feature = "v8_simple_multi_return_fuzzer")]
pub unsafe fn llvm_fuzzer_test_one_input(data: *const u8, size: usize) -> i32 {
    let support = FuzzerSupport::get();
    let isolate = FuzzerSupport::get_isolate(support);
    let i_isolate = isolate as *mut Isolate;
    let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(context_scope = ContextScope::construct(FuzzerSupport::get_context(support)));
    rt::object!(try_catch = TryCatch::construct(isolate));
    rt::object!(allocator = AccountingAllocator::construct());
    rt::object!(zone = Zone::construct(allocator, c"LLVMFuzzerTestOneInput".as_ptr()));
    let mut input = InputProvider::new(data, size);
    // Create randomized descriptor.
    let param_count = InputProvider::num_non_zero_bytes(&raw mut input, 0, NUM_TYPES);
    if param_count > V8_MAX_WASM_FUNCTION_PARAMS {
        return 0;
    }
    let return_count = InputProvider::num_non_zero_bytes(&raw mut input, param_count + 1, NUM_TYPES);
    if return_count > V8_MAX_WASM_FUNCTION_RETURNS {
        return 0;
    }
    let desc = create_random_call_descriptor(zone, return_count, param_count, &raw mut input);
    if (*V8_FLAGS.p()).wasm_fuzzer_gen_test.to_bool() {
        // Print some debugging output which describes the produced signature.
        rt::printf(c"[".as_ptr(), rt::va!());
        for j in 0..param_count {
            // Parameter 0 is the WasmContext.
            rt::printf(
                c" %s".as_ptr(),
                rt::va!(machine_repr_to_string(CallDescriptor::get_parameter_type(desc, j + 1).representation())),
            );
        }
        rt::printf(c" ] -> [".as_ptr(), rt::va!());
        let mut j: usize = 0;
        while j < CallDescriptor::return_count(desc) {
            rt::printf(
                c" %s".as_ptr(),
                rt::va!(machine_repr_to_string(CallDescriptor::get_return_type(desc, j).representation())),
            );
            j += 1;
        }
        rt::printf(c" ]\n\n".as_ptr(), rt::va!());
    }
    // Count parameters of each type.
    // Trivial hash table for the number of occurrences of parameter types. The
    // MachineRepresentation of the parameter types is used as hash code.
    let mut counts: [i32; MachineRepresentation::LastRepresentation as usize + 1] =
        [0; MachineRepresentation::LastRepresentation as usize + 1];
    for i in 0..param_count {
        // Parameter 0 is the WasmContext.
        let p = (&raw mut counts as *mut i32).offset(index(CallDescriptor::get_parameter_type(desc, i + 1)) as isize);
        *p = (*p).wrapping_add(1);
    }
    // Generate random inputs.
    rt::scoped!(
        UniquePtrI32ArrayI32,
        inputs = UniquePtrI32ArrayI32::with_ptr(rt::operator_new(rt::array_size::<i32>(param_count, 0)) as *mut i32)
    );
    rt::scoped!(
        UniquePtrI32ArrayI32,
        outputs = UniquePtrI32ArrayI32::with_ptr(rt::operator_new(rt::array_size::<i32>(
            CallDescriptor::return_count(desc),
            0
        )) as *mut i32)
    );
    for i in 0..param_count {
        *inputs.index(i) = InputProvider::next_int32(&raw mut input, 10000);
    }
    rt::local!(
        callee = RawMachineAssembler::construct(
            i_isolate,
            Zone::make_zone::<TFGraph>(zone, zone),
            desc,
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            AlignmentRequirements::full_unaligned_access_support()
        )
    );
    // Generate callee, returning random picks of its parameters.
    rt::scoped!(
        UniquePtrNodePtrArray,
        params = UniquePtrNodePtrArray::with_ptr(rt::operator_new(rt::array_size::<*mut Node>(
            CallDescriptor::parameter_count(desc).wrapping_add(2),
            0
        )) as *mut *mut Node)
    );
    // The first input of a return is the number of stack slots that should be
    // popped before returning.
    rt::scoped!(
        UniquePtrNodePtrArray,
        returns = UniquePtrNodePtrArray::with_ptr(rt::operator_new(rt::array_size::<*mut Node>(
            CallDescriptor::return_count(desc).wrapping_add(1),
            0
        )) as *mut *mut Node)
    );
    for i in 0..param_count {
        // Parameter(0) is the WasmContext.
        *params.index(i) = RawMachineAssembler::parameter(callee, i + 1);
    }
    let mut i: usize = 0;
    while i < CallDescriptor::return_count(desc) {
        let type_ = CallDescriptor::get_return_type(desc, i);
        // Find a random same-type parameter to return. Use a constant if none.
        if *(&raw mut counts as *mut i32).offset(index(type_) as isize) == 0 {
            *returns.index(i) = constant(callee, type_, 42);
            *outputs.index(i) = 42;
        } else {
            let mut n =
                InputProvider::next_int32(&raw mut input, *(&raw mut counts as *mut i32).offset(index(type_) as isize));
            let mut k: i32 = 0;
            while CallDescriptor::get_parameter_type(desc, k.wrapping_add(1) as usize)
                .op_ne(CallDescriptor::get_return_type(desc, i))
                || {
                    n = n.wrapping_sub(1);
                    n
                } > 0
            {
                k = k.wrapping_add(1);
            }
            *returns.index(i) = *params.index(k as usize);
            *outputs.index(i) = *inputs.index(k as usize);
        }
        i += 1;
    }
    RawMachineAssembler::return_i32(callee, CallDescriptor::return_count(desc) as i32, returns.get());
    rt::object!(
        info = OptimizedCompilationInfo::construct(
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"testing".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData
            },
            zone,
            CodeKind::WASM_FUNCTION,
            builtin::NoBuiltinId
        )
    );
    rt::object!(
        WasmCompilationResult,
        wasm_result = Pipeline::generate_wasm_code_for_testing(
            info,
            i_isolate,
            desc,
            RawMachineAssembler::graph(callee),
            AssemblerOptions::default(i_isolate),
            RawMachineAssembler::export_for_test(callee)
        )
    );
    check!(WasmCompilationResult::succeeded(wasm_result), c"wasm_result.succeeded()");
    rt::scoped!(
        shared_ptr<NativeModule>,
        module = allocate_native_module(i_isolate, (*wasm_result).code_desc.instr_size as usize)
    );
    rt::object!(wasm_code_ref_scope = WasmCodeRefScope::construct());
    let wasm_code =
        NativeModule::add_code_for_testing(module.arrow(), wasm_result, CallDescriptor::signature_hash(desc));
    let code_pointer = WasmCodePointerTable::allocate_and_initialize_entry(
        get_process_wide_wasm_code_pointer_table(),
        WasmCode::instruction_start(wasm_code),
        WasmCode::signature_hash(wasm_code),
    );
    // Generate wrapper.
    let mut expect: i32 = 0;
    let mut sig_builder = SignatureBuilderMachineSignature::new(zone, 1, 0);
    SignatureBuilderMachineSignature::add_return(&raw mut sig_builder, MachineType::Int32());
    // The wrapper is called from C++ and calls an off-heap WasmCode function.
    // Initialize the root register so runtime calls or traps can access the
    // isolate.
    let wrapper_desc = Linkage::get_simplified_c_descriptor(
        zone,
        SignatureBuilderMachineSignature::get(&raw const sig_builder),
        <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::InitializeRootRegister),
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
    );
    rt::local!(
        caller = RawMachineAssembler::construct(
            i_isolate,
            Zone::make_zone::<TFGraph>(zone, zone),
            wrapper_desc,
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            AlignmentRequirements::full_unaligned_access_support()
        )
    );
    *params.index(0) = RawMachineAssembler::int_ptr_constant(caller, code_pointer.value() as isize);
    // WasmContext dummy.
    *params.index(1) = RawMachineAssembler::pointer_constant(caller, std::ptr::null_mut::<rt::c_void>());
    for i in 0..param_count {
        *params.index(i + 2) = constant(caller, CallDescriptor::get_parameter_type(desc, i + 1), *inputs.index(i));
    }
    let call = RawMachineAssembler::add_node_with_input_count(
        caller,
        CommonOperatorBuilder::call(RawMachineAssembler::common(caller), desc),
        (param_count + 2) as i32,
        params.get(),
    );
    let mut ret_ = constant(caller, MachineType::Int32(), 0);
    let mut i: usize = 0;
    while i < CallDescriptor::return_count(desc) {
        'next: {
            // Skip roughly one third of the outputs.
            if InputProvider::next_int8(&raw mut input, 3) == 0 {
                break 'next;
            }
            let ret_i: *mut Node = if CallDescriptor::return_count(desc) == 1 {
                call
            } else {
                RawMachineAssembler::add_node_with_n1(
                    caller,
                    CommonOperatorBuilder::projection(RawMachineAssembler::common(caller), i),
                    call,
                )
            };
            ret_ = RawMachineAssembler::int32_add(
                caller,
                ret_,
                to_int32(caller, CallDescriptor::get_return_type(desc, i), ret_i),
            );
            expect = expect.wrapping_add(*outputs.index(i));
        }
        i += 1;
    }
    RawMachineAssembler::return_(caller, ret_);
    // Call the wrapper.
    rt::object!(
        wrapper_info = OptimizedCompilationInfo::construct(
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"wrapper".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData
            },
            zone,
            CodeKind::FOR_TESTING,
            builtin::NoBuiltinId
        )
    );
    let wrapper_code = DirectHandle::<Code>::from_handle(
        Pipeline::generate_code_for_testing_with_call_descriptor(
            wrapper_info,
            i_isolate,
            wrapper_desc,
            RawMachineAssembler::graph(caller),
            &AssemblerOptions::default(i_isolate),
            RawMachineAssembler::export_for_test(caller),
        )
        .to_handle_checked(),
    );
    let mut fn_ = <GeneratedCode_3<i32>>::from_code(i_isolate, wrapper_code.deref());
    let result = <GeneratedCode_3<i32>>::call(&raw mut fn_);
    WasmCodePointerTable::free_entry(get_process_wide_wasm_code_pointer_table(), code_pointer);
    check_eq!(expect, result, c"expect == result");
    0
}
