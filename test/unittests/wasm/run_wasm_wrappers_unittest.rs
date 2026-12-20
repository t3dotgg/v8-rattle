// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/run-wasm-wrappers-unittest.cc

use crate::builtin_definitions::builtin;
use crate::include::v8_isolate;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrRunWasmWrappersTestEagerWrapperReplacementTest,
    UniquePtrRunWasmWrappersTestJSToWasmWrapperGarbageCollectionTest, UniquePtrRunWasmWrappersTestWrapperBudgetTest,
    UniquePtrRunWasmWrappersTestWrapperReplacementIndirectExportTest,
    UniquePtrRunWasmWrappersTestWrapperReplacementTest, allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::logging::{check, check_eq, check_with_msg_2, cmp_eq_impl_i32, cmp_eq_impl_i32_2, v8_fatal};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{ConstVector, Vector, vector_of_array_ref, vector_of_ref};
use crate::src::copies::base::logging::cmp_eq_impl_code_kind;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, HandleScope, direct_handle_tagged};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::{DisableConservativeStackScanningScopeForTesting, Heap};
use crate::src::objects::casting::{cast, trusted_cast};
use crate::src::objects::cell::Cell;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase, TaggedArrayBaseProtectedWeakFixedArray};
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::heap_object::{HeapObject, is_code_heap_object};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::wasm::value_type::WASM_FUNC_REF;
use crate::src::wasm::wasm_constants::{EXTERNAL_TABLE, GENERIC_WRAPPER_BUDGET};
use crate::src::wasm::wasm_export_wrapper_cache::WasmExportWrapperCache;
use crate::src::wasm::wasm_module::AddressType;
use crate::src::wasm::wasm_module_builder::{WasmFunctionBuilder, WasmModuleBuilder, ZoneBuffer};
use crate::src::wasm::wasm_objects::{
    WasmExportedFunction, WasmExportedFunctionData, WasmFuncRef, WasmInstanceObject, WasmInternalFunction,
    WasmTableObject, WasmTrustedInstanceData,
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
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

impl WasmExportWrapperCache {
    /// Defined in test/unittests/wasm/run-wasm-wrappers-unittest.cc to not bloat
    /// shipping binaries.
    pub unsafe fn count_wrappers_for_testing(isolate: *mut Isolate) -> i32 {
        let mut num_wrappers: i32 = 0;
        let wrappers = Heap::js_to_wasm_wrappers(Isolate::heap(isolate));
        let wrappers_length = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut TrustedFixedArrayBase::ulength(
            wrappers.arrow() as *const TrustedFixedArrayBase,
        ));
        let mut i = Self::RESERVED_SLOTS as u32;
        while i < wrappers_length {
            'next: {
                // Each entry consists of two array slots, for key and value:
                // If the key is Smi(UNUSED), then the value is also Smi(UNUSED).
                // Otherwise the key is Smi(hash) for a non-negative "hash" (sig index),
                // and the value is either a weak Code reference or cleared.
                let key = TaggedArrayBaseProtectedWeakFixedArray::get_protected_weak_fixed_array(
                    wrappers.arrow() as *const TaggedArrayBaseProtectedWeakFixedArray,
                    i,
                );
                check!(key.base.is_smi(), c"key.IsSmi()");
                let value = TaggedArrayBaseProtectedWeakFixedArray::get_protected_weak_fixed_array(
                    wrappers.arrow() as *const TaggedArrayBaseProtectedWeakFixedArray,
                    i + 1,
                );
                if value.base.is_smi() {
                    let _cmp = cmp_eq_impl_i32(key.base.to_smi().value(), Self::UNUSED);
                    rt::check!(_cmp, v8_fatal, c"key.ToSmi().value() == kUnused");
                    let _cmp = cmp_eq_impl_i32(value.base.to_smi().value(), Self::UNUSED);
                    rt::check!(_cmp, v8_fatal, c"value.ToSmi().value() == kUnused");
                    break 'next;
                }
                if value.base.is_cleared() {
                    break 'next;
                }
                check!(value.base.is_weak(), c"value.IsWeak()");
                let obj = value.base.get_heap_object_assume_weak();
                check!(is_code_heap_object(obj), c"IsCode(obj)");
                let code = trusted_cast::<TaggedHeapObject, Tagged<Code>, Code, HeapObject>(obj);
                let _cmp = cmp_eq_impl_code_kind(CodeKind::JS_TO_WASM_FUNCTION, Code::kind(code.arrow()));
                rt::check!(_cmp, v8_fatal, c"CodeKind::JS_TO_WASM_FUNCTION == code->kind()");
                num_wrappers = num_wrappers.wrapping_add(1);
            }
            i = i.wrapping_add(Self::SLOTS_PER_ENTRY as u32);
        }
        num_wrappers
    }
}

pub unsafe fn compile_module(
    zone: *mut Zone,
    isolate: *mut Isolate,
    builder: *mut WasmModuleBuilder,
) -> DirectHandle<WasmInstanceObject> {
    let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE);
    WasmModuleBuilder::write_to(builder, &raw mut buffer);
    rt::object!(thrower = ErrorThrower::construct(isolate, c"CompileAndRunWasmModule".as_ptr()));
    let maybe_instance = compile_and_instantiate_for_testing(
        isolate,
        thrower,
        vector_of_ref::<ZoneBuffer, Vector<u8>, *mut u8>(&raw mut buffer).to_u8_vector(),
    );
    check_with_msg_2!(!ErrorThrower::error(thrower), ErrorThrower::error_msg(thrower));
    maybe_instance.to_handle_checked()
}

pub unsafe fn is_generic(wrapper: Tagged<Code>) -> bool {
    Code::is_builtin(wrapper.arrow()) && Code::builtin_id(wrapper.arrow()) == builtin::JSToWasmWrapper
}

pub unsafe fn is_specific(wrapper: Tagged<Code>) -> bool {
    matches!(Code::kind(wrapper.arrow()), CodeKind::JS_TO_WASM_FUNCTION)
}

pub unsafe fn smi_handle(isolate: *mut Isolate, value: i32) -> DirectHandle<Object> {
    DirectHandle::<Object>::with_object_object(TaggedObject::from_tagged_impl(Smi::from_int(value).base), isolate)
}

pub unsafe fn smi_call(
    isolate: *mut Isolate,
    exported_function: DirectHandle<WasmExportedFunction>,
    args: ConstVector<DirectHandle<Object>>,
    expected_result: i32,
) {
    let receiver = DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
    ));
    let result = DirectHandle::<Object>::from_handle(
        Execution::call(
            isolate,
            DirectHandle::<Object>::from_direct_handle_wasm_exported_function(exported_function),
            receiver,
            args,
        )
        .to_handle_checked(),
    );
    check!(is_smi_object(result.deref_object()), c"IsSmi(*result)");
    check_eq!(expected_result, Smi::to_int(result.deref_object()), c"expected_result == Smi::ToInt(*result)");
}

pub unsafe fn cleanup() {
    // By sending a low memory notifications, we will try hard to collect all
    // garbage and will therefore also invoke all weak callbacks of actually
    // unreachable persistent handles.
    let isolate = WasmExecutionTestBase::init_isolate_once();
    v8_isolate::Isolate::low_memory_notification(isolate as *mut v8_isolate::Isolate);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmWrappersTestWrapperBudgetTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmWrappersTestWrapperBudgetTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            // This test assumes use of the generic wrapper.
            rt::object!(
                use_wasm_generic_wrapper =
                    FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_generic_wrapper, true)
            );
            // Initialize the environment and create a module builder.
            rt::object!(allocator = AccountingAllocator::construct());
            rt::object!(zone = Zone::construct(allocator, c"TestBody".as_ptr()));
            let isolate = WasmExecutionTestBase::init_isolate_once();
            let _scope = rt::scoped(HandleScope::new(isolate));
            let builder = Zone::make_zone::<WasmModuleBuilder>(zone, zone);
            // Define the Wasm function.
            let sigs = rt::room!(TestSignatures);
            let f = WasmModuleBuilder::add_function(builder, TestSignatures::i_ii());
            WasmModuleBuilder::add_export(
                WasmFunctionBuilder::builder(f),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"main".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                f,
            );
            WasmFunctionBuilder::emit_code(
                f,
                initializer_list::<u8> {
                    __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_I32_MUL as u8, EXPR_END as u8]
                        as *const [u8; 6] as *const u8,
                    __size: 6,
                },
            );
            // Compile the module.
            let instance = compile_module(zone, isolate, builder);
            // Get the exported function and the function data.
            let main_export = get_exported_function(isolate, instance, c"main".as_ptr()).to_handle_checked();
            let main_function_data = DirectHandle::<WasmExportedFunctionData>::with_object(
                SharedFunctionInfo::wasm_exported_function_data(
                    JSFunction::shared(main_export.arrow().arrow().arrow() as *const JSFunction).arrow(),
                ),
                isolate,
            );
            // Check that the generic-wrapper budget has initially a value of
            // GENERIC_WRAPPER_BUDGET.
            let _cmp = cmp_eq_impl_i32_2(
                Smi::to_int(Cell::value(
                    WasmExportedFunctionData::wrapper_budget(main_function_data.arrow().arrow().arrow()).arrow(),
                )),
                GENERIC_WRAPPER_BUDGET,
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"Smi::ToInt(main_function_data->wrapper_budget()->value()) == kGenericWrapperBudget"
            );
            const { assert!(GENERIC_WRAPPER_BUDGET > 0) };
            // Call the exported Wasm function.
            let mut params: [DirectHandle<Object>; 2] = [smi_handle(isolate, 6), smi_handle(isolate, 7)];
            smi_call(
                isolate,
                main_export,
                vector_of_array_ref::<DirectHandle<Object>, 2>(&raw mut params).to_object_direct_handle_vector(),
                42,
            );
            // Check that the budget has now a value of (GENERIC_WRAPPER_BUDGET - 1).
            let _cmp = cmp_eq_impl_i32_2(
                Smi::to_int(Cell::value(
                    WasmExportedFunctionData::wrapper_budget(main_function_data.arrow().arrow().arrow()).arrow(),
                )),
                GENERIC_WRAPPER_BUDGET - 1,
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"Smi::ToInt(main_function_data->wrapper_budget()->value()) == kGenericWrapperBudget - 1"
            );
        }
        cleanup();
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmWrappersTestWrapperBudgetTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmWrappersTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WrapperBudget".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-wrappers-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    104,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-wrappers-unittest.cc".as_ptr(),
                104,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-wrappers-unittest.cc".as_ptr(),
                104,
            ),
            UniquePtrRunWasmWrappersTestWrapperBudgetTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmWrappersTestWrapperBudgetTest>>(TestFactoryImplVtable::<RunWasmWrappersTestWrapperBudgetTest>::new_run_wasm_wrappers_test_wrapper_budget_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmWrappersTestWrapperBudgetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_WRAPPERS_TEST_WRAPPER_BUDGET_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: RunWasmWrappersTestWrapperBudgetTestVtable {
        destroy: RunWasmWrappersTestWrapperBudgetTest::destroy,
        delete: |p0| unsafe {
            RunWasmWrappersTestWrapperBudgetTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmWrappersTestWrapperBudgetTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmWrappersTestWrapperReplacementTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmWrappersTestWrapperReplacementTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            // This test assumes use of the generic wrapper.
            rt::object!(
                use_wasm_generic_wrapper =
                    FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_generic_wrapper, true)
            );
            // Initialize the environment and create a module builder.
            rt::object!(allocator = AccountingAllocator::construct());
            rt::object!(zone = Zone::construct(allocator, c"TestBody".as_ptr()));
            let isolate = WasmExecutionTestBase::init_isolate_once();
            let _scope = rt::scoped(HandleScope::new(isolate));
            let builder = Zone::make_zone::<WasmModuleBuilder>(zone, zone);
            // Define the Wasm function.
            let sigs = rt::room!(TestSignatures);
            let f = WasmModuleBuilder::add_function(builder, TestSignatures::i_i());
            WasmModuleBuilder::add_export(
                WasmFunctionBuilder::builder(f),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"main".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                f,
            );
            WasmFunctionBuilder::emit_code(
                f,
                initializer_list::<u8> {
                    __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_END as u8] as *const [u8; 3] as *const u8,
                    __size: 3,
                },
            );
            // Compile the module.
            let instance = compile_module(zone, isolate, builder);
            // Get the exported function and the function data.
            let main_export = get_exported_function(isolate, instance, c"main".as_ptr()).to_handle_checked();
            let main_function_data = DirectHandle::<WasmExportedFunctionData>::with_object(
                SharedFunctionInfo::wasm_exported_function_data(
                    JSFunction::shared(main_export.arrow().arrow().arrow() as *const JSFunction).arrow(),
                ),
                isolate,
            );
            // Check that the generic-wrapper budget has initially a value of
            // GENERIC_WRAPPER_BUDGET.
            let _cmp = cmp_eq_impl_i32_2(
                Smi::to_int(Cell::value(
                    WasmExportedFunctionData::wrapper_budget(main_function_data.arrow().arrow().arrow()).arrow(),
                )),
                GENERIC_WRAPPER_BUDGET,
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"Smi::ToInt(main_function_data->wrapper_budget()->value()) == kGenericWrapperBudget"
            );
            const { assert!(GENERIC_WRAPPER_BUDGET > 0) };
            // Set the generic-wrapper budget to a value that allows for a few
            // more calls through the generic wrapper.
            let remaining_budget: i32 = 2;
            Cell::set_value(
                WasmExportedFunctionData::wrapper_budget(main_function_data.arrow().arrow().arrow()).arrow(),
                TaggedObject::from_tagged_impl(Smi::from_int(remaining_budget).base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            // Call the exported Wasm function as many times as required to almost
            // exhaust the remaining budget for using the generic wrapper.
            let mut wrapper_before_call = DirectHandle::<Code>::new();
            let mut i = remaining_budget;
            while i > 0 {
                {
                    // Verify that the wrapper to be used is the generic one.
                    wrapper_before_call = direct_handle_tagged::<Tagged<Code>, Code>(
                        JSFunction::code(
                            main_export.arrow().arrow().arrow() as *const JSFunction,
                            IsolateForSandbox::new::<Isolate>(isolate),
                        ),
                        isolate,
                    );
                    check!(is_generic(wrapper_before_call.deref()), c"IsGeneric(*wrapper_before_call)");
                    // Call the function.
                    let mut params: [DirectHandle<Object>; 1] = [smi_handle(isolate, i)];
                    smi_call(
                        isolate,
                        main_export,
                        vector_of_array_ref::<DirectHandle<Object>, 1>(&raw mut params)
                            .to_object_direct_handle_vector(),
                        i,
                    );
                    // Verify that the budget has now a value of (i - 1).
                    check_eq!(
                        Smi::to_int(Cell::value(
                            WasmExportedFunctionData::wrapper_budget(main_function_data.arrow().arrow().arrow())
                                .arrow()
                        )),
                        i - 1,
                        c"Smi::ToInt(main_function_data->wrapper_budget()->value()) == i - 1"
                    );
                }
                i -= 1;
            }
            // Get the wrapper-code object after the wrapper replacement.
            let wrapper_after_call = JSFunction::code(
                main_export.arrow().arrow().arrow() as *const JSFunction,
                IsolateForSandbox::new::<Isolate>(isolate),
            );
            // Verify that the budget has been exhausted.
            check_eq!(
                Smi::to_int(Cell::value(
                    WasmExportedFunctionData::wrapper_budget(main_function_data.arrow().arrow().arrow()).arrow()
                )),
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

pub static RUN_WASM_WRAPPERS_TEST_WRAPPER_REPLACEMENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_wrappers_test_wrapper_replacement_test_test_info() {
    *RUN_WASM_WRAPPERS_TEST_WRAPPER_REPLACEMENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmWrappersTestWrapperReplacementTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmWrappersTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WrapperReplacement".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-wrappers-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    152,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-wrappers-unittest.cc".as_ptr(),
                152,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-wrappers-unittest.cc".as_ptr(),
                152,
            ),
            UniquePtrRunWasmWrappersTestWrapperReplacementTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmWrappersTestWrapperReplacementTest>>(TestFactoryImplVtable::<RunWasmWrappersTestWrapperReplacementTest>::new_run_wasm_wrappers_test_wrapper_replacement_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmWrappersTestWrapperReplacementTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_WRAPPERS_TEST_WRAPPER_REPLACEMENT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: RunWasmWrappersTestWrapperReplacementTestVtable {
        destroy: RunWasmWrappersTestWrapperReplacementTest::destroy,
        delete: |p0| unsafe {
            RunWasmWrappersTestWrapperReplacementTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmWrappersTestWrapperReplacementTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmWrappersTestEagerWrapperReplacementTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmWrappersTestEagerWrapperReplacementTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            // This test assumes use of the generic wrapper.
            rt::object!(
                use_wasm_generic_wrapper =
                    FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_generic_wrapper, true)
            );
            // Initialize the environment and create a module builder.
            rt::object!(allocator = AccountingAllocator::construct());
            rt::object!(zone = Zone::construct(allocator, c"TestBody".as_ptr()));
            let isolate = WasmExecutionTestBase::init_isolate_once();
            let _scope = rt::scoped(HandleScope::new(isolate));
            let builder = Zone::make_zone::<WasmModuleBuilder>(zone, zone);
            // Define three Wasm functions.
            // Two of these functions (add and mult) will share the same signature,
            // while the other one (id) won't.
            let sigs = rt::room!(TestSignatures);
            let add = WasmModuleBuilder::add_function(builder, TestSignatures::i_ii());
            WasmModuleBuilder::add_export(
                WasmFunctionBuilder::builder(add),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"add".as_ptr(),
                    __size: 3,
                    _of: std::marker::PhantomData,
                },
                add,
            );
            WasmFunctionBuilder::emit_code(
                add,
                initializer_list::<u8> {
                    __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_I32_ADD as u8, EXPR_END as u8]
                        as *const [u8; 6] as *const u8,
                    __size: 6,
                },
            );
            let mult = WasmModuleBuilder::add_function(builder, TestSignatures::i_ii());
            WasmModuleBuilder::add_export(
                WasmFunctionBuilder::builder(mult),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"mult".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                mult,
            );
            WasmFunctionBuilder::emit_code(
                mult,
                initializer_list::<u8> {
                    __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_I32_MUL as u8, EXPR_END as u8]
                        as *const [u8; 6] as *const u8,
                    __size: 6,
                },
            );
            let id = WasmModuleBuilder::add_function(builder, TestSignatures::i_i());
            WasmModuleBuilder::add_export(
                WasmFunctionBuilder::builder(id),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"id".as_ptr(),
                    __size: 2,
                    _of: std::marker::PhantomData,
                },
                id,
            );
            WasmFunctionBuilder::emit_code(
                id,
                initializer_list::<u8> {
                    __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_END as u8] as *const [u8; 3] as *const u8,
                    __size: 3,
                },
            );
            // Compile the module.
            let instance = compile_module(zone, isolate, builder);
            // Get the exported functions.
            let add_export = get_exported_function(isolate, instance, c"add".as_ptr()).to_handle_checked();
            let mult_export = get_exported_function(isolate, instance, c"mult".as_ptr()).to_handle_checked();
            let id_export = get_exported_function(isolate, instance, c"id".as_ptr()).to_handle_checked();
            // Get the function data for all exported functions.
            let add_function_data = DirectHandle::<WasmExportedFunctionData>::with_object(
                SharedFunctionInfo::wasm_exported_function_data(
                    JSFunction::shared(add_export.arrow().arrow().arrow() as *const JSFunction).arrow(),
                ),
                isolate,
            );
            let mult_function_data = DirectHandle::<WasmExportedFunctionData>::with_object(
                SharedFunctionInfo::wasm_exported_function_data(
                    JSFunction::shared(mult_export.arrow().arrow().arrow() as *const JSFunction).arrow(),
                ),
                isolate,
            );
            let id_function_data = DirectHandle::<WasmExportedFunctionData>::with_object(
                SharedFunctionInfo::wasm_exported_function_data(
                    JSFunction::shared(id_export.arrow().arrow().arrow() as *const JSFunction).arrow(),
                ),
                isolate,
            );
            // Set the remaining generic-wrapper budget for add to 1,
            // so that the next call to it will cause the function to tier up.
            Cell::set_value(
                WasmExportedFunctionData::wrapper_budget(add_function_data.arrow().arrow().arrow()).arrow(),
                TaggedObject::from_tagged_impl(Smi::from_int(1).base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            // Verify that the generic-wrapper budgets for all functions are correct.
            check_eq!(
                Smi::to_int(Cell::value(
                    WasmExportedFunctionData::wrapper_budget(add_function_data.arrow().arrow().arrow()).arrow()
                )),
                1,
                c"Smi::ToInt(add_function_data->wrapper_budget()->value()) == 1"
            );
            let _cmp = cmp_eq_impl_i32_2(
                Smi::to_int(Cell::value(
                    WasmExportedFunctionData::wrapper_budget(mult_function_data.arrow().arrow().arrow()).arrow(),
                )),
                GENERIC_WRAPPER_BUDGET,
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"Smi::ToInt(mult_function_data->wrapper_budget()->value()) == kGenericWrapperBudget"
            );
            let _cmp = cmp_eq_impl_i32_2(
                Smi::to_int(Cell::value(
                    WasmExportedFunctionData::wrapper_budget(id_function_data.arrow().arrow().arrow()).arrow(),
                )),
                GENERIC_WRAPPER_BUDGET,
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"Smi::ToInt(id_function_data->wrapper_budget()->value()) == kGenericWrapperBudget"
            );
            // Verify that all functions are set to use the generic wrapper.
            check!(
                is_generic(JSFunction::code(
                    add_export.arrow().arrow().arrow() as *const JSFunction,
                    IsolateForSandbox::new::<Isolate>(isolate)
                )),
                c"IsGeneric(add_export->code(isolate))"
            );
            check!(
                is_generic(JSFunction::code(
                    mult_export.arrow().arrow().arrow() as *const JSFunction,
                    IsolateForSandbox::new::<Isolate>(isolate)
                )),
                c"IsGeneric(mult_export->code(isolate))"
            );
            check!(
                is_generic(JSFunction::code(
                    id_export.arrow().arrow().arrow() as *const JSFunction,
                    IsolateForSandbox::new::<Isolate>(isolate)
                )),
                c"IsGeneric(id_export->code(isolate))"
            );
            // Call the add function to trigger the tier up.
            {
                let mut params: [DirectHandle<Object>; 2] = [smi_handle(isolate, 10), smi_handle(isolate, 11)];
                smi_call(
                    isolate,
                    add_export,
                    vector_of_array_ref::<DirectHandle<Object>, 2>(&raw mut params).to_object_direct_handle_vector(),
                    21,
                );
                // Verify that the generic-wrapper budgets for all functions are correct.
                check_eq!(
                    Smi::to_int(Cell::value(
                        WasmExportedFunctionData::wrapper_budget(add_function_data.arrow().arrow().arrow()).arrow()
                    )),
                    0,
                    c"Smi::ToInt(add_function_data->wrapper_budget()->value()) == 0"
                );
                let _cmp = cmp_eq_impl_i32_2(
                    Smi::to_int(Cell::value(
                        WasmExportedFunctionData::wrapper_budget(mult_function_data.arrow().arrow().arrow()).arrow(),
                    )),
                    GENERIC_WRAPPER_BUDGET,
                );
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"Smi::ToInt(mult_function_data->wrapper_budget()->value()) == kGenericWrapperBudget"
                );
                let _cmp = cmp_eq_impl_i32_2(
                    Smi::to_int(Cell::value(
                        WasmExportedFunctionData::wrapper_budget(id_function_data.arrow().arrow().arrow()).arrow(),
                    )),
                    GENERIC_WRAPPER_BUDGET,
                );
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"Smi::ToInt(id_function_data->wrapper_budget()->value()) == kGenericWrapperBudget"
                );
                // Verify that the tier-up of the add function replaced the wrapper
                // for both the add and the mult functions, but not the id function.
                check!(
                    is_specific(JSFunction::code(
                        add_export.arrow().arrow().arrow() as *const JSFunction,
                        IsolateForSandbox::new::<Isolate>(isolate)
                    )),
                    c"IsSpecific(add_export->code(isolate))"
                );
                check!(
                    is_specific(JSFunction::code(
                        mult_export.arrow().arrow().arrow() as *const JSFunction,
                        IsolateForSandbox::new::<Isolate>(isolate)
                    )),
                    c"IsSpecific(mult_export->code(isolate))"
                );
                check!(
                    is_generic(JSFunction::code(
                        id_export.arrow().arrow().arrow() as *const JSFunction,
                        IsolateForSandbox::new::<Isolate>(isolate)
                    )),
                    c"IsGeneric(id_export->code(isolate))"
                );
            }
            // Call the mult function to verify that the compiled wrapper is used.
            {
                let mut params: [DirectHandle<Object>; 2] = [smi_handle(isolate, 6), smi_handle(isolate, 7)];
                smi_call(
                    isolate,
                    mult_export,
                    vector_of_array_ref::<DirectHandle<Object>, 2>(&raw mut params).to_object_direct_handle_vector(),
                    42,
                );
                // Verify that mult's budget is still intact, which means that the call
                // didn't go through the generic wrapper.
                let _cmp = cmp_eq_impl_i32_2(
                    Smi::to_int(Cell::value(
                        WasmExportedFunctionData::wrapper_budget(mult_function_data.arrow().arrow().arrow()).arrow(),
                    )),
                    GENERIC_WRAPPER_BUDGET,
                );
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"Smi::ToInt(mult_function_data->wrapper_budget()->value()) == kGenericWrapperBudget"
                );
            }
            // Call the id function to verify that the generic wrapper is used.
            let mut params: [DirectHandle<Object>; 1] = [smi_handle(isolate, 6)];
            smi_call(
                isolate,
                id_export,
                vector_of_array_ref::<DirectHandle<Object>, 1>(&raw mut params).to_object_direct_handle_vector(),
                6,
            );
            // Verify that id's budget decreased by 1, which means that the call
            // used the generic wrapper.
            let _cmp = cmp_eq_impl_i32_2(
                Smi::to_int(Cell::value(
                    WasmExportedFunctionData::wrapper_budget(id_function_data.arrow().arrow().arrow()).arrow(),
                )),
                GENERIC_WRAPPER_BUDGET - 1,
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"Smi::ToInt(id_function_data->wrapper_budget()->value()) == kGenericWrapperBudget - 1"
            );
        }
        cleanup();
    }
}

pub static RUN_WASM_WRAPPERS_TEST_EAGER_WRAPPER_REPLACEMENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_wrappers_test_eager_wrapper_replacement_test_test_info() {
    *RUN_WASM_WRAPPERS_TEST_EAGER_WRAPPER_REPLACEMENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmWrappersTestEagerWrapperReplacementTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmWrappersTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EagerWrapperReplacement".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-wrappers-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    226,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-wrappers-unittest.cc".as_ptr(),
                226,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-wrappers-unittest.cc".as_ptr(),
                226,
            ),
            UniquePtrRunWasmWrappersTestEagerWrapperReplacementTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmWrappersTestEagerWrapperReplacementTest>>(TestFactoryImplVtable::<RunWasmWrappersTestEagerWrapperReplacementTest>::new_run_wasm_wrappers_test_eager_wrapper_replacement_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmWrappersTestEagerWrapperReplacementTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_WRAPPERS_TEST_EAGER_WRAPPER_REPLACEMENT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: RunWasmWrappersTestEagerWrapperReplacementTestVtable {
        destroy: RunWasmWrappersTestEagerWrapperReplacementTest::destroy,
        delete: |p0| unsafe {
            RunWasmWrappersTestEagerWrapperReplacementTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmWrappersTestEagerWrapperReplacementTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmWrappersTestWrapperReplacementIndirectExportTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmWrappersTestWrapperReplacementIndirectExportTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            // This test assumes use of the generic wrapper.
            rt::object!(
                use_wasm_generic_wrapper =
                    FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_generic_wrapper, true)
            );
            // Initialize the environment and create a module builder.
            rt::object!(allocator = AccountingAllocator::construct());
            rt::object!(zone = Zone::construct(allocator, c"TestBody".as_ptr()));
            let isolate = WasmExecutionTestBase::init_isolate_once();
            let _scope = rt::scoped(HandleScope::new(isolate));
            let builder = Zone::make_zone::<WasmModuleBuilder>(zone, zone);
            // Define a Wasm function, but do not add it to the exports.
            let sigs = rt::room!(TestSignatures);
            let f = WasmModuleBuilder::add_function(builder, TestSignatures::i_i());
            WasmFunctionBuilder::emit_code(
                f,
                initializer_list::<u8> {
                    __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_END as u8] as *const [u8; 3] as *const u8,
                    __size: 3,
                },
            );
            let function_index = WasmFunctionBuilder::func_index(f);
            // Export a table of indirect functions.
            let table_size: u32 = 2;
            let table_index = WasmModuleBuilder::add_table_with_max_size(
                builder,
                WASM_FUNC_REF.base.to_value_type(),
                table_size,
                table_size,
                AddressType::I32,
            );
            WasmModuleBuilder::add_export_import_export_kind_code(
                builder,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"exported_table".as_ptr(),
                    __size: 14,
                    _of: std::marker::PhantomData,
                },
                EXTERNAL_TABLE,
                0,
            );
            // Point from the exported table to the Wasm function.
            WasmModuleBuilder::set_indirect_function(builder, table_index, 0, function_index);
            // Compile the module.
            let instance = compile_module(zone, isolate, builder);
            // Get the exported table.
            let table = DirectHandle::<WasmTableObject>::with_object(
                cast::<TaggedObject, Tagged<WasmTableObject>, WasmTableObject, Object>(<TaggedArrayBase<
                    FixedArray,
                    Object,
                >>::get(
                    WasmTrustedInstanceData::tables(
                        WasmInstanceObject::trusted_data(
                            instance.arrow().arrow().arrow(),
                            IsolateForSandbox::new::<Isolate>(isolate),
                        )
                        .arrow(),
                    )
                    .arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    table_index,
                )),
                isolate,
            );
            // Get the Wasm function through the exported table.
            let func_ref = cast::<DirectHandle<Object>, DirectHandle<WasmFuncRef>, WasmFuncRef, Object>(
                WasmTableObject::get(isolate, table, function_index),
            );
            let internal_function = DirectHandle::<WasmInternalFunction>::with_object(
                WasmFuncRef::internal(func_ref.arrow().arrow().arrow(), IsolateForSandbox::new::<Isolate>(isolate)),
                isolate,
            );
            let indirect_function =
                cast::<DirectHandle<JSFunction>, DirectHandle<WasmExportedFunction>, WasmExportedFunction, JSFunction>(
                    WasmInternalFunction::get_or_create_external(internal_function),
                );
            // Get the function data.
            let indirect_function_data = DirectHandle::<WasmExportedFunctionData>::with_object(
                SharedFunctionInfo::wasm_exported_function_data(
                    JSFunction::shared(indirect_function.arrow().arrow().arrow() as *const JSFunction).arrow(),
                ),
                isolate,
            );
            // Verify that the generic-wrapper budget has initially a value of
            // GENERIC_WRAPPER_BUDGET and the wrapper to be used for calls to the
            // indirect function is the generic one.
            check!(
                is_generic(JSFunction::code(
                    indirect_function.arrow().arrow().arrow() as *const JSFunction,
                    IsolateForSandbox::new::<Isolate>(isolate)
                )),
                c"IsGeneric(indirect_function->code(isolate))"
            );
            check!(
                Smi::to_int(Cell::value(
                    WasmExportedFunctionData::wrapper_budget(indirect_function_data.arrow().arrow().arrow()).arrow()
                )) as u32
                    == GENERIC_WRAPPER_BUDGET,
                c"Smi::ToInt(indirect_function_data->wrapper_budget()->value()) == kGenericWrapperBudget"
            );
            // Set the remaining generic-wrapper budget for the indirect function to 1,
            // so that the next call to it will cause the function to tier up.
            Cell::set_value(
                WasmExportedFunctionData::wrapper_budget(indirect_function_data.arrow().arrow().arrow()).arrow(),
                TaggedObject::from_tagged_impl(Smi::from_int(1).base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            // Call the Wasm function.
            let mut params: [DirectHandle<Object>; 1] = [smi_handle(isolate, 6)];
            smi_call(
                isolate,
                indirect_function,
                vector_of_array_ref::<DirectHandle<Object>, 1>(&raw mut params).to_object_direct_handle_vector(),
                6,
            );
            // Verify that the budget is now exhausted and the generic wrapper has been
            // replaced by a specific one.
            check_eq!(
                Smi::to_int(Cell::value(
                    WasmExportedFunctionData::wrapper_budget(indirect_function_data.arrow().arrow().arrow()).arrow()
                )),
                0,
                c"Smi::ToInt(indirect_function_data->wrapper_budget()->value()) == 0"
            );
            check!(
                is_specific(JSFunction::code(
                    indirect_function.arrow().arrow().arrow() as *const JSFunction,
                    IsolateForSandbox::new::<Isolate>(isolate)
                )),
                c"IsSpecific(indirect_function->code(isolate))"
            );
        }
        cleanup();
    }
}

pub static RUN_WASM_WRAPPERS_TEST_WRAPPER_REPLACEMENT_INDIRECT_EXPORT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_wrappers_test_wrapper_replacement_indirect_export_test_test_info() {
    *RUN_WASM_WRAPPERS_TEST_WRAPPER_REPLACEMENT_INDIRECT_EXPORT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmWrappersTestWrapperReplacementIndirectExportTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmWrappersTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WrapperReplacement_IndirectExport".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-wrappers-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    335,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-wrappers-unittest.cc".as_ptr(),
                335,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-wrappers-unittest.cc".as_ptr(),
                335,
            ),
            UniquePtrRunWasmWrappersTestWrapperReplacementIndirectExportTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmWrappersTestWrapperReplacementIndirectExportTest>>(TestFactoryImplVtable::<RunWasmWrappersTestWrapperReplacementIndirectExportTest>::new_run_wasm_wrappers_test_wrapper_replacement_indirect_export_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmWrappersTestWrapperReplacementIndirectExportTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_WRAPPERS_TEST_WRAPPER_REPLACEMENT_INDIRECT_EXPORT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: RunWasmWrappersTestWrapperReplacementIndirectExportTestVtable {
        destroy: RunWasmWrappersTestWrapperReplacementIndirectExportTest::destroy,
        delete: |p0| unsafe {
            RunWasmWrappersTestWrapperReplacementIndirectExportTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmWrappersTestWrapperReplacementIndirectExportTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmWrappersTestJSToWasmWrapperGarbageCollectionTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmWrappersTestJSToWasmWrapperGarbageCollectionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WasmExecutionTestBase::init_isolate_once();
        {
            // Initialize the environment and create a module builder.
            rt::object!(allocator = AccountingAllocator::construct());
            rt::object!(zone = Zone::construct(allocator, c"TestBody".as_ptr()));
            let _scope = rt::scoped(HandleScope::new(isolate));
            rt::object!(builder = WasmModuleBuilder::construct(zone));
            // Define an exported Wasm function.
            let sigs = rt::room!(TestSignatures);
            let f = WasmModuleBuilder::add_function(builder, TestSignatures::i_v());
            WasmModuleBuilder::add_export(
                builder,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"main".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                f,
            );
            WasmFunctionBuilder::emit_code(
                f,
                initializer_list::<u8> {
                    __begin: &[EXPR_I32_CONST as u8, 1 & (1u8 << 7).wrapping_sub(1), EXPR_END as u8] as *const [u8; 3]
                        as *const u8,
                    __size: 3,
                },
            );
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
                if (*V8_FLAGS.p()).wasm_generic_wrapper.to_bool() { 0 } else { 1 },
                WasmExportWrapperCache::count_wrappers_for_testing(isolate),
                c"v8_flags.wasm_generic_wrapper ? 0 : 1 == WasmExportWrapperCache::CountWrappersForTesting(isolate)"
            );
            // Get the exported function and the function data.
            let main_function = get_exported_function(isolate, instance, c"main".as_ptr()).to_handle_checked();
            let main_function_data = DirectHandle::<WasmExportedFunctionData>::with_object(
                SharedFunctionInfo::wasm_exported_function_data(
                    JSFunction::shared(main_function.arrow().arrow().arrow() as *const JSFunction).arrow(),
                ),
                isolate,
            );
            // Set the remaining generic-wrapper budget for add to 1,
            // so that the next call to it will cause the function to tier up.
            Cell::set_value(
                WasmExportedFunctionData::wrapper_budget(main_function_data.arrow().arrow().arrow()).arrow(),
                TaggedObject::from_tagged_impl(Smi::from_int(1).base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            // Call the Wasm function.
            smi_call(isolate, main_function, ConstVector::<DirectHandle<Object>>::new(), 1);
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
                no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(Isolate::heap(isolate))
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

pub static RUN_WASM_WRAPPERS_TEST_JS_TO_WASM_WRAPPER_GARBAGE_COLLECTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_wrappers_test_js_to_wasm_wrapper_garbage_collection_test_test_info() {
    *RUN_WASM_WRAPPERS_TEST_JS_TO_WASM_WRAPPER_GARBAGE_COLLECTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmWrappersTestJSToWasmWrapperGarbageCollectionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmWrappersTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"JSToWasmWrapperGarbageCollection".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-wrappers-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    407,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-wrappers-unittest.cc".as_ptr(),
                407,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-wrappers-unittest.cc".as_ptr(),
                407,
            ),
            UniquePtrRunWasmWrappersTestJSToWasmWrapperGarbageCollectionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmWrappersTestJSToWasmWrapperGarbageCollectionTest>>(TestFactoryImplVtable::<RunWasmWrappersTestJSToWasmWrapperGarbageCollectionTest>::new_run_wasm_wrappers_test_js_to_wasm_wrapper_garbage_collection_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmWrappersTestJSToWasmWrapperGarbageCollectionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_WRAPPERS_TEST_JS_TO_WASM_WRAPPER_GARBAGE_COLLECTION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: RunWasmWrappersTestJSToWasmWrapperGarbageCollectionTestVtable {
        destroy: RunWasmWrappersTestJSToWasmWrapperGarbageCollectionTest::destroy,
        delete: |p0| unsafe {
            RunWasmWrappersTestJSToWasmWrapperGarbageCollectionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmWrappersTestJSToWasmWrapperGarbageCollectionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
