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
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray, make_shared, shared_ptr};
use crate::lib::string_view::string_view;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{check, check_eq, unreachable};
use crate::src::base::memory::read_little_endian_value;
use crate::src::base::unique_array::UniqueArray;
use crate::src::codegen::assembler::AssemblerOptions;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineSemantic, MachineType, machine_repr_to_string};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::codegen::signature::{FunctionSig, MachineSignature, SignatureBuilder};
use crate::src::compiler::backend::instruction_selector::InstructionSelector;
use crate::src::compiler::linkage::{CallDescriptor, CallDescriptorFlag, Linkage};
use crate::src::compiler::machine_operator::{AlignmentRequirements, TruncateKind};
use crate::src::compiler::node::Node;
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::pipeline::Pipeline;
use crate::src::compiler::raw_machine_assembler::RawMachineAssembler;
use crate::src::compiler::wasm_compiler_definitions::{WasmCallKind, get_wasm_call_descriptor};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::simulator::GeneratedCode;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::wasm::function_compiler::WasmCompilationResult;
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCodeRefScope};
use crate::src::wasm::wasm_code_pointer_table::get_process_wide_wasm_code_pointer_table;
use crate::src::wasm::wasm_engine::get_wasm_engine;
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_limits::{V8_MAX_WASM_FUNCTION_PARAMS, V8_MAX_WASM_FUNCTION_RETURNS};
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::fuzzer::fuzzer_support::FuzzerSupport;
use rt::{Place as _, Ptr, Text as _};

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
    pub current: Ptr<u8>,
    pub end: Ptr<u8>,
}

impl InputProvider {
    #[inline]
    pub unsafe fn new(data: Ptr<u8>, size: usize) -> Self { Self { current: data, end: data.add(size) } }

    #[inline]
    pub unsafe fn num_non_zero_bytes(&self, offset: usize, limit: i32) -> usize {
        rt::dcheck!(limit <= u8::MAX as i32);
        rt::dcheck!(self.current.add(offset) >= self.current);
        let mut p = self.current.add(offset);
        while p < self.end {
            if rt::rem(*p as i32, limit) == 0 {
                break;
            }
            p = p.add(1);
        }
        (rt::ptr_diff(p, self.current) as usize).wrapping_sub(offset)
    }

    #[inline]
    pub unsafe fn next_int8(&self, limit: i32) -> i32 {
        rt::dcheck!(limit <= u8::MAX as i32);
        if self.current == self.end {
            return 0;
        }
        let result = *self.current;
        self.m().current = self.current.add(1);
        rt::rem(result as i32, limit)
    }

    #[inline]
    pub unsafe fn next_int32(&self, limit: i32) -> i32 {
        if self.current.add(size_of::<u32>()) > self.end {
            return 0;
        }
        let result = read_little_endian_value::<i32>(self.current.raw() as usize);
        self.m().current = self.current.add(size_of::<u32>());
        rt::rem(result, limit)
    }
}

pub unsafe fn random_type(input: Ptr<InputProvider>) -> MachineType {
    *TYPES.p().cast::<MachineType>().offset(input.next_int8(NUM_TYPES) as isize)
}

pub unsafe fn index(type_: MachineType) -> i32 { type_.representation() as i32 }

pub unsafe fn constant(m: Ptr<RawMachineAssembler>, type_: MachineType, value: i32) -> Ptr<Node> {
    match type_.representation() {
        MachineRepresentation::Word32 => m.int32_constant(value),
        MachineRepresentation::Word64 => m.int64_constant(value as isize),
        MachineRepresentation::Float32 => m.float32_constant(value as f32),
        MachineRepresentation::Float64 => m.float64_constant(value as f64),
        _ => unreachable!(),
    }
}

pub unsafe fn to_int32(m: Ptr<RawMachineAssembler>, type_: MachineType, a: Ptr<Node>) -> Ptr<Node> {
    match type_.representation() {
        MachineRepresentation::Word32 => a,
        MachineRepresentation::Word64 => m.truncate_int64_to_int32(a),
        MachineRepresentation::Float32 => m.truncate_float32_to_int32(a, TruncateKind::ArchitectureDefault),
        MachineRepresentation::Float64 => m.round_float64_to_int32(a),
        _ => unreachable!(),
    }
}

pub unsafe fn create_random_call_descriptor(
    zone: Ptr<Zone>,
    return_count: usize,
    param_count: usize,
    input: Ptr<InputProvider>,
) -> Ptr<CallDescriptor> {
    let builder = SignatureBuilder::<FunctionSig, ValueType>::new(zone, return_count, param_count);
    for _ in 0..param_count {
        let type_ = random_type(input);
        builder.add_param(ValueType::for_(type_));
    }
    // Read the end byte of the parameters.
    input.next_int8(1);
    for _ in 0..return_count {
        let type_ = random_type(input);
        builder.add_return(ValueType::for_(type_));
    }
    get_wasm_call_descriptor(zone, builder.get(), WasmCallKind::WasmIndirectFunction, false)
}

pub unsafe fn allocate_native_module(isolate: Ptr<Isolate>, code_size: usize) -> shared_ptr<NativeModule> {
    rt::scoped!(shared_ptr<WasmModule>, module = make_shared::<WasmModule>());
    module.m().num_declared_functions = 1;
    // We have to add the code object to a NativeModule, because the
    // WasmCallDescriptor assumes that code is on the native heap and not
    // within a code object.
    let mut native_module = get_wasm_engine().new_native_module(
        isolate,
        WasmEnabledFeatures::all(),
        WasmDetectedFeatures::new(),
        Ptr::to(&mut rt::scoped(CompileTimeImports::new()).0),
        shared_ptr::from_shared_ptr_2(module.p()),
        code_size,
    );
    let _native_module = rt::guard(native_module.p());
    native_module.set_wire_bytes(Ptr::to(&mut rt::scoped(UniqueArray::<u8>::new()).0));
    core::mem::forget(_native_module);
    native_module
}

#[cfg(feature = "v8_simple_multi_return_fuzzer")]
pub unsafe fn llvm_fuzzer_initialize(argc: Ptr<i32>, argv: Ptr<Ptr<Ptr<i8>>>) -> i32 {
    FuzzerSupport::initialize_fuzzer_support(argc, argv);
    0
}

#[cfg(feature = "v8_simple_multi_return_fuzzer")]
pub unsafe fn llvm_fuzzer_test_one_input(data: Ptr<u8>, size: usize) -> i32 {
    let support = FuzzerSupport::get();
    let isolate = support.get_isolate();
    let i_isolate = isolate.cast::<Isolate>();
    let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(context_scope = ContextScope::construct(support.get_context()));
    rt::object!(try_catch = TryCatch::construct(isolate));
    rt::object!(allocator = AccountingAllocator::construct());
    rt::object!(zone = Zone::construct(allocator, c"LLVMFuzzerTestOneInput".p()));
    let mut input = InputProvider::new(data, size);
    // Create randomized descriptor.
    let param_count = input.num_non_zero_bytes(0, NUM_TYPES);
    if param_count > V8_MAX_WASM_FUNCTION_PARAMS {
        return 0;
    }
    let return_count = input.num_non_zero_bytes(param_count + 1, NUM_TYPES);
    if return_count > V8_MAX_WASM_FUNCTION_RETURNS {
        return 0;
    }
    let desc = create_random_call_descriptor(zone, return_count, param_count, input.p());
    if V8_FLAGS.wasm_fuzzer_gen_test.to_value() {
        // Print some debugging output which describes the produced signature.
        rt::printf(c"[".p(), rt::va!());
        for j in 0..param_count {
            // Parameter 0 is the WasmContext.
            rt::printf(c" %s".p(), rt::va!(machine_repr_to_string(desc.get_parameter_type(j + 1).representation())));
        }
        rt::printf(c" ] -> [".p(), rt::va!());
        let mut j: usize = 0;
        while j < desc.return_count() {
            rt::printf(c" %s".p(), rt::va!(machine_repr_to_string(desc.get_return_type(j).representation())));
            j += 1;
        }
        rt::printf(c" ]\n\n".p(), rt::va!());
    }
    // Count parameters of each type.
    // Trivial hash table for the number of occurrences of parameter types. The
    // MachineRepresentation of the parameter types is used as hash code.
    let mut counts: [i32; MachineRepresentation::LAST_REPRESENTATION as usize + 1] =
        [0; MachineRepresentation::LAST_REPRESENTATION as usize + 1];
    for i in 0..param_count {
        // Parameter 0 is the WasmContext.
        let p = counts.p().cast::<i32>().offset(index(desc.get_parameter_type(i + 1)) as isize);
        *p.m() = (*p).wrapping_add(1);
    }
    // Generate random inputs.
    rt::scoped!(
        UniquePtrArray<DefaultDeleteArray<[i32; 0]>, i32>,
        inputs = UniquePtrArray::<DefaultDeleteArray<[i32; 0]>, i32>::with_ptr(
            rt::operator_new_array(rt::array_size::<i32>(param_count, 0)).cast()
        )
    );
    rt::scoped!(
        UniquePtrArray<DefaultDeleteArray<[i32; 0]>, i32>,
        outputs = UniquePtrArray::<DefaultDeleteArray<[i32; 0]>, i32>::with_ptr(
            rt::operator_new_array(rt::array_size::<i32>(desc.return_count(), 0)).cast()
        )
    );
    for i in 0..param_count {
        *inputs.index(i).m() = input.next_int32(10000);
    }
    rt::local!(
        callee = RawMachineAssembler::construct(
            i_isolate,
            zone.make_tf_graph(zone),
            desc,
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            AlignmentRequirements::full_unaligned_access_support()
        )
    );
    // Generate callee, returning random picks of its parameters.
    rt::scoped!(
        UniquePtrArray<DefaultDeleteArray<[Ptr<Node>; 0]>, Ptr<Node>>,
        params = UniquePtrArray::<DefaultDeleteArray<[Ptr<Node>; 0]>, Ptr<Node>>::with_ptr(
            rt::operator_new_array(rt::array_size::<Ptr<Node>>(desc.parameter_count().wrapping_add(2), 0)).cast()
        )
    );
    // The first input of a return is the number of stack slots that should be
    // popped before returning.
    rt::scoped!(
        UniquePtrArray<DefaultDeleteArray<[Ptr<Node>; 0]>, Ptr<Node>>,
        returns = UniquePtrArray::<DefaultDeleteArray<[Ptr<Node>; 0]>, Ptr<Node>>::with_ptr(
            rt::operator_new_array(rt::array_size::<Ptr<Node>>(desc.return_count().wrapping_add(1), 0)).cast()
        )
    );
    for i in 0..param_count {
        // Parameter(0) is the WasmContext.
        *params.index(i).m() = callee.parameter(i + 1);
    }
    let mut i: usize = 0;
    while i < desc.return_count() {
        let type_ = desc.get_return_type(i);
        // Find a random same-type parameter to return. Use a constant if none.
        if *counts.p().cast::<i32>().offset(index(type_) as isize) == 0 {
            *returns.index(i).m() = constant(callee, type_, 42);
            *outputs.index(i).m() = 42;
        } else {
            let mut n = input.next_int32(*counts.p().cast::<i32>().offset(index(type_) as isize));
            let mut k: i32 = 0;
            while desc.get_parameter_type(k.wrapping_add(1) as usize).ne(desc.get_return_type(i)) || {
                n = n.wrapping_sub(1);
                n
            } > 0
            {
                k = k.wrapping_add(1);
            }
            *returns.index(i).m() = *params.index(k as usize);
            *outputs.index(i).m() = *inputs.index(k as usize);
        }
        i += 1;
    }
    callee.return_i32(desc.return_count() as i32, returns.get());
    rt::object!(
        info = OptimizedCompilationInfo::construct(
            string_view::of(c"testing"),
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
            callee.graph(),
            AssemblerOptions::default(i_isolate),
            callee.export_for_test()
        )
    );
    check!(wasm_result.succeeded(), c"wasm_result.succeeded()");
    rt::scoped!(
        shared_ptr<NativeModule>,
        module = allocate_native_module(i_isolate, wasm_result.code_desc.instr_size as usize)
    );
    rt::object!(wasm_code_ref_scope = WasmCodeRefScope::construct());
    let wasm_code = module.add_code_for_testing(wasm_result, desc.signature_hash());
    let code_pointer = get_process_wide_wasm_code_pointer_table()
        .allocate_and_initialize_entry(wasm_code.instruction_start(), wasm_code.signature_hash());
    // Generate wrapper.
    let mut expect: i32 = 0;
    let sig_builder = SignatureBuilder::<MachineSignature, MachineType>::new(zone, 1, 0);
    sig_builder.add_return(MachineType::Int32());
    // The wrapper is called from C++ and calls an off-heap WasmCode function.
    // Initialize the root register so runtime calls or traps can access the
    // isolate.
    let wrapper_desc = Linkage::get_simplified_c_descriptor(
        zone,
        sig_builder.get(),
        <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::InitializeRootRegister),
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
    );
    rt::local!(
        caller = RawMachineAssembler::construct(
            i_isolate,
            zone.make_tf_graph(zone),
            wrapper_desc,
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            AlignmentRequirements::full_unaligned_access_support()
        )
    );
    *params.index(0).m() = caller.int_ptr_constant(code_pointer.value() as isize);
    // WasmContext dummy.
    *params.index(1).m() = caller.pointer_constant(Ptr::null());
    for i in 0..param_count {
        *params.index(i + 2).m() = constant(caller, desc.get_parameter_type(i + 1), *inputs.index(i));
    }
    let call = caller.add_node_with_input_count(caller.common().call(desc), (param_count + 2) as i32, params.get());
    let mut ret_ = constant(caller, MachineType::Int32(), 0);
    let mut i: usize = 0;
    while i < desc.return_count() {
        'next: {
            // Skip roughly one third of the outputs.
            if input.next_int8(3) == 0 {
                break 'next;
            }
            let ret_i: Ptr<Node> = if desc.return_count() == 1 {
                call
            } else {
                caller.add_node_with_n1_operator(caller.common().projection(i), call)
            };
            ret_ = caller.int32_add(ret_, to_int32(caller, desc.get_return_type(i), ret_i));
            expect = expect.wrapping_add(*outputs.index(i));
        }
        i += 1;
    }
    caller.return_(ret_);
    // Call the wrapper.
    rt::object!(
        wrapper_info = OptimizedCompilationInfo::construct(
            string_view::of(c"wrapper"),
            zone,
            CodeKind::FOR_TESTING,
            builtin::NoBuiltinId
        )
    );
    let wrapper_code = <DirectHandle<Code>>::from_handle(
        Pipeline::generate_code_for_testing_with_call_descriptor(
            wrapper_info,
            i_isolate,
            wrapper_desc,
            caller.graph(),
            Ptr::to(&mut AssemblerOptions::default(i_isolate)),
            caller.export_for_test(),
        )
        .to_handle_checked(),
    );
    let mut fn_ = GeneratedCode::<unsafe fn() -> i32>::from_code(i_isolate, wrapper_code.deref());
    let result = GeneratedCode::<unsafe fn() -> i32>::call_i32(fn_.p().raw());
    get_process_wide_wasm_code_pointer_table().free_entry(code_pointer);
    check_eq!(expect, result, c"expect == result");
    0
}
