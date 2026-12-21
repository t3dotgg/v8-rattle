// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/multiple-return-unittest.cc

use std::ptr;
use crate::builtin_definitions::builtin;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    DefaultDeleteArray, UniquePtrArray, UniquePtrMultipleReturnTestReturnLastValueFloat32Test,
    UniquePtrMultipleReturnTestReturnLastValueFloat64Test, UniquePtrMultipleReturnTestReturnLastValueInt32Test,
    UniquePtrMultipleReturnTestReturnLastValueInt64Test, UniquePtrMultipleReturnTestReturnMultipleFloat32Test,
    UniquePtrMultipleReturnTestReturnMultipleFloat64Test, UniquePtrMultipleReturnTestReturnMultipleInt32Test,
    UniquePtrMultipleReturnTestReturnMultipleInt64Test, UniquePtrMultipleReturnTestReturnSumOfReturnsFloat32Test,
    UniquePtrMultipleReturnTestReturnSumOfReturnsFloat64Test, UniquePtrMultipleReturnTestReturnSumOfReturnsInt32Test,
    UniquePtrMultipleReturnTestReturnSumOfReturnsInt64Test,
    UniquePtrMultipleReturnTestTestReturnMultipleValuesLargeFrameTest, allocator, make_shared, make_unique, shared_ptr,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::logging::{check, check_eq, check_eq_3, unreachable};
use crate::src::base::unique_array::UniqueArray;
use crate::src::codegen::assembler::AssemblerOptions;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType, machine_repr_to_string};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::codegen::signature::{FunctionSig, SignatureBuilder};
use crate::src::compiler::backend::instruction_selector::InstructionSelector;
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::machine_operator::{AlignmentRequirements, TruncateKind};
use crate::src::compiler::node::Node;
use crate::src::compiler::pipeline::Pipeline;
use crate::src::compiler::raw_machine_assembler::RawMachineAssembler;
use crate::src::compiler::wasm_compiler_definitions::{WasmCallKind, get_wasm_call_descriptor};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::HandleScope;
use crate::src::objects::code_kind::CodeKind;
use crate::src::wasm::function_compiler::WasmCompilationResult;
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCodeRefScope};
use crate::src::wasm::wasm_code_pointer_table::get_process_wide_wasm_code_pointer_table;
use crate::src::wasm::wasm_engine::get_wasm_engine;
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::common::call_tester::CallHelper;
use crate::test_::unittests::compiler::codegen_tester::RawMachineAssemblerTester;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_multiple_return_test;
use crate::test_::unittests::test_utils::{InternalTestWithIsolate, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn create_call_descriptor(
    zone: Ptr<Zone>,
    return_count: i32,
    param_count: i32,
    type_: MachineType,
) -> Ptr<CallDescriptor> {
    let builder = SignatureBuilder::<FunctionSig, ValueType>::new(zone, return_count as usize, param_count as usize);
    for _ in 0..param_count {
        builder.add_param(ValueType::for_(type_));
    }
    for _ in 0..return_count {
        builder.add_return(ValueType::for_(type_));
    }
    get_wasm_call_descriptor(zone, builder.get(), WasmCallKind::WasmIndirectFunction, false)
}

pub unsafe fn make_constant(m: Ptr<RawMachineAssembler>, type_: MachineType, value: i32) -> Ptr<Node> {
    match type_.representation() {
        MachineRepresentation::Word32 => m.int32_constant(value),
        MachineRepresentation::Word64 => m.int64_constant(value as isize),
        MachineRepresentation::Float32 => m.float32_constant(value as f32),
        MachineRepresentation::Float64 => m.float64_constant(value as f64),
        _ => unreachable!(),
    }
}

pub unsafe fn add(m: Ptr<RawMachineAssembler>, type_: MachineType, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
    match type_.representation() {
        MachineRepresentation::Word32 => m.int32_add(a, b),
        MachineRepresentation::Word64 => m.int64_add(a, b),
        MachineRepresentation::Float32 => m.float32_add(a, b),
        MachineRepresentation::Float64 => m.float64_add(a, b),
        _ => unreachable!(),
    }
}

pub unsafe fn sub(m: Ptr<RawMachineAssembler>, type_: MachineType, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
    match type_.representation() {
        MachineRepresentation::Word32 => m.int32_sub(a, b),
        MachineRepresentation::Word64 => m.int64_sub(a, b),
        MachineRepresentation::Float32 => m.float32_sub(a, b),
        MachineRepresentation::Float64 => m.float64_sub(a, b),
        _ => unreachable!(),
    }
}

pub unsafe fn mul(m: Ptr<RawMachineAssembler>, type_: MachineType, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
    match type_.representation() {
        MachineRepresentation::Word32 => m.int32_mul(a, b),
        MachineRepresentation::Word64 => m.int64_mul(a, b),
        MachineRepresentation::Float32 => m.float32_mul(a, b),
        MachineRepresentation::Float64 => m.float64_mul(a, b),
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(MultipleReturnTest, base: InternalTestWithIsolate);

impl MultipleReturnTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MULTIPLE_RETURN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }

    #[inline]
    pub unsafe fn test_return_multiple_values<
        const MIN_PARAM_COUNT: i32,
        const MAX_PARAM_COUNT: i32,
        const N: usize,
    >(
        &self,
        type_: MachineType,
        min_count: i32,
        max_count: i32,
    ) {
        let mut t = rt::room!([i32; 2]);
        *t.p().cast::<i32>().m() = MIN_PARAM_COUNT;
        *t.p().cast::<i32>().add(1).m() = MAX_PARAM_COUNT;
        let range = initializer_list::<i32>::of(t.p().raw());
        for param_count in rt::values(range.begin(), range.end()) {
            for count in min_count..max_count {
                rt::printf(
                    c"\n==== type = %s, parameter_count = %d, count = %d ====\n\n\n".p(),
                    rt::va!(machine_repr_to_string(type_.representation()), param_count, count),
                );
                rt::object!(allocator = AccountingAllocator::construct());
                rt::object!(zone = Zone::construct(allocator, c"TestReturnMultipleValues".p()));
                let desc = create_call_descriptor(zone, count, param_count, type_);
                let _handles = rt::scoped(HandleScope::new(self.i_isolate()));
                rt::object!(main_zone = Zone::construct(allocator, c"TestReturnMultipleValues".p()));
                rt::local!(
                    m = RawMachineAssembler::construct(
                        self.i_isolate(),
                        main_zone.make_tf_graph(main_zone),
                        desc,
                        MachineType::PointerRepresentation(),
                        InstructionSelector::supported_machine_operator_flags(),
                        AlignmentRequirements::full_unaligned_access_support()
                    )
                );
                // m.Parameter(0) is the WasmContext.
                let p0 = m.parameter(1);
                let p1 = m.parameter(2);
                rt::scoped!(
                    UniquePtrArray<DefaultDeleteArray<[Ptr<Node>; 0]>, Ptr<Node>>,
                    returns = UniquePtrArray::<DefaultDeleteArray<[Ptr<Node>; 0]>, Ptr<Node>>::with_ptr(
                        rt::operator_new_array(rt::array_size::<Ptr<Node>>(count as usize, 0)).cast()
                    )
                );
                for i in 0..count {
                    if i % 3 == 0 {
                        *returns.index(i as usize).m() = add(m, type_, p0, p1);
                    }
                    if i % 3 == 1 {
                        *returns.index(i as usize).m() = sub(m, type_, p0, p1);
                    }
                    if i % 3 == 2 {
                        *returns.index(i as usize).m() = mul(m, type_, p0, p1);
                    }
                }
                m.return_i32(count, returns.get());
                rt::object!(
                    info = OptimizedCompilationInfo::construct(
                        string_view::of(c"testing"),
                        main_zone,
                        CodeKind::WASM_FUNCTION,
                        builtin::NoBuiltinId
                    )
                );
                rt::object!(
                    WasmCompilationResult,
                    wasm_result = Pipeline::generate_wasm_code_for_testing(
                        info,
                        self.i_isolate(),
                        desc,
                        m.graph(),
                        AssemblerOptions::default(self.i_isolate()),
                        m.export_for_test()
                    )
                );
                check!(wasm_result.succeeded(), c"wasm_result.succeeded()");
                let a: i32 = 47;
                let b: i32 = 12;
                let mut expect: i32 = 0;
                let mut i: i32 = 0;
                let mut sign: i32 = 1;
                while i < count {
                    if i % 3 == 0 {
                        expect = expect.wrapping_add(sign.wrapping_mul(a + b));
                    }
                    if i % 3 == 1 {
                        expect = expect.wrapping_add(sign.wrapping_mul(a - b));
                    }
                    if i % 3 == 2 {
                        expect = expect.wrapping_add(sign.wrapping_mul(a * b));
                    }
                    if i % 4 == 0 {
                        sign = sign.wrapping_neg();
                    }
                    i += 1;
                }
                rt::scoped!(
                    shared_ptr<NativeModule>,
                    module = allocate_native_module(self.i_isolate(), wasm_result.code_desc.instr_size as usize)
                );
                rt::object!(wasm_code_ref_scope = WasmCodeRefScope::construct());
                let wasm_code = module.add_code_for_testing(wasm_result, desc.signature_hash());
                let code_pointer = get_process_wide_wasm_code_pointer_table()
                    .allocate_and_initialize_entry(wasm_code.instruction_start(), wasm_code.signature_hash());
                rt::object!(caller_zone = Zone::construct(allocator, c"TestReturnMultipleValues".p()));
                rt::object!(mt = RawMachineAssemblerTester::<i32>::construct(self.i_isolate(), caller_zone));
                let input_count: i32 = 2i32.wrapping_add(param_count);
                rt::local!(call_inputs, [Ptr<Node>; N]);
                call_inputs.m()[0] = rt::base_after!(mt, CallHelper<i32>, RawMachineAssembler)
                    .int_ptr_constant(code_pointer.value() as isize);
                // WasmContext dummy
                call_inputs.m()[1] =
                    rt::base_after!(mt, CallHelper<i32>, RawMachineAssembler).pointer_constant(Ptr::null());
                // Special inputs for the test.
                call_inputs.m()[2] = make_constant(mt.cast::<u8>().add(size_of::<CallHelper<i32>>()).cast(), type_, a);
                call_inputs.m()[3] = make_constant(mt.cast::<u8>().add(size_of::<CallHelper<i32>>()).cast(), type_, b);
                for i in 2..param_count {
                    *call_inputs.cast::<Ptr<Node>>().offset(2i32.wrapping_add(i) as isize).m() =
                        make_constant(mt.cast::<u8>().add(size_of::<CallHelper<i32>>()).cast(), type_, i);
                }
                let ret_multi = rt::base_after!(mt, CallHelper<i32>, RawMachineAssembler).add_node_with_input_count(
                    rt::base_after!(mt, CallHelper<i32>, RawMachineAssembler).common().call(desc),
                    input_count,
                    call_inputs.cast(),
                );
                let mut ret_ = make_constant(mt.cast::<u8>().add(size_of::<CallHelper<i32>>()).cast(), type_, 0);
                let mut sign = false;
                for i in 0..count {
                    let x: Ptr<Node> = if count == 1 {
                        ret_multi
                    } else {
                        rt::base_after!(mt, CallHelper<i32>, RawMachineAssembler).add_node_with_n1_operator(
                            rt::base_after!(mt, CallHelper<i32>, RawMachineAssembler).common().projection(i as usize),
                            ret_multi,
                        )
                    };
                    ret_ = if sign {
                        sub(mt.cast::<u8>().add(size_of::<CallHelper<i32>>()).cast(), type_, ret_, x)
                    } else {
                        add(mt.cast::<u8>().add(size_of::<CallHelper<i32>>()).cast(), type_, ret_, x)
                    };
                    if i % 4 == 0 {
                        sign = !sign;
                    }
                }
                rt::base_after!(mt, CallHelper<i32>, RawMachineAssembler).return_(to_int32(
                    mt.cast::<u8>().add(size_of::<CallHelper<i32>>()).cast(),
                    type_,
                    ret_,
                ));
                check_eq!(expect, mt.call(), c"expect == mt.Call()");
                get_process_wide_wasm_code_pointer_table().free_entry(code_pointer);
            }
        }
    }

    #[inline]
    pub unsafe fn return_last_value(&self, type_: MachineType) {
        let mut slot_counts: [i32; 4] = [1, 2, 3, 600];
        for slot_count in rt::values_in(slot_counts.p()) {
            rt::object!(allocator = AccountingAllocator::construct());
            rt::object!(zone = Zone::construct(allocator, c"ReturnLastValue".p()));
            // The wasm-linkage provides 2 return registers at the moment, on all
            // platforms.
            let return_count: i32 = 2i32.wrapping_add(slot_count);
            let desc = create_call_descriptor(zone, return_count, 0, type_);
            let _handles = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(self)));
            rt::object!(main_zone = Zone::construct(allocator, c"ReturnLastValue".p()));
            rt::local!(
                m = RawMachineAssembler::construct(
                    TestWithIsolate::i_isolate(self),
                    main_zone.make_tf_graph(main_zone),
                    desc,
                    MachineType::PointerRepresentation(),
                    InstructionSelector::supported_machine_operator_flags(),
                    AlignmentRequirements::full_unaligned_access_support()
                )
            );
            rt::scoped!(
                UniquePtrArray<DefaultDeleteArray<[Ptr<Node>; 0]>, Ptr<Node>>,
                returns = UniquePtrArray::<DefaultDeleteArray<[Ptr<Node>; 0]>, Ptr<Node>>::with_ptr(
                    rt::operator_new_array(rt::array_size::<Ptr<Node>>(return_count as usize, 0)).cast()
                )
            );
            for i in 0..return_count {
                *returns.index(i as usize).m() = make_constant(m, type_, i);
            }
            m.return_i32(return_count, returns.get());
            rt::object!(
                info = OptimizedCompilationInfo::construct(
                    string_view::of(c"testing"),
                    main_zone,
                    CodeKind::WASM_FUNCTION,
                    builtin::NoBuiltinId
                )
            );
            rt::object!(
                WasmCompilationResult,
                wasm_result = Pipeline::generate_wasm_code_for_testing(
                    info,
                    TestWithIsolate::i_isolate(self),
                    desc,
                    m.graph(),
                    AssemblerOptions::default(TestWithIsolate::i_isolate(self)),
                    m.export_for_test()
                )
            );
            check!(wasm_result.succeeded(), c"wasm_result.succeeded()");
            rt::scoped!(
                shared_ptr<NativeModule>,
                module =
                    allocate_native_module(TestWithIsolate::i_isolate(self), wasm_result.code_desc.instr_size as usize)
            );
            rt::object!(wasm_code_ref_scope = WasmCodeRefScope::construct());
            let wasm_code = module.add_code_for_testing(wasm_result, desc.signature_hash());
            let code_pointer = get_process_wide_wasm_code_pointer_table()
                .allocate_and_initialize_entry(wasm_code.instruction_start(), wasm_code.signature_hash());
            // Generate caller.
            let expect = return_count.wrapping_sub(1);
            rt::object!(caller_zone = Zone::construct(allocator, c"ReturnLastValue".p()));
            rt::object!(
                mt = RawMachineAssemblerTester::<i32>::construct(TestWithIsolate::i_isolate(self), caller_zone)
            );
            // WasmContext dummy
            let mut inputs: [Ptr<Node>; 2] = [
                rt::base_after!(mt, CallHelper<i32>, RawMachineAssembler)
                    .int_ptr_constant(code_pointer.value() as isize),
                rt::base_after!(mt, CallHelper<i32>, RawMachineAssembler).pointer_constant(Ptr::null()),
            ];
            let call = rt::base_after!(mt, CallHelper<i32>, RawMachineAssembler).add_node_with_input_count(
                rt::base_after!(mt, CallHelper<i32>, RawMachineAssembler).common().call(desc),
                2,
                inputs.p().cast(),
            );
            rt::base_after!(mt, CallHelper<i32>, RawMachineAssembler).return_(to_int32(
                mt.cast::<u8>().add(size_of::<CallHelper<i32>>()).cast(),
                type_,
                rt::base_after!(mt, CallHelper<i32>, RawMachineAssembler).add_node_with_n1_operator(
                    rt::base_after!(mt, CallHelper<i32>, RawMachineAssembler)
                        .common()
                        .projection(return_count.wrapping_sub(1) as usize),
                    call,
                ),
            ));
            check_eq!(expect, mt.call(), c"expect == mt.Call()");
            get_process_wide_wasm_code_pointer_table().free_entry(code_pointer);
        }
    }

    #[inline]
    pub unsafe fn return_sum_of_returns(&self, type_: MachineType) {
        let mut unused_stack_slots: i32 = 0;
        while unused_stack_slots <= 2 {
            {
                rt::object!(allocator = AccountingAllocator::construct());
                rt::object!(zone = Zone::construct(allocator, c"ReturnSumOfReturns".p()));
                // Let {unused_stack_slots + 1} returns be on the stack.
                // The wasm-linkage provides 2 return registers at the moment, on all
                // platforms.
                let return_count: i32 = 2 + unused_stack_slots + 1;
                let desc = create_call_descriptor(zone, return_count, 0, type_);
                let _handles = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(self)));
                rt::object!(main_zone = Zone::construct(allocator, c"ReturnSumOfReturns".p()));
                rt::local!(
                    m = RawMachineAssembler::construct(
                        TestWithIsolate::i_isolate(self),
                        main_zone.make_tf_graph(main_zone),
                        desc,
                        MachineType::PointerRepresentation(),
                        InstructionSelector::supported_machine_operator_flags(),
                        AlignmentRequirements::full_unaligned_access_support()
                    )
                );
                rt::scoped!(
                    UniquePtrArray<DefaultDeleteArray<[Ptr<Node>; 0]>, Ptr<Node>>,
                    returns = UniquePtrArray::<DefaultDeleteArray<[Ptr<Node>; 0]>, Ptr<Node>>::with_ptr(
                        rt::operator_new_array(rt::array_size::<Ptr<Node>>(return_count as usize, 0)).cast()
                    )
                );
                for i in 0..return_count {
                    *returns.index(i as usize).m() = make_constant(m, type_, i);
                }
                m.return_i32(return_count, returns.get());
                rt::object!(
                    info = OptimizedCompilationInfo::construct(
                        string_view::of(c"testing"),
                        main_zone,
                        CodeKind::WASM_FUNCTION,
                        builtin::NoBuiltinId
                    )
                );
                rt::object!(
                    WasmCompilationResult,
                    wasm_result = Pipeline::generate_wasm_code_for_testing(
                        info,
                        TestWithIsolate::i_isolate(self),
                        desc,
                        m.graph(),
                        AssemblerOptions::default(TestWithIsolate::i_isolate(self)),
                        m.export_for_test()
                    )
                );
                check!(wasm_result.succeeded(), c"wasm_result.succeeded()");
                rt::scoped!(
                    shared_ptr<NativeModule>,
                    module = allocate_native_module(
                        TestWithIsolate::i_isolate(self),
                        wasm_result.code_desc.instr_size as usize
                    )
                );
                rt::object!(wasm_code_ref_scope = WasmCodeRefScope::construct());
                let wasm_code = module.add_code_for_testing(wasm_result, desc.signature_hash());
                let code_pointer = get_process_wide_wasm_code_pointer_table()
                    .allocate_and_initialize_entry(wasm_code.instruction_start(), wasm_code.signature_hash());
                // Generate caller.
                rt::object!(caller_zone = Zone::construct(allocator, c"ReturnSumOfReturns".p()));
                rt::object!(
                    mt = RawMachineAssemblerTester::<i32>::construct(TestWithIsolate::i_isolate(self), caller_zone)
                );
                // WasmContext dummy
                let mut call_inputs: [Ptr<Node>; 2] = [
                    rt::base_after!(mt, CallHelper<i32>, RawMachineAssembler)
                        .int_ptr_constant(code_pointer.value() as isize),
                    rt::base_after!(mt, CallHelper<i32>, RawMachineAssembler).pointer_constant(Ptr::null()),
                ];
                let call = rt::base_after!(mt, CallHelper<i32>, RawMachineAssembler).add_node_with_input_count(
                    rt::base_after!(mt, CallHelper<i32>, RawMachineAssembler).common().call(desc),
                    2,
                    call_inputs.p().cast(),
                );
                let mut expect: u32 = 0;
                let mut result = rt::base_after!(mt, CallHelper<i32>, RawMachineAssembler).int32_constant(0);
                for i in 0..return_count {
                    expect = expect.wrapping_add(i as u32);
                    result = rt::base_after!(mt, CallHelper<i32>, RawMachineAssembler).int32_add(
                        result,
                        to_int32(
                            mt.cast::<u8>().add(size_of::<CallHelper<i32>>()).cast(),
                            type_,
                            rt::base_after!(mt, CallHelper<i32>, RawMachineAssembler).add_node_with_n1_operator(
                                rt::base_after!(mt, CallHelper<i32>, RawMachineAssembler)
                                    .common()
                                    .projection(i as usize),
                                call,
                            ),
                        ),
                    );
                }
                rt::base_after!(mt, CallHelper<i32>, RawMachineAssembler).return_(result);
                check_eq_3!(expect, mt.call(), c"expect == mt.Call()");
                get_process_wide_wasm_code_pointer_table().free_entry(code_pointer);
            }
            unused_stack_slots += 1;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTestVtable {
    pub destroy: unsafe fn(*mut MultipleReturnTest),
    pub delete: unsafe fn(*mut MultipleReturnTest),
    pub set_up: unsafe fn(*mut MultipleReturnTest),
    pub tear_down: unsafe fn(*mut MultipleReturnTest),
    pub test_body: unsafe fn(*mut MultipleReturnTest),
    pub setup: unsafe fn(*mut MultipleReturnTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MULTIPLE_RETURN_TEST_VTABLE: rt::Const<(rt::VTable<MultipleReturnTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MultipleReturnTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

/// Create a frame larger than UINT16_MAX to force TF to use an extra register
/// when popping the frame.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTestTestReturnMultipleValuesLargeFrameTest {
    pub base: MultipleReturnTest,
}

rt::derives!(MultipleReturnTestTestReturnMultipleValuesLargeFrameTest, base: MultipleReturnTest);

impl MultipleReturnTestTestReturnMultipleValuesLargeFrameTest {
    pub unsafe fn test_body(&self) { self.test_return_multiple_values::<1000, 1000, 1002>(MachineType::Int32(), 2, 3); }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MultipleReturnTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestReturnMultipleValuesLargeFrame".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/multiple-return-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 389)).0), get_type_id_multiple_return_test(), SuiteApiResolver::<MultipleReturnTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/multiple-return-unittest.cc".p(), 389), SuiteApiResolver::<MultipleReturnTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/multiple-return-unittest.cc".p(), 389), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMultipleReturnTestTestReturnMultipleValuesLargeFrameTest>(TestFactoryImpl::<MultipleReturnTestTestReturnMultipleValuesLargeFrameTest>::new_multiple_return_test_test_return_multiple_values_large_frame_test())).0).release().cast())
    };
}

impl MultipleReturnTestTestReturnMultipleValuesLargeFrameTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MultipleReturnTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MULTIPLE_RETURN_TEST_TEST_RETURN_MULTIPLE_VALUES_LARGE_FRAME_TEST_VTABLE));
        // Create a frame larger than UINT16_MAX to force TF to use an extra register
        // when popping the frame.
    }

    #[inline]
    pub unsafe fn destroy(&self) { MultipleReturnTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTestTestReturnMultipleValuesLargeFrameTestVtable {
    pub destroy: unsafe fn(*mut MultipleReturnTestTestReturnMultipleValuesLargeFrameTest),
    pub delete: unsafe fn(*mut MultipleReturnTestTestReturnMultipleValuesLargeFrameTest),
    pub set_up: unsafe fn(*mut MultipleReturnTestTestReturnMultipleValuesLargeFrameTest),
    pub tear_down: unsafe fn(*mut MultipleReturnTestTestReturnMultipleValuesLargeFrameTest),
    pub test_body: unsafe fn(*mut MultipleReturnTestTestReturnMultipleValuesLargeFrameTest),
    pub setup:
        unsafe fn(*mut MultipleReturnTestTestReturnMultipleValuesLargeFrameTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MULTIPLE_RETURN_TEST_TEST_RETURN_MULTIPLE_VALUES_LARGE_FRAME_TEST_VTABLE: rt::Const<(
    rt::VTable<MultipleReturnTestTestReturnMultipleValuesLargeFrameTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MultipleReturnTestTestReturnMultipleValuesLargeFrameTestVtable {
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
pub struct MultipleReturnTestReturnMultipleInt32Test {
    pub base: MultipleReturnTest,
}

rt::derives!(MultipleReturnTestReturnMultipleInt32Test, base: MultipleReturnTest);

impl MultipleReturnTestReturnMultipleInt32Test {
    pub unsafe fn test_body(&self) { self.test_return_multiple_values::<2, 9, 11>(MachineType::Int32(), 0, 20); }
}

pub static MULTIPLE_RETURN_TEST_RETURN_MULTIPLE_INT32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_multiple_return_test_return_multiple_int32_test_test_info() {
    *MULTIPLE_RETURN_TEST_RETURN_MULTIPLE_INT32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MultipleReturnTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReturnMultipleInt32".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/multiple-return-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 395)).0), get_type_id_multiple_return_test(), SuiteApiResolver::<MultipleReturnTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/multiple-return-unittest.cc".p(), 395), SuiteApiResolver::<MultipleReturnTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/multiple-return-unittest.cc".p(), 395), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMultipleReturnTestReturnMultipleInt32Test>(TestFactoryImpl::<MultipleReturnTestReturnMultipleInt32Test>::new_multiple_return_test_return_multiple_int32_test())).0).release().cast())
    };
}

impl MultipleReturnTestReturnMultipleInt32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        MultipleReturnTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MULTIPLE_RETURN_TEST_RETURN_MULTIPLE_INT32_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MultipleReturnTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTestReturnMultipleInt32TestVtable {
    pub destroy: unsafe fn(*mut MultipleReturnTestReturnMultipleInt32Test),
    pub delete: unsafe fn(*mut MultipleReturnTestReturnMultipleInt32Test),
    pub set_up: unsafe fn(*mut MultipleReturnTestReturnMultipleInt32Test),
    pub tear_down: unsafe fn(*mut MultipleReturnTestReturnMultipleInt32Test),
    pub test_body: unsafe fn(*mut MultipleReturnTestReturnMultipleInt32Test),
    pub setup: unsafe fn(*mut MultipleReturnTestReturnMultipleInt32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MULTIPLE_RETURN_TEST_RETURN_MULTIPLE_INT32_TEST_VTABLE: rt::Const<(
    rt::VTable<MultipleReturnTestReturnMultipleInt32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MultipleReturnTestReturnMultipleInt32TestVtable {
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
pub struct MultipleReturnTestReturnMultipleInt64Test {
    pub base: MultipleReturnTest,
}

rt::derives!(MultipleReturnTestReturnMultipleInt64Test, base: MultipleReturnTest);

impl MultipleReturnTestReturnMultipleInt64Test {
    pub unsafe fn test_body(&self) { self.test_return_multiple_values::<2, 9, 11>(MachineType::Int64(), 0, 20); }
}

pub static MULTIPLE_RETURN_TEST_RETURN_MULTIPLE_INT64_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_multiple_return_test_return_multiple_int64_test_test_info() {
    *MULTIPLE_RETURN_TEST_RETURN_MULTIPLE_INT64_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MultipleReturnTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReturnMultipleInt64".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/multiple-return-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 397)).0), get_type_id_multiple_return_test(), SuiteApiResolver::<MultipleReturnTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/multiple-return-unittest.cc".p(), 397), SuiteApiResolver::<MultipleReturnTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/multiple-return-unittest.cc".p(), 397), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMultipleReturnTestReturnMultipleInt64Test>(TestFactoryImpl::<MultipleReturnTestReturnMultipleInt64Test>::new_multiple_return_test_return_multiple_int64_test())).0).release().cast())
    };
}

impl MultipleReturnTestReturnMultipleInt64Test {
    #[inline]
    pub unsafe fn construct(&self) {
        MultipleReturnTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MULTIPLE_RETURN_TEST_RETURN_MULTIPLE_INT64_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MultipleReturnTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTestReturnMultipleInt64TestVtable {
    pub destroy: unsafe fn(*mut MultipleReturnTestReturnMultipleInt64Test),
    pub delete: unsafe fn(*mut MultipleReturnTestReturnMultipleInt64Test),
    pub set_up: unsafe fn(*mut MultipleReturnTestReturnMultipleInt64Test),
    pub tear_down: unsafe fn(*mut MultipleReturnTestReturnMultipleInt64Test),
    pub test_body: unsafe fn(*mut MultipleReturnTestReturnMultipleInt64Test),
    pub setup: unsafe fn(*mut MultipleReturnTestReturnMultipleInt64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MULTIPLE_RETURN_TEST_RETURN_MULTIPLE_INT64_TEST_VTABLE: rt::Const<(
    rt::VTable<MultipleReturnTestReturnMultipleInt64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MultipleReturnTestReturnMultipleInt64TestVtable {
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
pub struct MultipleReturnTestReturnMultipleFloat32Test {
    pub base: MultipleReturnTest,
}

rt::derives!(MultipleReturnTestReturnMultipleFloat32Test, base: MultipleReturnTest);

impl MultipleReturnTestReturnMultipleFloat32Test {
    pub unsafe fn test_body(&self) { self.test_return_multiple_values::<2, 9, 11>(MachineType::Float32(), 0, 20); }
}

pub static MULTIPLE_RETURN_TEST_RETURN_MULTIPLE_FLOAT32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_multiple_return_test_return_multiple_float32_test_test_info() {
    *MULTIPLE_RETURN_TEST_RETURN_MULTIPLE_FLOAT32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MultipleReturnTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReturnMultipleFloat32".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/multiple-return-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 399)).0), get_type_id_multiple_return_test(), SuiteApiResolver::<MultipleReturnTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/multiple-return-unittest.cc".p(), 399), SuiteApiResolver::<MultipleReturnTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/multiple-return-unittest.cc".p(), 399), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMultipleReturnTestReturnMultipleFloat32Test>(TestFactoryImpl::<MultipleReturnTestReturnMultipleFloat32Test>::new_multiple_return_test_return_multiple_float32_test())).0).release().cast())
    };
}

impl MultipleReturnTestReturnMultipleFloat32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        MultipleReturnTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MULTIPLE_RETURN_TEST_RETURN_MULTIPLE_FLOAT32_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MultipleReturnTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTestReturnMultipleFloat32TestVtable {
    pub destroy: unsafe fn(*mut MultipleReturnTestReturnMultipleFloat32Test),
    pub delete: unsafe fn(*mut MultipleReturnTestReturnMultipleFloat32Test),
    pub set_up: unsafe fn(*mut MultipleReturnTestReturnMultipleFloat32Test),
    pub tear_down: unsafe fn(*mut MultipleReturnTestReturnMultipleFloat32Test),
    pub test_body: unsafe fn(*mut MultipleReturnTestReturnMultipleFloat32Test),
    pub setup: unsafe fn(*mut MultipleReturnTestReturnMultipleFloat32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MULTIPLE_RETURN_TEST_RETURN_MULTIPLE_FLOAT32_TEST_VTABLE: rt::Const<(
    rt::VTable<MultipleReturnTestReturnMultipleFloat32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MultipleReturnTestReturnMultipleFloat32TestVtable {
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
pub struct MultipleReturnTestReturnMultipleFloat64Test {
    pub base: MultipleReturnTest,
}

rt::derives!(MultipleReturnTestReturnMultipleFloat64Test, base: MultipleReturnTest);

impl MultipleReturnTestReturnMultipleFloat64Test {
    pub unsafe fn test_body(&self) { self.test_return_multiple_values::<2, 9, 11>(MachineType::Float64(), 0, 20); }
}

pub static MULTIPLE_RETURN_TEST_RETURN_MULTIPLE_FLOAT64_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_multiple_return_test_return_multiple_float64_test_test_info() {
    *MULTIPLE_RETURN_TEST_RETURN_MULTIPLE_FLOAT64_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MultipleReturnTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReturnMultipleFloat64".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/multiple-return-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 400)).0), get_type_id_multiple_return_test(), SuiteApiResolver::<MultipleReturnTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/multiple-return-unittest.cc".p(), 400), SuiteApiResolver::<MultipleReturnTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/multiple-return-unittest.cc".p(), 400), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMultipleReturnTestReturnMultipleFloat64Test>(TestFactoryImpl::<MultipleReturnTestReturnMultipleFloat64Test>::new_multiple_return_test_return_multiple_float64_test())).0).release().cast())
    };
}

impl MultipleReturnTestReturnMultipleFloat64Test {
    #[inline]
    pub unsafe fn construct(&self) {
        MultipleReturnTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MULTIPLE_RETURN_TEST_RETURN_MULTIPLE_FLOAT64_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MultipleReturnTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTestReturnMultipleFloat64TestVtable {
    pub destroy: unsafe fn(*mut MultipleReturnTestReturnMultipleFloat64Test),
    pub delete: unsafe fn(*mut MultipleReturnTestReturnMultipleFloat64Test),
    pub set_up: unsafe fn(*mut MultipleReturnTestReturnMultipleFloat64Test),
    pub tear_down: unsafe fn(*mut MultipleReturnTestReturnMultipleFloat64Test),
    pub test_body: unsafe fn(*mut MultipleReturnTestReturnMultipleFloat64Test),
    pub setup: unsafe fn(*mut MultipleReturnTestReturnMultipleFloat64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MULTIPLE_RETURN_TEST_RETURN_MULTIPLE_FLOAT64_TEST_VTABLE: rt::Const<(
    rt::VTable<MultipleReturnTestReturnMultipleFloat64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MultipleReturnTestReturnMultipleFloat64TestVtable {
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
pub struct MultipleReturnTestReturnLastValueInt32Test {
    pub base: MultipleReturnTest,
}

rt::derives!(MultipleReturnTestReturnLastValueInt32Test, base: MultipleReturnTest);

impl MultipleReturnTestReturnLastValueInt32Test {
    pub unsafe fn test_body(&self) { self.return_last_value(MachineType::Int32()); }
}

pub static MULTIPLE_RETURN_TEST_RETURN_LAST_VALUE_INT32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_multiple_return_test_return_last_value_int32_test_test_info() {
    *MULTIPLE_RETURN_TEST_RETURN_LAST_VALUE_INT32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MultipleReturnTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReturnLastValueInt32".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/multiple-return-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 404)).0), get_type_id_multiple_return_test(), SuiteApiResolver::<MultipleReturnTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/multiple-return-unittest.cc".p(), 404), SuiteApiResolver::<MultipleReturnTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/multiple-return-unittest.cc".p(), 404), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMultipleReturnTestReturnLastValueInt32Test>(TestFactoryImpl::<MultipleReturnTestReturnLastValueInt32Test>::new_multiple_return_test_return_last_value_int32_test())).0).release().cast())
    };
}

impl MultipleReturnTestReturnLastValueInt32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        MultipleReturnTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MULTIPLE_RETURN_TEST_RETURN_LAST_VALUE_INT32_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MultipleReturnTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTestReturnLastValueInt32TestVtable {
    pub destroy: unsafe fn(*mut MultipleReturnTestReturnLastValueInt32Test),
    pub delete: unsafe fn(*mut MultipleReturnTestReturnLastValueInt32Test),
    pub set_up: unsafe fn(*mut MultipleReturnTestReturnLastValueInt32Test),
    pub tear_down: unsafe fn(*mut MultipleReturnTestReturnLastValueInt32Test),
    pub test_body: unsafe fn(*mut MultipleReturnTestReturnLastValueInt32Test),
    pub setup: unsafe fn(*mut MultipleReturnTestReturnLastValueInt32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MULTIPLE_RETURN_TEST_RETURN_LAST_VALUE_INT32_TEST_VTABLE: rt::Const<(
    rt::VTable<MultipleReturnTestReturnLastValueInt32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MultipleReturnTestReturnLastValueInt32TestVtable {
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
pub struct MultipleReturnTestReturnLastValueInt64Test {
    pub base: MultipleReturnTest,
}

rt::derives!(MultipleReturnTestReturnLastValueInt64Test, base: MultipleReturnTest);

impl MultipleReturnTestReturnLastValueInt64Test {
    pub unsafe fn test_body(&self) { self.return_last_value(MachineType::Int64()); }
}

pub static MULTIPLE_RETURN_TEST_RETURN_LAST_VALUE_INT64_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_multiple_return_test_return_last_value_int64_test_test_info() {
    *MULTIPLE_RETURN_TEST_RETURN_LAST_VALUE_INT64_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MultipleReturnTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReturnLastValueInt64".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/multiple-return-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 408)).0), get_type_id_multiple_return_test(), SuiteApiResolver::<MultipleReturnTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/multiple-return-unittest.cc".p(), 408), SuiteApiResolver::<MultipleReturnTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/multiple-return-unittest.cc".p(), 408), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMultipleReturnTestReturnLastValueInt64Test>(TestFactoryImpl::<MultipleReturnTestReturnLastValueInt64Test>::new_multiple_return_test_return_last_value_int64_test())).0).release().cast())
    };
}

impl MultipleReturnTestReturnLastValueInt64Test {
    #[inline]
    pub unsafe fn construct(&self) {
        MultipleReturnTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MULTIPLE_RETURN_TEST_RETURN_LAST_VALUE_INT64_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MultipleReturnTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTestReturnLastValueInt64TestVtable {
    pub destroy: unsafe fn(*mut MultipleReturnTestReturnLastValueInt64Test),
    pub delete: unsafe fn(*mut MultipleReturnTestReturnLastValueInt64Test),
    pub set_up: unsafe fn(*mut MultipleReturnTestReturnLastValueInt64Test),
    pub tear_down: unsafe fn(*mut MultipleReturnTestReturnLastValueInt64Test),
    pub test_body: unsafe fn(*mut MultipleReturnTestReturnLastValueInt64Test),
    pub setup: unsafe fn(*mut MultipleReturnTestReturnLastValueInt64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MULTIPLE_RETURN_TEST_RETURN_LAST_VALUE_INT64_TEST_VTABLE: rt::Const<(
    rt::VTable<MultipleReturnTestReturnLastValueInt64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MultipleReturnTestReturnLastValueInt64TestVtable {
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
pub struct MultipleReturnTestReturnLastValueFloat32Test {
    pub base: MultipleReturnTest,
}

rt::derives!(MultipleReturnTestReturnLastValueFloat32Test, base: MultipleReturnTest);

impl MultipleReturnTestReturnLastValueFloat32Test {
    pub unsafe fn test_body(&self) { self.return_last_value(MachineType::Float32()); }
}

pub static MULTIPLE_RETURN_TEST_RETURN_LAST_VALUE_FLOAT32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_multiple_return_test_return_last_value_float32_test_test_info() {
    *MULTIPLE_RETURN_TEST_RETURN_LAST_VALUE_FLOAT32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MultipleReturnTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReturnLastValueFloat32".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/multiple-return-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 412)).0), get_type_id_multiple_return_test(), SuiteApiResolver::<MultipleReturnTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/multiple-return-unittest.cc".p(), 412), SuiteApiResolver::<MultipleReturnTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/multiple-return-unittest.cc".p(), 412), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMultipleReturnTestReturnLastValueFloat32Test>(TestFactoryImpl::<MultipleReturnTestReturnLastValueFloat32Test>::new_multiple_return_test_return_last_value_float32_test())).0).release().cast())
    };
}

impl MultipleReturnTestReturnLastValueFloat32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        MultipleReturnTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MULTIPLE_RETURN_TEST_RETURN_LAST_VALUE_FLOAT32_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MultipleReturnTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTestReturnLastValueFloat32TestVtable {
    pub destroy: unsafe fn(*mut MultipleReturnTestReturnLastValueFloat32Test),
    pub delete: unsafe fn(*mut MultipleReturnTestReturnLastValueFloat32Test),
    pub set_up: unsafe fn(*mut MultipleReturnTestReturnLastValueFloat32Test),
    pub tear_down: unsafe fn(*mut MultipleReturnTestReturnLastValueFloat32Test),
    pub test_body: unsafe fn(*mut MultipleReturnTestReturnLastValueFloat32Test),
    pub setup: unsafe fn(*mut MultipleReturnTestReturnLastValueFloat32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MULTIPLE_RETURN_TEST_RETURN_LAST_VALUE_FLOAT32_TEST_VTABLE: rt::Const<(
    rt::VTable<MultipleReturnTestReturnLastValueFloat32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MultipleReturnTestReturnLastValueFloat32TestVtable {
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
pub struct MultipleReturnTestReturnLastValueFloat64Test {
    pub base: MultipleReturnTest,
}

rt::derives!(MultipleReturnTestReturnLastValueFloat64Test, base: MultipleReturnTest);

impl MultipleReturnTestReturnLastValueFloat64Test {
    pub unsafe fn test_body(&self) { self.return_last_value(MachineType::Float64()); }
}

pub static MULTIPLE_RETURN_TEST_RETURN_LAST_VALUE_FLOAT64_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_multiple_return_test_return_last_value_float64_test_test_info() {
    *MULTIPLE_RETURN_TEST_RETURN_LAST_VALUE_FLOAT64_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MultipleReturnTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReturnLastValueFloat64".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/multiple-return-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 415)).0), get_type_id_multiple_return_test(), SuiteApiResolver::<MultipleReturnTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/multiple-return-unittest.cc".p(), 415), SuiteApiResolver::<MultipleReturnTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/multiple-return-unittest.cc".p(), 415), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMultipleReturnTestReturnLastValueFloat64Test>(TestFactoryImpl::<MultipleReturnTestReturnLastValueFloat64Test>::new_multiple_return_test_return_last_value_float64_test())).0).release().cast())
    };
}

impl MultipleReturnTestReturnLastValueFloat64Test {
    #[inline]
    pub unsafe fn construct(&self) {
        MultipleReturnTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MULTIPLE_RETURN_TEST_RETURN_LAST_VALUE_FLOAT64_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MultipleReturnTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTestReturnLastValueFloat64TestVtable {
    pub destroy: unsafe fn(*mut MultipleReturnTestReturnLastValueFloat64Test),
    pub delete: unsafe fn(*mut MultipleReturnTestReturnLastValueFloat64Test),
    pub set_up: unsafe fn(*mut MultipleReturnTestReturnLastValueFloat64Test),
    pub tear_down: unsafe fn(*mut MultipleReturnTestReturnLastValueFloat64Test),
    pub test_body: unsafe fn(*mut MultipleReturnTestReturnLastValueFloat64Test),
    pub setup: unsafe fn(*mut MultipleReturnTestReturnLastValueFloat64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MULTIPLE_RETURN_TEST_RETURN_LAST_VALUE_FLOAT64_TEST_VTABLE: rt::Const<(
    rt::VTable<MultipleReturnTestReturnLastValueFloat64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MultipleReturnTestReturnLastValueFloat64TestVtable {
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
pub struct MultipleReturnTestReturnSumOfReturnsInt32Test {
    pub base: MultipleReturnTest,
}

rt::derives!(MultipleReturnTestReturnSumOfReturnsInt32Test, base: MultipleReturnTest);

impl MultipleReturnTestReturnSumOfReturnsInt32Test {
    pub unsafe fn test_body(&self) { self.return_sum_of_returns(MachineType::Int32()); }
}

pub static MULTIPLE_RETURN_TEST_RETURN_SUM_OF_RETURNS_INT32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_multiple_return_test_return_sum_of_returns_int32_test_test_info() {
    *MULTIPLE_RETURN_TEST_RETURN_SUM_OF_RETURNS_INT32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MultipleReturnTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReturnSumOfReturnsInt32".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/multiple-return-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 419)).0), get_type_id_multiple_return_test(), SuiteApiResolver::<MultipleReturnTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/multiple-return-unittest.cc".p(), 419), SuiteApiResolver::<MultipleReturnTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/multiple-return-unittest.cc".p(), 419), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMultipleReturnTestReturnSumOfReturnsInt32Test>(TestFactoryImpl::<MultipleReturnTestReturnSumOfReturnsInt32Test>::new_multiple_return_test_return_sum_of_returns_int32_test())).0).release().cast())
    };
}

impl MultipleReturnTestReturnSumOfReturnsInt32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        MultipleReturnTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MULTIPLE_RETURN_TEST_RETURN_SUM_OF_RETURNS_INT32_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MultipleReturnTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTestReturnSumOfReturnsInt32TestVtable {
    pub destroy: unsafe fn(*mut MultipleReturnTestReturnSumOfReturnsInt32Test),
    pub delete: unsafe fn(*mut MultipleReturnTestReturnSumOfReturnsInt32Test),
    pub set_up: unsafe fn(*mut MultipleReturnTestReturnSumOfReturnsInt32Test),
    pub tear_down: unsafe fn(*mut MultipleReturnTestReturnSumOfReturnsInt32Test),
    pub test_body: unsafe fn(*mut MultipleReturnTestReturnSumOfReturnsInt32Test),
    pub setup: unsafe fn(*mut MultipleReturnTestReturnSumOfReturnsInt32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MULTIPLE_RETURN_TEST_RETURN_SUM_OF_RETURNS_INT32_TEST_VTABLE: rt::Const<(
    rt::VTable<MultipleReturnTestReturnSumOfReturnsInt32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MultipleReturnTestReturnSumOfReturnsInt32TestVtable {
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
pub struct MultipleReturnTestReturnSumOfReturnsInt64Test {
    pub base: MultipleReturnTest,
}

rt::derives!(MultipleReturnTestReturnSumOfReturnsInt64Test, base: MultipleReturnTest);

impl MultipleReturnTestReturnSumOfReturnsInt64Test {
    pub unsafe fn test_body(&self) { self.return_sum_of_returns(MachineType::Int64()); }
}

pub static MULTIPLE_RETURN_TEST_RETURN_SUM_OF_RETURNS_INT64_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_multiple_return_test_return_sum_of_returns_int64_test_test_info() {
    *MULTIPLE_RETURN_TEST_RETURN_SUM_OF_RETURNS_INT64_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MultipleReturnTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReturnSumOfReturnsInt64".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/multiple-return-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 423)).0), get_type_id_multiple_return_test(), SuiteApiResolver::<MultipleReturnTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/multiple-return-unittest.cc".p(), 423), SuiteApiResolver::<MultipleReturnTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/multiple-return-unittest.cc".p(), 423), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMultipleReturnTestReturnSumOfReturnsInt64Test>(TestFactoryImpl::<MultipleReturnTestReturnSumOfReturnsInt64Test>::new_multiple_return_test_return_sum_of_returns_int64_test())).0).release().cast())
    };
}

impl MultipleReturnTestReturnSumOfReturnsInt64Test {
    #[inline]
    pub unsafe fn construct(&self) {
        MultipleReturnTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MULTIPLE_RETURN_TEST_RETURN_SUM_OF_RETURNS_INT64_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MultipleReturnTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTestReturnSumOfReturnsInt64TestVtable {
    pub destroy: unsafe fn(*mut MultipleReturnTestReturnSumOfReturnsInt64Test),
    pub delete: unsafe fn(*mut MultipleReturnTestReturnSumOfReturnsInt64Test),
    pub set_up: unsafe fn(*mut MultipleReturnTestReturnSumOfReturnsInt64Test),
    pub tear_down: unsafe fn(*mut MultipleReturnTestReturnSumOfReturnsInt64Test),
    pub test_body: unsafe fn(*mut MultipleReturnTestReturnSumOfReturnsInt64Test),
    pub setup: unsafe fn(*mut MultipleReturnTestReturnSumOfReturnsInt64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MULTIPLE_RETURN_TEST_RETURN_SUM_OF_RETURNS_INT64_TEST_VTABLE: rt::Const<(
    rt::VTable<MultipleReturnTestReturnSumOfReturnsInt64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MultipleReturnTestReturnSumOfReturnsInt64TestVtable {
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
pub struct MultipleReturnTestReturnSumOfReturnsFloat32Test {
    pub base: MultipleReturnTest,
}

rt::derives!(MultipleReturnTestReturnSumOfReturnsFloat32Test, base: MultipleReturnTest);

impl MultipleReturnTestReturnSumOfReturnsFloat32Test {
    pub unsafe fn test_body(&self) { self.return_sum_of_returns(MachineType::Float32()); }
}

pub static MULTIPLE_RETURN_TEST_RETURN_SUM_OF_RETURNS_FLOAT32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_multiple_return_test_return_sum_of_returns_float32_test_test_info() {
    *MULTIPLE_RETURN_TEST_RETURN_SUM_OF_RETURNS_FLOAT32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MultipleReturnTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReturnSumOfReturnsFloat32".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/multiple-return-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 427)).0), get_type_id_multiple_return_test(), SuiteApiResolver::<MultipleReturnTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/multiple-return-unittest.cc".p(), 427), SuiteApiResolver::<MultipleReturnTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/multiple-return-unittest.cc".p(), 427), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMultipleReturnTestReturnSumOfReturnsFloat32Test>(TestFactoryImpl::<MultipleReturnTestReturnSumOfReturnsFloat32Test>::new_multiple_return_test_return_sum_of_returns_float32_test())).0).release().cast())
    };
}

impl MultipleReturnTestReturnSumOfReturnsFloat32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        MultipleReturnTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MULTIPLE_RETURN_TEST_RETURN_SUM_OF_RETURNS_FLOAT32_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MultipleReturnTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTestReturnSumOfReturnsFloat32TestVtable {
    pub destroy: unsafe fn(*mut MultipleReturnTestReturnSumOfReturnsFloat32Test),
    pub delete: unsafe fn(*mut MultipleReturnTestReturnSumOfReturnsFloat32Test),
    pub set_up: unsafe fn(*mut MultipleReturnTestReturnSumOfReturnsFloat32Test),
    pub tear_down: unsafe fn(*mut MultipleReturnTestReturnSumOfReturnsFloat32Test),
    pub test_body: unsafe fn(*mut MultipleReturnTestReturnSumOfReturnsFloat32Test),
    pub setup: unsafe fn(*mut MultipleReturnTestReturnSumOfReturnsFloat32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MULTIPLE_RETURN_TEST_RETURN_SUM_OF_RETURNS_FLOAT32_TEST_VTABLE: rt::Const<(
    rt::VTable<MultipleReturnTestReturnSumOfReturnsFloat32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MultipleReturnTestReturnSumOfReturnsFloat32TestVtable {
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
pub struct MultipleReturnTestReturnSumOfReturnsFloat64Test {
    pub base: MultipleReturnTest,
}

rt::derives!(MultipleReturnTestReturnSumOfReturnsFloat64Test, base: MultipleReturnTest);

impl MultipleReturnTestReturnSumOfReturnsFloat64Test {
    pub unsafe fn test_body(&self) { self.return_sum_of_returns(MachineType::Float64()); }
}

pub static MULTIPLE_RETURN_TEST_RETURN_SUM_OF_RETURNS_FLOAT64_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_multiple_return_test_return_sum_of_returns_float64_test_test_info() {
    *MULTIPLE_RETURN_TEST_RETURN_SUM_OF_RETURNS_FLOAT64_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MultipleReturnTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReturnSumOfReturnsFloat64".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/multiple-return-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 430)).0), get_type_id_multiple_return_test(), SuiteApiResolver::<MultipleReturnTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/multiple-return-unittest.cc".p(), 430), SuiteApiResolver::<MultipleReturnTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/multiple-return-unittest.cc".p(), 430), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMultipleReturnTestReturnSumOfReturnsFloat64Test>(TestFactoryImpl::<MultipleReturnTestReturnSumOfReturnsFloat64Test>::new_multiple_return_test_return_sum_of_returns_float64_test())).0).release().cast())
    };
}

impl MultipleReturnTestReturnSumOfReturnsFloat64Test {
    #[inline]
    pub unsafe fn construct(&self) {
        MultipleReturnTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MULTIPLE_RETURN_TEST_RETURN_SUM_OF_RETURNS_FLOAT64_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MultipleReturnTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTestReturnSumOfReturnsFloat64TestVtable {
    pub destroy: unsafe fn(*mut MultipleReturnTestReturnSumOfReturnsFloat64Test),
    pub delete: unsafe fn(*mut MultipleReturnTestReturnSumOfReturnsFloat64Test),
    pub set_up: unsafe fn(*mut MultipleReturnTestReturnSumOfReturnsFloat64Test),
    pub tear_down: unsafe fn(*mut MultipleReturnTestReturnSumOfReturnsFloat64Test),
    pub test_body: unsafe fn(*mut MultipleReturnTestReturnSumOfReturnsFloat64Test),
    pub setup: unsafe fn(*mut MultipleReturnTestReturnSumOfReturnsFloat64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MULTIPLE_RETURN_TEST_RETURN_SUM_OF_RETURNS_FLOAT64_TEST_VTABLE: rt::Const<(
    rt::VTable<MultipleReturnTestReturnSumOfReturnsFloat64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MultipleReturnTestReturnSumOfReturnsFloat64TestVtable {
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
