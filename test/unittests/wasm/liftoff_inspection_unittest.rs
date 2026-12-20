// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/liftoff-inspection-unittest.cc

use crate::experimental::fuzztests::modules_fuzztest::{Destroy, New};
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::lib::algorithm::{copy, equal_with_last2_and_pred};
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrDebugSideTable, UniquePtrLiftoffInspectionTestLiftoffBreakpointSimpleTest,
    UniquePtrLiftoffInspectionTestLiftoffDebugSideTableCallConstTest,
    UniquePtrLiftoffInspectionTestLiftoffDebugSideTableCallTest,
    UniquePtrLiftoffInspectionTestLiftoffDebugSideTableCatchAllTest,
    UniquePtrLiftoffInspectionTestLiftoffDebugSideTableIndirectCallTest,
    UniquePtrLiftoffInspectionTestLiftoffDebugSideTableLoopTest,
    UniquePtrLiftoffInspectionTestLiftoffDebugSideTableSimpleTest,
    UniquePtrLiftoffInspectionTestLiftoffDebugSideTableTrapTest,
    UniquePtrLiftoffInspectionTestLiftoffDeterministicCallTest,
    UniquePtrLiftoffInspectionTestLiftoffDeterministicIndirectCallTest,
    UniquePtrLiftoffInspectionTestLiftoffDeterministicLoopTest,
    UniquePtrLiftoffInspectionTestLiftoffDeterministicSimpleTest,
    UniquePtrLiftoffInspectionTestLiftoffDeterministicTrapTest, UniquePtrLiftoffInspectionTestRegress1199526Test,
    allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::lib::vector::{VectorDebugSideTableEntry, VectorEntryValue, VectorI32Allocator, VectorWasmFunction};
use crate::src::base::logging::{check, check_eq, cmp_eq_impl_vector, v8_fatal};
use crate::src::base::vector::{ConstVector, Vector, vector_of, vector_of_initializer_list, vector_of_with_size};
use crate::src::codegen::signature::Signature;
use crate::src::copies::base::logging::cmp_eq_impl_isize_isize;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::HandleScope;
use crate::src::wasm::wasm_debug;
use crate::src::wasm::baseline::liftoff_compiler::{
    LiftoffOptions, LocationKindForDeopt, execute_liftoff_compilation, generate_liftoff_debug_side_table,
};
use crate::src::wasm::compilation_environment::CompilationEnv;
use crate::src::wasm::function_body_decoder::FunctionBody;
use crate::src::wasm::function_compiler::WasmCompilationResult;
use crate::src::wasm::value_type::{ValueType, ValueTypeBase, WASM_ANY_REF, WASM_FUNC_REF, WASM_I32, WASM_I32_STATIC};
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode, WasmCodeRefScope};
use crate::src::wasm::wasm_constants::VOID_CODE;
use crate::src::wasm::wasm_debug::{DebugSideTable, EntryStorage, EntryValue, Eq};
use crate::src::wasm::wasm_features::WasmDetectedFeatures;
use crate::src::wasm::wasm_objects::WasmTrustedInstanceData;
use crate::src::wasm::wasm_opcodes::{
    EXPR_BR_IF, EXPR_CALL_FUNCTION, EXPR_CALL_INDIRECT, EXPR_CATCH_ALL, EXPR_DROP, EXPR_END, EXPR_I32_ADD,
    EXPR_I32_CONST, EXPR_I32_DIV_S, EXPR_LOCAL_GET, EXPR_LOCAL_SET, EXPR_LOOP, EXPR_THROW, EXPR_TRY,
};
use crate::src::wasm::wasm_tier::ForDebugging;
use crate::src::zone::zone::Zone;
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::common::wasm::wasm_macro_gen::to_byte;
use crate::test_::common::wasm::wasm_run_utils::{
    ManuallyImportedJSFunction, TestingModuleBuilder, WasmFunctionCompiler, WasmRunnerBase, test_execution_tier,
};
use crate::test_::unittests::copies::src::base::logging::{
    cmp_eq_impl_entry_value, cmp_eq_impl_u8_vector, cmp_eq_impl_wasm_detected_features,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_execution_test_base;
use crate::test_::unittests::wasm::wasm_runner::WasmExecutionTestBase;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffCompileEnvironment {
    pub isolate: *mut Isolate,
    pub handle_scope: HandleScope,
    pub zone: Zone,
    /// wasm_runner is used to build actual code objects needed to request lazy
    /// generation of debug side tables.
    pub wasm_runner: WasmRunnerBase,
    pub code_ref_scope: WasmCodeRefScope,
}

impl LiftoffCompileEnvironment {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmCodeRefScope::destroy(&raw mut (*this).code_ref_scope);
        WasmRunnerBase::destroy(&raw mut (*this).wasm_runner);
        Zone::destroy(&raw mut (*this).zone);
        HandleScope::destroy(&raw mut (*this).handle_scope);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFunction {
    pub code: *mut WasmCode,
    pub body: FunctionBody,
}

impl LiftoffCompileEnvironment {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).isolate = WasmExecutionTestBase::init_isolate_once();
        (*this).handle_scope = HandleScope::new((*this).isolate);
        Zone::construct(
            &raw mut (*this).zone,
            Isolate::allocator((*this).isolate),
            c"LiftoffCompileEnvironment".as_ptr(),
        );
        WasmRunnerBase::construct(
            &raw mut (*this).wasm_runner,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            test_execution_tier::LIFTOFF,
            0,
            (*this).isolate,
        );
        WasmCodeRefScope::construct(&raw mut (*this).code_ref_scope);
        // Add a table of length 1, for indirect calls.
        TestingModuleBuilder::add_indirect_function_table(
            WasmRunnerBase::builder(&raw mut (*this).wasm_runner),
            std::ptr::null::<u16>(),
            1,
            WASM_FUNC_REF.base.to_value_type(),
        );
        // Set tiered down such that we generate debugging code.
        TestingModuleBuilder::set_debug_state(WasmRunnerBase::builder(&raw mut (*this).wasm_runner));
    }

    #[inline]
    pub unsafe fn check_deterministic_compilation(
        this: *mut Self,
        return_types: initializer_list<ValueType>,
        param_types: initializer_list<ValueType>,
        raw_function_bytes: initializer_list<u8>,
    ) {
        let test_func = Self::add_function(this, return_types, param_types, raw_function_bytes);
        // Now compile the function with Liftoff two times.
        let native_module = WasmTrustedInstanceData::native_module(
            TestingModuleBuilder::trusted_instance_data(WasmRunnerBase::builder(&raw mut (*this).wasm_runner))
                .arrow()
                .arrow()
                .arrow(),
        );
        rt::scoped!(CompilationEnv, env = CompilationEnv::for_module(native_module));
        let mut detected1 = WasmDetectedFeatures::new();
        let mut detected2 = WasmDetectedFeatures::new();
        rt::object!(
            WasmCompilationResult,
            result1 = execute_liftoff_compilation(
                &raw mut env,
                &raw const test_func.body,
                &LiftoffOptions {
                    func_index: WasmCode::index(test_func.code),
                    for_debugging: ForDebugging::NotForDebugging,
                    counter_updates: NativeModule::counter_updates(native_module),
                    detected_features: &raw mut detected1,
                    breakpoints: ConstVector::<i32>::new(),
                    dead_breakpoints: ConstVector::<i32>::new(),
                    debug_sidetable: std::ptr::null_mut::<UniquePtrDebugSideTable>(),
                    max_steps: std::ptr::null_mut::<i32>(),
                    deopt_info_bytecode_offset: u32::MAX,
                    deopt_location_kind: LocationKindForDeopt::None
                }
            )
        );
        rt::object!(
            WasmCompilationResult,
            result2 = execute_liftoff_compilation(
                &raw mut env,
                &raw const test_func.body,
                &LiftoffOptions {
                    func_index: WasmCode::index(test_func.code),
                    for_debugging: ForDebugging::NotForDebugging,
                    counter_updates: NativeModule::counter_updates(native_module),
                    detected_features: &raw mut detected2,
                    breakpoints: ConstVector::<i32>::new(),
                    dead_breakpoints: ConstVector::<i32>::new(),
                    debug_sidetable: std::ptr::null_mut::<UniquePtrDebugSideTable>(),
                    max_steps: std::ptr::null_mut::<i32>(),
                    deopt_info_bytecode_offset: u32::MAX,
                    deopt_location_kind: LocationKindForDeopt::None
                }
            )
        );
        check!(WasmCompilationResult::succeeded(result1), c"result1.succeeded()");
        check!(WasmCompilationResult::succeeded(result2), c"result2.succeeded()");
        // Check that the generated code matches.
        let code1 = vector_of_with_size::<*mut u8, Vector<u8>>(
            (*result1).code_desc.buffer,
            (*result1).code_desc.instr_size as usize,
        );
        let code2 = vector_of_with_size::<*mut u8, Vector<u8>>(
            (*result2).code_desc.buffer,
            (*result2).code_desc.instr_size as usize,
        );
        let _cmp = cmp_eq_impl_u8_vector(code1, code2);
        rt::check!(_cmp, v8_fatal, c"code1 == code2");
        let _cmp = cmp_eq_impl_wasm_detected_features(detected1, detected2);
        rt::check!(_cmp, v8_fatal, c"detected1 == detected2");
    }

    #[inline]
    pub unsafe fn generate_debug_side_table(
        this: *mut Self,
        return_types: initializer_list<ValueType>,
        param_types: initializer_list<ValueType>,
        raw_function_bytes: initializer_list<u8>,
        breakpoints: *mut VectorI32Allocator,
    ) -> UniquePtrDebugSideTable {
        let test_func = Self::add_function(this, return_types, param_types, raw_function_bytes);
        let native_module = WasmTrustedInstanceData::native_module(
            TestingModuleBuilder::trusted_instance_data(WasmRunnerBase::builder(&raw mut (*this).wasm_runner))
                .arrow()
                .arrow()
                .arrow(),
        );
        rt::scoped!(CompilationEnv, env = CompilationEnv::for_module(native_module));
        let mut debug_side_table_via_compilation = UniquePtrDebugSideTable::new();
        let _debug_side_table_via_compilation = rt::guard(&raw mut debug_side_table_via_compilation);
        rt::object!(
            WasmCompilationResult,
            result = execute_liftoff_compilation(
                &raw mut env,
                &raw const test_func.body,
                &LiftoffOptions {
                    func_index: 0,
                    for_debugging: ForDebugging::ForDebugging,
                    counter_updates: NativeModule::counter_updates(native_module),
                    detected_features: std::ptr::null_mut::<WasmDetectedFeatures>(),
                    breakpoints: vector_of::<VectorI32Allocator, i32>(breakpoints).to_i32_vector(),
                    dead_breakpoints: ConstVector::<i32>::new(),
                    debug_sidetable: &raw mut debug_side_table_via_compilation,
                    max_steps: std::ptr::null_mut::<i32>(),
                    deopt_info_bytecode_offset: u32::MAX,
                    deopt_location_kind: LocationKindForDeopt::None
                }
            )
        );
        check!(WasmCompilationResult::succeeded(result), c"result.succeeded()");
        // If there are no breakpoint, then {execute_liftoff_compilation} should
        // provide the same debug side table.
        if VectorI32Allocator::empty(breakpoints) {
            rt::scoped!(UniquePtrDebugSideTable, debug_side_table = generate_liftoff_debug_side_table(test_func.code));
            Self::check_table_equals(debug_side_table.deref(), debug_side_table_via_compilation.deref());
        }
        core::mem::forget(_debug_side_table_via_compilation);
        debug_side_table_via_compilation
    }

    #[inline]
    pub unsafe fn builder(this: *mut Self) -> *mut TestingModuleBuilder {
        WasmRunnerBase::builder(&raw mut (*this).wasm_runner)
    }

    #[inline]
    pub unsafe fn check_table_equals(a: *const DebugSideTable, b: *const DebugSideTable) {
        check_eq!(DebugSideTable::num_locals(a), DebugSideTable::num_locals(b), c"a.num_locals() == b.num_locals()");
        let _cmp = cmp_eq_impl_isize_isize(
            DebugSideTable::entries(a).size_debug_side_table_entry(),
            DebugSideTable::entries(b).size_debug_side_table_entry(),
        );
        rt::check!(_cmp, v8_fatal, c"a.entries().size() == b.entries().size()");
        check!(equal_with_last2_and_pred::<wasm_debug::DebugSideTableEntry>(DebugSideTable::entries(a).begin(), DebugSideTable::entries(a).end(), DebugSideTable::entries(b).begin(), DebugSideTable::entries(b).end(), Some(Self::check_entry_equals)), c"std::equal(a.entries().begin(), a.entries().end(), b.entries().begin(), b.entries().end(), &CheckEntryEquals)");
    }

    #[inline]
    pub unsafe fn check_entry_equals(
        a: *const wasm_debug::DebugSideTableEntry,
        b: *const wasm_debug::DebugSideTableEntry,
    ) -> bool {
        check_eq!(
            wasm_debug::DebugSideTableEntry::pc_offset(a),
            wasm_debug::DebugSideTableEntry::pc_offset(b),
            c"a.pc_offset() == b.pc_offset()"
        );
        check_eq!(
            wasm_debug::DebugSideTableEntry::stack_height(a),
            wasm_debug::DebugSideTableEntry::stack_height(b),
            c"a.stack_height() == b.stack_height()"
        );
        let _cmp = cmp_eq_impl_entry_value(
            wasm_debug::DebugSideTableEntry::changed_values(a),
            wasm_debug::DebugSideTableEntry::changed_values(b),
        );
        rt::check!(_cmp, v8_fatal, c"a.changed_values() == b.changed_values()");
        true
    }

    #[inline]
    pub unsafe fn add_sig(
        this: *mut Self,
        return_types: initializer_list<ValueType>,
        param_types: initializer_list<ValueType>,
    ) -> *mut Signature<ValueType> {
        let storage = Zone::allocate_array::<ValueType>(
            &raw mut (*this).zone,
            return_types.size().wrapping_add(param_types.size()),
        );
        copy::<*const ValueType, *mut ValueType, *const ValueType>(return_types.begin(), return_types.end(), storage);
        copy::<*const ValueType, *mut ValueType, *const ValueType>(
            param_types.begin(),
            param_types.end(),
            storage.add(return_types.size()),
        );
        let sig = Zone::make::<Signature<ValueType>>(
            &raw mut (*this).zone,
            Signature::<ValueType>::new(return_types.size(), param_types.size(), storage),
        );
        sig
    }

    #[inline]
    pub unsafe fn add_function(
        this: *mut Self,
        return_types: initializer_list<ValueType>,
        param_types: initializer_list<ValueType>,
        function_bytes: initializer_list<u8>,
    ) -> TestFunction {
        let sig = Self::add_sig(this, return_types, param_types);
        // Compile the function so we can get the WasmCode* which is later used to
        // generate the debug side table lazily.
        let func_compiler = WasmRunnerBase::new_function_function_sig(&raw mut (*this).wasm_runner, sig, c"f".as_ptr());
        WasmFunctionCompiler::build_vector(func_compiler, vector_of_initializer_list::<u8>(function_bytes));
        let code = TestingModuleBuilder::get_function_code(
            WasmRunnerBase::builder(&raw mut (*this).wasm_runner),
            WasmFunctionCompiler::function_index(func_compiler),
        );
        // Get the wire bytes created by the function compiler (including locals
        // declaration and the trailing "end" opcode).
        let native_module = WasmCode::native_module(code);
        let function = VectorWasmFunction::index_const(
            &raw const (*NativeModule::module(native_module)).functions,
            WasmCode::index(code) as usize,
        );
        let function_wire_bytes = NativeModule::wire_bytes(native_module)
            .sub_vector((*function).code.offset() as usize, (*function).code.end_offset() as usize);
        let body = FunctionBody::new(sig, 0, function_wire_bytes.begin(), function_wire_bytes.end());
        TestFunction { code, body }
    }
}

impl rt::Destroy for LiftoffCompileEnvironment {
    #[inline(always)]
    unsafe fn destroy(this: *mut LiftoffCompileEnvironment) { LiftoffCompileEnvironment::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugSideTableEntry {
    pub stack_height: i32,
    pub changed_values: VectorEntryValue,
}

impl DebugSideTableEntry {
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            stack_height: (*p1).stack_height,
            changed_values: VectorEntryValue::new_move(&raw mut (*p1).changed_values),
        }
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        (*this).stack_height = (*p1).stack_height;
        VectorEntryValue::construct_copy(&raw mut (*this).changed_values, &raw const (*p1).changed_values);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorEntryValue::destroy(&raw mut (*this).changed_values); }
}

impl New<*mut DebugSideTableEntry, false, (), (), (), false> for DebugSideTableEntry {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { DebugSideTableEntry::new_move(p1) }
}

impl ConstructCopy<*const DebugSideTableEntry, 0, (), (), (), (), (), (), (), (), (), (), 0> for DebugSideTableEntry {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { DebugSideTableEntry::construct_copy(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for DebugSideTableEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { DebugSideTableEntry::destroy(this) }
}

impl DebugSideTableEntry {
    /// Construct via vector or implicitly via initializer list.
    #[inline]
    pub unsafe fn new(stack_height: i32, changed_values: *mut VectorEntryValue) -> Self {
        Self { stack_height, changed_values: VectorEntryValue::new_move(changed_values) }
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, stack_height: i32, changed_values: initializer_list<EntryValue>) {
        (*this).stack_height = stack_height;
        VectorEntryValue::construct_from_initializer_list(&raw mut (*this).changed_values, changed_values);
    }

    #[inline]
    pub unsafe fn eq(this: *const Self, other: *const Self) -> bool {
        (*this).stack_height == (*other).stack_height
            && equal_with_last2_and_pred::<EntryValue>(
                VectorEntryValue::begin_const(&raw const (*this).changed_values),
                VectorEntryValue::end_const(&raw const (*this).changed_values),
                VectorEntryValue::begin_const(&raw const (*other).changed_values),
                VectorEntryValue::end_const(&raw const (*other).changed_values),
                Some(Self::check_value_equals),
            )
    }

    /// Check for equality, but ignore exact register and stack offset.
    #[inline]
    pub unsafe fn check_value_equals(a: *const EntryValue, b: *const EntryValue) -> bool {
        (*a).index == (*b).index
            && (*a).type_.eq((*b).type_)
            && (*a).storage == (*b).storage
            && (!matches!((*a).storage, EntryStorage::Constant) || (*a).i32_const == (*b).i32_const)
    }
}

impl rt::Destroy for DebugSideTableEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut DebugSideTableEntry) { DebugSideTableEntry::destroy(this) }
}

impl Eq for DebugSideTableEntry {
    #[inline(always)]
    unsafe fn eq(this: *const Self, other: *const Self) -> bool { DebugSideTableEntry::eq(this, other) }
}

/// Named constructors to make the tests more readable.
pub unsafe fn constant(index: i32, type_: ValueType, constant: i32) -> EntryValue {
    let mut value = EntryValue::new();
    value.index = index;
    value.type_ = type_;
    value.storage = EntryStorage::Constant;
    value.i32_const = constant;
    value
}

pub unsafe fn register(index: i32, type_: ValueType) -> EntryValue {
    let mut value = EntryValue::new();
    value.index = index;
    value.type_ = type_;
    value.storage = EntryStorage::Register;
    value
}

pub unsafe fn stack(index: i32, type_: ValueType) -> EntryValue {
    let mut value = EntryValue::new();
    value.index = index;
    value.type_ = type_;
    value.storage = EntryStorage::Stack;
    value
}

pub unsafe fn check_debug_side_table(
    expected_entries: *mut VectorDebugSideTableEntry,
    debug_side_table: *const DebugSideTable,
) {
    rt::scoped!(VectorDebugSideTableEntry, entries = VectorDebugSideTableEntry::new());
    let range = DebugSideTable::entries(debug_side_table);
    for entry in rt::each(range.begin().__i, range.end().__i) {
        {
            rt::temp!(t, VectorEntryValue);
            VectorDebugSideTableEntry::emplace_back_24::<i32, *mut VectorEntryValue, i32, VectorEntryValue>(
                &raw mut entries,
                &mut wasm_debug::DebugSideTableEntry::stack_height(entry),
                {
                    VectorEntryValue::construct_with_first_first::<*const EntryValue, *const EntryValue>(
                        t.p(),
                        wasm_debug::DebugSideTableEntry::changed_values(entry).begin(),
                        wasm_debug::DebugSideTableEntry::changed_values(entry).end(),
                    );
                    t.live()
                },
            );
        }
    }
    let _cmp = cmp_eq_impl_vector::<DebugSideTableEntry>(expected_entries, &raw const entries);
    rt::check!(_cmp, v8_fatal, c"expected_entries == entries");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTestLiftoffDeterministicSimpleTest {
    pub base: WasmExecutionTestBase,
}

impl LiftoffInspectionTestLiftoffDeterministicSimpleTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(env = LiftoffCompileEnvironment::construct());
        LiftoffCompileEnvironment::check_deterministic_compilation(
            env,
            initializer_list::<ValueType> {
                __begin: &[WASM_I32.to_value_type()] as *const [ValueType; 1] as *const ValueType,
                __size: 1,
            },
            initializer_list::<ValueType> {
                __begin: &[WASM_I32.to_value_type(), WASM_I32.to_value_type()] as *const [ValueType; 2]
                    as *const ValueType,
                __size: 2,
            },
            initializer_list::<u8> {
                __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_I32_ADD as u8] as *const [u8; 5]
                    as *const u8,
                __size: 5,
            },
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLiftoffInspectionTestLiftoffDeterministicSimpleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LiftoffInspectionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Liftoff_deterministic_simple".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                268,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                268,
            ),
            UniquePtrLiftoffInspectionTestLiftoffDeterministicSimpleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LiftoffInspectionTestLiftoffDeterministicSimpleTest>>(TestFactoryImplVtable::<LiftoffInspectionTestLiftoffDeterministicSimpleTest>::new_liftoff_inspection_test_liftoff_deterministic_simple_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiftoffInspectionTestLiftoffDeterministicSimpleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const LIFTOFF_INSPECTION_TEST_LIFTOFF_DETERMINISTIC_SIMPLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTestLiftoffDeterministicSimpleTestVtable {
    pub destroy: unsafe fn(*mut LiftoffInspectionTestLiftoffDeterministicSimpleTest),
    pub delete: unsafe fn(*mut LiftoffInspectionTestLiftoffDeterministicSimpleTest),
    pub set_up: unsafe fn(*mut LiftoffInspectionTestLiftoffDeterministicSimpleTest),
    pub tear_down: unsafe fn(*mut LiftoffInspectionTestLiftoffDeterministicSimpleTest),
    pub test_body: unsafe fn(*mut LiftoffInspectionTestLiftoffDeterministicSimpleTest),
    pub setup:
        unsafe fn(*mut LiftoffInspectionTestLiftoffDeterministicSimpleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LIFTOFF_INSPECTION_TEST_LIFTOFF_DETERMINISTIC_SIMPLE_TEST_VTABLE: rt::Const<(
    rt::VTable<LiftoffInspectionTestLiftoffDeterministicSimpleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiftoffInspectionTestLiftoffDeterministicSimpleTestVtable {
        destroy: LiftoffInspectionTestLiftoffDeterministicSimpleTest::destroy,
        delete: |p0| unsafe {
            LiftoffInspectionTestLiftoffDeterministicSimpleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LiftoffInspectionTestLiftoffDeterministicSimpleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTestLiftoffDeterministicCallTest {
    pub base: WasmExecutionTestBase,
}

impl LiftoffInspectionTestLiftoffDeterministicCallTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(env = LiftoffCompileEnvironment::construct());
        LiftoffCompileEnvironment::check_deterministic_compilation(
            env,
            initializer_list::<ValueType> {
                __begin: &[WASM_I32.to_value_type()] as *const [ValueType; 1] as *const ValueType,
                __size: 1,
            },
            initializer_list::<ValueType> {
                __begin: &[WASM_I32.to_value_type()] as *const [ValueType; 1] as *const ValueType,
                __size: 1,
            },
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    0,
                    EXPR_CALL_FUNCTION as u8,
                    0,
                    EXPR_LOCAL_GET as u8,
                    0,
                    EXPR_I32_ADD as u8,
                ] as *const [u8; 7] as *const u8,
                __size: 7,
            },
        );
    }
}

pub static LIFTOFF_INSPECTION_TEST_LIFTOFF_DETERMINISTIC_CALL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_liftoff_inspection_test_liftoff_deterministic_call_test_test_info() {
    *LIFTOFF_INSPECTION_TEST_LIFTOFF_DETERMINISTIC_CALL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLiftoffInspectionTestLiftoffDeterministicCallTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LiftoffInspectionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Liftoff_deterministic_call".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                275,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                275,
            ),
            UniquePtrLiftoffInspectionTestLiftoffDeterministicCallTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LiftoffInspectionTestLiftoffDeterministicCallTest>>(TestFactoryImplVtable::<LiftoffInspectionTestLiftoffDeterministicCallTest>::new_liftoff_inspection_test_liftoff_deterministic_call_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiftoffInspectionTestLiftoffDeterministicCallTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const LIFTOFF_INSPECTION_TEST_LIFTOFF_DETERMINISTIC_CALL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTestLiftoffDeterministicCallTestVtable {
    pub destroy: unsafe fn(*mut LiftoffInspectionTestLiftoffDeterministicCallTest),
    pub delete: unsafe fn(*mut LiftoffInspectionTestLiftoffDeterministicCallTest),
    pub set_up: unsafe fn(*mut LiftoffInspectionTestLiftoffDeterministicCallTest),
    pub tear_down: unsafe fn(*mut LiftoffInspectionTestLiftoffDeterministicCallTest),
    pub test_body: unsafe fn(*mut LiftoffInspectionTestLiftoffDeterministicCallTest),
    pub setup: unsafe fn(*mut LiftoffInspectionTestLiftoffDeterministicCallTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LIFTOFF_INSPECTION_TEST_LIFTOFF_DETERMINISTIC_CALL_TEST_VTABLE: rt::Const<(
    rt::VTable<LiftoffInspectionTestLiftoffDeterministicCallTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiftoffInspectionTestLiftoffDeterministicCallTestVtable {
        destroy: LiftoffInspectionTestLiftoffDeterministicCallTest::destroy,
        delete: |p0| unsafe {
            LiftoffInspectionTestLiftoffDeterministicCallTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LiftoffInspectionTestLiftoffDeterministicCallTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTestLiftoffDeterministicIndirectCallTest {
    pub base: WasmExecutionTestBase,
}

impl LiftoffInspectionTestLiftoffDeterministicIndirectCallTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(env = LiftoffCompileEnvironment::construct());
        LiftoffCompileEnvironment::check_deterministic_compilation(
            env,
            initializer_list::<ValueType> {
                __begin: &[WASM_I32.to_value_type()] as *const [ValueType; 1] as *const ValueType,
                __size: 1,
            },
            initializer_list::<ValueType> {
                __begin: &[WASM_I32.to_value_type()] as *const [ValueType; 1] as *const ValueType,
                __size: 1,
            },
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    0,
                    EXPR_I32_CONST as u8,
                    47 & (1u8 << 7).wrapping_sub(1),
                    EXPR_CALL_INDIRECT as u8,
                    to_byte(0),
                    0,
                    EXPR_LOCAL_GET as u8,
                    0,
                    EXPR_I32_ADD as u8,
                ] as *const [u8; 10] as *const u8,
                __size: 10,
            },
        );
    }
}

pub static LIFTOFF_INSPECTION_TEST_LIFTOFF_DETERMINISTIC_INDIRECT_CALL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_liftoff_inspection_test_liftoff_deterministic_indirect_call_test_test_info() {
    *LIFTOFF_INSPECTION_TEST_LIFTOFF_DETERMINISTIC_INDIRECT_CALL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLiftoffInspectionTestLiftoffDeterministicIndirectCallTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LiftoffInspectionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Liftoff_deterministic_indirect_call".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                283,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                283,
            ),
            UniquePtrLiftoffInspectionTestLiftoffDeterministicIndirectCallTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<LiftoffInspectionTestLiftoffDeterministicIndirectCallTest>,
                >(TestFactoryImplVtable::<
                    LiftoffInspectionTestLiftoffDeterministicIndirectCallTest,
                >::new_liftoff_inspection_test_liftoff_deterministic_indirect_call_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiftoffInspectionTestLiftoffDeterministicIndirectCallTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const LIFTOFF_INSPECTION_TEST_LIFTOFF_DETERMINISTIC_INDIRECT_CALL_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTestLiftoffDeterministicIndirectCallTestVtable {
    pub destroy: unsafe fn(*mut LiftoffInspectionTestLiftoffDeterministicIndirectCallTest),
    pub delete: unsafe fn(*mut LiftoffInspectionTestLiftoffDeterministicIndirectCallTest),
    pub set_up: unsafe fn(*mut LiftoffInspectionTestLiftoffDeterministicIndirectCallTest),
    pub tear_down: unsafe fn(*mut LiftoffInspectionTestLiftoffDeterministicIndirectCallTest),
    pub test_body: unsafe fn(*mut LiftoffInspectionTestLiftoffDeterministicIndirectCallTest),
    pub setup:
        unsafe fn(*mut LiftoffInspectionTestLiftoffDeterministicIndirectCallTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LIFTOFF_INSPECTION_TEST_LIFTOFF_DETERMINISTIC_INDIRECT_CALL_TEST_VTABLE: rt::Const<(
    rt::VTable<LiftoffInspectionTestLiftoffDeterministicIndirectCallTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiftoffInspectionTestLiftoffDeterministicIndirectCallTestVtable {
        destroy: LiftoffInspectionTestLiftoffDeterministicIndirectCallTest::destroy,
        delete: |p0| unsafe {
            LiftoffInspectionTestLiftoffDeterministicIndirectCallTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LiftoffInspectionTestLiftoffDeterministicIndirectCallTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTestLiftoffDeterministicLoopTest {
    pub base: WasmExecutionTestBase,
}

impl LiftoffInspectionTestLiftoffDeterministicLoopTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(env = LiftoffCompileEnvironment::construct());
        LiftoffCompileEnvironment::check_deterministic_compilation(
            env,
            initializer_list::<ValueType> {
                __begin: &[WASM_I32.to_value_type()] as *const [ValueType; 1] as *const ValueType,
                __size: 1,
            },
            initializer_list::<ValueType> {
                __begin: &[WASM_I32.to_value_type()] as *const [ValueType; 1] as *const ValueType,
                __size: 1,
            },
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOOP as u8,
                    VOID_CODE,
                    EXPR_LOCAL_GET as u8,
                    0,
                    EXPR_BR_IF as u8,
                    0,
                    EXPR_END as u8,
                    EXPR_LOCAL_GET as u8,
                    0,
                ] as *const [u8; 9] as *const u8,
                __size: 9,
            },
        );
    }
}

pub static LIFTOFF_INSPECTION_TEST_LIFTOFF_DETERMINISTIC_LOOP_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_liftoff_inspection_test_liftoff_deterministic_loop_test_test_info() {
    *LIFTOFF_INSPECTION_TEST_LIFTOFF_DETERMINISTIC_LOOP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLiftoffInspectionTestLiftoffDeterministicLoopTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LiftoffInspectionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Liftoff_deterministic_loop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                291,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                291,
            ),
            UniquePtrLiftoffInspectionTestLiftoffDeterministicLoopTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LiftoffInspectionTestLiftoffDeterministicLoopTest>>(TestFactoryImplVtable::<LiftoffInspectionTestLiftoffDeterministicLoopTest>::new_liftoff_inspection_test_liftoff_deterministic_loop_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiftoffInspectionTestLiftoffDeterministicLoopTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const LIFTOFF_INSPECTION_TEST_LIFTOFF_DETERMINISTIC_LOOP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTestLiftoffDeterministicLoopTestVtable {
    pub destroy: unsafe fn(*mut LiftoffInspectionTestLiftoffDeterministicLoopTest),
    pub delete: unsafe fn(*mut LiftoffInspectionTestLiftoffDeterministicLoopTest),
    pub set_up: unsafe fn(*mut LiftoffInspectionTestLiftoffDeterministicLoopTest),
    pub tear_down: unsafe fn(*mut LiftoffInspectionTestLiftoffDeterministicLoopTest),
    pub test_body: unsafe fn(*mut LiftoffInspectionTestLiftoffDeterministicLoopTest),
    pub setup: unsafe fn(*mut LiftoffInspectionTestLiftoffDeterministicLoopTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LIFTOFF_INSPECTION_TEST_LIFTOFF_DETERMINISTIC_LOOP_TEST_VTABLE: rt::Const<(
    rt::VTable<LiftoffInspectionTestLiftoffDeterministicLoopTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiftoffInspectionTestLiftoffDeterministicLoopTestVtable {
        destroy: LiftoffInspectionTestLiftoffDeterministicLoopTest::destroy,
        delete: |p0| unsafe {
            LiftoffInspectionTestLiftoffDeterministicLoopTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LiftoffInspectionTestLiftoffDeterministicLoopTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTestLiftoffDeterministicTrapTest {
    pub base: WasmExecutionTestBase,
}

impl LiftoffInspectionTestLiftoffDeterministicTrapTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(env = LiftoffCompileEnvironment::construct());
        LiftoffCompileEnvironment::check_deterministic_compilation(
            env,
            initializer_list::<ValueType> {
                __begin: &[WASM_I32.to_value_type()] as *const [ValueType; 1] as *const ValueType,
                __size: 1,
            },
            initializer_list::<ValueType> {
                __begin: &[WASM_I32.to_value_type(), WASM_I32.to_value_type()] as *const [ValueType; 2]
                    as *const ValueType,
                __size: 2,
            },
            initializer_list::<u8> {
                __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_I32_DIV_S as u8] as *const [u8; 5]
                    as *const u8,
                __size: 5,
            },
        );
    }
}

pub static LIFTOFF_INSPECTION_TEST_LIFTOFF_DETERMINISTIC_TRAP_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_liftoff_inspection_test_liftoff_deterministic_trap_test_test_info() {
    *LIFTOFF_INSPECTION_TEST_LIFTOFF_DETERMINISTIC_TRAP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLiftoffInspectionTestLiftoffDeterministicTrapTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LiftoffInspectionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Liftoff_deterministic_trap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                298,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                298,
            ),
            UniquePtrLiftoffInspectionTestLiftoffDeterministicTrapTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LiftoffInspectionTestLiftoffDeterministicTrapTest>>(TestFactoryImplVtable::<LiftoffInspectionTestLiftoffDeterministicTrapTest>::new_liftoff_inspection_test_liftoff_deterministic_trap_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiftoffInspectionTestLiftoffDeterministicTrapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const LIFTOFF_INSPECTION_TEST_LIFTOFF_DETERMINISTIC_TRAP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTestLiftoffDeterministicTrapTestVtable {
    pub destroy: unsafe fn(*mut LiftoffInspectionTestLiftoffDeterministicTrapTest),
    pub delete: unsafe fn(*mut LiftoffInspectionTestLiftoffDeterministicTrapTest),
    pub set_up: unsafe fn(*mut LiftoffInspectionTestLiftoffDeterministicTrapTest),
    pub tear_down: unsafe fn(*mut LiftoffInspectionTestLiftoffDeterministicTrapTest),
    pub test_body: unsafe fn(*mut LiftoffInspectionTestLiftoffDeterministicTrapTest),
    pub setup: unsafe fn(*mut LiftoffInspectionTestLiftoffDeterministicTrapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LIFTOFF_INSPECTION_TEST_LIFTOFF_DETERMINISTIC_TRAP_TEST_VTABLE: rt::Const<(
    rt::VTable<LiftoffInspectionTestLiftoffDeterministicTrapTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiftoffInspectionTestLiftoffDeterministicTrapTestVtable {
        destroy: LiftoffInspectionTestLiftoffDeterministicTrapTest::destroy,
        delete: |p0| unsafe {
            LiftoffInspectionTestLiftoffDeterministicTrapTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LiftoffInspectionTestLiftoffDeterministicTrapTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTestLiftoffDebugSideTableSimpleTest {
    pub base: WasmExecutionTestBase,
}

impl LiftoffInspectionTestLiftoffDebugSideTableSimpleTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(env = LiftoffCompileEnvironment::construct());
        rt::scoped!(
            UniquePtrDebugSideTable,
            debug_side_table = LiftoffCompileEnvironment::generate_debug_side_table(
                env,
                initializer_list::<ValueType> {
                    __begin: &[WASM_I32.to_value_type()] as *const [ValueType; 1] as *const ValueType,
                    __size: 1
                },
                initializer_list::<ValueType> {
                    __begin: &[WASM_I32.to_value_type(), WASM_I32.to_value_type()] as *const [ValueType; 2]
                        as *const ValueType,
                    __size: 2
                },
                initializer_list::<u8> {
                    __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_I32_ADD as u8] as *const [u8; 5]
                        as *const u8,
                    __size: 5
                },
                &mut rt::scoped(VectorI32Allocator::new()).0
            )
        );
        // function entry, locals in registers.
        // OOL stack check, locals spilled, stack still empty.
        {
            let mut t = rt::room!([EntryValue; 2]);
            let mut t_3 = rt::room!([EntryValue; 2]);
            rt::temp!(t_2, [DebugSideTableEntry; 2]);
            rt::temp!(t_4, VectorDebugSideTableEntry);
            VectorDebugSideTableEntry::construct_from_initializer_list_initializer_list(
                t_4.p(),
                initializer_list::<DebugSideTableEntry> {
                    __begin: {
                        let a = t_2.p() as *mut DebugSideTableEntry;
                        t = [register(0, WASM_I32.to_value_type()), register(1, WASM_I32.to_value_type())];
                        DebugSideTableEntry::construct(
                            a,
                            2,
                            initializer_list::<EntryValue> { __begin: &raw const t as *const EntryValue, __size: 2 },
                        );
                        DebugSideTableEntry::construct(
                            a.add(1),
                            2,
                            initializer_list::<EntryValue> {
                                __begin: {
                                    t_3 = [stack(0, WASM_I32.to_value_type()), stack(1, WASM_I32.to_value_type())];
                                    &raw const t_3
                                } as *const EntryValue,
                                __size: 2,
                            },
                        );
                        t_2.live()
                    } as *const DebugSideTableEntry,
                    __size: 2,
                },
            );
            check_debug_side_table(t_4.live(), debug_side_table.get());
        }
    }
}

pub static LIFTOFF_INSPECTION_TEST_LIFTOFF_DEBUG_SIDE_TABLE_SIMPLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_liftoff_inspection_test_liftoff_debug_side_table_simple_test_test_info() {
    *LIFTOFF_INSPECTION_TEST_LIFTOFF_DEBUG_SIDE_TABLE_SIMPLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLiftoffInspectionTestLiftoffDebugSideTableSimpleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LiftoffInspectionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Liftoff_debug_side_table_simple".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                305,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                305,
            ),
            UniquePtrLiftoffInspectionTestLiftoffDebugSideTableSimpleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LiftoffInspectionTestLiftoffDebugSideTableSimpleTest>>(TestFactoryImplVtable::<LiftoffInspectionTestLiftoffDebugSideTableSimpleTest>::new_liftoff_inspection_test_liftoff_debug_side_table_simple_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiftoffInspectionTestLiftoffDebugSideTableSimpleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const LIFTOFF_INSPECTION_TEST_LIFTOFF_DEBUG_SIDE_TABLE_SIMPLE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTestLiftoffDebugSideTableSimpleTestVtable {
    pub destroy: unsafe fn(*mut LiftoffInspectionTestLiftoffDebugSideTableSimpleTest),
    pub delete: unsafe fn(*mut LiftoffInspectionTestLiftoffDebugSideTableSimpleTest),
    pub set_up: unsafe fn(*mut LiftoffInspectionTestLiftoffDebugSideTableSimpleTest),
    pub tear_down: unsafe fn(*mut LiftoffInspectionTestLiftoffDebugSideTableSimpleTest),
    pub test_body: unsafe fn(*mut LiftoffInspectionTestLiftoffDebugSideTableSimpleTest),
    pub setup:
        unsafe fn(*mut LiftoffInspectionTestLiftoffDebugSideTableSimpleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LIFTOFF_INSPECTION_TEST_LIFTOFF_DEBUG_SIDE_TABLE_SIMPLE_TEST_VTABLE: rt::Const<(
    rt::VTable<LiftoffInspectionTestLiftoffDebugSideTableSimpleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiftoffInspectionTestLiftoffDebugSideTableSimpleTestVtable {
        destroy: LiftoffInspectionTestLiftoffDebugSideTableSimpleTest::destroy,
        delete: |p0| unsafe {
            LiftoffInspectionTestLiftoffDebugSideTableSimpleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LiftoffInspectionTestLiftoffDebugSideTableSimpleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTestLiftoffDebugSideTableCallTest {
    pub base: WasmExecutionTestBase,
}

impl LiftoffInspectionTestLiftoffDebugSideTableCallTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(env = LiftoffCompileEnvironment::construct());
        rt::scoped!(
            UniquePtrDebugSideTable,
            debug_side_table = LiftoffCompileEnvironment::generate_debug_side_table(
                env,
                initializer_list::<ValueType> {
                    __begin: &[WASM_I32.to_value_type()] as *const [ValueType; 1] as *const ValueType,
                    __size: 1
                },
                initializer_list::<ValueType> {
                    __begin: &[WASM_I32.to_value_type()] as *const [ValueType; 1] as *const ValueType,
                    __size: 1
                },
                initializer_list::<u8> {
                    __begin: &[
                        EXPR_LOCAL_GET as u8,
                        0,
                        EXPR_CALL_FUNCTION as u8,
                        0,
                        EXPR_LOCAL_GET as u8,
                        0,
                        EXPR_I32_ADD as u8
                    ] as *const [u8; 7] as *const u8,
                    __size: 7
                },
                &mut rt::scoped(VectorI32Allocator::new()).0
            )
        );
        // function entry, local in register.
        // call, local spilled, stack empty.
        // OOL stack check, local spilled as before, stack empty.
        {
            let mut t = rt::room!([EntryValue; 1]);
            let mut t_3 = rt::room!([EntryValue; 1]);
            rt::temp!(t_2, [DebugSideTableEntry; 3]);
            rt::temp!(t_4, VectorDebugSideTableEntry);
            VectorDebugSideTableEntry::construct_from_initializer_list_initializer_list(
                t_4.p(),
                initializer_list::<DebugSideTableEntry> {
                    __begin: {
                        let a = t_2.p() as *mut DebugSideTableEntry;
                        t = [register(0, WASM_I32.to_value_type())];
                        DebugSideTableEntry::construct(
                            a,
                            1,
                            initializer_list::<EntryValue> { __begin: &raw const t as *const EntryValue, __size: 1 },
                        );
                        DebugSideTableEntry::construct(
                            a.add(1),
                            1,
                            initializer_list::<EntryValue> {
                                __begin: {
                                    t_3 = [stack(0, WASM_I32.to_value_type())];
                                    &raw const t_3
                                } as *const EntryValue,
                                __size: 1,
                            },
                        );
                        DebugSideTableEntry::construct(a.add(2), 1, initializer_list::<EntryValue>::new());
                        t_2.live()
                    } as *const DebugSideTableEntry,
                    __size: 3,
                },
            );
            check_debug_side_table(t_4.live(), debug_side_table.get());
        }
    }
}

pub static LIFTOFF_INSPECTION_TEST_LIFTOFF_DEBUG_SIDE_TABLE_CALL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_liftoff_inspection_test_liftoff_debug_side_table_call_test_test_info() {
    *LIFTOFF_INSPECTION_TEST_LIFTOFF_DEBUG_SIDE_TABLE_CALL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLiftoffInspectionTestLiftoffDebugSideTableCallTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LiftoffInspectionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Liftoff_debug_side_table_call".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                320,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                320,
            ),
            UniquePtrLiftoffInspectionTestLiftoffDebugSideTableCallTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LiftoffInspectionTestLiftoffDebugSideTableCallTest>>(TestFactoryImplVtable::<LiftoffInspectionTestLiftoffDebugSideTableCallTest>::new_liftoff_inspection_test_liftoff_debug_side_table_call_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiftoffInspectionTestLiftoffDebugSideTableCallTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const LIFTOFF_INSPECTION_TEST_LIFTOFF_DEBUG_SIDE_TABLE_CALL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTestLiftoffDebugSideTableCallTestVtable {
    pub destroy: unsafe fn(*mut LiftoffInspectionTestLiftoffDebugSideTableCallTest),
    pub delete: unsafe fn(*mut LiftoffInspectionTestLiftoffDebugSideTableCallTest),
    pub set_up: unsafe fn(*mut LiftoffInspectionTestLiftoffDebugSideTableCallTest),
    pub tear_down: unsafe fn(*mut LiftoffInspectionTestLiftoffDebugSideTableCallTest),
    pub test_body: unsafe fn(*mut LiftoffInspectionTestLiftoffDebugSideTableCallTest),
    pub setup: unsafe fn(*mut LiftoffInspectionTestLiftoffDebugSideTableCallTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LIFTOFF_INSPECTION_TEST_LIFTOFF_DEBUG_SIDE_TABLE_CALL_TEST_VTABLE: rt::Const<(
    rt::VTable<LiftoffInspectionTestLiftoffDebugSideTableCallTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiftoffInspectionTestLiftoffDebugSideTableCallTestVtable {
        destroy: LiftoffInspectionTestLiftoffDebugSideTableCallTest::destroy,
        delete: |p0| unsafe {
            LiftoffInspectionTestLiftoffDebugSideTableCallTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LiftoffInspectionTestLiftoffDebugSideTableCallTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTestLiftoffDebugSideTableCallConstTest {
    pub base: WasmExecutionTestBase,
}

impl LiftoffInspectionTestLiftoffDebugSideTableCallConstTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(env = LiftoffCompileEnvironment::construct());
        let const_: i32 = 13;
        rt::scoped!(
            UniquePtrDebugSideTable,
            debug_side_table = LiftoffCompileEnvironment::generate_debug_side_table(
                env,
                initializer_list::<ValueType> {
                    __begin: &[WASM_I32.to_value_type()] as *const [ValueType; 1] as *const ValueType,
                    __size: 1
                },
                initializer_list::<ValueType> {
                    __begin: &[WASM_I32.to_value_type()] as *const [ValueType; 1] as *const ValueType,
                    __size: 1
                },
                initializer_list::<u8> {
                    __begin: &[
                        EXPR_I32_CONST as u8,
                        13 & (1u8 << 7).wrapping_sub(1),
                        EXPR_LOCAL_SET as u8,
                        0,
                        EXPR_LOCAL_GET as u8,
                        0,
                        EXPR_CALL_FUNCTION as u8,
                        0,
                        EXPR_LOCAL_GET as u8,
                        0,
                        EXPR_I32_ADD as u8
                    ] as *const [u8; 11] as *const u8,
                    __size: 11
                },
                &mut rt::scoped(VectorI32Allocator::new()).0
            )
        );
        // function entry, local in register.
        // call, local is kConst.
        // OOL stack check, local spilled.
        {
            let mut t = rt::room!([EntryValue; 1]);
            let mut t_3 = rt::room!([EntryValue; 1]);
            let mut t_4 = rt::room!([EntryValue; 1]);
            rt::temp!(t_2, [DebugSideTableEntry; 3]);
            rt::temp!(t_5, VectorDebugSideTableEntry);
            VectorDebugSideTableEntry::construct_from_initializer_list_initializer_list(
                t_5.p(),
                initializer_list::<DebugSideTableEntry> {
                    __begin: {
                        let a = t_2.p() as *mut DebugSideTableEntry;
                        t = [register(0, WASM_I32.to_value_type())];
                        DebugSideTableEntry::construct(
                            a,
                            1,
                            initializer_list::<EntryValue> { __begin: &raw const t as *const EntryValue, __size: 1 },
                        );
                        DebugSideTableEntry::construct(
                            a.add(1),
                            1,
                            initializer_list::<EntryValue> {
                                __begin: {
                                    t_3 = [constant(0, WASM_I32.to_value_type(), const_)];
                                    &raw const t_3
                                } as *const EntryValue,
                                __size: 1,
                            },
                        );
                        DebugSideTableEntry::construct(
                            a.add(2),
                            1,
                            initializer_list::<EntryValue> {
                                __begin: {
                                    t_4 = [stack(0, WASM_I32.to_value_type())];
                                    &raw const t_4
                                } as *const EntryValue,
                                __size: 1,
                            },
                        );
                        t_2.live()
                    } as *const DebugSideTableEntry,
                    __size: 3,
                },
            );
            check_debug_side_table(t_5.live(), debug_side_table.get());
        }
    }
}

pub static LIFTOFF_INSPECTION_TEST_LIFTOFF_DEBUG_SIDE_TABLE_CALL_CONST_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_liftoff_inspection_test_liftoff_debug_side_table_call_const_test_test_info() {
    *LIFTOFF_INSPECTION_TEST_LIFTOFF_DEBUG_SIDE_TABLE_CALL_CONST_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLiftoffInspectionTestLiftoffDebugSideTableCallConstTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LiftoffInspectionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Liftoff_debug_side_table_call_const".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                338,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                338,
            ),
            UniquePtrLiftoffInspectionTestLiftoffDebugSideTableCallConstTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LiftoffInspectionTestLiftoffDebugSideTableCallConstTest>>(TestFactoryImplVtable::<LiftoffInspectionTestLiftoffDebugSideTableCallConstTest>::new_liftoff_inspection_test_liftoff_debug_side_table_call_const_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiftoffInspectionTestLiftoffDebugSideTableCallConstTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const LIFTOFF_INSPECTION_TEST_LIFTOFF_DEBUG_SIDE_TABLE_CALL_CONST_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTestLiftoffDebugSideTableCallConstTestVtable {
    pub destroy: unsafe fn(*mut LiftoffInspectionTestLiftoffDebugSideTableCallConstTest),
    pub delete: unsafe fn(*mut LiftoffInspectionTestLiftoffDebugSideTableCallConstTest),
    pub set_up: unsafe fn(*mut LiftoffInspectionTestLiftoffDebugSideTableCallConstTest),
    pub tear_down: unsafe fn(*mut LiftoffInspectionTestLiftoffDebugSideTableCallConstTest),
    pub test_body: unsafe fn(*mut LiftoffInspectionTestLiftoffDebugSideTableCallConstTest),
    pub setup:
        unsafe fn(*mut LiftoffInspectionTestLiftoffDebugSideTableCallConstTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LIFTOFF_INSPECTION_TEST_LIFTOFF_DEBUG_SIDE_TABLE_CALL_CONST_TEST_VTABLE: rt::Const<(
    rt::VTable<LiftoffInspectionTestLiftoffDebugSideTableCallConstTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiftoffInspectionTestLiftoffDebugSideTableCallConstTestVtable {
        destroy: LiftoffInspectionTestLiftoffDebugSideTableCallConstTest::destroy,
        delete: |p0| unsafe {
            LiftoffInspectionTestLiftoffDebugSideTableCallConstTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LiftoffInspectionTestLiftoffDebugSideTableCallConstTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTestLiftoffDebugSideTableIndirectCallTest {
    pub base: WasmExecutionTestBase,
}

impl LiftoffInspectionTestLiftoffDebugSideTableIndirectCallTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(env = LiftoffCompileEnvironment::construct());
        let const_: i32 = 47;
        rt::scoped!(
            UniquePtrDebugSideTable,
            debug_side_table = LiftoffCompileEnvironment::generate_debug_side_table(
                env,
                initializer_list::<ValueType> {
                    __begin: &[WASM_I32.to_value_type()] as *const [ValueType; 1] as *const ValueType,
                    __size: 1
                },
                initializer_list::<ValueType> {
                    __begin: &[WASM_I32.to_value_type()] as *const [ValueType; 1] as *const ValueType,
                    __size: 1
                },
                initializer_list::<u8> {
                    __begin: &[
                        EXPR_I32_CONST as u8,
                        47 & (1u8 << 7).wrapping_sub(1),
                        EXPR_LOCAL_GET as u8,
                        0,
                        EXPR_CALL_INDIRECT as u8,
                        to_byte(0),
                        0,
                        EXPR_LOCAL_GET as u8,
                        0,
                        EXPR_I32_ADD as u8
                    ] as *const [u8; 10] as *const u8,
                    __size: 10
                },
                &mut rt::scoped(VectorI32Allocator::new()).0
            )
        );
        // function entry, local in register.
        // indirect call, local spilled, stack empty.
        // OOL stack check, local still spilled.
        // OOL trap (invalid index), local 0 and stack slot 2 are in
        // registers.
        // OOL trap (null func), stack unmodified.
        // OOL trap (sig mismatch), stack unmodified.
        {
            let mut t = rt::room!([EntryValue; 1]);
            let mut t_3 = rt::room!([EntryValue; 1]);
            let mut t_4 = rt::room!([EntryValue; 3]);
            rt::temp!(t_2, [DebugSideTableEntry; 6]);
            rt::temp!(t_5, VectorDebugSideTableEntry);
            VectorDebugSideTableEntry::construct_from_initializer_list_initializer_list(
                t_5.p(),
                initializer_list::<DebugSideTableEntry> {
                    __begin: {
                        let a = t_2.p() as *mut DebugSideTableEntry;
                        t = [register(0, WASM_I32.to_value_type())];
                        DebugSideTableEntry::construct(
                            a,
                            1,
                            initializer_list::<EntryValue> { __begin: &raw const t as *const EntryValue, __size: 1 },
                        );
                        DebugSideTableEntry::construct(
                            a.add(1),
                            1,
                            initializer_list::<EntryValue> {
                                __begin: {
                                    t_3 = [stack(0, WASM_I32.to_value_type())];
                                    &raw const t_3
                                } as *const EntryValue,
                                __size: 1,
                            },
                        );
                        DebugSideTableEntry::construct(a.add(2), 1, initializer_list::<EntryValue>::new());
                        DebugSideTableEntry::construct(
                            a.add(3),
                            3,
                            initializer_list::<EntryValue> {
                                __begin: {
                                    t_4 = [
                                        register(0, WASM_I32.to_value_type()),
                                        constant(1, WASM_I32.to_value_type(), const_),
                                        register(2, WASM_I32.to_value_type()),
                                    ];
                                    &raw const t_4
                                } as *const EntryValue,
                                __size: 3,
                            },
                        );
                        DebugSideTableEntry::construct(a.add(4), 3, initializer_list::<EntryValue>::new());
                        DebugSideTableEntry::construct(a.add(5), 3, initializer_list::<EntryValue>::new());
                        t_2.live()
                    } as *const DebugSideTableEntry,
                    __size: 6,
                },
            );
            check_debug_side_table(t_5.live(), debug_side_table.get());
        }
    }
}

pub static LIFTOFF_INSPECTION_TEST_LIFTOFF_DEBUG_SIDE_TABLE_INDIRECT_CALL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_liftoff_inspection_test_liftoff_debug_side_table_indirect_call_test_test_info() {
    *LIFTOFF_INSPECTION_TEST_LIFTOFF_DEBUG_SIDE_TABLE_INDIRECT_CALL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLiftoffInspectionTestLiftoffDebugSideTableIndirectCallTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LiftoffInspectionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Liftoff_debug_side_table_indirect_call".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                358,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                358,
            ),
            UniquePtrLiftoffInspectionTestLiftoffDebugSideTableIndirectCallTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<LiftoffInspectionTestLiftoffDebugSideTableIndirectCallTest>,
                >(TestFactoryImplVtable::<
                    LiftoffInspectionTestLiftoffDebugSideTableIndirectCallTest,
                >::new_liftoff_inspection_test_liftoff_debug_side_table_indirect_call_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiftoffInspectionTestLiftoffDebugSideTableIndirectCallTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const LIFTOFF_INSPECTION_TEST_LIFTOFF_DEBUG_SIDE_TABLE_INDIRECT_CALL_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTestLiftoffDebugSideTableIndirectCallTestVtable {
    pub destroy: unsafe fn(*mut LiftoffInspectionTestLiftoffDebugSideTableIndirectCallTest),
    pub delete: unsafe fn(*mut LiftoffInspectionTestLiftoffDebugSideTableIndirectCallTest),
    pub set_up: unsafe fn(*mut LiftoffInspectionTestLiftoffDebugSideTableIndirectCallTest),
    pub tear_down: unsafe fn(*mut LiftoffInspectionTestLiftoffDebugSideTableIndirectCallTest),
    pub test_body: unsafe fn(*mut LiftoffInspectionTestLiftoffDebugSideTableIndirectCallTest),
    pub setup: unsafe fn(
        *mut LiftoffInspectionTestLiftoffDebugSideTableIndirectCallTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LIFTOFF_INSPECTION_TEST_LIFTOFF_DEBUG_SIDE_TABLE_INDIRECT_CALL_TEST_VTABLE: rt::Const<(
    rt::VTable<LiftoffInspectionTestLiftoffDebugSideTableIndirectCallTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiftoffInspectionTestLiftoffDebugSideTableIndirectCallTestVtable {
        destroy: LiftoffInspectionTestLiftoffDebugSideTableIndirectCallTest::destroy,
        delete: |p0| unsafe {
            LiftoffInspectionTestLiftoffDebugSideTableIndirectCallTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LiftoffInspectionTestLiftoffDebugSideTableIndirectCallTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTestLiftoffDebugSideTableLoopTest {
    pub base: WasmExecutionTestBase,
}

impl LiftoffInspectionTestLiftoffDebugSideTableLoopTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(env = LiftoffCompileEnvironment::construct());
        let const_: i32 = 42;
        rt::scoped!(
            UniquePtrDebugSideTable,
            debug_side_table = LiftoffCompileEnvironment::generate_debug_side_table(
                env,
                initializer_list::<ValueType> {
                    __begin: &[WASM_I32.to_value_type()] as *const [ValueType; 1] as *const ValueType,
                    __size: 1
                },
                initializer_list::<ValueType> {
                    __begin: &[WASM_I32.to_value_type()] as *const [ValueType; 1] as *const ValueType,
                    __size: 1
                },
                initializer_list::<u8> {
                    __begin: &[
                        EXPR_I32_CONST as u8,
                        42 & (1u8 << 7).wrapping_sub(1),
                        EXPR_LOOP as u8,
                        VOID_CODE,
                        EXPR_LOCAL_GET as u8,
                        0,
                        EXPR_BR_IF as u8,
                        0,
                        EXPR_END as u8
                    ] as *const [u8; 9] as *const u8,
                    __size: 9
                },
                &mut rt::scoped(VectorI32Allocator::new()).0
            )
        );
        // function entry, local in register.
        // OOL stack check, local spilled, stack empty.
        // OOL loop stack check, local still spilled, stack has {kConst}.
        {
            let mut t = rt::room!([EntryValue; 1]);
            let mut t_3 = rt::room!([EntryValue; 1]);
            let mut t_4 = rt::room!([EntryValue; 1]);
            rt::temp!(t_2, [DebugSideTableEntry; 3]);
            rt::temp!(t_5, VectorDebugSideTableEntry);
            VectorDebugSideTableEntry::construct_from_initializer_list_initializer_list(
                t_5.p(),
                initializer_list::<DebugSideTableEntry> {
                    __begin: {
                        let a = t_2.p() as *mut DebugSideTableEntry;
                        t = [register(0, WASM_I32.to_value_type())];
                        DebugSideTableEntry::construct(
                            a,
                            1,
                            initializer_list::<EntryValue> { __begin: &raw const t as *const EntryValue, __size: 1 },
                        );
                        DebugSideTableEntry::construct(
                            a.add(1),
                            1,
                            initializer_list::<EntryValue> {
                                __begin: {
                                    t_3 = [stack(0, WASM_I32.to_value_type())];
                                    &raw const t_3
                                } as *const EntryValue,
                                __size: 1,
                            },
                        );
                        DebugSideTableEntry::construct(
                            a.add(2),
                            2,
                            initializer_list::<EntryValue> {
                                __begin: {
                                    t_4 = [constant(1, WASM_I32.to_value_type(), const_)];
                                    &raw const t_4
                                } as *const EntryValue,
                                __size: 1,
                            },
                        );
                        t_2.live()
                    } as *const DebugSideTableEntry,
                    __size: 3,
                },
            );
            check_debug_side_table(t_5.live(), debug_side_table.get());
        }
    }
}

pub static LIFTOFF_INSPECTION_TEST_LIFTOFF_DEBUG_SIDE_TABLE_LOOP_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_liftoff_inspection_test_liftoff_debug_side_table_loop_test_test_info() {
    *LIFTOFF_INSPECTION_TEST_LIFTOFF_DEBUG_SIDE_TABLE_LOOP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLiftoffInspectionTestLiftoffDebugSideTableLoopTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LiftoffInspectionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Liftoff_debug_side_table_loop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                387,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                387,
            ),
            UniquePtrLiftoffInspectionTestLiftoffDebugSideTableLoopTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LiftoffInspectionTestLiftoffDebugSideTableLoopTest>>(TestFactoryImplVtable::<LiftoffInspectionTestLiftoffDebugSideTableLoopTest>::new_liftoff_inspection_test_liftoff_debug_side_table_loop_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiftoffInspectionTestLiftoffDebugSideTableLoopTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const LIFTOFF_INSPECTION_TEST_LIFTOFF_DEBUG_SIDE_TABLE_LOOP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTestLiftoffDebugSideTableLoopTestVtable {
    pub destroy: unsafe fn(*mut LiftoffInspectionTestLiftoffDebugSideTableLoopTest),
    pub delete: unsafe fn(*mut LiftoffInspectionTestLiftoffDebugSideTableLoopTest),
    pub set_up: unsafe fn(*mut LiftoffInspectionTestLiftoffDebugSideTableLoopTest),
    pub tear_down: unsafe fn(*mut LiftoffInspectionTestLiftoffDebugSideTableLoopTest),
    pub test_body: unsafe fn(*mut LiftoffInspectionTestLiftoffDebugSideTableLoopTest),
    pub setup: unsafe fn(*mut LiftoffInspectionTestLiftoffDebugSideTableLoopTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LIFTOFF_INSPECTION_TEST_LIFTOFF_DEBUG_SIDE_TABLE_LOOP_TEST_VTABLE: rt::Const<(
    rt::VTable<LiftoffInspectionTestLiftoffDebugSideTableLoopTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiftoffInspectionTestLiftoffDebugSideTableLoopTestVtable {
        destroy: LiftoffInspectionTestLiftoffDebugSideTableLoopTest::destroy,
        delete: |p0| unsafe {
            LiftoffInspectionTestLiftoffDebugSideTableLoopTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LiftoffInspectionTestLiftoffDebugSideTableLoopTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTestLiftoffDebugSideTableTrapTest {
    pub base: WasmExecutionTestBase,
}

impl LiftoffInspectionTestLiftoffDebugSideTableTrapTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(env = LiftoffCompileEnvironment::construct());
        rt::scoped!(
            UniquePtrDebugSideTable,
            debug_side_table = LiftoffCompileEnvironment::generate_debug_side_table(
                env,
                initializer_list::<ValueType> {
                    __begin: &[WASM_I32.to_value_type()] as *const [ValueType; 1] as *const ValueType,
                    __size: 1
                },
                initializer_list::<ValueType> {
                    __begin: &[WASM_I32.to_value_type(), WASM_I32.to_value_type()] as *const [ValueType; 2]
                        as *const ValueType,
                    __size: 2
                },
                initializer_list::<u8> {
                    __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_I32_DIV_S as u8] as *const [u8; 5]
                        as *const u8,
                    __size: 5
                },
                &mut rt::scoped(VectorI32Allocator::new()).0
            )
        );
        // function entry, locals in registers.
        // OOL stack check, local spilled, stack empty.
        // OOL trap (div by zero), locals are spilled because of
        // spill_div_registers on x64 and ia32.
        // OOL trap (div by zero), locals back in registers.
        // OOL trap (unrepresentable), stack as before.
        {
            let mut t = rt::room!([EntryValue; 2]);
            let mut t_3 = rt::room!([EntryValue; 2]);
            rt::temp!(t_2, [DebugSideTableEntry; 4]);
            rt::temp!(t_4, VectorDebugSideTableEntry);
            VectorDebugSideTableEntry::construct_from_initializer_list_initializer_list(
                t_4.p(),
                initializer_list::<DebugSideTableEntry> {
                    __begin: {
                        let a = t_2.p() as *mut DebugSideTableEntry;
                        t = [register(0, WASM_I32.to_value_type()), register(1, WASM_I32.to_value_type())];
                        DebugSideTableEntry::construct(
                            a,
                            2,
                            initializer_list::<EntryValue> { __begin: &raw const t as *const EntryValue, __size: 2 },
                        );
                        DebugSideTableEntry::construct(
                            a.add(1),
                            2,
                            initializer_list::<EntryValue> {
                                __begin: {
                                    t_3 = [stack(0, WASM_I32.to_value_type()), stack(1, WASM_I32.to_value_type())];
                                    &raw const t_3
                                } as *const EntryValue,
                                __size: 2,
                            },
                        );
                        DebugSideTableEntry::construct(a.add(2), 2, initializer_list::<EntryValue>::new());
                        DebugSideTableEntry::construct(a.add(3), 2, initializer_list::<EntryValue>::new());
                        t_2.live()
                    } as *const DebugSideTableEntry,
                    __size: 4,
                },
            );
            check_debug_side_table(t_4.live(), debug_side_table.get());
        }
    }
}

pub static LIFTOFF_INSPECTION_TEST_LIFTOFF_DEBUG_SIDE_TABLE_TRAP_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_liftoff_inspection_test_liftoff_debug_side_table_trap_test_test_info() {
    *LIFTOFF_INSPECTION_TEST_LIFTOFF_DEBUG_SIDE_TABLE_TRAP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLiftoffInspectionTestLiftoffDebugSideTableTrapTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LiftoffInspectionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Liftoff_debug_side_table_trap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                405,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                405,
            ),
            UniquePtrLiftoffInspectionTestLiftoffDebugSideTableTrapTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LiftoffInspectionTestLiftoffDebugSideTableTrapTest>>(TestFactoryImplVtable::<LiftoffInspectionTestLiftoffDebugSideTableTrapTest>::new_liftoff_inspection_test_liftoff_debug_side_table_trap_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiftoffInspectionTestLiftoffDebugSideTableTrapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const LIFTOFF_INSPECTION_TEST_LIFTOFF_DEBUG_SIDE_TABLE_TRAP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTestLiftoffDebugSideTableTrapTestVtable {
    pub destroy: unsafe fn(*mut LiftoffInspectionTestLiftoffDebugSideTableTrapTest),
    pub delete: unsafe fn(*mut LiftoffInspectionTestLiftoffDebugSideTableTrapTest),
    pub set_up: unsafe fn(*mut LiftoffInspectionTestLiftoffDebugSideTableTrapTest),
    pub tear_down: unsafe fn(*mut LiftoffInspectionTestLiftoffDebugSideTableTrapTest),
    pub test_body: unsafe fn(*mut LiftoffInspectionTestLiftoffDebugSideTableTrapTest),
    pub setup: unsafe fn(*mut LiftoffInspectionTestLiftoffDebugSideTableTrapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LIFTOFF_INSPECTION_TEST_LIFTOFF_DEBUG_SIDE_TABLE_TRAP_TEST_VTABLE: rt::Const<(
    rt::VTable<LiftoffInspectionTestLiftoffDebugSideTableTrapTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiftoffInspectionTestLiftoffDebugSideTableTrapTestVtable {
        destroy: LiftoffInspectionTestLiftoffDebugSideTableTrapTest::destroy,
        delete: |p0| unsafe {
            LiftoffInspectionTestLiftoffDebugSideTableTrapTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LiftoffInspectionTestLiftoffDebugSideTableTrapTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTestLiftoffBreakpointSimpleTest {
    pub base: WasmExecutionTestBase,
}

impl LiftoffInspectionTestLiftoffBreakpointSimpleTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(env = LiftoffCompileEnvironment::construct());
        // Set two breakpoints. At both locations, values are live in registers.
        rt::scoped!(
            UniquePtrDebugSideTable,
            debug_side_table = {
                let mut t = rt::room!([i32; 2]);
                rt::temp!(t_2, VectorI32Allocator);
                LiftoffCompileEnvironment::generate_debug_side_table(
                    env,
                    initializer_list::<ValueType> {
                        __begin: &[WASM_I32.to_value_type()] as *const [ValueType; 1] as *const ValueType,
                        __size: 1,
                    },
                    initializer_list::<ValueType> {
                        __begin: &[WASM_I32.to_value_type(), WASM_I32.to_value_type()] as *const [ValueType; 2]
                            as *const ValueType,
                        __size: 2,
                    },
                    initializer_list::<u8> {
                        __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_I32_ADD as u8]
                            as *const [u8; 5] as *const u8,
                        __size: 5,
                    },
                    {
                        VectorI32Allocator::construct_from_initializer_list(
                            t_2.p(),
                            initializer_list::<i32> {
                                __begin: {
                                    t = [
                                        /* break at beginning of function (first local.get) */ 1,
                                        /* break at i32.add */ 5,
                                    ];
                                    &raw const t
                                } as *const i32,
                                __size: 2,
                            },
                        );
                        t_2.live()
                    },
                )
            }
        );
        // First break point, locals in registers.
        // Second break point, locals unchanged, two register stack values.
        // OOL stack check, locals spilled, stack empty.
        {
            let mut t = rt::room!([EntryValue; 2]);
            let mut t_2 = rt::room!([EntryValue; 2]);
            let mut t_5 = rt::room!([EntryValue; 2]);
            rt::temp!(t_4, [DebugSideTableEntry; 3]);
            rt::temp!(t_3, VectorDebugSideTableEntry);
            VectorDebugSideTableEntry::construct_from_initializer_list_initializer_list(
                t_3.p(),
                initializer_list::<DebugSideTableEntry> {
                    __begin: {
                        let a = t_4.p() as *mut DebugSideTableEntry;
                        t = [register(0, WASM_I32.to_value_type()), register(1, WASM_I32.to_value_type())];
                        DebugSideTableEntry::construct(
                            a,
                            2,
                            initializer_list::<EntryValue> { __begin: &raw const t as *const EntryValue, __size: 2 },
                        );
                        DebugSideTableEntry::construct(
                            a.add(1),
                            4,
                            initializer_list::<EntryValue> {
                                __begin: {
                                    t_2 =
                                        [register(2, WASM_I32.to_value_type()), register(3, WASM_I32.to_value_type())];
                                    &raw const t_2
                                } as *const EntryValue,
                                __size: 2,
                            },
                        );
                        DebugSideTableEntry::construct(
                            a.add(2),
                            2,
                            initializer_list::<EntryValue> {
                                __begin: {
                                    t_5 = [stack(0, WASM_I32.to_value_type()), stack(1, WASM_I32.to_value_type())];
                                    &raw const t_5
                                } as *const EntryValue,
                                __size: 2,
                            },
                        );
                        t_4.live()
                    } as *const DebugSideTableEntry,
                    __size: 3,
                },
            );
            check_debug_side_table(t_3.live(), debug_side_table.get());
        }
    }
}

pub static LIFTOFF_INSPECTION_TEST_LIFTOFF_BREAKPOINT_SIMPLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_liftoff_inspection_test_liftoff_breakpoint_simple_test_test_info() {
    *LIFTOFF_INSPECTION_TEST_LIFTOFF_BREAKPOINT_SIMPLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLiftoffInspectionTestLiftoffBreakpointSimpleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LiftoffInspectionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Liftoff_breakpoint_simple".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                430,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                430,
            ),
            UniquePtrLiftoffInspectionTestLiftoffBreakpointSimpleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LiftoffInspectionTestLiftoffBreakpointSimpleTest>>(TestFactoryImplVtable::<LiftoffInspectionTestLiftoffBreakpointSimpleTest>::new_liftoff_inspection_test_liftoff_breakpoint_simple_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiftoffInspectionTestLiftoffBreakpointSimpleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const LIFTOFF_INSPECTION_TEST_LIFTOFF_BREAKPOINT_SIMPLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTestLiftoffBreakpointSimpleTestVtable {
    pub destroy: unsafe fn(*mut LiftoffInspectionTestLiftoffBreakpointSimpleTest),
    pub delete: unsafe fn(*mut LiftoffInspectionTestLiftoffBreakpointSimpleTest),
    pub set_up: unsafe fn(*mut LiftoffInspectionTestLiftoffBreakpointSimpleTest),
    pub tear_down: unsafe fn(*mut LiftoffInspectionTestLiftoffBreakpointSimpleTest),
    pub test_body: unsafe fn(*mut LiftoffInspectionTestLiftoffBreakpointSimpleTest),
    pub setup: unsafe fn(*mut LiftoffInspectionTestLiftoffBreakpointSimpleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LIFTOFF_INSPECTION_TEST_LIFTOFF_BREAKPOINT_SIMPLE_TEST_VTABLE: rt::Const<(
    rt::VTable<LiftoffInspectionTestLiftoffBreakpointSimpleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiftoffInspectionTestLiftoffBreakpointSimpleTestVtable {
        destroy: LiftoffInspectionTestLiftoffBreakpointSimpleTest::destroy,
        delete: |p0| unsafe {
            LiftoffInspectionTestLiftoffBreakpointSimpleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LiftoffInspectionTestLiftoffBreakpointSimpleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTestLiftoffDebugSideTableCatchAllTest {
    pub base: WasmExecutionTestBase,
}

impl LiftoffInspectionTestLiftoffDebugSideTableCatchAllTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(env = LiftoffCompileEnvironment::construct());
        let sigs = rt::room!(TestSignatures);
        let ex =
            TestingModuleBuilder::add_exception(LiftoffCompileEnvironment::builder(env), TestSignatures::v_v()) as i32;
        let exception_type = WASM_ANY_REF.as_non_null().base.to_value_type();
        rt::scoped!(
            UniquePtrDebugSideTable,
            debug_side_table = {
                let mut t = rt::room!([i32; 1]);
                rt::temp!(t_2, VectorI32Allocator);
                LiftoffCompileEnvironment::generate_debug_side_table(
                    env,
                    initializer_list::<ValueType>::new(),
                    initializer_list::<ValueType> {
                        __begin: &[WASM_I32.to_value_type()] as *const [ValueType; 1] as *const ValueType,
                        __size: 1,
                    },
                    initializer_list::<u8> {
                        __begin: &[
                            EXPR_TRY as u8,
                            ValueTypeBase::value_type_code(WASM_I32_STATIC.p() as *const ValueTypeBase),
                            EXPR_I32_CONST as u8,
                            (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                            (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                            ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                            EXPR_THROW as u8,
                            ex as u8,
                            EXPR_CATCH_ALL as u8,
                            EXPR_I32_CONST as u8,
                            (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                            (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                            ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                            EXPR_END as u8,
                            EXPR_DROP as u8,
                        ] as *const [u8; 19] as *const u8,
                        __size: 19,
                    },
                    {
                        VectorI32Allocator::construct_from_initializer_list(
                            t_2.p(),
                            initializer_list::<i32> {
                                __begin: {
                                    t = [/* Break at the end of the try block. */ 18];
                                    &raw const t
                                } as *const i32,
                                __size: 1,
                            },
                        );
                        t_2.live()
                    },
                )
            }
        );
        // function entry.
        // throw.
        // breakpoint.
        {
            let mut t = rt::room!([EntryValue; 1]);
            let mut t_2 = rt::room!([EntryValue; 2]);
            let mut t_5 = rt::room!([EntryValue; 2]);
            rt::temp!(t_4, [DebugSideTableEntry; 4]);
            rt::temp!(t_3, VectorDebugSideTableEntry);
            VectorDebugSideTableEntry::construct_from_initializer_list_initializer_list(
                t_3.p(),
                initializer_list::<DebugSideTableEntry> {
                    __begin: {
                        let a = t_4.p() as *mut DebugSideTableEntry;
                        t = [register(0, WASM_I32.to_value_type())];
                        DebugSideTableEntry::construct(
                            a,
                            1,
                            initializer_list::<EntryValue> { __begin: &raw const t as *const EntryValue, __size: 1 },
                        );
                        DebugSideTableEntry::construct(
                            a.add(1),
                            2,
                            initializer_list::<EntryValue> {
                                __begin: {
                                    t_2 =
                                        [stack(0, WASM_I32.to_value_type()), constant(1, WASM_I32.to_value_type(), 0)];
                                    &raw const t_2
                                } as *const EntryValue,
                                __size: 2,
                            },
                        );
                        DebugSideTableEntry::construct(
                            a.add(2),
                            3,
                            initializer_list::<EntryValue> {
                                __begin: {
                                    t_5 = [register(1, exception_type), constant(2, WASM_I32.to_value_type(), 1)];
                                    &raw const t_5
                                } as *const EntryValue,
                                __size: 2,
                            },
                        );
                        DebugSideTableEntry::construct(a.add(3), 1, initializer_list::<EntryValue>::new());
                        t_4.live()
                    } as *const DebugSideTableEntry,
                    __size: 4,
                },
            );
            check_debug_side_table(t_3.live(), debug_side_table.get());
        }
    }
}

pub static LIFTOFF_INSPECTION_TEST_LIFTOFF_DEBUG_SIDE_TABLE_CATCH_ALL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_liftoff_inspection_test_liftoff_debug_side_table_catch_all_test_test_info() {
    *LIFTOFF_INSPECTION_TEST_LIFTOFF_DEBUG_SIDE_TABLE_CATCH_ALL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLiftoffInspectionTestLiftoffDebugSideTableCatchAllTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LiftoffInspectionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Liftoff_debug_side_table_catch_all".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                452,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                452,
            ),
            UniquePtrLiftoffInspectionTestLiftoffDebugSideTableCatchAllTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LiftoffInspectionTestLiftoffDebugSideTableCatchAllTest>>(TestFactoryImplVtable::<LiftoffInspectionTestLiftoffDebugSideTableCatchAllTest>::new_liftoff_inspection_test_liftoff_debug_side_table_catch_all_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiftoffInspectionTestLiftoffDebugSideTableCatchAllTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const LIFTOFF_INSPECTION_TEST_LIFTOFF_DEBUG_SIDE_TABLE_CATCH_ALL_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTestLiftoffDebugSideTableCatchAllTestVtable {
    pub destroy: unsafe fn(*mut LiftoffInspectionTestLiftoffDebugSideTableCatchAllTest),
    pub delete: unsafe fn(*mut LiftoffInspectionTestLiftoffDebugSideTableCatchAllTest),
    pub set_up: unsafe fn(*mut LiftoffInspectionTestLiftoffDebugSideTableCatchAllTest),
    pub tear_down: unsafe fn(*mut LiftoffInspectionTestLiftoffDebugSideTableCatchAllTest),
    pub test_body: unsafe fn(*mut LiftoffInspectionTestLiftoffDebugSideTableCatchAllTest),
    pub setup:
        unsafe fn(*mut LiftoffInspectionTestLiftoffDebugSideTableCatchAllTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LIFTOFF_INSPECTION_TEST_LIFTOFF_DEBUG_SIDE_TABLE_CATCH_ALL_TEST_VTABLE: rt::Const<(
    rt::VTable<LiftoffInspectionTestLiftoffDebugSideTableCatchAllTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiftoffInspectionTestLiftoffDebugSideTableCatchAllTestVtable {
        destroy: LiftoffInspectionTestLiftoffDebugSideTableCatchAllTest::destroy,
        delete: |p0| unsafe {
            LiftoffInspectionTestLiftoffDebugSideTableCatchAllTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LiftoffInspectionTestLiftoffDebugSideTableCatchAllTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTestRegress1199526Test {
    pub base: WasmExecutionTestBase,
}

impl LiftoffInspectionTestRegress1199526Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(env = LiftoffCompileEnvironment::construct());
        let exception_type = WASM_ANY_REF.as_non_null().base.to_value_type();
        rt::scoped!(
            UniquePtrDebugSideTable,
            debug_side_table = LiftoffCompileEnvironment::generate_debug_side_table(
                env,
                initializer_list::<ValueType>::new(),
                initializer_list::<ValueType>::new(),
                initializer_list::<u8> {
                    __begin: &[
                        EXPR_TRY as u8,
                        VOID_CODE,
                        EXPR_CALL_FUNCTION as u8,
                        0,
                        EXPR_CATCH_ALL as u8,
                        EXPR_LOOP as u8,
                        VOID_CODE,
                        EXPR_END as u8,
                        EXPR_END as u8
                    ] as *const [u8; 9] as *const u8,
                    __size: 9
                },
                &mut rt::scoped(VectorI32Allocator::new()).0
            )
        );
        // function entry.
        // break on entry.
        // function call.
        // loop stack check.
        {
            let mut t = rt::room!([EntryValue; 1]);
            rt::temp!(t_2, [DebugSideTableEntry; 4]);
            rt::temp!(t_3, VectorDebugSideTableEntry);
            VectorDebugSideTableEntry::construct_from_initializer_list_initializer_list(
                t_3.p(),
                initializer_list::<DebugSideTableEntry> {
                    __begin: {
                        let a = t_2.p() as *mut DebugSideTableEntry;
                        DebugSideTableEntry::construct(a, 0, initializer_list::<EntryValue>::new());
                        DebugSideTableEntry::construct(a.add(1), 0, initializer_list::<EntryValue>::new());
                        DebugSideTableEntry::construct(a.add(2), 0, initializer_list::<EntryValue>::new());
                        DebugSideTableEntry::construct(
                            a.add(3),
                            1,
                            initializer_list::<EntryValue> {
                                __begin: {
                                    t = [stack(0, exception_type)];
                                    &raw const t
                                } as *const EntryValue,
                                __size: 1,
                            },
                        );
                        t_2.live()
                    } as *const DebugSideTableEntry,
                    __size: 4,
                },
            );
            check_debug_side_table(t_3.live(), debug_side_table.get());
        }
    }
}

pub static LIFTOFF_INSPECTION_TEST_REGRESS1199526_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_liftoff_inspection_test_regress1199526_test_test_info() {
    *LIFTOFF_INSPECTION_TEST_REGRESS1199526_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLiftoffInspectionTestRegress1199526Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"LiftoffInspectionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Regress1199526".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                478,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".as_ptr(),
                478,
            ),
            UniquePtrLiftoffInspectionTestRegress1199526Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LiftoffInspectionTestRegress1199526Test>>(TestFactoryImplVtable::<LiftoffInspectionTestRegress1199526Test>::new_liftoff_inspection_test_regress1199526_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiftoffInspectionTestRegress1199526Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const LIFTOFF_INSPECTION_TEST_REGRESS1199526_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTestRegress1199526TestVtable {
    pub destroy: unsafe fn(*mut LiftoffInspectionTestRegress1199526Test),
    pub delete: unsafe fn(*mut LiftoffInspectionTestRegress1199526Test),
    pub set_up: unsafe fn(*mut LiftoffInspectionTestRegress1199526Test),
    pub tear_down: unsafe fn(*mut LiftoffInspectionTestRegress1199526Test),
    pub test_body: unsafe fn(*mut LiftoffInspectionTestRegress1199526Test),
    pub setup: unsafe fn(*mut LiftoffInspectionTestRegress1199526Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LIFTOFF_INSPECTION_TEST_REGRESS1199526_TEST_VTABLE: rt::Const<(
    rt::VTable<LiftoffInspectionTestRegress1199526TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiftoffInspectionTestRegress1199526TestVtable {
        destroy: LiftoffInspectionTestRegress1199526Test::destroy,
        delete: |p0| unsafe {
            LiftoffInspectionTestRegress1199526Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LiftoffInspectionTestRegress1199526Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
