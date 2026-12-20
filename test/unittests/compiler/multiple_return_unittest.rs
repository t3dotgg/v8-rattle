// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/multiple-return-unittest.cc

use crate::builtin_definitions::builtin;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrMultipleReturnTestReturnLastValueFloat32Test, UniquePtrMultipleReturnTestReturnLastValueFloat64Test,
    UniquePtrMultipleReturnTestReturnLastValueInt32Test, UniquePtrMultipleReturnTestReturnLastValueInt64Test,
    UniquePtrMultipleReturnTestReturnMultipleFloat32Test, UniquePtrMultipleReturnTestReturnMultipleFloat64Test,
    UniquePtrMultipleReturnTestReturnMultipleInt32Test, UniquePtrMultipleReturnTestReturnMultipleInt64Test,
    UniquePtrMultipleReturnTestReturnSumOfReturnsFloat32Test, UniquePtrMultipleReturnTestReturnSumOfReturnsFloat64Test,
    UniquePtrMultipleReturnTestReturnSumOfReturnsInt32Test, UniquePtrMultipleReturnTestReturnSumOfReturnsInt64Test,
    UniquePtrMultipleReturnTestTestReturnMultipleValuesLargeFrameTest, UniquePtrNodePtrArray, allocator, make_shared_2,
    make_unique, shared_ptr,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::base::logging::{check, check_eq, cmp_eq_impl_13, unreachable, v8_fatal};
use crate::src::base::unique_array::UniqueArray;
use crate::src::codegen::assembler::AssemblerOptions;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType, machine_repr_to_string};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::codegen::signature::SignatureBuilderFunctionSig;
use crate::src::compiler::backend::instruction_selector::InstructionSelector;
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::machine_operator::{AlignmentRequirements, TruncateKind};
use crate::src::compiler::node::Node;
use crate::src::compiler::pipeline::Pipeline;
use crate::src::compiler::raw_machine_assembler::RawMachineAssembler;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::wasm_compiler_definitions::{WasmCallKind, get_wasm_call_descriptor};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::HandleScope;
use crate::src::objects::code_kind::CodeKind;
use crate::src::wasm::function_compiler::WasmCompilationResult;
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode, WasmCodeRefScope};
use crate::src::wasm::wasm_code_pointer_table::{WasmCodePointerTable, get_process_wide_wasm_code_pointer_table};
use crate::src::wasm::wasm_engine::{WasmEngine, get_wasm_engine};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::common::call_tester::CallHelper;
use crate::test_::unittests::compiler::codegen_tester::RawMachineAssemblerTesterVtable;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_multiple_return_test;
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixin, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

pub unsafe fn create_call_descriptor(
    zone: *mut Zone,
    return_count: i32,
    param_count: i32,
    type_: MachineType,
) -> *mut CallDescriptor {
    let mut builder = SignatureBuilderFunctionSig::new(zone, return_count as usize, param_count as usize);
    for _ in 0..param_count {
        SignatureBuilderFunctionSig::add_param(&raw mut builder, ValueType::for_(type_));
    }
    for _ in 0..return_count {
        SignatureBuilderFunctionSig::add_return(&raw mut builder, ValueType::for_(type_));
    }
    get_wasm_call_descriptor::<ValueType>(
        zone,
        SignatureBuilderFunctionSig::get(&raw const builder),
        WasmCallKind::WasmIndirectFunction,
        false,
    )
}

pub unsafe fn make_constant(m: *mut RawMachineAssembler, type_: MachineType, value: i32) -> *mut Node {
    match type_.representation() {
        MachineRepresentation::Word32 => RawMachineAssembler::int32_constant(m, value),
        MachineRepresentation::Word64 => RawMachineAssembler::int64_constant(m, value as isize),
        MachineRepresentation::Float32 => RawMachineAssembler::float32_constant(m, value as f32),
        MachineRepresentation::Float64 => RawMachineAssembler::float64_constant(m, value as f64),
        _ => unreachable!(),
    }
}

pub unsafe fn add(m: *mut RawMachineAssembler, type_: MachineType, a: *mut Node, b: *mut Node) -> *mut Node {
    match type_.representation() {
        MachineRepresentation::Word32 => RawMachineAssembler::int32_add(m, a, b),
        MachineRepresentation::Word64 => RawMachineAssembler::int64_add(m, a, b),
        MachineRepresentation::Float32 => RawMachineAssembler::float32_add(m, a, b),
        MachineRepresentation::Float64 => RawMachineAssembler::float64_add(m, a, b),
        _ => unreachable!(),
    }
}

pub unsafe fn sub(m: *mut RawMachineAssembler, type_: MachineType, a: *mut Node, b: *mut Node) -> *mut Node {
    match type_.representation() {
        MachineRepresentation::Word32 => RawMachineAssembler::int32_sub(m, a, b),
        MachineRepresentation::Word64 => RawMachineAssembler::int64_sub(m, a, b),
        MachineRepresentation::Float32 => RawMachineAssembler::float32_sub(m, a, b),
        MachineRepresentation::Float64 => RawMachineAssembler::float64_sub(m, a, b),
        _ => unreachable!(),
    }
}

pub unsafe fn mul(m: *mut RawMachineAssembler, type_: MachineType, a: *mut Node, b: *mut Node) -> *mut Node {
    match type_.representation() {
        MachineRepresentation::Word32 => RawMachineAssembler::int32_mul(m, a, b),
        MachineRepresentation::Word64 => RawMachineAssembler::int64_mul(m, a, b),
        MachineRepresentation::Float32 => RawMachineAssembler::float32_mul(m, a, b),
        MachineRepresentation::Float64 => RawMachineAssembler::float64_mul(m, a, b),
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl MultipleReturnTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) = &raw const MULTIPLE_RETURN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }

    #[inline]
    pub unsafe fn test_return_multiple_values<
        const MIN_PARAM_COUNT: i32,
        const MAX_PARAM_COUNT: i32,
        const N: usize,
    >(
        this: *mut Self,
        type_: MachineType,
        min_count: i32,
        max_count: i32,
    ) {
        {
            let mut t = rt::room!([i32; 2]);
            *(&raw mut t as *mut i32) = MIN_PARAM_COUNT;
            *(&raw mut t as *mut i32).add(1) = MAX_PARAM_COUNT;
            let range = initializer_list::<i32> { __begin: &raw mut t as *const i32, __size: 2 };
            for param_count in rt::values(range.begin(), range.end()) {
                for count in min_count..max_count {
                    rt::printf(
                        c"\n==== type = %s, parameter_count = %d, count = %d ====\n\n\n".as_ptr(),
                        rt::va!(machine_repr_to_string(type_.representation()), param_count, count),
                    );
                    rt::object!(allocator = AccountingAllocator::construct());
                    rt::object!(zone = Zone::construct(allocator, c"TestReturnMultipleValues".as_ptr()));
                    let desc = create_call_descriptor(zone, count, param_count, type_);
                    let _handles = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::i_isolate(
                        this as *const WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >,
                    )));
                    rt::object!(main_zone = Zone::construct(allocator, c"TestReturnMultipleValues".as_ptr()));
                    rt::local!(
                        m = RawMachineAssembler::construct(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            Zone::make_zone::<TFGraph>(main_zone, main_zone),
                            desc,
                            MachineType::PointerRepresentation(),
                            InstructionSelector::supported_machine_operator_flags(),
                            AlignmentRequirements::full_unaligned_access_support()
                        )
                    );
                    // m.Parameter(0) is the WasmContext.
                    let p0 = RawMachineAssembler::parameter(m, 1);
                    let p1 = RawMachineAssembler::parameter(m, 2);
                    rt::scoped!(
                        UniquePtrNodePtrArray,
                        returns = UniquePtrNodePtrArray::with_ptr(rt::operator_new(rt::array_size::<*mut Node>(
                            count as usize,
                            0
                        )) as *mut *mut Node)
                    );
                    for i in 0..count {
                        if i % 3 == 0 {
                            *returns.index(i as usize) = add(m, type_, p0, p1);
                        }
                        if i % 3 == 1 {
                            *returns.index(i as usize) = sub(m, type_, p0, p1);
                        }
                        if i % 3 == 2 {
                            *returns.index(i as usize) = mul(m, type_, p0, p1);
                        }
                    }
                    RawMachineAssembler::return_i32(m, count, returns.get());
                    rt::object!(
                        info = OptimizedCompilationInfo::construct(
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"testing".as_ptr(),
                                __size: 7,
                                _of: std::marker::PhantomData
                            },
                            main_zone,
                            CodeKind::WASM_FUNCTION,
                            builtin::NoBuiltinId
                        )
                    );
                    rt::object!(
                        WasmCompilationResult,
                        wasm_result = Pipeline::generate_wasm_code_for_testing(
                            info,
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            desc,
                            RawMachineAssembler::graph(m),
                            AssemblerOptions::default(WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            )),
                            RawMachineAssembler::export_for_test(m)
                        )
                    );
                    check!(WasmCompilationResult::succeeded(wasm_result), c"wasm_result.succeeded()");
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
                        module = allocate_native_module(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            (*wasm_result).code_desc.instr_size as usize
                        )
                    );
                    rt::object!(wasm_code_ref_scope = WasmCodeRefScope::construct());
                    let wasm_code = NativeModule::add_code_for_testing(
                        module.arrow(),
                        wasm_result,
                        CallDescriptor::signature_hash(desc),
                    );
                    let code_pointer = WasmCodePointerTable::allocate_and_initialize_entry(
                        get_process_wide_wasm_code_pointer_table(),
                        WasmCode::instruction_start(wasm_code),
                        WasmCode::signature_hash(wasm_code),
                    );
                    rt::object!(caller_zone = Zone::construct(allocator, c"TestReturnMultipleValues".as_ptr()));
                    rt::object!(
                        mt = RawMachineAssemblerTesterVtable::<i32>::construct_i32(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            caller_zone
                        )
                    );
                    let input_count: i32 = 2i32.wrapping_add(param_count);
                    rt::local!(call_inputs, [*mut Node; N]);
                    (*call_inputs)[0] = RawMachineAssembler::int_ptr_constant(
                        &raw mut (*mt).base_raw_machine_assembler,
                        code_pointer.value() as isize,
                    );
                    // WasmContext dummy
                    (*call_inputs)[1] = RawMachineAssembler::pointer_constant(
                        &raw mut (*mt).base_raw_machine_assembler,
                        std::ptr::null_mut::<rt::c_void>(),
                    );
                    // Special inputs for the test.
                    (*call_inputs)[2] = make_constant(&raw mut (*mt).base_raw_machine_assembler, type_, a);
                    (*call_inputs)[3] = make_constant(&raw mut (*mt).base_raw_machine_assembler, type_, b);
                    for i in 2..param_count {
                        *(call_inputs as *mut *mut Node).offset(2i32.wrapping_add(i) as isize) =
                            make_constant(&raw mut (*mt).base_raw_machine_assembler, type_, i);
                    }
                    let ret_multi = RawMachineAssembler::add_node_with_input_count(
                        &raw mut (*mt).base_raw_machine_assembler,
                        CommonOperatorBuilder::call(
                            RawMachineAssembler::common(&raw mut (*mt).base_raw_machine_assembler),
                            desc,
                        ),
                        input_count,
                        call_inputs as *const *mut Node,
                    );
                    let mut ret_ = make_constant(&raw mut (*mt).base_raw_machine_assembler, type_, 0);
                    let mut sign = false;
                    for i in 0..count {
                        let x: *mut Node = if count == 1 {
                            ret_multi
                        } else {
                            RawMachineAssembler::add_node_with_n1(
                                &raw mut (*mt).base_raw_machine_assembler,
                                CommonOperatorBuilder::projection(
                                    RawMachineAssembler::common(&raw mut (*mt).base_raw_machine_assembler),
                                    i as usize,
                                ),
                                ret_multi,
                            )
                        };
                        ret_ = if sign {
                            sub(&raw mut (*mt).base_raw_machine_assembler, type_, ret_, x)
                        } else {
                            add(&raw mut (*mt).base_raw_machine_assembler, type_, ret_, x)
                        };
                        if i % 4 == 0 {
                            sign = !sign;
                        }
                    }
                    RawMachineAssembler::return_(
                        &raw mut (*mt).base_raw_machine_assembler,
                        to_int32(&raw mut (*mt).base_raw_machine_assembler, type_, ret_),
                    );
                    check_eq!(expect, CallHelper::<i32>::call(mt as *mut CallHelper<i32>), c"expect == mt.Call()");
                    WasmCodePointerTable::free_entry(get_process_wide_wasm_code_pointer_table(), code_pointer);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn return_last_value(this: *mut Self, type_: MachineType) {
        let slot_counts: [i32; 4] = [1, 2, 3, 600];
        for slot_count in rt::values_in(&raw const slot_counts) {
            rt::object!(allocator = AccountingAllocator::construct());
            rt::object!(zone = Zone::construct(allocator, c"ReturnLastValue".as_ptr()));
            // The wasm-linkage provides 2 return registers at the moment, on all
            // platforms.
            let return_count: i32 = 2i32.wrapping_add(slot_count);
            let desc = create_call_descriptor(zone, return_count, 0, type_);
            let _handles = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )));
            rt::object!(main_zone = Zone::construct(allocator, c"ReturnLastValue".as_ptr()));
            rt::local!(m = RawMachineAssembler::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), Zone::make_zone::<TFGraph>(main_zone, main_zone), desc, MachineType::PointerRepresentation(), InstructionSelector::supported_machine_operator_flags(), AlignmentRequirements::full_unaligned_access_support()));
            rt::scoped!(
                UniquePtrNodePtrArray,
                returns = UniquePtrNodePtrArray::with_ptr(rt::operator_new(rt::array_size::<*mut Node>(
                    return_count as usize,
                    0
                )) as *mut *mut Node)
            );
            for i in 0..return_count {
                *returns.index(i as usize) = make_constant(m, type_, i);
            }
            RawMachineAssembler::return_i32(m, return_count, returns.get());
            rt::object!(
                info = OptimizedCompilationInfo::construct(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"testing".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData
                    },
                    main_zone,
                    CodeKind::WASM_FUNCTION,
                    builtin::NoBuiltinId
                )
            );
            rt::object!(WasmCompilationResult, wasm_result = Pipeline::generate_wasm_code_for_testing(info, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), desc, RawMachineAssembler::graph(m), AssemblerOptions::default(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>)), RawMachineAssembler::export_for_test(m)));
            check!(WasmCompilationResult::succeeded(wasm_result), c"wasm_result.succeeded()");
            rt::scoped!(shared_ptr<NativeModule>, module = allocate_native_module(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), (*wasm_result).code_desc.instr_size as usize));
            rt::object!(wasm_code_ref_scope = WasmCodeRefScope::construct());
            let wasm_code =
                NativeModule::add_code_for_testing(module.arrow(), wasm_result, CallDescriptor::signature_hash(desc));
            let code_pointer = WasmCodePointerTable::allocate_and_initialize_entry(
                get_process_wide_wasm_code_pointer_table(),
                WasmCode::instruction_start(wasm_code),
                WasmCode::signature_hash(wasm_code),
            );
            // Generate caller.
            let expect = return_count.wrapping_sub(1);
            rt::object!(caller_zone = Zone::construct(allocator, c"ReturnLastValue".as_ptr()));
            rt::object!(mt = RawMachineAssemblerTesterVtable::<i32>::construct_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), caller_zone));
            // WasmContext dummy
            let mut inputs: [*mut Node; 2] = [
                RawMachineAssembler::int_ptr_constant(
                    &raw mut (*mt).base_raw_machine_assembler,
                    code_pointer.value() as isize,
                ),
                RawMachineAssembler::pointer_constant(
                    &raw mut (*mt).base_raw_machine_assembler,
                    std::ptr::null_mut::<rt::c_void>(),
                ),
            ];
            let call = RawMachineAssembler::add_node_with_input_count(
                &raw mut (*mt).base_raw_machine_assembler,
                CommonOperatorBuilder::call(
                    RawMachineAssembler::common(&raw mut (*mt).base_raw_machine_assembler),
                    desc,
                ),
                2,
                &raw mut inputs as *const *mut Node,
            );
            RawMachineAssembler::return_(
                &raw mut (*mt).base_raw_machine_assembler,
                to_int32(
                    &raw mut (*mt).base_raw_machine_assembler,
                    type_,
                    RawMachineAssembler::add_node_with_n1(
                        &raw mut (*mt).base_raw_machine_assembler,
                        CommonOperatorBuilder::projection(
                            RawMachineAssembler::common(&raw mut (*mt).base_raw_machine_assembler),
                            return_count.wrapping_sub(1) as usize,
                        ),
                        call,
                    ),
                ),
            );
            check_eq!(expect, CallHelper::<i32>::call(mt as *mut CallHelper<i32>), c"expect == mt.Call()");
            WasmCodePointerTable::free_entry(get_process_wide_wasm_code_pointer_table(), code_pointer);
        }
    }

    #[inline]
    pub unsafe fn return_sum_of_returns(this: *mut Self, type_: MachineType) {
        let mut unused_stack_slots: i32 = 0;
        while unused_stack_slots <= 2 {
            {
                rt::object!(allocator = AccountingAllocator::construct());
                rt::object!(zone = Zone::construct(allocator, c"ReturnSumOfReturns".as_ptr()));
                // Let {unused_stack_slots + 1} returns be on the stack.
                // The wasm-linkage provides 2 return registers at the moment, on all
                // platforms.
                let return_count: i32 = 2 + unused_stack_slots + 1;
                let desc = create_call_descriptor(zone, return_count, 0, type_);
                let _handles = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                )));
                rt::object!(main_zone = Zone::construct(allocator, c"ReturnSumOfReturns".as_ptr()));
                rt::local!(
                    m =
                        RawMachineAssembler::construct(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            Zone::make_zone::<TFGraph>(main_zone, main_zone),
                            desc,
                            MachineType::PointerRepresentation(),
                            InstructionSelector::supported_machine_operator_flags(),
                            AlignmentRequirements::full_unaligned_access_support()
                        )
                );
                rt::scoped!(
                    UniquePtrNodePtrArray,
                    returns = UniquePtrNodePtrArray::with_ptr(rt::operator_new(rt::array_size::<*mut Node>(
                        return_count as usize,
                        0
                    )) as *mut *mut Node)
                );
                for i in 0..return_count {
                    *returns.index(i as usize) = make_constant(m, type_, i);
                }
                RawMachineAssembler::return_i32(m, return_count, returns.get());
                rt::object!(
                    info = OptimizedCompilationInfo::construct(
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"testing".as_ptr(),
                            __size: 7,
                            _of: std::marker::PhantomData
                        },
                        main_zone,
                        CodeKind::WASM_FUNCTION,
                        builtin::NoBuiltinId
                    )
                );
                rt::object!(
                    WasmCompilationResult,
                    wasm_result =
                        Pipeline::generate_wasm_code_for_testing(
                            info,
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            desc,
                            RawMachineAssembler::graph(m),
                            AssemblerOptions::default(WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            )),
                            RawMachineAssembler::export_for_test(m)
                        )
                );
                check!(WasmCompilationResult::succeeded(wasm_result), c"wasm_result.succeeded()");
                rt::scoped!(
                    shared_ptr<NativeModule>,
                    module =
                        allocate_native_module(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            (*wasm_result).code_desc.instr_size as usize
                        )
                );
                rt::object!(wasm_code_ref_scope = WasmCodeRefScope::construct());
                let wasm_code = NativeModule::add_code_for_testing(
                    module.arrow(),
                    wasm_result,
                    CallDescriptor::signature_hash(desc),
                );
                let code_pointer = WasmCodePointerTable::allocate_and_initialize_entry(
                    get_process_wide_wasm_code_pointer_table(),
                    WasmCode::instruction_start(wasm_code),
                    WasmCode::signature_hash(wasm_code),
                );
                // Generate caller.
                rt::object!(caller_zone = Zone::construct(allocator, c"ReturnSumOfReturns".as_ptr()));
                rt::object!(
                    mt =
                        RawMachineAssemblerTesterVtable::<i32>::construct_i32(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            caller_zone
                        )
                );
                // WasmContext dummy
                let mut call_inputs: [*mut Node; 2] = [
                    RawMachineAssembler::int_ptr_constant(
                        &raw mut (*mt).base_raw_machine_assembler,
                        code_pointer.value() as isize,
                    ),
                    RawMachineAssembler::pointer_constant(
                        &raw mut (*mt).base_raw_machine_assembler,
                        std::ptr::null_mut::<rt::c_void>(),
                    ),
                ];
                let call = RawMachineAssembler::add_node_with_input_count(
                    &raw mut (*mt).base_raw_machine_assembler,
                    CommonOperatorBuilder::call(
                        RawMachineAssembler::common(&raw mut (*mt).base_raw_machine_assembler),
                        desc,
                    ),
                    2,
                    &raw mut call_inputs as *const *mut Node,
                );
                let mut expect: u32 = 0;
                let mut result = RawMachineAssembler::int32_constant(&raw mut (*mt).base_raw_machine_assembler, 0);
                for i in 0..return_count {
                    expect = expect.wrapping_add(i as u32);
                    result = RawMachineAssembler::int32_add(
                        &raw mut (*mt).base_raw_machine_assembler,
                        result,
                        to_int32(
                            &raw mut (*mt).base_raw_machine_assembler,
                            type_,
                            RawMachineAssembler::add_node_with_n1(
                                &raw mut (*mt).base_raw_machine_assembler,
                                CommonOperatorBuilder::projection(
                                    RawMachineAssembler::common(&raw mut (*mt).base_raw_machine_assembler),
                                    i as usize,
                                ),
                                call,
                            ),
                        ),
                    );
                }
                RawMachineAssembler::return_(&raw mut (*mt).base_raw_machine_assembler, result);
                let _cmp = cmp_eq_impl_13::<u32, i32>(expect, CallHelper::<i32>::call(mt as *mut CallHelper<i32>));
                rt::check!(_cmp, v8_fatal, c"expect == mt.Call()");
                WasmCodePointerTable::free_entry(get_process_wide_wasm_code_pointer_table(), code_pointer);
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
        type_info: std::ptr::null(),
        slots: MultipleReturnTestVtable {
            destroy: MultipleReturnTest::destroy,
            delete: |p0| unsafe {
                MultipleReturnTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

/// Create a frame larger than UINT16_MAX to force TF to use an extra register
/// when popping the frame.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTestTestReturnMultipleValuesLargeFrameTest {
    pub base: MultipleReturnTest,
}

impl MultipleReturnTestTestReturnMultipleValuesLargeFrameTest {
    pub unsafe fn test_body(this: *mut Self) {
        MultipleReturnTest::test_return_multiple_values::<1000, 1000, 1002>(
            this as *mut MultipleReturnTest,
            MachineType::Int32(),
            2,
            3,
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMultipleReturnTestTestReturnMultipleValuesLargeFrameTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MultipleReturnTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestReturnMultipleValuesLargeFrame".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    389,
                );
                t_2.live()
            },
            get_type_id_multiple_return_test(),
            SuiteApiResolver::<MultipleReturnTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                389,
            ),
            SuiteApiResolver::<MultipleReturnTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                389,
            ),
            UniquePtrMultipleReturnTestTestReturnMultipleValuesLargeFrameTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MultipleReturnTestTestReturnMultipleValuesLargeFrameTest>>(TestFactoryImplVtable::<MultipleReturnTestTestReturnMultipleValuesLargeFrameTest>::new_multiple_return_test_test_return_multiple_values_large_frame_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MultipleReturnTestTestReturnMultipleValuesLargeFrameTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MultipleReturnTest::construct(this as *mut MultipleReturnTest);
        *(this as *mut *const rt::Table) =
            &raw const MULTIPLE_RETURN_TEST_TEST_RETURN_MULTIPLE_VALUES_LARGE_FRAME_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Create a frame larger than UINT16_MAX to force TF to use an extra register
        // when popping the frame.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MultipleReturnTest::destroy(this as *mut MultipleReturnTest); }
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
    type_info: std::ptr::null(),
    slots: MultipleReturnTestTestReturnMultipleValuesLargeFrameTestVtable {
        destroy: MultipleReturnTestTestReturnMultipleValuesLargeFrameTest::destroy,
        delete: |p0| unsafe {
            MultipleReturnTestTestReturnMultipleValuesLargeFrameTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MultipleReturnTestTestReturnMultipleValuesLargeFrameTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTestReturnMultipleInt32Test {
    pub base: MultipleReturnTest,
}

impl MultipleReturnTestReturnMultipleInt32Test {
    pub unsafe fn test_body(this: *mut Self) {
        MultipleReturnTest::test_return_multiple_values::<2, 9, 11>(
            this as *mut MultipleReturnTest,
            MachineType::Int32(),
            0,
            20,
        );
    }
}

pub static MULTIPLE_RETURN_TEST_RETURN_MULTIPLE_INT32_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_multiple_return_test_return_multiple_int32_test_test_info() {
    *MULTIPLE_RETURN_TEST_RETURN_MULTIPLE_INT32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMultipleReturnTestReturnMultipleInt32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"MultipleReturnTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReturnMultipleInt32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    395,
                );
                t_2.live()
            },
            get_type_id_multiple_return_test(),
            SuiteApiResolver::<MultipleReturnTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                395,
            ),
            SuiteApiResolver::<MultipleReturnTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                395,
            ),
            UniquePtrMultipleReturnTestReturnMultipleInt32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MultipleReturnTestReturnMultipleInt32Test>>(TestFactoryImplVtable::<MultipleReturnTestReturnMultipleInt32Test>::new_multiple_return_test_return_multiple_int32_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MultipleReturnTestReturnMultipleInt32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MultipleReturnTest::construct(this as *mut MultipleReturnTest);
        *(this as *mut *const rt::Table) =
            &raw const MULTIPLE_RETURN_TEST_RETURN_MULTIPLE_INT32_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MultipleReturnTest::destroy(this as *mut MultipleReturnTest); }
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
    type_info: std::ptr::null(),
    slots: MultipleReturnTestReturnMultipleInt32TestVtable {
        destroy: MultipleReturnTestReturnMultipleInt32Test::destroy,
        delete: |p0| unsafe {
            MultipleReturnTestReturnMultipleInt32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MultipleReturnTestReturnMultipleInt32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTestReturnMultipleInt64Test {
    pub base: MultipleReturnTest,
}

impl MultipleReturnTestReturnMultipleInt64Test {
    pub unsafe fn test_body(this: *mut Self) {
        MultipleReturnTest::test_return_multiple_values::<2, 9, 11>(
            this as *mut MultipleReturnTest,
            MachineType::Int64(),
            0,
            20,
        );
    }
}

pub static MULTIPLE_RETURN_TEST_RETURN_MULTIPLE_INT64_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_multiple_return_test_return_multiple_int64_test_test_info() {
    *MULTIPLE_RETURN_TEST_RETURN_MULTIPLE_INT64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMultipleReturnTestReturnMultipleInt64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"MultipleReturnTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReturnMultipleInt64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    397,
                );
                t_2.live()
            },
            get_type_id_multiple_return_test(),
            SuiteApiResolver::<MultipleReturnTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                397,
            ),
            SuiteApiResolver::<MultipleReturnTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                397,
            ),
            UniquePtrMultipleReturnTestReturnMultipleInt64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MultipleReturnTestReturnMultipleInt64Test>>(TestFactoryImplVtable::<MultipleReturnTestReturnMultipleInt64Test>::new_multiple_return_test_return_multiple_int64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MultipleReturnTestReturnMultipleInt64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MultipleReturnTest::construct(this as *mut MultipleReturnTest);
        *(this as *mut *const rt::Table) =
            &raw const MULTIPLE_RETURN_TEST_RETURN_MULTIPLE_INT64_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MultipleReturnTest::destroy(this as *mut MultipleReturnTest); }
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
    type_info: std::ptr::null(),
    slots: MultipleReturnTestReturnMultipleInt64TestVtable {
        destroy: MultipleReturnTestReturnMultipleInt64Test::destroy,
        delete: |p0| unsafe {
            MultipleReturnTestReturnMultipleInt64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MultipleReturnTestReturnMultipleInt64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTestReturnMultipleFloat32Test {
    pub base: MultipleReturnTest,
}

impl MultipleReturnTestReturnMultipleFloat32Test {
    pub unsafe fn test_body(this: *mut Self) {
        MultipleReturnTest::test_return_multiple_values::<2, 9, 11>(
            this as *mut MultipleReturnTest,
            MachineType::Float32(),
            0,
            20,
        );
    }
}

pub static MULTIPLE_RETURN_TEST_RETURN_MULTIPLE_FLOAT32_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_multiple_return_test_return_multiple_float32_test_test_info() {
    *MULTIPLE_RETURN_TEST_RETURN_MULTIPLE_FLOAT32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMultipleReturnTestReturnMultipleFloat32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"MultipleReturnTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReturnMultipleFloat32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    399,
                );
                t_2.live()
            },
            get_type_id_multiple_return_test(),
            SuiteApiResolver::<MultipleReturnTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                399,
            ),
            SuiteApiResolver::<MultipleReturnTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                399,
            ),
            UniquePtrMultipleReturnTestReturnMultipleFloat32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MultipleReturnTestReturnMultipleFloat32Test>>(TestFactoryImplVtable::<MultipleReturnTestReturnMultipleFloat32Test>::new_multiple_return_test_return_multiple_float32_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MultipleReturnTestReturnMultipleFloat32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MultipleReturnTest::construct(this as *mut MultipleReturnTest);
        *(this as *mut *const rt::Table) =
            &raw const MULTIPLE_RETURN_TEST_RETURN_MULTIPLE_FLOAT32_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MultipleReturnTest::destroy(this as *mut MultipleReturnTest); }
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
    type_info: std::ptr::null(),
    slots: MultipleReturnTestReturnMultipleFloat32TestVtable {
        destroy: MultipleReturnTestReturnMultipleFloat32Test::destroy,
        delete: |p0| unsafe {
            MultipleReturnTestReturnMultipleFloat32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MultipleReturnTestReturnMultipleFloat32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTestReturnMultipleFloat64Test {
    pub base: MultipleReturnTest,
}

impl MultipleReturnTestReturnMultipleFloat64Test {
    pub unsafe fn test_body(this: *mut Self) {
        MultipleReturnTest::test_return_multiple_values::<2, 9, 11>(
            this as *mut MultipleReturnTest,
            MachineType::Float64(),
            0,
            20,
        );
    }
}

pub static MULTIPLE_RETURN_TEST_RETURN_MULTIPLE_FLOAT64_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_multiple_return_test_return_multiple_float64_test_test_info() {
    *MULTIPLE_RETURN_TEST_RETURN_MULTIPLE_FLOAT64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMultipleReturnTestReturnMultipleFloat64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"MultipleReturnTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReturnMultipleFloat64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    400,
                );
                t_2.live()
            },
            get_type_id_multiple_return_test(),
            SuiteApiResolver::<MultipleReturnTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                400,
            ),
            SuiteApiResolver::<MultipleReturnTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                400,
            ),
            UniquePtrMultipleReturnTestReturnMultipleFloat64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MultipleReturnTestReturnMultipleFloat64Test>>(TestFactoryImplVtable::<MultipleReturnTestReturnMultipleFloat64Test>::new_multiple_return_test_return_multiple_float64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MultipleReturnTestReturnMultipleFloat64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MultipleReturnTest::construct(this as *mut MultipleReturnTest);
        *(this as *mut *const rt::Table) =
            &raw const MULTIPLE_RETURN_TEST_RETURN_MULTIPLE_FLOAT64_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MultipleReturnTest::destroy(this as *mut MultipleReturnTest); }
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
    type_info: std::ptr::null(),
    slots: MultipleReturnTestReturnMultipleFloat64TestVtable {
        destroy: MultipleReturnTestReturnMultipleFloat64Test::destroy,
        delete: |p0| unsafe {
            MultipleReturnTestReturnMultipleFloat64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MultipleReturnTestReturnMultipleFloat64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTestReturnLastValueInt32Test {
    pub base: MultipleReturnTest,
}

impl MultipleReturnTestReturnLastValueInt32Test {
    pub unsafe fn test_body(this: *mut Self) {
        MultipleReturnTest::return_last_value(this as *mut MultipleReturnTest, MachineType::Int32());
    }
}

pub static MULTIPLE_RETURN_TEST_RETURN_LAST_VALUE_INT32_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_multiple_return_test_return_last_value_int32_test_test_info() {
    *MULTIPLE_RETURN_TEST_RETURN_LAST_VALUE_INT32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMultipleReturnTestReturnLastValueInt32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"MultipleReturnTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReturnLastValueInt32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    404,
                );
                t_2.live()
            },
            get_type_id_multiple_return_test(),
            SuiteApiResolver::<MultipleReturnTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                404,
            ),
            SuiteApiResolver::<MultipleReturnTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                404,
            ),
            UniquePtrMultipleReturnTestReturnLastValueInt32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MultipleReturnTestReturnLastValueInt32Test>>(TestFactoryImplVtable::<MultipleReturnTestReturnLastValueInt32Test>::new_multiple_return_test_return_last_value_int32_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MultipleReturnTestReturnLastValueInt32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MultipleReturnTest::construct(this as *mut MultipleReturnTest);
        *(this as *mut *const rt::Table) =
            &raw const MULTIPLE_RETURN_TEST_RETURN_LAST_VALUE_INT32_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MultipleReturnTest::destroy(this as *mut MultipleReturnTest); }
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
    type_info: std::ptr::null(),
    slots: MultipleReturnTestReturnLastValueInt32TestVtable {
        destroy: MultipleReturnTestReturnLastValueInt32Test::destroy,
        delete: |p0| unsafe {
            MultipleReturnTestReturnLastValueInt32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MultipleReturnTestReturnLastValueInt32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTestReturnLastValueInt64Test {
    pub base: MultipleReturnTest,
}

impl MultipleReturnTestReturnLastValueInt64Test {
    pub unsafe fn test_body(this: *mut Self) {
        MultipleReturnTest::return_last_value(this as *mut MultipleReturnTest, MachineType::Int64());
    }
}

pub static MULTIPLE_RETURN_TEST_RETURN_LAST_VALUE_INT64_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_multiple_return_test_return_last_value_int64_test_test_info() {
    *MULTIPLE_RETURN_TEST_RETURN_LAST_VALUE_INT64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMultipleReturnTestReturnLastValueInt64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"MultipleReturnTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReturnLastValueInt64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    408,
                );
                t_2.live()
            },
            get_type_id_multiple_return_test(),
            SuiteApiResolver::<MultipleReturnTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                408,
            ),
            SuiteApiResolver::<MultipleReturnTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                408,
            ),
            UniquePtrMultipleReturnTestReturnLastValueInt64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MultipleReturnTestReturnLastValueInt64Test>>(TestFactoryImplVtable::<MultipleReturnTestReturnLastValueInt64Test>::new_multiple_return_test_return_last_value_int64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MultipleReturnTestReturnLastValueInt64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MultipleReturnTest::construct(this as *mut MultipleReturnTest);
        *(this as *mut *const rt::Table) =
            &raw const MULTIPLE_RETURN_TEST_RETURN_LAST_VALUE_INT64_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MultipleReturnTest::destroy(this as *mut MultipleReturnTest); }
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
    type_info: std::ptr::null(),
    slots: MultipleReturnTestReturnLastValueInt64TestVtable {
        destroy: MultipleReturnTestReturnLastValueInt64Test::destroy,
        delete: |p0| unsafe {
            MultipleReturnTestReturnLastValueInt64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MultipleReturnTestReturnLastValueInt64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTestReturnLastValueFloat32Test {
    pub base: MultipleReturnTest,
}

impl MultipleReturnTestReturnLastValueFloat32Test {
    pub unsafe fn test_body(this: *mut Self) {
        MultipleReturnTest::return_last_value(this as *mut MultipleReturnTest, MachineType::Float32());
    }
}

pub static MULTIPLE_RETURN_TEST_RETURN_LAST_VALUE_FLOAT32_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_multiple_return_test_return_last_value_float32_test_test_info() {
    *MULTIPLE_RETURN_TEST_RETURN_LAST_VALUE_FLOAT32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMultipleReturnTestReturnLastValueFloat32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"MultipleReturnTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReturnLastValueFloat32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    412,
                );
                t_2.live()
            },
            get_type_id_multiple_return_test(),
            SuiteApiResolver::<MultipleReturnTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                412,
            ),
            SuiteApiResolver::<MultipleReturnTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                412,
            ),
            UniquePtrMultipleReturnTestReturnLastValueFloat32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MultipleReturnTestReturnLastValueFloat32Test>>(TestFactoryImplVtable::<MultipleReturnTestReturnLastValueFloat32Test>::new_multiple_return_test_return_last_value_float32_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MultipleReturnTestReturnLastValueFloat32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MultipleReturnTest::construct(this as *mut MultipleReturnTest);
        *(this as *mut *const rt::Table) =
            &raw const MULTIPLE_RETURN_TEST_RETURN_LAST_VALUE_FLOAT32_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MultipleReturnTest::destroy(this as *mut MultipleReturnTest); }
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
    type_info: std::ptr::null(),
    slots: MultipleReturnTestReturnLastValueFloat32TestVtable {
        destroy: MultipleReturnTestReturnLastValueFloat32Test::destroy,
        delete: |p0| unsafe {
            MultipleReturnTestReturnLastValueFloat32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MultipleReturnTestReturnLastValueFloat32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTestReturnLastValueFloat64Test {
    pub base: MultipleReturnTest,
}

impl MultipleReturnTestReturnLastValueFloat64Test {
    pub unsafe fn test_body(this: *mut Self) {
        MultipleReturnTest::return_last_value(this as *mut MultipleReturnTest, MachineType::Float64());
    }
}

pub static MULTIPLE_RETURN_TEST_RETURN_LAST_VALUE_FLOAT64_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_multiple_return_test_return_last_value_float64_test_test_info() {
    *MULTIPLE_RETURN_TEST_RETURN_LAST_VALUE_FLOAT64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMultipleReturnTestReturnLastValueFloat64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"MultipleReturnTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReturnLastValueFloat64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    415,
                );
                t_2.live()
            },
            get_type_id_multiple_return_test(),
            SuiteApiResolver::<MultipleReturnTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                415,
            ),
            SuiteApiResolver::<MultipleReturnTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                415,
            ),
            UniquePtrMultipleReturnTestReturnLastValueFloat64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MultipleReturnTestReturnLastValueFloat64Test>>(TestFactoryImplVtable::<MultipleReturnTestReturnLastValueFloat64Test>::new_multiple_return_test_return_last_value_float64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MultipleReturnTestReturnLastValueFloat64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MultipleReturnTest::construct(this as *mut MultipleReturnTest);
        *(this as *mut *const rt::Table) =
            &raw const MULTIPLE_RETURN_TEST_RETURN_LAST_VALUE_FLOAT64_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MultipleReturnTest::destroy(this as *mut MultipleReturnTest); }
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
    type_info: std::ptr::null(),
    slots: MultipleReturnTestReturnLastValueFloat64TestVtable {
        destroy: MultipleReturnTestReturnLastValueFloat64Test::destroy,
        delete: |p0| unsafe {
            MultipleReturnTestReturnLastValueFloat64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MultipleReturnTestReturnLastValueFloat64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTestReturnSumOfReturnsInt32Test {
    pub base: MultipleReturnTest,
}

impl MultipleReturnTestReturnSumOfReturnsInt32Test {
    pub unsafe fn test_body(this: *mut Self) {
        MultipleReturnTest::return_sum_of_returns(this as *mut MultipleReturnTest, MachineType::Int32());
    }
}

pub static MULTIPLE_RETURN_TEST_RETURN_SUM_OF_RETURNS_INT32_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_multiple_return_test_return_sum_of_returns_int32_test_test_info() {
    *MULTIPLE_RETURN_TEST_RETURN_SUM_OF_RETURNS_INT32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMultipleReturnTestReturnSumOfReturnsInt32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"MultipleReturnTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReturnSumOfReturnsInt32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    419,
                );
                t_2.live()
            },
            get_type_id_multiple_return_test(),
            SuiteApiResolver::<MultipleReturnTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                419,
            ),
            SuiteApiResolver::<MultipleReturnTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                419,
            ),
            UniquePtrMultipleReturnTestReturnSumOfReturnsInt32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MultipleReturnTestReturnSumOfReturnsInt32Test>>(TestFactoryImplVtable::<MultipleReturnTestReturnSumOfReturnsInt32Test>::new_multiple_return_test_return_sum_of_returns_int32_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MultipleReturnTestReturnSumOfReturnsInt32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MultipleReturnTest::construct(this as *mut MultipleReturnTest);
        *(this as *mut *const rt::Table) =
            &raw const MULTIPLE_RETURN_TEST_RETURN_SUM_OF_RETURNS_INT32_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MultipleReturnTest::destroy(this as *mut MultipleReturnTest); }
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
    type_info: std::ptr::null(),
    slots: MultipleReturnTestReturnSumOfReturnsInt32TestVtable {
        destroy: MultipleReturnTestReturnSumOfReturnsInt32Test::destroy,
        delete: |p0| unsafe {
            MultipleReturnTestReturnSumOfReturnsInt32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MultipleReturnTestReturnSumOfReturnsInt32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTestReturnSumOfReturnsInt64Test {
    pub base: MultipleReturnTest,
}

impl MultipleReturnTestReturnSumOfReturnsInt64Test {
    pub unsafe fn test_body(this: *mut Self) {
        MultipleReturnTest::return_sum_of_returns(this as *mut MultipleReturnTest, MachineType::Int64());
    }
}

pub static MULTIPLE_RETURN_TEST_RETURN_SUM_OF_RETURNS_INT64_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_multiple_return_test_return_sum_of_returns_int64_test_test_info() {
    *MULTIPLE_RETURN_TEST_RETURN_SUM_OF_RETURNS_INT64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMultipleReturnTestReturnSumOfReturnsInt64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"MultipleReturnTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReturnSumOfReturnsInt64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    423,
                );
                t_2.live()
            },
            get_type_id_multiple_return_test(),
            SuiteApiResolver::<MultipleReturnTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                423,
            ),
            SuiteApiResolver::<MultipleReturnTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                423,
            ),
            UniquePtrMultipleReturnTestReturnSumOfReturnsInt64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MultipleReturnTestReturnSumOfReturnsInt64Test>>(TestFactoryImplVtable::<MultipleReturnTestReturnSumOfReturnsInt64Test>::new_multiple_return_test_return_sum_of_returns_int64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MultipleReturnTestReturnSumOfReturnsInt64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MultipleReturnTest::construct(this as *mut MultipleReturnTest);
        *(this as *mut *const rt::Table) =
            &raw const MULTIPLE_RETURN_TEST_RETURN_SUM_OF_RETURNS_INT64_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MultipleReturnTest::destroy(this as *mut MultipleReturnTest); }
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
    type_info: std::ptr::null(),
    slots: MultipleReturnTestReturnSumOfReturnsInt64TestVtable {
        destroy: MultipleReturnTestReturnSumOfReturnsInt64Test::destroy,
        delete: |p0| unsafe {
            MultipleReturnTestReturnSumOfReturnsInt64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MultipleReturnTestReturnSumOfReturnsInt64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTestReturnSumOfReturnsFloat32Test {
    pub base: MultipleReturnTest,
}

impl MultipleReturnTestReturnSumOfReturnsFloat32Test {
    pub unsafe fn test_body(this: *mut Self) {
        MultipleReturnTest::return_sum_of_returns(this as *mut MultipleReturnTest, MachineType::Float32());
    }
}

pub static MULTIPLE_RETURN_TEST_RETURN_SUM_OF_RETURNS_FLOAT32_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_multiple_return_test_return_sum_of_returns_float32_test_test_info() {
    *MULTIPLE_RETURN_TEST_RETURN_SUM_OF_RETURNS_FLOAT32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMultipleReturnTestReturnSumOfReturnsFloat32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"MultipleReturnTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReturnSumOfReturnsFloat32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    427,
                );
                t_2.live()
            },
            get_type_id_multiple_return_test(),
            SuiteApiResolver::<MultipleReturnTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                427,
            ),
            SuiteApiResolver::<MultipleReturnTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                427,
            ),
            UniquePtrMultipleReturnTestReturnSumOfReturnsFloat32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MultipleReturnTestReturnSumOfReturnsFloat32Test>>(TestFactoryImplVtable::<MultipleReturnTestReturnSumOfReturnsFloat32Test>::new_multiple_return_test_return_sum_of_returns_float32_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MultipleReturnTestReturnSumOfReturnsFloat32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MultipleReturnTest::construct(this as *mut MultipleReturnTest);
        *(this as *mut *const rt::Table) =
            &raw const MULTIPLE_RETURN_TEST_RETURN_SUM_OF_RETURNS_FLOAT32_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MultipleReturnTest::destroy(this as *mut MultipleReturnTest); }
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
    type_info: std::ptr::null(),
    slots: MultipleReturnTestReturnSumOfReturnsFloat32TestVtable {
        destroy: MultipleReturnTestReturnSumOfReturnsFloat32Test::destroy,
        delete: |p0| unsafe {
            MultipleReturnTestReturnSumOfReturnsFloat32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MultipleReturnTestReturnSumOfReturnsFloat32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleReturnTestReturnSumOfReturnsFloat64Test {
    pub base: MultipleReturnTest,
}

impl MultipleReturnTestReturnSumOfReturnsFloat64Test {
    pub unsafe fn test_body(this: *mut Self) {
        MultipleReturnTest::return_sum_of_returns(this as *mut MultipleReturnTest, MachineType::Float64());
    }
}

pub static MULTIPLE_RETURN_TEST_RETURN_SUM_OF_RETURNS_FLOAT64_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_multiple_return_test_return_sum_of_returns_float64_test_test_info() {
    *MULTIPLE_RETURN_TEST_RETURN_SUM_OF_RETURNS_FLOAT64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMultipleReturnTestReturnSumOfReturnsFloat64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"MultipleReturnTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReturnSumOfReturnsFloat64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    430,
                );
                t_2.live()
            },
            get_type_id_multiple_return_test(),
            SuiteApiResolver::<MultipleReturnTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                430,
            ),
            SuiteApiResolver::<MultipleReturnTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/multiple-return-unittest.cc".as_ptr(),
                430,
            ),
            UniquePtrMultipleReturnTestReturnSumOfReturnsFloat64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MultipleReturnTestReturnSumOfReturnsFloat64Test>>(TestFactoryImplVtable::<MultipleReturnTestReturnSumOfReturnsFloat64Test>::new_multiple_return_test_return_sum_of_returns_float64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MultipleReturnTestReturnSumOfReturnsFloat64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MultipleReturnTest::construct(this as *mut MultipleReturnTest);
        *(this as *mut *const rt::Table) =
            &raw const MULTIPLE_RETURN_TEST_RETURN_SUM_OF_RETURNS_FLOAT64_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MultipleReturnTest::destroy(this as *mut MultipleReturnTest); }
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
    type_info: std::ptr::null(),
    slots: MultipleReturnTestReturnSumOfReturnsFloat64TestVtable {
        destroy: MultipleReturnTestReturnSumOfReturnsFloat64Test::destroy,
        delete: |p0| unsafe {
            MultipleReturnTestReturnSumOfReturnsFloat64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MultipleReturnTestReturnSumOfReturnsFloat64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
