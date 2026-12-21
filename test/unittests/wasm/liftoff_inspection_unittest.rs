// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/liftoff-inspection-unittest.cc

use std::ptr;
use crate::include::v8_maybe::NewWithZone;
use crate::lib::algorithm::{copy, equal_with_last2_and_pred_ptr_wrap_iter};
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrLiftoffInspectionTestLiftoffBreakpointSimpleTest,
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
    allocator, default_delete, make_unique, unique_ptr,
};
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::src::base::logging::{check, check_eq, cmp_eq_impl_vector, v8_fatal};
use crate::src::base::vector::{Vector, vector_of, vector_of_initializer_list, vector_of_with_size};
use crate::src::codegen::signature::FunctionSig;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::HandleScope;
use crate::src::wasm::wasm_debug;
use crate::src::wasm::baseline::liftoff_compiler::{
    LiftoffOptions, LocationKindForDeopt, execute_liftoff_compilation, generate_liftoff_debug_side_table,
};
use crate::src::wasm::compilation_environment::CompilationEnv;
use crate::src::wasm::function_body_decoder::FunctionBody;
use crate::src::wasm::function_compiler::WasmCompilationResult;
use crate::src::wasm::value_type::{ValueType, WASM_ANY_REF, WASM_FUNC_REF, WASM_I32, WASM_I32_STATIC};
use crate::src::wasm::wasm_code_manager::{WasmCode, WasmCodeRefScope};
use crate::src::wasm::wasm_constants::VOID_CODE;
use crate::src::wasm::wasm_debug::{DebugSideTable, EntryStorage, EntryValue};
use crate::src::wasm::wasm_features::WasmDetectedFeatures;
use crate::src::wasm::wasm_opcodes::{
    EXPR_BR_IF, EXPR_CALL_FUNCTION, EXPR_CALL_INDIRECT, EXPR_CATCH_ALL, EXPR_DROP, EXPR_END, EXPR_I32_ADD,
    EXPR_I32_CONST, EXPR_I32_DIV_S, EXPR_LOCAL_GET, EXPR_LOCAL_SET, EXPR_LOOP, EXPR_THROW, EXPR_TRY,
};
use crate::src::wasm::wasm_tier::ForDebugging;
use crate::src::zone::zone::Zone;
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::common::wasm::wasm_macro_gen::to_byte;
use crate::test_::common::wasm::wasm_run_utils::{TestingModuleBuilder, WasmRunnerBase, test_execution_tier};
use crate::test_::unittests::copies::src::base::logging::{
    cmp_eq_impl_entry_value, cmp_eq_impl_u8, cmp_eq_impl_wasm_detected_features,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_execution_test_base;
use crate::test_::unittests::wasm::wasm_runner::WasmExecutionTestBase;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffCompileEnvironment {
    pub isolate: Ptr<Isolate>,
    pub handle_scope: HandleScope,
    pub zone: Zone,
    /// wasm_runner is used to build actual code objects needed to request lazy
    /// generation of debug side tables.
    pub wasm_runner: WasmRunnerBase,
    pub code_ref_scope: WasmCodeRefScope,
}

impl LiftoffCompileEnvironment {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.code_ref_scope.destroy();
        self.wasm_runner.destroy();
        self.zone.destroy();
        self.handle_scope.destroy();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFunction {
    pub code: Ptr<WasmCode>,
    pub body: FunctionBody,
}

impl LiftoffCompileEnvironment {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().isolate = WasmExecutionTestBase::init_isolate_once();
        self.m().handle_scope = HandleScope::new(self.isolate);
        self.zone.construct(self.isolate.allocator(), c"LiftoffCompileEnvironment".p());
        self.wasm_runner.construct(Ptr::null(), test_execution_tier::LIFTOFF, 0, self.isolate);
        self.code_ref_scope.construct();
        // Add a table of length 1, for indirect calls.
        self.wasm_runner.builder().add_indirect_function_table(Ptr::null(), 1, WASM_FUNC_REF.to_value_type());
        // Set tiered down such that we generate debugging code.
        self.wasm_runner.builder().set_debug_state();
    }

    #[inline]
    pub unsafe fn check_deterministic_compilation(
        &self,
        return_types: initializer_list<ValueType>,
        param_types: initializer_list<ValueType>,
        raw_function_bytes: initializer_list<u8>,
    ) {
        let test_func = self.add_function(return_types, param_types, raw_function_bytes);
        // Now compile the function with Liftoff two times.
        let native_module = self.wasm_runner.builder().trusted_instance_data().native_module();
        rt::scoped!(CompilationEnv, env = CompilationEnv::for_module(native_module));
        let mut detected1 = WasmDetectedFeatures::new();
        let mut detected2 = WasmDetectedFeatures::new();
        rt::object!(
            WasmCompilationResult,
            result1 = execute_liftoff_compilation(
                env.p(),
                test_func.body.p(),
                Ptr::to(&mut LiftoffOptions {
                    func_index: test_func.code.index(),
                    for_debugging: ForDebugging::NotForDebugging,
                    counter_updates: native_module.counter_updates(),
                    detected_features: detected1.p(),
                    breakpoints: Vector::new(),
                    dead_breakpoints: Vector::new(),
                    debug_sidetable: Ptr::null(),
                    max_steps: Ptr::null(),
                    deopt_info_bytecode_offset: u32::MAX,
                    deopt_location_kind: LocationKindForDeopt::None
                })
            )
        );
        rt::object!(
            WasmCompilationResult,
            result2 = execute_liftoff_compilation(
                env.p(),
                test_func.body.p(),
                Ptr::to(&mut LiftoffOptions {
                    func_index: test_func.code.index(),
                    for_debugging: ForDebugging::NotForDebugging,
                    counter_updates: native_module.counter_updates(),
                    detected_features: detected2.p(),
                    breakpoints: Vector::new(),
                    dead_breakpoints: Vector::new(),
                    debug_sidetable: Ptr::null(),
                    max_steps: Ptr::null(),
                    deopt_info_bytecode_offset: u32::MAX,
                    deopt_location_kind: LocationKindForDeopt::None
                })
            )
        );
        check!(result1.succeeded(), c"result1.succeeded()");
        check!(result2.succeeded(), c"result2.succeeded()");
        // Check that the generated code matches.
        let code1 = vector_of_with_size(result1.code_desc.buffer, result1.code_desc.instr_size as usize);
        let code2 = vector_of_with_size(result2.code_desc.buffer, result2.code_desc.instr_size as usize);
        let _cmp = cmp_eq_impl_u8(code1, code2);
        rt::check!(_cmp, v8_fatal, c"code1 == code2");
        let _cmp = cmp_eq_impl_wasm_detected_features(detected1, detected2);
        rt::check!(_cmp, v8_fatal, c"detected1 == detected2");
    }

    #[inline]
    pub unsafe fn generate_debug_side_table(
        &self,
        return_types: initializer_list<ValueType>,
        param_types: initializer_list<ValueType>,
        raw_function_bytes: initializer_list<u8>,
        breakpoints: Ptr<vector<i32, allocator<i32>>>,
    ) -> unique_ptr<DebugSideTable, default_delete<DebugSideTable>> {
        let test_func = self.add_function(return_types, param_types, raw_function_bytes);
        let native_module = self.wasm_runner.builder().trusted_instance_data().native_module();
        rt::scoped!(CompilationEnv, env = CompilationEnv::for_module(native_module));
        let mut debug_side_table_via_compilation = unique_ptr::<DebugSideTable, default_delete<DebugSideTable>>::new();
        let _debug_side_table_via_compilation = rt::guard(debug_side_table_via_compilation.p());
        rt::object!(
            WasmCompilationResult,
            result = execute_liftoff_compilation(
                env.p(),
                test_func.body.p(),
                Ptr::to(&mut LiftoffOptions {
                    func_index: 0,
                    for_debugging: ForDebugging::ForDebugging,
                    counter_updates: native_module.counter_updates(),
                    detected_features: Ptr::null(),
                    breakpoints: vector_of(breakpoints).to_vector(),
                    dead_breakpoints: Vector::new(),
                    debug_sidetable: debug_side_table_via_compilation.p(),
                    max_steps: Ptr::null(),
                    deopt_info_bytecode_offset: u32::MAX,
                    deopt_location_kind: LocationKindForDeopt::None
                })
            )
        );
        check!(result.succeeded(), c"result.succeeded()");
        // If there are no breakpoint, then {execute_liftoff_compilation} should
        // provide the same debug side table.
        if breakpoints.empty() {
            rt::scoped!(unique_ptr<DebugSideTable, default_delete<DebugSideTable>>, debug_side_table = generate_liftoff_debug_side_table(test_func.code));
            Self::check_table_equals(debug_side_table.deref(), debug_side_table_via_compilation.deref());
        }
        core::mem::forget(_debug_side_table_via_compilation);
        debug_side_table_via_compilation
    }

    #[inline]
    pub unsafe fn builder(&self) -> Ptr<TestingModuleBuilder> { self.wasm_runner.builder() }

    #[inline]
    pub unsafe fn check_table_equals(a: Ptr<DebugSideTable>, b: Ptr<DebugSideTable>) {
        check_eq!(a.num_locals(), b.num_locals(), c"a.num_locals() == b.num_locals()");
        check_eq!(a.entries().size(), b.entries().size(), c"a.entries().size() == b.entries().size()");
        check!(equal_with_last2_and_pred_ptr_wrap_iter(a.entries().begin_2(), a.entries().end_2(), b.entries().begin_2(), b.entries().end_2(), Some(Self::check_entry_equals_plain)), c"std::equal(a.entries().begin(), a.entries().end(), b.entries().begin(), b.entries().end(), &CheckEntryEquals)");
    }

    #[inline]
    pub unsafe fn check_entry_equals(
        a: Ptr<wasm_debug::DebugSideTableEntry>,
        b: Ptr<wasm_debug::DebugSideTableEntry>,
    ) -> bool {
        check_eq!(a.pc_offset(), b.pc_offset(), c"a.pc_offset() == b.pc_offset()");
        check_eq!(a.stack_height(), b.stack_height(), c"a.stack_height() == b.stack_height()");
        let _cmp = cmp_eq_impl_entry_value(a.changed_values(), b.changed_values());
        rt::check!(_cmp, v8_fatal, c"a.changed_values() == b.changed_values()");
        true
    }

    pub unsafe fn check_entry_equals_plain(
        p0: *const wasm_debug::DebugSideTableEntry,
        p1: *const wasm_debug::DebugSideTableEntry,
    ) -> bool {
        Self::check_entry_equals(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn add_sig(
        &self,
        return_types: initializer_list<ValueType>,
        param_types: initializer_list<ValueType>,
    ) -> Ptr<FunctionSig> {
        let storage = self.zone.allocate_array::<ValueType>(return_types.size().wrapping_add(param_types.size()));
        copy::<_, _, ValueType>(return_types.begin(), return_types.end(), storage);
        copy::<_, _, ValueType>(param_types.begin(), param_types.end(), storage.add(return_types.size()));
        let sig = self.zone.make(FunctionSig::new(return_types.size(), param_types.size(), storage));
        sig
    }

    #[inline]
    pub unsafe fn add_function(
        &self,
        return_types: initializer_list<ValueType>,
        param_types: initializer_list<ValueType>,
        function_bytes: initializer_list<u8>,
    ) -> TestFunction {
        let sig = self.add_sig(return_types, param_types);
        // Compile the function so we can get the WasmCode* which is later used to
        // generate the debug side table lazily.
        let func_compiler = self.wasm_runner.new_function_function_sig(sig, c"f".p());
        func_compiler.build_vector(vector_of_initializer_list(function_bytes));
        let code = self.wasm_runner.builder().get_function_code(func_compiler.function_index());
        // Get the wire bytes created by the function compiler (including locals
        // declaration and the trailing "end" opcode).
        let native_module = code.native_module();
        let function = native_module.module().functions.index(code.index() as usize);
        let function_wire_bytes =
            native_module.wire_bytes().sub_vector(function.code.offset() as usize, function.code.end_offset() as usize);
        let body = FunctionBody::new(sig, 0, function_wire_bytes.begin(), function_wire_bytes.end());
        TestFunction { code, body }
    }
}

impl rt::Destroy for LiftoffCompileEnvironment {
    #[inline(always)]
    unsafe fn destroy(this: *mut LiftoffCompileEnvironment) { LiftoffCompileEnvironment::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugSideTableEntry {
    pub stack_height: i32,
    pub changed_values: vector<EntryValue, allocator<EntryValue>>,
}

impl DebugSideTableEntry {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { stack_height: other.stack_height, changed_values: vector::new_copy(other.changed_values.p()) }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { stack_height: other.stack_height, changed_values: vector::new_move(other.changed_values.p()) }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.changed_values.destroy(); }
}

rt::forward!(DebugSideTableEntry as NewWithZone<Ptr<DebugSideTableEntry>, false, (), (), (), false>: new(other: Ptr<DebugSideTableEntry>) -> Self = Self::new_copy);

impl DebugSideTableEntry {
    /// Construct via vector or implicitly via initializer list.
    #[inline]
    pub unsafe fn new(stack_height: i32, changed_values: Ptr<vector<EntryValue, allocator<EntryValue>>>) -> Self {
        Self { stack_height, changed_values: vector::new_move(changed_values) }
    }

    #[inline]
    pub unsafe fn new_initializer_list(stack_height: i32, changed_values: initializer_list<EntryValue>) -> Self {
        Self { stack_height, changed_values: vector::from_initializer_list(changed_values) }
    }

    #[inline]
    pub unsafe fn eq(&self, other: Ptr<Self>) -> bool {
        self.stack_height == other.stack_height
            && equal_with_last2_and_pred_ptr_wrap_iter(
                self.changed_values.begin(),
                self.changed_values.end(),
                other.changed_values.begin(),
                other.changed_values.end(),
                Some(Self::check_value_equals_plain),
            )
    }

    /// Check for equality, but ignore exact register and stack offset.
    #[inline]
    pub unsafe fn check_value_equals(a: Ptr<EntryValue>, b: Ptr<EntryValue>) -> bool {
        a.index == b.index
            && a.type_.eq(b.type_)
            && a.storage == b.storage
            && (!matches!(a.storage, EntryStorage::Constant) || a.i32_const == b.i32_const)
    }

    pub unsafe fn check_value_equals_plain(p0: *const EntryValue, p1: *const EntryValue) -> bool {
        Self::check_value_equals(Ptr::new(p0), Ptr::new(p1))
    }
}

impl rt::Destroy for DebugSideTableEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut DebugSideTableEntry) { DebugSideTableEntry::destroy(&*this) }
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
    expected_entries: Ptr<vector<DebugSideTableEntry, allocator<DebugSideTableEntry>>>,
    debug_side_table: Ptr<DebugSideTable>,
) {
    rt::scoped!(vector<DebugSideTableEntry, allocator<DebugSideTableEntry>>, entries = vector::<DebugSideTableEntry, allocator<DebugSideTableEntry>>::new());
    let range = debug_side_table.entries();
    for entry in rt::each(range.begin_2().__i, range.end_2().__i) {
        entries.emplace_back_debug_side_table_entry(
            Ptr::to(&mut entry.stack_height()),
            Ptr::to(
                &mut rt::scoped(vector::with_first_first(entry.changed_values().begin(), entry.changed_values().end()))
                    .0,
            ),
        );
    }
    let _cmp = cmp_eq_impl_vector(expected_entries, entries.p());
    rt::check!(_cmp, v8_fatal, c"expected_entries == entries");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffInspectionTestLiftoffDeterministicSimpleTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(LiftoffInspectionTestLiftoffDeterministicSimpleTest, base: WasmExecutionTestBase);

impl LiftoffInspectionTestLiftoffDeterministicSimpleTest {
    pub unsafe fn test_body(&self) {
        rt::object!(env = LiftoffCompileEnvironment::construct());
        env.check_deterministic_compilation(
            initializer_list::of(&[WASM_I32.to_value_type()]),
            initializer_list::of(&[WASM_I32.to_value_type(), WASM_I32.to_value_type()]),
            initializer_list::of(&[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_I32_ADD as u8]),
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LiftoffInspectionTest".p(), rt::zeroed!(allocator<i8>))).0), c"Liftoff_deterministic_simple".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 268)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".p(), 268), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".p(), 268), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLiftoffInspectionTestLiftoffDeterministicSimpleTest>(TestFactoryImpl::<LiftoffInspectionTestLiftoffDeterministicSimpleTest>::new_liftoff_inspection_test_liftoff_deterministic_simple_test())).0).release().cast())
    };
}

impl LiftoffInspectionTestLiftoffDeterministicSimpleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LIFTOFF_INSPECTION_TEST_LIFTOFF_DETERMINISTIC_SIMPLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: LiftoffInspectionTestLiftoffDeterministicSimpleTestVtable {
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
pub struct LiftoffInspectionTestLiftoffDeterministicCallTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(LiftoffInspectionTestLiftoffDeterministicCallTest, base: WasmExecutionTestBase);

impl LiftoffInspectionTestLiftoffDeterministicCallTest {
    pub unsafe fn test_body(&self) {
        rt::object!(env = LiftoffCompileEnvironment::construct());
        env.check_deterministic_compilation(
            initializer_list::of(&[WASM_I32.to_value_type()]),
            initializer_list::of(&[WASM_I32.to_value_type()]),
            initializer_list::of(&[
                EXPR_LOCAL_GET as u8,
                0,
                EXPR_CALL_FUNCTION as u8,
                0,
                EXPR_LOCAL_GET as u8,
                0,
                EXPR_I32_ADD as u8,
            ]),
        );
    }
}

pub static LIFTOFF_INSPECTION_TEST_LIFTOFF_DETERMINISTIC_CALL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_liftoff_inspection_test_liftoff_deterministic_call_test_test_info() {
    *LIFTOFF_INSPECTION_TEST_LIFTOFF_DETERMINISTIC_CALL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LiftoffInspectionTest".p(), rt::zeroed!(allocator<i8>))).0), c"Liftoff_deterministic_call".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 275)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".p(), 275), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".p(), 275), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLiftoffInspectionTestLiftoffDeterministicCallTest>(TestFactoryImpl::<LiftoffInspectionTestLiftoffDeterministicCallTest>::new_liftoff_inspection_test_liftoff_deterministic_call_test())).0).release().cast())
    };
}

impl LiftoffInspectionTestLiftoffDeterministicCallTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LIFTOFF_INSPECTION_TEST_LIFTOFF_DETERMINISTIC_CALL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: LiftoffInspectionTestLiftoffDeterministicCallTestVtable {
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
pub struct LiftoffInspectionTestLiftoffDeterministicIndirectCallTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(LiftoffInspectionTestLiftoffDeterministicIndirectCallTest, base: WasmExecutionTestBase);

impl LiftoffInspectionTestLiftoffDeterministicIndirectCallTest {
    pub unsafe fn test_body(&self) {
        rt::object!(env = LiftoffCompileEnvironment::construct());
        env.check_deterministic_compilation(
            initializer_list::of(&[WASM_I32.to_value_type()]),
            initializer_list::of(&[WASM_I32.to_value_type()]),
            initializer_list::of(&[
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
            ]),
        );
    }
}

pub static LIFTOFF_INSPECTION_TEST_LIFTOFF_DETERMINISTIC_INDIRECT_CALL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_liftoff_inspection_test_liftoff_deterministic_indirect_call_test_test_info() {
    *LIFTOFF_INSPECTION_TEST_LIFTOFF_DETERMINISTIC_INDIRECT_CALL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LiftoffInspectionTest".p(), rt::zeroed!(allocator<i8>))).0), c"Liftoff_deterministic_indirect_call".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 283)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".p(), 283), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".p(), 283), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLiftoffInspectionTestLiftoffDeterministicIndirectCallTest>(TestFactoryImpl::<LiftoffInspectionTestLiftoffDeterministicIndirectCallTest>::new_liftoff_inspection_test_liftoff_deterministic_indirect_call_test())).0).release().cast())
    };
}

impl LiftoffInspectionTestLiftoffDeterministicIndirectCallTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LIFTOFF_INSPECTION_TEST_LIFTOFF_DETERMINISTIC_INDIRECT_CALL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: LiftoffInspectionTestLiftoffDeterministicIndirectCallTestVtable {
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
pub struct LiftoffInspectionTestLiftoffDeterministicLoopTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(LiftoffInspectionTestLiftoffDeterministicLoopTest, base: WasmExecutionTestBase);

impl LiftoffInspectionTestLiftoffDeterministicLoopTest {
    pub unsafe fn test_body(&self) {
        rt::object!(env = LiftoffCompileEnvironment::construct());
        env.check_deterministic_compilation(
            initializer_list::of(&[WASM_I32.to_value_type()]),
            initializer_list::of(&[WASM_I32.to_value_type()]),
            initializer_list::of(&[
                EXPR_LOOP as u8,
                VOID_CODE,
                EXPR_LOCAL_GET as u8,
                0,
                EXPR_BR_IF as u8,
                0,
                EXPR_END as u8,
                EXPR_LOCAL_GET as u8,
                0,
            ]),
        );
    }
}

pub static LIFTOFF_INSPECTION_TEST_LIFTOFF_DETERMINISTIC_LOOP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_liftoff_inspection_test_liftoff_deterministic_loop_test_test_info() {
    *LIFTOFF_INSPECTION_TEST_LIFTOFF_DETERMINISTIC_LOOP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LiftoffInspectionTest".p(), rt::zeroed!(allocator<i8>))).0), c"Liftoff_deterministic_loop".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 291)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".p(), 291), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".p(), 291), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLiftoffInspectionTestLiftoffDeterministicLoopTest>(TestFactoryImpl::<LiftoffInspectionTestLiftoffDeterministicLoopTest>::new_liftoff_inspection_test_liftoff_deterministic_loop_test())).0).release().cast())
    };
}

impl LiftoffInspectionTestLiftoffDeterministicLoopTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LIFTOFF_INSPECTION_TEST_LIFTOFF_DETERMINISTIC_LOOP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: LiftoffInspectionTestLiftoffDeterministicLoopTestVtable {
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
pub struct LiftoffInspectionTestLiftoffDeterministicTrapTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(LiftoffInspectionTestLiftoffDeterministicTrapTest, base: WasmExecutionTestBase);

impl LiftoffInspectionTestLiftoffDeterministicTrapTest {
    pub unsafe fn test_body(&self) {
        rt::object!(env = LiftoffCompileEnvironment::construct());
        env.check_deterministic_compilation(
            initializer_list::of(&[WASM_I32.to_value_type()]),
            initializer_list::of(&[WASM_I32.to_value_type(), WASM_I32.to_value_type()]),
            initializer_list::of(&[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_I32_DIV_S as u8]),
        );
    }
}

pub static LIFTOFF_INSPECTION_TEST_LIFTOFF_DETERMINISTIC_TRAP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_liftoff_inspection_test_liftoff_deterministic_trap_test_test_info() {
    *LIFTOFF_INSPECTION_TEST_LIFTOFF_DETERMINISTIC_TRAP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LiftoffInspectionTest".p(), rt::zeroed!(allocator<i8>))).0), c"Liftoff_deterministic_trap".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 298)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".p(), 298), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".p(), 298), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLiftoffInspectionTestLiftoffDeterministicTrapTest>(TestFactoryImpl::<LiftoffInspectionTestLiftoffDeterministicTrapTest>::new_liftoff_inspection_test_liftoff_deterministic_trap_test())).0).release().cast())
    };
}

impl LiftoffInspectionTestLiftoffDeterministicTrapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LIFTOFF_INSPECTION_TEST_LIFTOFF_DETERMINISTIC_TRAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: LiftoffInspectionTestLiftoffDeterministicTrapTestVtable {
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
pub struct LiftoffInspectionTestLiftoffDebugSideTableSimpleTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(LiftoffInspectionTestLiftoffDebugSideTableSimpleTest, base: WasmExecutionTestBase);

impl LiftoffInspectionTestLiftoffDebugSideTableSimpleTest {
    pub unsafe fn test_body(&self) {
        rt::object!(env = LiftoffCompileEnvironment::construct());
        rt::scoped!(unique_ptr<DebugSideTable, default_delete<DebugSideTable>>, debug_side_table = env.generate_debug_side_table(initializer_list::of(&[WASM_I32.to_value_type()]), initializer_list::of(&[WASM_I32.to_value_type(), WASM_I32.to_value_type()]), initializer_list::of(&[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_I32_ADD as u8]), Ptr::to(&mut rt::scoped(vector::<i32, allocator<i32>>::new()).0)));
        // function entry, locals in registers.
        // OOL stack check, locals spilled, stack still empty.
        check_debug_side_table(
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list_initializer_list(
                    initializer_list::<DebugSideTableEntry>::of(
                        &rt::scoped([
                            DebugSideTableEntry::new_initializer_list(
                                2,
                                initializer_list::of(&[
                                    register(0, WASM_I32.to_value_type()),
                                    register(1, WASM_I32.to_value_type()),
                                ]),
                            ),
                            DebugSideTableEntry::new_initializer_list(
                                2,
                                initializer_list::of(&[
                                    stack(0, WASM_I32.to_value_type()),
                                    stack(1, WASM_I32.to_value_type()),
                                ]),
                            ),
                        ])
                        .0,
                    ),
                ))
                .0,
            ),
            debug_side_table.get(),
        );
    }
}

pub static LIFTOFF_INSPECTION_TEST_LIFTOFF_DEBUG_SIDE_TABLE_SIMPLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_liftoff_inspection_test_liftoff_debug_side_table_simple_test_test_info() {
    *LIFTOFF_INSPECTION_TEST_LIFTOFF_DEBUG_SIDE_TABLE_SIMPLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LiftoffInspectionTest".p(), rt::zeroed!(allocator<i8>))).0), c"Liftoff_debug_side_table_simple".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 305)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".p(), 305), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".p(), 305), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLiftoffInspectionTestLiftoffDebugSideTableSimpleTest>(TestFactoryImpl::<LiftoffInspectionTestLiftoffDebugSideTableSimpleTest>::new_liftoff_inspection_test_liftoff_debug_side_table_simple_test())).0).release().cast())
    };
}

impl LiftoffInspectionTestLiftoffDebugSideTableSimpleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LIFTOFF_INSPECTION_TEST_LIFTOFF_DEBUG_SIDE_TABLE_SIMPLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: LiftoffInspectionTestLiftoffDebugSideTableSimpleTestVtable {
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
pub struct LiftoffInspectionTestLiftoffDebugSideTableCallTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(LiftoffInspectionTestLiftoffDebugSideTableCallTest, base: WasmExecutionTestBase);

impl LiftoffInspectionTestLiftoffDebugSideTableCallTest {
    pub unsafe fn test_body(&self) {
        rt::object!(env = LiftoffCompileEnvironment::construct());
        rt::scoped!(unique_ptr<DebugSideTable, default_delete<DebugSideTable>>, debug_side_table = env.generate_debug_side_table(initializer_list::of(&[WASM_I32.to_value_type()]), initializer_list::of(&[WASM_I32.to_value_type()]), initializer_list::of(&[EXPR_LOCAL_GET as u8, 0, EXPR_CALL_FUNCTION as u8, 0, EXPR_LOCAL_GET as u8, 0, EXPR_I32_ADD as u8]), Ptr::to(&mut rt::scoped(vector::<i32, allocator<i32>>::new()).0)));
        // function entry, local in register.
        // call, local spilled, stack empty.
        // OOL stack check, local spilled as before, stack empty.
        check_debug_side_table(
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list_initializer_list(
                    initializer_list::<DebugSideTableEntry>::of(
                        &rt::scoped([
                            DebugSideTableEntry::new_initializer_list(
                                1,
                                initializer_list::of(&[register(0, WASM_I32.to_value_type())]),
                            ),
                            DebugSideTableEntry::new_initializer_list(
                                1,
                                initializer_list::of(&[stack(0, WASM_I32.to_value_type())]),
                            ),
                            DebugSideTableEntry::new_initializer_list(1, initializer_list::new()),
                        ])
                        .0,
                    ),
                ))
                .0,
            ),
            debug_side_table.get(),
        );
    }
}

pub static LIFTOFF_INSPECTION_TEST_LIFTOFF_DEBUG_SIDE_TABLE_CALL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_liftoff_inspection_test_liftoff_debug_side_table_call_test_test_info() {
    *LIFTOFF_INSPECTION_TEST_LIFTOFF_DEBUG_SIDE_TABLE_CALL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LiftoffInspectionTest".p(), rt::zeroed!(allocator<i8>))).0), c"Liftoff_debug_side_table_call".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 320)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".p(), 320), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".p(), 320), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLiftoffInspectionTestLiftoffDebugSideTableCallTest>(TestFactoryImpl::<LiftoffInspectionTestLiftoffDebugSideTableCallTest>::new_liftoff_inspection_test_liftoff_debug_side_table_call_test())).0).release().cast())
    };
}

impl LiftoffInspectionTestLiftoffDebugSideTableCallTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LIFTOFF_INSPECTION_TEST_LIFTOFF_DEBUG_SIDE_TABLE_CALL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: LiftoffInspectionTestLiftoffDebugSideTableCallTestVtable {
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
pub struct LiftoffInspectionTestLiftoffDebugSideTableCallConstTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(LiftoffInspectionTestLiftoffDebugSideTableCallConstTest, base: WasmExecutionTestBase);

impl LiftoffInspectionTestLiftoffDebugSideTableCallConstTest {
    pub unsafe fn test_body(&self) {
        rt::object!(env = LiftoffCompileEnvironment::construct());
        let const_: i32 = 13;
        rt::scoped!(unique_ptr<DebugSideTable, default_delete<DebugSideTable>>, debug_side_table = env.generate_debug_side_table(initializer_list::of(&[WASM_I32.to_value_type()]), initializer_list::of(&[WASM_I32.to_value_type()]), initializer_list::of(&[EXPR_I32_CONST as u8, 13 & (1u8 << 7).wrapping_sub(1), EXPR_LOCAL_SET as u8, 0, EXPR_LOCAL_GET as u8, 0, EXPR_CALL_FUNCTION as u8, 0, EXPR_LOCAL_GET as u8, 0, EXPR_I32_ADD as u8]), Ptr::to(&mut rt::scoped(vector::<i32, allocator<i32>>::new()).0)));
        // function entry, local in register.
        // call, local is kConst.
        // OOL stack check, local spilled.
        check_debug_side_table(
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list_initializer_list(
                    initializer_list::<DebugSideTableEntry>::of(
                        &rt::scoped([
                            DebugSideTableEntry::new_initializer_list(
                                1,
                                initializer_list::of(&[register(0, WASM_I32.to_value_type())]),
                            ),
                            DebugSideTableEntry::new_initializer_list(
                                1,
                                initializer_list::of(&[constant(0, WASM_I32.to_value_type(), const_)]),
                            ),
                            DebugSideTableEntry::new_initializer_list(
                                1,
                                initializer_list::of(&[stack(0, WASM_I32.to_value_type())]),
                            ),
                        ])
                        .0,
                    ),
                ))
                .0,
            ),
            debug_side_table.get(),
        );
    }
}

pub static LIFTOFF_INSPECTION_TEST_LIFTOFF_DEBUG_SIDE_TABLE_CALL_CONST_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_liftoff_inspection_test_liftoff_debug_side_table_call_const_test_test_info() {
    *LIFTOFF_INSPECTION_TEST_LIFTOFF_DEBUG_SIDE_TABLE_CALL_CONST_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LiftoffInspectionTest".p(), rt::zeroed!(allocator<i8>))).0), c"Liftoff_debug_side_table_call_const".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 338)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".p(), 338), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".p(), 338), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLiftoffInspectionTestLiftoffDebugSideTableCallConstTest>(TestFactoryImpl::<LiftoffInspectionTestLiftoffDebugSideTableCallConstTest>::new_liftoff_inspection_test_liftoff_debug_side_table_call_const_test())).0).release().cast())
    };
}

impl LiftoffInspectionTestLiftoffDebugSideTableCallConstTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LIFTOFF_INSPECTION_TEST_LIFTOFF_DEBUG_SIDE_TABLE_CALL_CONST_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: LiftoffInspectionTestLiftoffDebugSideTableCallConstTestVtable {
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
pub struct LiftoffInspectionTestLiftoffDebugSideTableIndirectCallTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(LiftoffInspectionTestLiftoffDebugSideTableIndirectCallTest, base: WasmExecutionTestBase);

impl LiftoffInspectionTestLiftoffDebugSideTableIndirectCallTest {
    pub unsafe fn test_body(&self) {
        rt::object!(env = LiftoffCompileEnvironment::construct());
        let const_: i32 = 47;
        rt::scoped!(unique_ptr<DebugSideTable, default_delete<DebugSideTable>>, debug_side_table = env.generate_debug_side_table(initializer_list::of(&[WASM_I32.to_value_type()]), initializer_list::of(&[WASM_I32.to_value_type()]), initializer_list::of(&[EXPR_I32_CONST as u8, 47 & (1u8 << 7).wrapping_sub(1), EXPR_LOCAL_GET as u8, 0, EXPR_CALL_INDIRECT as u8, to_byte(0), 0, EXPR_LOCAL_GET as u8, 0, EXPR_I32_ADD as u8]), Ptr::to(&mut rt::scoped(vector::<i32, allocator<i32>>::new()).0)));
        // function entry, local in register.
        // indirect call, local spilled, stack empty.
        // OOL stack check, local still spilled.
        // OOL trap (invalid index), local 0 and stack slot 2 are in
        // registers.
        // OOL trap (null func), stack unmodified.
        // OOL trap (sig mismatch), stack unmodified.
        rt::temp!(t, [DebugSideTableEntry; 6]);
        let a = t.p().cast::<DebugSideTableEntry>();
        let mut t_2: [EntryValue; 1] = [register(0, WASM_I32.to_value_type())];
        *a.m() = DebugSideTableEntry::new_initializer_list(1, initializer_list::<EntryValue>::of(t_2.p().raw()));
        let mut t_3: [EntryValue; 1] = [stack(0, WASM_I32.to_value_type())];
        *a.add(1).m() = DebugSideTableEntry::new_initializer_list(1, initializer_list::<EntryValue>::of(t_3.p().raw()));
        *a.add(2).m() = DebugSideTableEntry::new_initializer_list(1, initializer_list::new());
        let mut t_4: [EntryValue; 3] = [
            register(0, WASM_I32.to_value_type()),
            constant(1, WASM_I32.to_value_type(), const_),
            register(2, WASM_I32.to_value_type()),
        ];
        *a.add(3).m() = DebugSideTableEntry::new_initializer_list(3, initializer_list::<EntryValue>::of(t_4.p().raw()));
        *a.add(4).m() = DebugSideTableEntry::new_initializer_list(3, initializer_list::new());
        *a.add(5).m() = DebugSideTableEntry::new_initializer_list(3, initializer_list::new());
        rt::scoped!(vector<DebugSideTableEntry, allocator<DebugSideTableEntry>>, t_5 = vector::from_initializer_list_initializer_list(initializer_list::<DebugSideTableEntry>::of(t.live().raw())));
        check_debug_side_table(t_5.p(), debug_side_table.get());
    }
}

pub static LIFTOFF_INSPECTION_TEST_LIFTOFF_DEBUG_SIDE_TABLE_INDIRECT_CALL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_liftoff_inspection_test_liftoff_debug_side_table_indirect_call_test_test_info() {
    *LIFTOFF_INSPECTION_TEST_LIFTOFF_DEBUG_SIDE_TABLE_INDIRECT_CALL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LiftoffInspectionTest".p(), rt::zeroed!(allocator<i8>))).0), c"Liftoff_debug_side_table_indirect_call".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 358)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".p(), 358), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".p(), 358), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLiftoffInspectionTestLiftoffDebugSideTableIndirectCallTest>(TestFactoryImpl::<LiftoffInspectionTestLiftoffDebugSideTableIndirectCallTest>::new_liftoff_inspection_test_liftoff_debug_side_table_indirect_call_test())).0).release().cast())
    };
}

impl LiftoffInspectionTestLiftoffDebugSideTableIndirectCallTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LIFTOFF_INSPECTION_TEST_LIFTOFF_DEBUG_SIDE_TABLE_INDIRECT_CALL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: LiftoffInspectionTestLiftoffDebugSideTableIndirectCallTestVtable {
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
pub struct LiftoffInspectionTestLiftoffDebugSideTableLoopTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(LiftoffInspectionTestLiftoffDebugSideTableLoopTest, base: WasmExecutionTestBase);

impl LiftoffInspectionTestLiftoffDebugSideTableLoopTest {
    pub unsafe fn test_body(&self) {
        rt::object!(env = LiftoffCompileEnvironment::construct());
        let const_: i32 = 42;
        rt::scoped!(unique_ptr<DebugSideTable, default_delete<DebugSideTable>>, debug_side_table = env.generate_debug_side_table(initializer_list::of(&[WASM_I32.to_value_type()]), initializer_list::of(&[WASM_I32.to_value_type()]), initializer_list::of(&[EXPR_I32_CONST as u8, 42 & (1u8 << 7).wrapping_sub(1), EXPR_LOOP as u8, VOID_CODE, EXPR_LOCAL_GET as u8, 0, EXPR_BR_IF as u8, 0, EXPR_END as u8]), Ptr::to(&mut rt::scoped(vector::<i32, allocator<i32>>::new()).0)));
        // function entry, local in register.
        // OOL stack check, local spilled, stack empty.
        // OOL loop stack check, local still spilled, stack has {kConst}.
        check_debug_side_table(
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list_initializer_list(
                    initializer_list::<DebugSideTableEntry>::of(
                        &rt::scoped([
                            DebugSideTableEntry::new_initializer_list(
                                1,
                                initializer_list::of(&[register(0, WASM_I32.to_value_type())]),
                            ),
                            DebugSideTableEntry::new_initializer_list(
                                1,
                                initializer_list::of(&[stack(0, WASM_I32.to_value_type())]),
                            ),
                            DebugSideTableEntry::new_initializer_list(
                                2,
                                initializer_list::of(&[constant(1, WASM_I32.to_value_type(), const_)]),
                            ),
                        ])
                        .0,
                    ),
                ))
                .0,
            ),
            debug_side_table.get(),
        );
    }
}

pub static LIFTOFF_INSPECTION_TEST_LIFTOFF_DEBUG_SIDE_TABLE_LOOP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_liftoff_inspection_test_liftoff_debug_side_table_loop_test_test_info() {
    *LIFTOFF_INSPECTION_TEST_LIFTOFF_DEBUG_SIDE_TABLE_LOOP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LiftoffInspectionTest".p(), rt::zeroed!(allocator<i8>))).0), c"Liftoff_debug_side_table_loop".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 387)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".p(), 387), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".p(), 387), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLiftoffInspectionTestLiftoffDebugSideTableLoopTest>(TestFactoryImpl::<LiftoffInspectionTestLiftoffDebugSideTableLoopTest>::new_liftoff_inspection_test_liftoff_debug_side_table_loop_test())).0).release().cast())
    };
}

impl LiftoffInspectionTestLiftoffDebugSideTableLoopTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LIFTOFF_INSPECTION_TEST_LIFTOFF_DEBUG_SIDE_TABLE_LOOP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: LiftoffInspectionTestLiftoffDebugSideTableLoopTestVtable {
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
pub struct LiftoffInspectionTestLiftoffDebugSideTableTrapTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(LiftoffInspectionTestLiftoffDebugSideTableTrapTest, base: WasmExecutionTestBase);

impl LiftoffInspectionTestLiftoffDebugSideTableTrapTest {
    pub unsafe fn test_body(&self) {
        rt::object!(env = LiftoffCompileEnvironment::construct());
        rt::scoped!(unique_ptr<DebugSideTable, default_delete<DebugSideTable>>, debug_side_table = env.generate_debug_side_table(initializer_list::of(&[WASM_I32.to_value_type()]), initializer_list::of(&[WASM_I32.to_value_type(), WASM_I32.to_value_type()]), initializer_list::of(&[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_I32_DIV_S as u8]), Ptr::to(&mut rt::scoped(vector::<i32, allocator<i32>>::new()).0)));
        // function entry, locals in registers.
        // OOL stack check, local spilled, stack empty.
        // OOL trap (div by zero), locals are spilled because of
        // spill_div_registers on x64 and ia32.
        // OOL trap (div by zero), locals back in registers.
        // OOL trap (unrepresentable), stack as before.
        check_debug_side_table(
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list_initializer_list(
                    initializer_list::<DebugSideTableEntry>::of(
                        &rt::scoped([
                            DebugSideTableEntry::new_initializer_list(
                                2,
                                initializer_list::of(&[
                                    register(0, WASM_I32.to_value_type()),
                                    register(1, WASM_I32.to_value_type()),
                                ]),
                            ),
                            DebugSideTableEntry::new_initializer_list(
                                2,
                                initializer_list::of(&[
                                    stack(0, WASM_I32.to_value_type()),
                                    stack(1, WASM_I32.to_value_type()),
                                ]),
                            ),
                            DebugSideTableEntry::new_initializer_list(2, initializer_list::new()),
                            DebugSideTableEntry::new_initializer_list(2, initializer_list::new()),
                        ])
                        .0,
                    ),
                ))
                .0,
            ),
            debug_side_table.get(),
        );
    }
}

pub static LIFTOFF_INSPECTION_TEST_LIFTOFF_DEBUG_SIDE_TABLE_TRAP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_liftoff_inspection_test_liftoff_debug_side_table_trap_test_test_info() {
    *LIFTOFF_INSPECTION_TEST_LIFTOFF_DEBUG_SIDE_TABLE_TRAP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LiftoffInspectionTest".p(), rt::zeroed!(allocator<i8>))).0), c"Liftoff_debug_side_table_trap".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 405)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".p(), 405), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".p(), 405), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLiftoffInspectionTestLiftoffDebugSideTableTrapTest>(TestFactoryImpl::<LiftoffInspectionTestLiftoffDebugSideTableTrapTest>::new_liftoff_inspection_test_liftoff_debug_side_table_trap_test())).0).release().cast())
    };
}

impl LiftoffInspectionTestLiftoffDebugSideTableTrapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LIFTOFF_INSPECTION_TEST_LIFTOFF_DEBUG_SIDE_TABLE_TRAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: LiftoffInspectionTestLiftoffDebugSideTableTrapTestVtable {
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
pub struct LiftoffInspectionTestLiftoffBreakpointSimpleTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(LiftoffInspectionTestLiftoffBreakpointSimpleTest, base: WasmExecutionTestBase);

impl LiftoffInspectionTestLiftoffBreakpointSimpleTest {
    pub unsafe fn test_body(&self) {
        rt::object!(env = LiftoffCompileEnvironment::construct());
        // Set two breakpoints. At both locations, values are live in registers.
        rt::scoped!(unique_ptr<DebugSideTable, default_delete<DebugSideTable>>, debug_side_table = env.generate_debug_side_table(initializer_list::of(&[WASM_I32.to_value_type()]), initializer_list::of(&[WASM_I32.to_value_type(), WASM_I32.to_value_type()]), initializer_list::of(&[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_I32_ADD as u8]), Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::<i32>::of(&[/* break at beginning of function (first local.get) */ 1, /* break at i32.add */ 5]))).0)));
        // First break point, locals in registers.
        // Second break point, locals unchanged, two register stack values.
        // OOL stack check, locals spilled, stack empty.
        check_debug_side_table(
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list_initializer_list(
                    initializer_list::<DebugSideTableEntry>::of(
                        &rt::scoped([
                            DebugSideTableEntry::new_initializer_list(
                                2,
                                initializer_list::of(&[
                                    register(0, WASM_I32.to_value_type()),
                                    register(1, WASM_I32.to_value_type()),
                                ]),
                            ),
                            DebugSideTableEntry::new_initializer_list(
                                4,
                                initializer_list::of(&[
                                    register(2, WASM_I32.to_value_type()),
                                    register(3, WASM_I32.to_value_type()),
                                ]),
                            ),
                            DebugSideTableEntry::new_initializer_list(
                                2,
                                initializer_list::of(&[
                                    stack(0, WASM_I32.to_value_type()),
                                    stack(1, WASM_I32.to_value_type()),
                                ]),
                            ),
                        ])
                        .0,
                    ),
                ))
                .0,
            ),
            debug_side_table.get(),
        );
    }
}

pub static LIFTOFF_INSPECTION_TEST_LIFTOFF_BREAKPOINT_SIMPLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_liftoff_inspection_test_liftoff_breakpoint_simple_test_test_info() {
    *LIFTOFF_INSPECTION_TEST_LIFTOFF_BREAKPOINT_SIMPLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LiftoffInspectionTest".p(), rt::zeroed!(allocator<i8>))).0), c"Liftoff_breakpoint_simple".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 430)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".p(), 430), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".p(), 430), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLiftoffInspectionTestLiftoffBreakpointSimpleTest>(TestFactoryImpl::<LiftoffInspectionTestLiftoffBreakpointSimpleTest>::new_liftoff_inspection_test_liftoff_breakpoint_simple_test())).0).release().cast())
    };
}

impl LiftoffInspectionTestLiftoffBreakpointSimpleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LIFTOFF_INSPECTION_TEST_LIFTOFF_BREAKPOINT_SIMPLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: LiftoffInspectionTestLiftoffBreakpointSimpleTestVtable {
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
pub struct LiftoffInspectionTestLiftoffDebugSideTableCatchAllTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(LiftoffInspectionTestLiftoffDebugSideTableCatchAllTest, base: WasmExecutionTestBase);

impl LiftoffInspectionTestLiftoffDebugSideTableCatchAllTest {
    pub unsafe fn test_body(&self) {
        rt::object!(env = LiftoffCompileEnvironment::construct());
        let sigs = rt::room!(TestSignatures);
        let ex = env.builder().add_exception(TestSignatures::v_v()) as i32;
        let exception_type = WASM_ANY_REF.as_non_null().to_value_type();
        rt::scoped!(unique_ptr<DebugSideTable, default_delete<DebugSideTable>>, debug_side_table = env.generate_debug_side_table(initializer_list::new(), initializer_list::of(&[WASM_I32.to_value_type()]), initializer_list::of(&[
            EXPR_TRY as u8,
            WASM_I32_STATIC.p().value_type_code(),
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
        ]), Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::<i32>::of(&[/* Break at the end of the try block. */ 18]))).0)));
        // function entry.
        // throw.
        // breakpoint.
        check_debug_side_table(
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list_initializer_list(
                    initializer_list::<DebugSideTableEntry>::of(
                        &rt::scoped([
                            DebugSideTableEntry::new_initializer_list(
                                1,
                                initializer_list::of(&[register(0, WASM_I32.to_value_type())]),
                            ),
                            DebugSideTableEntry::new_initializer_list(
                                2,
                                initializer_list::of(&[
                                    stack(0, WASM_I32.to_value_type()),
                                    constant(1, WASM_I32.to_value_type(), 0),
                                ]),
                            ),
                            DebugSideTableEntry::new_initializer_list(
                                3,
                                initializer_list::of(&[
                                    register(1, exception_type),
                                    constant(2, WASM_I32.to_value_type(), 1),
                                ]),
                            ),
                            DebugSideTableEntry::new_initializer_list(1, initializer_list::new()),
                        ])
                        .0,
                    ),
                ))
                .0,
            ),
            debug_side_table.get(),
        );
    }
}

pub static LIFTOFF_INSPECTION_TEST_LIFTOFF_DEBUG_SIDE_TABLE_CATCH_ALL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_liftoff_inspection_test_liftoff_debug_side_table_catch_all_test_test_info() {
    *LIFTOFF_INSPECTION_TEST_LIFTOFF_DEBUG_SIDE_TABLE_CATCH_ALL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LiftoffInspectionTest".p(), rt::zeroed!(allocator<i8>))).0), c"Liftoff_debug_side_table_catch_all".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 452)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".p(), 452), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".p(), 452), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLiftoffInspectionTestLiftoffDebugSideTableCatchAllTest>(TestFactoryImpl::<LiftoffInspectionTestLiftoffDebugSideTableCatchAllTest>::new_liftoff_inspection_test_liftoff_debug_side_table_catch_all_test())).0).release().cast())
    };
}

impl LiftoffInspectionTestLiftoffDebugSideTableCatchAllTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LIFTOFF_INSPECTION_TEST_LIFTOFF_DEBUG_SIDE_TABLE_CATCH_ALL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: LiftoffInspectionTestLiftoffDebugSideTableCatchAllTestVtable {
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
pub struct LiftoffInspectionTestRegress1199526Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(LiftoffInspectionTestRegress1199526Test, base: WasmExecutionTestBase);

impl LiftoffInspectionTestRegress1199526Test {
    pub unsafe fn test_body(&self) {
        rt::object!(env = LiftoffCompileEnvironment::construct());
        let exception_type = WASM_ANY_REF.as_non_null().to_value_type();
        rt::scoped!(unique_ptr<DebugSideTable, default_delete<DebugSideTable>>, debug_side_table = env.generate_debug_side_table(initializer_list::new(), initializer_list::new(), initializer_list::of(&[EXPR_TRY as u8, VOID_CODE, EXPR_CALL_FUNCTION as u8, 0, EXPR_CATCH_ALL as u8, EXPR_LOOP as u8, VOID_CODE, EXPR_END as u8, EXPR_END as u8]), Ptr::to(&mut rt::scoped(vector::<i32, allocator<i32>>::new()).0)));
        // function entry.
        // break on entry.
        // function call.
        // loop stack check.
        check_debug_side_table(
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list_initializer_list(
                    initializer_list::<DebugSideTableEntry>::of(
                        &rt::scoped([
                            DebugSideTableEntry::new_initializer_list(0, initializer_list::new()),
                            DebugSideTableEntry::new_initializer_list(0, initializer_list::new()),
                            DebugSideTableEntry::new_initializer_list(0, initializer_list::new()),
                            DebugSideTableEntry::new_initializer_list(
                                1,
                                initializer_list::of(&[stack(0, exception_type)]),
                            ),
                        ])
                        .0,
                    ),
                ))
                .0,
            ),
            debug_side_table.get(),
        );
    }
}

pub static LIFTOFF_INSPECTION_TEST_REGRESS1199526_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_liftoff_inspection_test_regress1199526_test_test_info() {
    *LIFTOFF_INSPECTION_TEST_REGRESS1199526_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LiftoffInspectionTest".p(), rt::zeroed!(allocator<i8>))).0), c"Regress1199526".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 478)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".p(), 478), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/liftoff-inspection-unittest.cc".p(), 478), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLiftoffInspectionTestRegress1199526Test>(TestFactoryImpl::<LiftoffInspectionTestRegress1199526Test>::new_liftoff_inspection_test_regress1199526_test())).0).release().cast())
    };
}

impl LiftoffInspectionTestRegress1199526Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LIFTOFF_INSPECTION_TEST_REGRESS1199526_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: LiftoffInspectionTestRegress1199526TestVtable {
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
