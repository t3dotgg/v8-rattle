// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/run-wasm-wrappers-unittest.cc

use std::ptr;
use crate::builtin_definitions::builtin;
use crate::include::v8_isolate;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrRunWasmWrappersTestEagerWrapperReplacementTest,
    UniquePtrRunWasmWrappersTestJSToWasmWrapperGarbageCollectionTest, UniquePtrRunWasmWrappersTestWrapperBudgetTest,
    UniquePtrRunWasmWrappersTestWrapperReplacementIndirectExportTest,
    UniquePtrRunWasmWrappersTestWrapperReplacementTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::logging::{check, check_eq, check_eq_4, check_with_msg_2, cmp_eq_impl_i32, v8_fatal};
use crate::src::base::vector::{Vector, vector_of, vector_of_2};
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2, direct_handle_tagged};
use crate::src::heap::heap::DisableConservativeStackScanningScopeForTesting;
use crate::src::objects::casting::{cast, trusted_cast};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::heap_object::{HeapObject, is_code_heap_object};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::wasm::value_type::WASM_FUNC_REF;
use crate::src::wasm::wasm_constants::{EXTERNAL_TABLE, GENERIC_WRAPPER_BUDGET};
use crate::src::wasm::wasm_export_wrapper_cache::WasmExportWrapperCache;
use crate::src::wasm::wasm_module::AddressType;
use crate::src::wasm::wasm_module_builder::{WasmModuleBuilder, ZoneBuffer};
use crate::src::wasm::wasm_objects::{
    WasmExportedFunction, WasmExportedFunctionData, WasmFuncRef, WasmInstanceObject, WasmInternalFunction,
    WasmTableObject,
};
use crate::src::wasm::wasm_opcodes::{EXPR_END, EXPR_I32_ADD, EXPR_I32_CONST, EXPR_I32_MUL, EXPR_LOCAL_GET};
use crate::src::wasm::wasm_result::ErrorThrower;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::common::wasm::wasm_module_runner::{compile_and_instantiate_for_testing, get_exported_function};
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

impl WasmExportWrapperCache {
    /// Defined in test/unittests/wasm/run-wasm-wrappers-unittest.cc to not bloat
    /// shipping binaries.
    pub unsafe fn count_wrappers_for_testing(isolate: Ptr<Isolate>) -> i32 {
        let mut num_wrappers: i32 = 0;
        let wrappers = isolate.heap_mut().js_to_wasm_wrappers();
        let wrappers_length = *Ptr::to(&mut TrustedFixedArrayBase::ulength(&wrappers)).value_move();
        let mut i = Self::RESERVED_SLOTS as u32;
        while i < wrappers_length {
            'next: {
                // Each entry consists of two array slots, for key and value:
                // If the key is Smi(UNUSED), then the value is also Smi(UNUSED).
                // Otherwise the key is Smi(hash) for a non-negative "hash" (sig index),
                // and the value is either a weak Code reference or cleared.
                let key = wrappers.get(i);
                check!(key.base.is_smi(), c"key.IsSmi()");
                let value = wrappers.get(i + 1);
                if value.base.is_smi() {
                    let _cmp = key.base.to_smi().value() == Self::UNUSED;
                    rt::check!(_cmp, v8_fatal, c"key.ToSmi().value() == kUnused");
                    let _cmp = value.base.to_smi().value() == Self::UNUSED;
                    rt::check!(_cmp, v8_fatal, c"value.ToSmi().value() == kUnused");
                    break 'next;
                }
                if value.base.is_cleared_weak() {
                    break 'next;
                }
                check!(value.base.is_weak_weak(), c"value.IsWeak()");
                let obj = value.base.get_heap_object_assume_weak_weak();
                check!(is_code_heap_object(obj), c"IsCode(obj)");
                let code = trusted_cast::<Code, HeapObject, _, Tagged<Code>>(obj);
                let _cmp = matches!(code.kind(), CodeKind::JS_TO_WASM_FUNCTION);
                rt::check!(_cmp, v8_fatal, c"CodeKind::JS_TO_WASM_FUNCTION == code->kind()");
                num_wrappers = num_wrappers.wrapping_add(1);
            }
            i = i.wrapping_add(Self::SLOTS_PER_ENTRY as u32);
        }
        num_wrappers
    }
}

pub unsafe fn compile_module(
    zone: Ptr<Zone>,
    isolate: Ptr<Isolate>,
    builder: Ptr<WasmModuleBuilder>,
) -> DirectHandle<WasmInstanceObject> {
    let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE);
    builder.write_to(buffer.p());
    rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(isolate, c"CompileAndRunWasmModule".p()));
    let maybe_instance = compile_and_instantiate_for_testing(isolate, thrower.p(), vector_of(buffer.p()).to_vector());
    check_with_msg_2!(!thrower.error(), thrower.error_msg());
    maybe_instance.to_handle_checked()
}

pub unsafe fn is_generic(wrapper: Tagged<Code>) -> bool {
    wrapper.is_builtin() && wrapper.builtin_id() == builtin::JSToWasmWrapper
}

pub unsafe fn is_specific(wrapper: Tagged<Code>) -> bool { matches!(wrapper.kind(), CodeKind::JS_TO_WASM_FUNCTION) }

pub unsafe fn smi_handle(isolate: Ptr<Isolate>, value: i32) -> DirectHandle<Object, Handle<Object>> {
    DirectHandle::<Object, Handle<Object>>::with_object_object(
        TaggedObject::from_tagged_impl(Smi::from_int(value).base),
        isolate,
    )
}

pub unsafe fn smi_call(
    isolate: Ptr<Isolate>,
    exported_function: DirectHandle<WasmExportedFunction>,
    args: Vector<DirectHandle<Object, Handle<Object>>>,
    expected_result: i32,
) {
    let receiver = DirectHandle::<Object, Handle<Object>>::from_handle_undefined(isolate.factory().undefined_value());
    let result = DirectHandle::<Object, Handle<Object>>::from_handle(
        Execution::call(
            isolate,
            DirectHandle::from_direct_handle_wasm_exported_function(exported_function),
            receiver,
            args,
        )
        .to_handle_checked_2(),
    );
    check!(is_smi_object(result.deref_object()), c"IsSmi(*result)");
    check_eq!(expected_result, Smi::to_int(result.deref_object()), c"expected_result == Smi::ToInt(*result)");
}

pub unsafe fn cleanup() {
    // By sending a low memory notifications, we will try hard to collect all
    // garbage and will therefore also invoke all weak callbacks of actually
    // unreachable persistent handles.
    let isolate = WasmExecutionTestBase::init_isolate_once();
    isolate.cast::<v8_isolate::Isolate>().low_memory_notification();
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmWrappersTestWrapperBudgetTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmWrappersTestWrapperBudgetTest, base: WasmExecutionTestBase);

impl RunWasmWrappersTestWrapperBudgetTest {
    pub unsafe fn test_body(&self) {
        {
            // This test assumes use of the generic wrapper.
            rt::object!(
                use_wasm_generic_wrapper = FlagScope::<bool>::construct(V8_FLAGS.p().wasm_generic_wrapper.p(), true)
            );
            // Initialize the environment and create a module builder.
            rt::object!(allocator = AccountingAllocator::construct());
            rt::object!(zone = Zone::construct(allocator, c"TestBody".p()));
            let isolate = WasmExecutionTestBase::init_isolate_once();
            let _scope = rt::scoped(HandleScope::new(isolate));
            let builder = zone.make_wasm_module_builder(zone);
            // Define the Wasm function.
            let sigs = rt::room!(TestSignatures);
            let f = builder.add_function(TestSignatures::i_ii());
            f.builder().add_export(string_view::of(c"main"), f);
            f.emit_code(initializer_list::of(&[
                EXPR_LOCAL_GET as u8,
                0,
                EXPR_LOCAL_GET as u8,
                1,
                EXPR_I32_MUL as u8,
                EXPR_END as u8,
            ]));
            // Compile the module.
            let instance = compile_module(zone, isolate, builder);
            // Get the exported function and the function data.
            let main_export = get_exported_function(isolate, instance, c"main".p()).to_handle_checked();
            let main_function_data = <DirectHandle<WasmExportedFunctionData>>::with_object(
                main_export.shared().wasm_exported_function_data(),
                isolate,
            );
            // Check that the generic-wrapper budget has initially a value of
            // GENERIC_WRAPPER_BUDGET.
            let _cmp =
                cmp_eq_impl_i32(Smi::to_int(main_function_data.wrapper_budget().value()), GENERIC_WRAPPER_BUDGET);
            rt::check!(
                _cmp,
                v8_fatal,
                c"Smi::ToInt(main_function_data->wrapper_budget()->value()) == kGenericWrapperBudget"
            );
            const { assert!(GENERIC_WRAPPER_BUDGET > 0) };
            // Call the exported Wasm function.
            let mut params: [DirectHandle<Object, Handle<Object>>; 2] =
                [smi_handle(isolate, 6), smi_handle(isolate, 7)];
            smi_call(isolate, main_export, vector_of_2(params.p()).to_vector(), 42);
            // Check that the budget has now a value of (GENERIC_WRAPPER_BUDGET - 1).
            check_eq_4!(
                Smi::to_int(main_function_data.wrapper_budget().value()),
                GENERIC_WRAPPER_BUDGET - 1,
                c"Smi::ToInt(main_function_data->wrapper_budget()->value()) == kGenericWrapperBudget - 1"
            );
        }
        cleanup();
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmWrappersTest".p(), rt::zeroed!(allocator<i8>))).0), c"WrapperBudget".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-wrappers-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 104)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-wrappers-unittest.cc".p(), 104), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-wrappers-unittest.cc".p(), 104), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmWrappersTestWrapperBudgetTest>(TestFactoryImpl::<RunWasmWrappersTestWrapperBudgetTest>::new_run_wasm_wrappers_test_wrapper_budget_test())).0).release().cast())
    };
}

impl RunWasmWrappersTestWrapperBudgetTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_WRAPPERS_TEST_WRAPPER_BUDGET_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmWrappersTestWrapperBudgetTestVtable {
    pub destroy: unsafe fn(*mut RunWasmWrappersTestWrapperBudgetTest),
    pub delete: unsafe fn(*mut RunWasmWrappersTestWrapperBudgetTest),
    pub set_up: unsafe fn(*mut RunWasmWrappersTestWrapperBudgetTest),
    pub tear_down: unsafe fn(*mut RunWasmWrappersTestWrapperBudgetTest),
    pub test_body: unsafe fn(*mut RunWasmWrappersTestWrapperBudgetTest),
    pub setup: unsafe fn(*mut RunWasmWrappersTestWrapperBudgetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_WRAPPERS_TEST_WRAPPER_BUDGET_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmWrappersTestWrapperBudgetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmWrappersTestWrapperBudgetTestVtable {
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
pub struct RunWasmWrappersTestWrapperReplacementTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmWrappersTestWrapperReplacementTest, base: WasmExecutionTestBase);

impl RunWasmWrappersTestWrapperReplacementTest {
    pub unsafe fn test_body(&self) {
        {
            // This test assumes use of the generic wrapper.
            rt::object!(
                use_wasm_generic_wrapper = FlagScope::<bool>::construct(V8_FLAGS.p().wasm_generic_wrapper.p(), true)
            );
            // Initialize the environment and create a module builder.
            rt::object!(allocator = AccountingAllocator::construct());
            rt::object!(zone = Zone::construct(allocator, c"TestBody".p()));
            let isolate = WasmExecutionTestBase::init_isolate_once();
            let _scope = rt::scoped(HandleScope::new(isolate));
            let builder = zone.make_wasm_module_builder(zone);
            // Define the Wasm function.
            let sigs = rt::room!(TestSignatures);
            let f = builder.add_function(TestSignatures::i_i());
            f.builder().add_export(string_view::of(c"main"), f);
            f.emit_code(initializer_list::of(&[EXPR_LOCAL_GET as u8, 0, EXPR_END as u8]));
            // Compile the module.
            let instance = compile_module(zone, isolate, builder);
            // Get the exported function and the function data.
            let main_export = get_exported_function(isolate, instance, c"main".p()).to_handle_checked();
            let main_function_data = <DirectHandle<WasmExportedFunctionData>>::with_object(
                main_export.shared().wasm_exported_function_data(),
                isolate,
            );
            // Check that the generic-wrapper budget has initially a value of
            // GENERIC_WRAPPER_BUDGET.
            let _cmp =
                cmp_eq_impl_i32(Smi::to_int(main_function_data.wrapper_budget().value()), GENERIC_WRAPPER_BUDGET);
            rt::check!(
                _cmp,
                v8_fatal,
                c"Smi::ToInt(main_function_data->wrapper_budget()->value()) == kGenericWrapperBudget"
            );
            const { assert!(GENERIC_WRAPPER_BUDGET > 0) };
            // Set the generic-wrapper budget to a value that allows for a few
            // more calls through the generic wrapper.
            let remaining_budget: i32 = 2;
            main_function_data.wrapper_budget().set_value(
                TaggedObject::from_tagged_impl(Smi::from_int(remaining_budget).base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            // Call the exported Wasm function as many times as required to almost
            // exhaust the remaining budget for using the generic wrapper.
            let mut wrapper_before_call = <DirectHandle<Code>>::new();
            let mut i = remaining_budget;
            while i > 0 {
                {
                    // Verify that the wrapper to be used is the generic one.
                    wrapper_before_call = direct_handle_tagged::<Code, _, Handle_2<Code>>(
                        main_export.code(IsolateForSandbox::from_isolate(isolate)),
                        isolate,
                    );
                    check!(is_generic(wrapper_before_call.deref()), c"IsGeneric(*wrapper_before_call)");
                    // Call the function.
                    let mut params: [DirectHandle<Object, Handle<Object>>; 1] = [smi_handle(isolate, i)];
                    smi_call(isolate, main_export, vector_of_2(params.p()).to_vector(), i);
                    // Verify that the budget has now a value of (i - 1).
                    check_eq!(
                        Smi::to_int(main_function_data.wrapper_budget().value()),
                        i - 1,
                        c"Smi::ToInt(main_function_data->wrapper_budget()->value()) == i - 1"
                    );
                }
                i -= 1;
            }
            // Get the wrapper-code object after the wrapper replacement.
            let wrapper_after_call = main_export.code(IsolateForSandbox::from_isolate(isolate));
            // Verify that the budget has been exhausted.
            check_eq!(
                Smi::to_int(main_function_data.wrapper_budget().value()),
                0,
                c"Smi::ToInt(main_function_data->wrapper_budget()->value()) == 0"
            );
            // Verify that the wrapper-code object has changed and the wrapper is now a
            // specific one.
            // TODO(saelo): here we have to use full pointer comparison while not all
            // Code objects have been moved into trusted space.
            check!(
                !wrapper_after_call.base.base.safe_equals(wrapper_before_call.deref().base.base),
                c"!wrapper_after_call.SafeEquals(*wrapper_before_call)"
            );
            check!(is_specific(wrapper_after_call), c"IsSpecific(wrapper_after_call)");
        }
        cleanup();
    }
}

pub static RUN_WASM_WRAPPERS_TEST_WRAPPER_REPLACEMENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_wrappers_test_wrapper_replacement_test_test_info() {
    *RUN_WASM_WRAPPERS_TEST_WRAPPER_REPLACEMENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmWrappersTest".p(), rt::zeroed!(allocator<i8>))).0), c"WrapperReplacement".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-wrappers-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 152)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-wrappers-unittest.cc".p(), 152), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-wrappers-unittest.cc".p(), 152), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmWrappersTestWrapperReplacementTest>(TestFactoryImpl::<RunWasmWrappersTestWrapperReplacementTest>::new_run_wasm_wrappers_test_wrapper_replacement_test())).0).release().cast())
    };
}

impl RunWasmWrappersTestWrapperReplacementTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_WRAPPERS_TEST_WRAPPER_REPLACEMENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmWrappersTestWrapperReplacementTestVtable {
    pub destroy: unsafe fn(*mut RunWasmWrappersTestWrapperReplacementTest),
    pub delete: unsafe fn(*mut RunWasmWrappersTestWrapperReplacementTest),
    pub set_up: unsafe fn(*mut RunWasmWrappersTestWrapperReplacementTest),
    pub tear_down: unsafe fn(*mut RunWasmWrappersTestWrapperReplacementTest),
    pub test_body: unsafe fn(*mut RunWasmWrappersTestWrapperReplacementTest),
    pub setup: unsafe fn(*mut RunWasmWrappersTestWrapperReplacementTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_WRAPPERS_TEST_WRAPPER_REPLACEMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmWrappersTestWrapperReplacementTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmWrappersTestWrapperReplacementTestVtable {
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
pub struct RunWasmWrappersTestEagerWrapperReplacementTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmWrappersTestEagerWrapperReplacementTest, base: WasmExecutionTestBase);

impl RunWasmWrappersTestEagerWrapperReplacementTest {
    pub unsafe fn test_body(&self) {
        {
            // This test assumes use of the generic wrapper.
            rt::object!(
                use_wasm_generic_wrapper = FlagScope::<bool>::construct(V8_FLAGS.p().wasm_generic_wrapper.p(), true)
            );
            // Initialize the environment and create a module builder.
            rt::object!(allocator = AccountingAllocator::construct());
            rt::object!(zone = Zone::construct(allocator, c"TestBody".p()));
            let isolate = WasmExecutionTestBase::init_isolate_once();
            let _scope = rt::scoped(HandleScope::new(isolate));
            let builder = zone.make_wasm_module_builder(zone);
            // Define three Wasm functions.
            // Two of these functions (add and mult) will share the same signature,
            // while the other one (id) won't.
            let sigs = rt::room!(TestSignatures);
            let add = builder.add_function(TestSignatures::i_ii());
            add.builder().add_export(string_view::of(c"add"), add);
            add.emit_code(initializer_list::of(&[
                EXPR_LOCAL_GET as u8,
                0,
                EXPR_LOCAL_GET as u8,
                1,
                EXPR_I32_ADD as u8,
                EXPR_END as u8,
            ]));
            let mult = builder.add_function(TestSignatures::i_ii());
            mult.builder().add_export(string_view::of(c"mult"), mult);
            mult.emit_code(initializer_list::of(&[
                EXPR_LOCAL_GET as u8,
                0,
                EXPR_LOCAL_GET as u8,
                1,
                EXPR_I32_MUL as u8,
                EXPR_END as u8,
            ]));
            let id = builder.add_function(TestSignatures::i_i());
            id.builder().add_export(string_view::of(c"id"), id);
            id.emit_code(initializer_list::of(&[EXPR_LOCAL_GET as u8, 0, EXPR_END as u8]));
            // Compile the module.
            let instance = compile_module(zone, isolate, builder);
            // Get the exported functions.
            let add_export = get_exported_function(isolate, instance, c"add".p()).to_handle_checked();
            let mult_export = get_exported_function(isolate, instance, c"mult".p()).to_handle_checked();
            let id_export = get_exported_function(isolate, instance, c"id".p()).to_handle_checked();
            // Get the function data for all exported functions.
            let add_function_data = <DirectHandle<WasmExportedFunctionData>>::with_object(
                add_export.shared().wasm_exported_function_data(),
                isolate,
            );
            let mult_function_data = <DirectHandle<WasmExportedFunctionData>>::with_object(
                mult_export.shared().wasm_exported_function_data(),
                isolate,
            );
            let id_function_data = <DirectHandle<WasmExportedFunctionData>>::with_object(
                id_export.shared().wasm_exported_function_data(),
                isolate,
            );
            // Set the remaining generic-wrapper budget for add to 1,
            // so that the next call to it will cause the function to tier up.
            add_function_data.wrapper_budget().set_value(
                TaggedObject::from_tagged_impl(Smi::from_int(1).base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            // Verify that the generic-wrapper budgets for all functions are correct.
            check_eq!(
                Smi::to_int(add_function_data.wrapper_budget().value()),
                1,
                c"Smi::ToInt(add_function_data->wrapper_budget()->value()) == 1"
            );
            let _cmp =
                cmp_eq_impl_i32(Smi::to_int(mult_function_data.wrapper_budget().value()), GENERIC_WRAPPER_BUDGET);
            rt::check!(
                _cmp,
                v8_fatal,
                c"Smi::ToInt(mult_function_data->wrapper_budget()->value()) == kGenericWrapperBudget"
            );
            let _cmp = cmp_eq_impl_i32(Smi::to_int(id_function_data.wrapper_budget().value()), GENERIC_WRAPPER_BUDGET);
            rt::check!(
                _cmp,
                v8_fatal,
                c"Smi::ToInt(id_function_data->wrapper_budget()->value()) == kGenericWrapperBudget"
            );
            // Verify that all functions are set to use the generic wrapper.
            check!(
                is_generic(add_export.code(IsolateForSandbox::from_isolate(isolate))),
                c"IsGeneric(add_export->code(isolate))"
            );
            check!(
                is_generic(mult_export.code(IsolateForSandbox::from_isolate(isolate))),
                c"IsGeneric(mult_export->code(isolate))"
            );
            check!(
                is_generic(id_export.code(IsolateForSandbox::from_isolate(isolate))),
                c"IsGeneric(id_export->code(isolate))"
            );
            // Call the add function to trigger the tier up.
            {
                let mut params: [DirectHandle<Object, Handle<Object>>; 2] =
                    [smi_handle(isolate, 10), smi_handle(isolate, 11)];
                smi_call(isolate, add_export, vector_of_2(params.p()).to_vector(), 21);
                // Verify that the generic-wrapper budgets for all functions are correct.
                check_eq!(
                    Smi::to_int(add_function_data.wrapper_budget().value()),
                    0,
                    c"Smi::ToInt(add_function_data->wrapper_budget()->value()) == 0"
                );
                let _cmp =
                    cmp_eq_impl_i32(Smi::to_int(mult_function_data.wrapper_budget().value()), GENERIC_WRAPPER_BUDGET);
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"Smi::ToInt(mult_function_data->wrapper_budget()->value()) == kGenericWrapperBudget"
                );
                let _cmp =
                    cmp_eq_impl_i32(Smi::to_int(id_function_data.wrapper_budget().value()), GENERIC_WRAPPER_BUDGET);
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"Smi::ToInt(id_function_data->wrapper_budget()->value()) == kGenericWrapperBudget"
                );
                // Verify that the tier-up of the add function replaced the wrapper
                // for both the add and the mult functions, but not the id function.
                check!(
                    is_specific(add_export.code(IsolateForSandbox::from_isolate(isolate))),
                    c"IsSpecific(add_export->code(isolate))"
                );
                check!(
                    is_specific(mult_export.code(IsolateForSandbox::from_isolate(isolate))),
                    c"IsSpecific(mult_export->code(isolate))"
                );
                check!(
                    is_generic(id_export.code(IsolateForSandbox::from_isolate(isolate))),
                    c"IsGeneric(id_export->code(isolate))"
                );
            }
            // Call the mult function to verify that the compiled wrapper is used.
            {
                let mut params: [DirectHandle<Object, Handle<Object>>; 2] =
                    [smi_handle(isolate, 6), smi_handle(isolate, 7)];
                smi_call(isolate, mult_export, vector_of_2(params.p()).to_vector(), 42);
                // Verify that mult's budget is still intact, which means that the call
                // didn't go through the generic wrapper.
                let _cmp =
                    cmp_eq_impl_i32(Smi::to_int(mult_function_data.wrapper_budget().value()), GENERIC_WRAPPER_BUDGET);
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"Smi::ToInt(mult_function_data->wrapper_budget()->value()) == kGenericWrapperBudget"
                );
            }
            // Call the id function to verify that the generic wrapper is used.
            let mut params: [DirectHandle<Object, Handle<Object>>; 1] = [smi_handle(isolate, 6)];
            smi_call(isolate, id_export, vector_of_2(params.p()).to_vector(), 6);
            // Verify that id's budget decreased by 1, which means that the call
            // used the generic wrapper.
            check_eq_4!(
                Smi::to_int(id_function_data.wrapper_budget().value()),
                GENERIC_WRAPPER_BUDGET - 1,
                c"Smi::ToInt(id_function_data->wrapper_budget()->value()) == kGenericWrapperBudget - 1"
            );
        }
        cleanup();
    }
}

pub static RUN_WASM_WRAPPERS_TEST_EAGER_WRAPPER_REPLACEMENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_wrappers_test_eager_wrapper_replacement_test_test_info() {
    *RUN_WASM_WRAPPERS_TEST_EAGER_WRAPPER_REPLACEMENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmWrappersTest".p(), rt::zeroed!(allocator<i8>))).0), c"EagerWrapperReplacement".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-wrappers-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 226)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-wrappers-unittest.cc".p(), 226), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-wrappers-unittest.cc".p(), 226), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmWrappersTestEagerWrapperReplacementTest>(TestFactoryImpl::<RunWasmWrappersTestEagerWrapperReplacementTest>::new_run_wasm_wrappers_test_eager_wrapper_replacement_test())).0).release().cast())
    };
}

impl RunWasmWrappersTestEagerWrapperReplacementTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_WRAPPERS_TEST_EAGER_WRAPPER_REPLACEMENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmWrappersTestEagerWrapperReplacementTestVtable {
    pub destroy: unsafe fn(*mut RunWasmWrappersTestEagerWrapperReplacementTest),
    pub delete: unsafe fn(*mut RunWasmWrappersTestEagerWrapperReplacementTest),
    pub set_up: unsafe fn(*mut RunWasmWrappersTestEagerWrapperReplacementTest),
    pub tear_down: unsafe fn(*mut RunWasmWrappersTestEagerWrapperReplacementTest),
    pub test_body: unsafe fn(*mut RunWasmWrappersTestEagerWrapperReplacementTest),
    pub setup: unsafe fn(*mut RunWasmWrappersTestEagerWrapperReplacementTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_WRAPPERS_TEST_EAGER_WRAPPER_REPLACEMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmWrappersTestEagerWrapperReplacementTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmWrappersTestEagerWrapperReplacementTestVtable {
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
pub struct RunWasmWrappersTestWrapperReplacementIndirectExportTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmWrappersTestWrapperReplacementIndirectExportTest, base: WasmExecutionTestBase);

impl RunWasmWrappersTestWrapperReplacementIndirectExportTest {
    pub unsafe fn test_body(&self) {
        {
            // This test assumes use of the generic wrapper.
            rt::object!(
                use_wasm_generic_wrapper = FlagScope::<bool>::construct(V8_FLAGS.p().wasm_generic_wrapper.p(), true)
            );
            // Initialize the environment and create a module builder.
            rt::object!(allocator = AccountingAllocator::construct());
            rt::object!(zone = Zone::construct(allocator, c"TestBody".p()));
            let isolate = WasmExecutionTestBase::init_isolate_once();
            let _scope = rt::scoped(HandleScope::new(isolate));
            let builder = zone.make_wasm_module_builder(zone);
            // Define a Wasm function, but do not add it to the exports.
            let sigs = rt::room!(TestSignatures);
            let f = builder.add_function(TestSignatures::i_i());
            f.emit_code(initializer_list::of(&[EXPR_LOCAL_GET as u8, 0, EXPR_END as u8]));
            let function_index = f.func_index();
            // Export a table of indirect functions.
            let table_size: u32 = 2;
            let table_index = builder.add_table_with_max_size(
                WASM_FUNC_REF.to_value_type(),
                table_size,
                table_size,
                AddressType::I32,
            );
            builder.add_export_import_export_kind_code(string_view::of(c"exported_table"), EXTERNAL_TABLE, 0);
            // Point from the exported table to the Wasm function.
            builder.set_indirect_function(table_index, 0, function_index);
            // Compile the module.
            let instance = compile_module(zone, isolate, builder);
            // Get the exported table.
            let table = <DirectHandle<WasmTableObject>>::with_object(
                cast::<WasmTableObject, Object, _, Tagged<WasmTableObject>>(
                    instance.trusted_data(IsolateForSandbox::from_isolate(isolate)).tables().get(table_index),
                ),
                isolate,
            );
            // Get the Wasm function through the exported table.
            let func_ref = cast::<WasmFuncRef, Object, _, DirectHandle<WasmFuncRef>>(WasmTableObject::get(
                isolate,
                table,
                function_index,
            ));
            let internal_function = <DirectHandle<WasmInternalFunction>>::with_object(
                func_ref.internal(IsolateForSandbox::from_isolate(isolate)),
                isolate,
            );
            let indirect_function = cast::<WasmExportedFunction, JSFunction, _, DirectHandle<WasmExportedFunction>>(
                WasmInternalFunction::get_or_create_external(internal_function),
            );
            // Get the function data.
            let indirect_function_data = <DirectHandle<WasmExportedFunctionData>>::with_object(
                indirect_function.shared().wasm_exported_function_data(),
                isolate,
            );
            // Verify that the generic-wrapper budget has initially a value of
            // GENERIC_WRAPPER_BUDGET and the wrapper to be used for calls to the
            // indirect function is the generic one.
            check!(
                is_generic(indirect_function.code(IsolateForSandbox::from_isolate(isolate))),
                c"IsGeneric(indirect_function->code(isolate))"
            );
            check!(
                Smi::to_int(indirect_function_data.wrapper_budget().value()) as u32 == GENERIC_WRAPPER_BUDGET,
                c"Smi::ToInt(indirect_function_data->wrapper_budget()->value()) == kGenericWrapperBudget"
            );
            // Set the remaining generic-wrapper budget for the indirect function to 1,
            // so that the next call to it will cause the function to tier up.
            indirect_function_data.wrapper_budget().set_value(
                TaggedObject::from_tagged_impl(Smi::from_int(1).base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            // Call the Wasm function.
            let mut params: [DirectHandle<Object, Handle<Object>>; 1] = [smi_handle(isolate, 6)];
            smi_call(isolate, indirect_function, vector_of_2(params.p()).to_vector(), 6);
            // Verify that the budget is now exhausted and the generic wrapper has been
            // replaced by a specific one.
            check_eq!(
                Smi::to_int(indirect_function_data.wrapper_budget().value()),
                0,
                c"Smi::ToInt(indirect_function_data->wrapper_budget()->value()) == 0"
            );
            check!(
                is_specific(indirect_function.code(IsolateForSandbox::from_isolate(isolate))),
                c"IsSpecific(indirect_function->code(isolate))"
            );
        }
        cleanup();
    }
}

pub static RUN_WASM_WRAPPERS_TEST_WRAPPER_REPLACEMENT_INDIRECT_EXPORT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_wrappers_test_wrapper_replacement_indirect_export_test_test_info() {
    *RUN_WASM_WRAPPERS_TEST_WRAPPER_REPLACEMENT_INDIRECT_EXPORT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmWrappersTest".p(), rt::zeroed!(allocator<i8>))).0), c"WrapperReplacement_IndirectExport".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-wrappers-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 335)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-wrappers-unittest.cc".p(), 335), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-wrappers-unittest.cc".p(), 335), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmWrappersTestWrapperReplacementIndirectExportTest>(TestFactoryImpl::<RunWasmWrappersTestWrapperReplacementIndirectExportTest>::new_run_wasm_wrappers_test_wrapper_replacement_indirect_export_test())).0).release().cast())
    };
}

impl RunWasmWrappersTestWrapperReplacementIndirectExportTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_WRAPPERS_TEST_WRAPPER_REPLACEMENT_INDIRECT_EXPORT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmWrappersTestWrapperReplacementIndirectExportTestVtable {
    pub destroy: unsafe fn(*mut RunWasmWrappersTestWrapperReplacementIndirectExportTest),
    pub delete: unsafe fn(*mut RunWasmWrappersTestWrapperReplacementIndirectExportTest),
    pub set_up: unsafe fn(*mut RunWasmWrappersTestWrapperReplacementIndirectExportTest),
    pub tear_down: unsafe fn(*mut RunWasmWrappersTestWrapperReplacementIndirectExportTest),
    pub test_body: unsafe fn(*mut RunWasmWrappersTestWrapperReplacementIndirectExportTest),
    pub setup:
        unsafe fn(*mut RunWasmWrappersTestWrapperReplacementIndirectExportTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_WRAPPERS_TEST_WRAPPER_REPLACEMENT_INDIRECT_EXPORT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmWrappersTestWrapperReplacementIndirectExportTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmWrappersTestWrapperReplacementIndirectExportTestVtable {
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
pub struct RunWasmWrappersTestJSToWasmWrapperGarbageCollectionTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmWrappersTestJSToWasmWrapperGarbageCollectionTest, base: WasmExecutionTestBase);

impl RunWasmWrappersTestJSToWasmWrapperGarbageCollectionTest {
    pub unsafe fn test_body(&self) {
        let isolate = WasmExecutionTestBase::init_isolate_once();
        {
            // Initialize the environment and create a module builder.
            rt::object!(allocator = AccountingAllocator::construct());
            rt::object!(zone = Zone::construct(allocator, c"TestBody".p()));
            let _scope = rt::scoped(HandleScope::new(isolate));
            rt::object!(builder = WasmModuleBuilder::construct(zone));
            // Define an exported Wasm function.
            let sigs = rt::room!(TestSignatures);
            let f = builder.add_function(TestSignatures::i_v());
            builder.add_export(string_view::of(c"main"), f);
            f.emit_code(initializer_list::of(&[EXPR_I32_CONST as u8, 1 & (1u8 << 7).wrapping_sub(1), EXPR_END as u8]));
            // Before compilation there should be no compiled wrappers.
            check_eq!(
                0,
                WasmExportWrapperCache::count_wrappers_for_testing(isolate),
                c"0 == WasmExportWrapperCache::CountWrappersForTesting(isolate)"
            );
            // Compile the module.
            let instance = compile_module(zone, isolate, builder);
            // If the generic wrapper is disabled, this should have compiled a wrapper.
            check_eq!(
                (if V8_FLAGS.wasm_generic_wrapper.to_value() { 0 } else { 1 }),
                WasmExportWrapperCache::count_wrappers_for_testing(isolate),
                c"v8_flags.wasm_generic_wrapper ? 0 : 1 == WasmExportWrapperCache::CountWrappersForTesting(isolate)"
            );
            // Get the exported function and the function data.
            let main_function = get_exported_function(isolate, instance, c"main".p()).to_handle_checked();
            let main_function_data = <DirectHandle<WasmExportedFunctionData>>::with_object(
                main_function.shared().wasm_exported_function_data(),
                isolate,
            );
            // Set the remaining generic-wrapper budget for add to 1,
            // so that the next call to it will cause the function to tier up.
            main_function_data.wrapper_budget().set_value(
                TaggedObject::from_tagged_impl(Smi::from_int(1).base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            // Call the Wasm function.
            smi_call(isolate, main_function, Vector::new(), 1);
            // There should be exactly one compiled wrapper now.
            check_eq!(
                1,
                WasmExportWrapperCache::count_wrappers_for_testing(isolate),
                c"1 == WasmExportWrapperCache::CountWrappersForTesting(isolate)"
            );
        }
        // After GC all compiled wrappers must be cleared again.
        {
            // Disable stack scanning in case CSS is being used to prevent references
            // that leaked to the C++ stack from keeping the wrapper alive.
            rt::object!(
                no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(isolate.heap_mut())
            );
            cleanup();
        }
        check_eq!(
            0,
            WasmExportWrapperCache::count_wrappers_for_testing(isolate),
            c"0 == WasmExportWrapperCache::CountWrappersForTesting(isolate)"
        );
    }
}

pub static RUN_WASM_WRAPPERS_TEST_JS_TO_WASM_WRAPPER_GARBAGE_COLLECTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_wrappers_test_js_to_wasm_wrapper_garbage_collection_test_test_info() {
    *RUN_WASM_WRAPPERS_TEST_JS_TO_WASM_WRAPPER_GARBAGE_COLLECTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmWrappersTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSToWasmWrapperGarbageCollection".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-wrappers-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 407)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-wrappers-unittest.cc".p(), 407), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-wrappers-unittest.cc".p(), 407), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmWrappersTestJSToWasmWrapperGarbageCollectionTest>(TestFactoryImpl::<RunWasmWrappersTestJSToWasmWrapperGarbageCollectionTest>::new_run_wasm_wrappers_test_js_to_wasm_wrapper_garbage_collection_test())).0).release().cast())
    };
}

impl RunWasmWrappersTestJSToWasmWrapperGarbageCollectionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_WRAPPERS_TEST_JS_TO_WASM_WRAPPER_GARBAGE_COLLECTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmWrappersTestJSToWasmWrapperGarbageCollectionTestVtable {
    pub destroy: unsafe fn(*mut RunWasmWrappersTestJSToWasmWrapperGarbageCollectionTest),
    pub delete: unsafe fn(*mut RunWasmWrappersTestJSToWasmWrapperGarbageCollectionTest),
    pub set_up: unsafe fn(*mut RunWasmWrappersTestJSToWasmWrapperGarbageCollectionTest),
    pub tear_down: unsafe fn(*mut RunWasmWrappersTestJSToWasmWrapperGarbageCollectionTest),
    pub test_body: unsafe fn(*mut RunWasmWrappersTestJSToWasmWrapperGarbageCollectionTest),
    pub setup:
        unsafe fn(*mut RunWasmWrappersTestJSToWasmWrapperGarbageCollectionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_WRAPPERS_TEST_JS_TO_WASM_WRAPPER_GARBAGE_COLLECTION_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmWrappersTestJSToWasmWrapperGarbageCollectionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmWrappersTestJSToWasmWrapperGarbageCollectionTestVtable {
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
