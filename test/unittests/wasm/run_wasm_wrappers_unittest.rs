// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/run-wasm-wrappers-unittest.cc

use crate::builtin_definitions::builtin;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::logging::{CmpEQImpl_i32_i32, V8_Fatal};
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::base::vector::{
    Vector_const_DirectHandle_Object,
    base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_16f7b,
    base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_7ce69,
};
use crate::src::copies::base::logging::{CmpEQImpl_CodeKind_CodeKind, CmpEQImpl_i32_u32};
use crate::src::copies::lib::initializer_list::initializer_list_const_u8;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle_Code, DirectHandle_Object, DirectHandle_WasmExportedFunction, DirectHandle_WasmExportedFunctionData,
    DirectHandle_WasmInstanceObject, DirectHandle_WasmInternalFunction, DirectHandle_WasmTableObject, HandleScope,
    direct_handle_Code,
};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::heap::heap::{DisableConservativeStackScanningScopeForTesting, Heap};
use crate::src::objects::casting::{
    Cast_WasmFuncRef_Object_DirectHandle, Cast_WasmTableObject_Object_Tagged, Cast_ac58,
    TrustedCast_Code_HeapObject_Tagged,
};
use crate::src::objects::cell::Cell;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::fixed_array::{TaggedArrayBase_0a70, TaggedArrayBase_FixedArray_Object};
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::heap_object::IsCode_Tagged_HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::objects::UPDATE_WRITE_BARRIER;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged_Code, Tagged_HeapObject, Tagged_Object};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::wasm::value_type::kWasmFuncRef;
use crate::src::wasm::wasm_constants::{kExternalTable, kGenericWrapperBudget};
use crate::src::wasm::wasm_export_wrapper_cache::WasmExportWrapperCache;
use crate::src::wasm::wasm_module::address_type;
use crate::src::wasm::wasm_module_builder::{WasmFunctionBuilder, WasmModuleBuilder, ZoneBuffer};
use crate::src::wasm::wasm_objects::{
    WasmExportedFunctionData, WasmFuncRef, WasmInstanceObject, WasmInternalFunction, WasmTableObject,
    WasmTrustedInstanceData,
};
use crate::src::wasm::wasm_opcodes::{kExprEnd, kExprI32Add, kExprI32Const, kExprI32Mul, kExprLocalGet};
use crate::src::wasm::wasm_result::ErrorThrower;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::common::copies::src::base::vector::VectorOf_ZoneBuffer_ref;
use crate::test_::common::flag_utils::FlagScope_bool;
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::common::wasm::wasm_module_runner::{CompileAndInstantiateForTesting, GetExportedFunction};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_43a5_743a5, make_unique_0b94, make_unique_258f, make_unique_bec8, make_unique_ebb7,
    make_unique_f8e1, unique_ptr_1592, unique_ptr_62eb, unique_ptr_ad15, unique_ptr_c3c9,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_WasmExecutionTestBase, SuiteApiResolver_WasmExecutionTestBase,
};
use crate::test_::unittests::wasm::wasm_runner::WasmExecutionTestBase;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

impl WasmExportWrapperCache {
    // static
    pub unsafe fn CountWrappersForTesting(isolate: *mut Isolate) -> i32 {
        let mut num_wrappers: i32 = 0;
        let wrappers = Heap::js_to_wasm_wrappers(Isolate::heap(isolate));
        let wrappers_length = *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
            &raw const (*wrappers.op_arrow()).base.base,
        ));
        let mut i = Self::kReservedSlots as u32;
        while i < wrappers_length {
            'next: {
                // Each entry consists of two array slots, for key and value:
                // If the key is Smi(kUnused), then the value is also Smi(kUnused).
                // Otherwise the key is Smi(hash) for a non-negative "hash" (sig index),
                // and the value is either a weak Code reference or cleared.
                let key = TaggedArrayBase_0a70::get(wrappers.op_arrow() as *const TaggedArrayBase_0a70, i);
                rt::check!(key.base.IsSmi(), V8_Fatal, c"key.IsSmi()");
                let value =
                    TaggedArrayBase_0a70::get(wrappers.op_arrow() as *const TaggedArrayBase_0a70, i.wrapping_add(1));
                if value.base.IsSmi() {
                    let _cmp = CmpEQImpl_i32_i32(key.base.ToSmi().value(), Self::kUnused);
                    rt::check!(_cmp, V8_Fatal, c"key.ToSmi().value() == kUnused");
                    let _cmp = CmpEQImpl_i32_i32(value.base.ToSmi().value(), Self::kUnused);
                    rt::check!(_cmp, V8_Fatal, c"value.ToSmi().value() == kUnused");
                    break 'next;
                }
                if value.base.IsCleared() {
                    break 'next;
                }
                rt::check!(value.base.IsWeak(), V8_Fatal, c"value.IsWeak()");
                let obj: Tagged_HeapObject = value.base.GetHeapObjectAssumeWeak();
                rt::check!(IsCode_Tagged_HeapObject(obj), V8_Fatal, c"IsCode(obj)");
                let code = TrustedCast_Code_HeapObject_Tagged(obj, SourceLocation::CurrentIfDebug());
                let _cmp = CmpEQImpl_CodeKind_CodeKind(code_kind::JS_TO_WASM_FUNCTION, Code::kind(code.op_arrow()));
                rt::check!(_cmp, V8_Fatal, c"CodeKind::JS_TO_WASM_FUNCTION == code->kind()");
                num_wrappers = num_wrappers.wrapping_add(1);
            }
            i = i.wrapping_add(Self::kSlotsPerEntry as u32);
        }
        num_wrappers
    }
}

pub unsafe fn CompileModule(
    zone: *mut Zone,
    isolate: *mut Isolate,
    builder: *mut WasmModuleBuilder,
) -> DirectHandle_WasmInstanceObject {
    let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::kInitialSize);
    WasmModuleBuilder::WriteTo(builder, &raw mut buffer);
    let mut thrower = rt::room!(ErrorThrower);
    ErrorThrower::ctor(&raw mut thrower, isolate, c"CompileAndRunWasmModule".as_ptr());
    let _thrower = rt::guard(&raw mut thrower);
    let maybe_instance = CompileAndInstantiateForTesting(
        isolate,
        &raw mut thrower,
        VectorOf_ZoneBuffer_ref(&raw mut buffer).to_Vector_const_u8_u8(),
    );
    if ErrorThrower::error(&raw const thrower) {
        V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(ErrorThrower::error_msg(&raw mut thrower)));
    }
    maybe_instance.ToHandleChecked()
}

pub unsafe fn IsGeneric(wrapper: Tagged_Code) -> bool {
    Code::is_builtin(wrapper.op_arrow()) && Code::builtin_id(wrapper.op_arrow()) == builtin::JSToWasmWrapper
}

pub unsafe fn IsSpecific(wrapper: Tagged_Code) -> bool {
    Code::kind(wrapper.op_arrow()) == code_kind::JS_TO_WASM_FUNCTION
}

pub unsafe fn SmiHandle(isolate: *mut Isolate, value: i32) -> DirectHandle_Object {
    DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(value).base),
        isolate,
    )
}

pub unsafe fn SmiCall(
    isolate: *mut Isolate,
    exported_function: DirectHandle_WasmExportedFunction,
    args: Vector_const_DirectHandle_Object,
    expected_result: i32,
) {
    let receiver = DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
        Isolate::factory(isolate) as *mut FactoryBase_Factory
    ));
    let result = DirectHandle_Object::new_Object(
        Execution::Call(isolate, DirectHandle_Object::new_WasmExportedFunction(exported_function), receiver, args)
            .ToHandleChecked(),
    );
    rt::check!(IsSmi_Tagged_Object(result.op_deref()), V8_Fatal, c"IsSmi(*result)");
    let _cmp = CmpEQImpl_i32_i32(expected_result, Smi::ToInt(result.op_deref()));
    rt::check!(_cmp, V8_Fatal, c"expected_result == Smi::ToInt(*result)");
}

pub unsafe fn Cleanup() {
    // By sending a low memory notifications, we will try hard to collect all
    // garbage and will therefore also invoke all weak callbacks of actually
    // unreachable persistent handles.
    let isolate = WasmExecutionTestBase::InitIsolateOnce();
    crate::include::v8_isolate::Isolate::LowMemoryNotification(isolate as *mut crate::include::v8_isolate::Isolate);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmWrappersTest_WrapperBudget_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmWrappersTest_WrapperBudget_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmWrappersTest_WrapperBudget_Test),
    pub delete: unsafe fn(*mut RunWasmWrappersTest_WrapperBudget_Test),
    pub SetUp: unsafe fn(*mut RunWasmWrappersTest_WrapperBudget_Test),
    pub TearDown: unsafe fn(*mut RunWasmWrappersTest_WrapperBudget_Test),
    pub TestBody: unsafe fn(*mut RunWasmWrappersTest_WrapperBudget_Test),
    pub Setup: unsafe fn(*mut RunWasmWrappersTest_WrapperBudget_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmWrappersTest_WrapperBudget_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmWrappersTest_WrapperBudget_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmWrappersTest_WrapperBudget_Test_vtable {
        destroy: RunWasmWrappersTest_WrapperBudget_Test::dtor,
        delete: |p0| unsafe {
            RunWasmWrappersTest_WrapperBudget_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmWrappersTest_WrapperBudget_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmWrappersTest_WrapperBudget_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmWrappersTest_WrapperBudget_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            // This test assumes use of the generic wrapper.
            let mut use_wasm_generic_wrapper = rt::room!(FlagScope_bool);
            FlagScope_bool::ctor(
                &raw mut use_wasm_generic_wrapper,
                &raw mut (*v8_flags.p()).wasm_generic_wrapper,
                true,
            );
            let _use_wasm_generic_wrapper = rt::guard(&raw mut use_wasm_generic_wrapper);
            // Initialize the environment and create a module builder.
            let mut allocator = rt::room!(AccountingAllocator);
            AccountingAllocator::ctor(&raw mut allocator);
            let _allocator = rt::guard(&raw mut allocator);
            let mut zone = rt::room!(Zone);
            Zone::ctor(&raw mut zone, &raw mut allocator, c"TestBody".as_ptr());
            let _zone = rt::guard(&raw mut zone);
            let isolate = WasmExecutionTestBase::InitIsolateOnce();
            let _scope = rt::scoped(HandleScope::new(isolate));
            let builder = Zone::New_WasmModuleBuilder_Zone_ptr(&raw mut zone, &mut &raw mut zone);
            // Define the Wasm function.
            let sigs = rt::room!(TestSignatures);
            let f = WasmModuleBuilder::AddFunction(builder, TestSignatures::i_ii());
            WasmModuleBuilder::AddExport(
                WasmFunctionBuilder::builder(f),
                string_view { __data_: c"main".as_ptr(), __size_: 4 },
                f,
            );
            WasmFunctionBuilder::EmitCode(
                f,
                initializer_list_const_u8 {
                    __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, kExprI32Mul as u8, kExprEnd as u8]
                        as *const [u8; 6] as *const u8,
                    __size_: 6,
                },
            );
            // Compile the module.
            let instance = CompileModule(&raw mut zone, isolate, builder);
            // Get the exported function and the function data.
            let main_export: DirectHandle_WasmExportedFunction =
                GetExportedFunction(isolate, instance, c"main".as_ptr()).ToHandleChecked();
            let main_function_data = DirectHandle_WasmExportedFunctionData::new(
                SharedFunctionInfo::wasm_exported_function_data(
                    JSFunction::shared(main_export.op_arrow().op_arrow().op_arrow() as *const JSFunction).op_arrow(),
                ),
                isolate,
            );
            let _cmp = CmpEQImpl_i32_u32(
                Smi::ToInt(Cell::value(
                    WasmExportedFunctionData::wrapper_budget(main_function_data.op_arrow().op_arrow().op_arrow())
                        .op_arrow(),
                )),
                kGenericWrapperBudget,
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"Smi::ToInt(main_function_data->wrapper_budget()->value()) == kGenericWrapperBudget"
            );
            // Call the exported Wasm function.
            let mut params: [DirectHandle_Object; 2] = [SmiHandle(isolate, 6), SmiHandle(isolate, 7)];
            SmiCall(
                isolate,
                main_export,
                base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_16f7b(&raw mut params)
                    .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
                42,
            );
            let _cmp = CmpEQImpl_i32_u32(
                Smi::ToInt(Cell::value(
                    WasmExportedFunctionData::wrapper_budget(main_function_data.op_arrow().op_arrow().op_arrow())
                        .op_arrow(),
                )),
                kGenericWrapperBudget - 1,
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"Smi::ToInt(main_function_data->wrapper_budget()->value()) == kGenericWrapperBudget - 1"
            );
        }
        Cleanup();
    }
}

pub static RunWasmWrappersTest_WrapperBudget_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmWrappersTest_WrapperBudget_Test_test_info_() {
    *RunWasmWrappersTest_WrapperBudget_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1592);
        string::ctor_0(t_1.p(), c"RunWasmWrappersTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WrapperBudget".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-wrappers-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    104,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-wrappers-unittest.cc".as_ptr(),
                104,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-wrappers-unittest.cc".as_ptr(),
                104,
            ),
            unique_ptr_1592::release({
                *t_4.p() = make_unique_258f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmWrappersTest_WrapperBudget_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmWrappersTest_WrapperReplacement_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmWrappersTest_WrapperReplacement_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmWrappersTest_WrapperReplacement_Test),
    pub delete: unsafe fn(*mut RunWasmWrappersTest_WrapperReplacement_Test),
    pub SetUp: unsafe fn(*mut RunWasmWrappersTest_WrapperReplacement_Test),
    pub TearDown: unsafe fn(*mut RunWasmWrappersTest_WrapperReplacement_Test),
    pub TestBody: unsafe fn(*mut RunWasmWrappersTest_WrapperReplacement_Test),
    pub Setup: unsafe fn(*mut RunWasmWrappersTest_WrapperReplacement_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmWrappersTest_WrapperReplacement_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmWrappersTest_WrapperReplacement_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmWrappersTest_WrapperReplacement_Test_vtable {
        destroy: RunWasmWrappersTest_WrapperReplacement_Test::dtor,
        delete: |p0| unsafe {
            RunWasmWrappersTest_WrapperReplacement_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmWrappersTest_WrapperReplacement_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmWrappersTest_WrapperReplacement_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmWrappersTest_WrapperReplacement_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            // This test assumes use of the generic wrapper.
            let mut use_wasm_generic_wrapper = rt::room!(FlagScope_bool);
            FlagScope_bool::ctor(
                &raw mut use_wasm_generic_wrapper,
                &raw mut (*v8_flags.p()).wasm_generic_wrapper,
                true,
            );
            let _use_wasm_generic_wrapper = rt::guard(&raw mut use_wasm_generic_wrapper);
            // Initialize the environment and create a module builder.
            let mut allocator = rt::room!(AccountingAllocator);
            AccountingAllocator::ctor(&raw mut allocator);
            let _allocator = rt::guard(&raw mut allocator);
            let mut zone = rt::room!(Zone);
            Zone::ctor(&raw mut zone, &raw mut allocator, c"TestBody".as_ptr());
            let _zone = rt::guard(&raw mut zone);
            let isolate = WasmExecutionTestBase::InitIsolateOnce();
            let _scope = rt::scoped(HandleScope::new(isolate));
            let builder = Zone::New_WasmModuleBuilder_Zone_ptr(&raw mut zone, &mut &raw mut zone);
            // Define the Wasm function.
            let sigs = rt::room!(TestSignatures);
            let f = WasmModuleBuilder::AddFunction(builder, TestSignatures::i_i());
            WasmModuleBuilder::AddExport(
                WasmFunctionBuilder::builder(f),
                string_view { __data_: c"main".as_ptr(), __size_: 4 },
                f,
            );
            WasmFunctionBuilder::EmitCode(
                f,
                initializer_list_const_u8 {
                    __begin_: &[kExprLocalGet as u8, 0, kExprEnd as u8] as *const [u8; 3] as *const u8,
                    __size_: 3,
                },
            );
            // Compile the module.
            let instance = CompileModule(&raw mut zone, isolate, builder);
            // Get the exported function and the function data.
            let main_export: DirectHandle_WasmExportedFunction =
                GetExportedFunction(isolate, instance, c"main".as_ptr()).ToHandleChecked();
            let main_function_data = DirectHandle_WasmExportedFunctionData::new(
                SharedFunctionInfo::wasm_exported_function_data(
                    JSFunction::shared(main_export.op_arrow().op_arrow().op_arrow() as *const JSFunction).op_arrow(),
                ),
                isolate,
            );
            let _cmp = CmpEQImpl_i32_u32(
                Smi::ToInt(Cell::value(
                    WasmExportedFunctionData::wrapper_budget(main_function_data.op_arrow().op_arrow().op_arrow())
                        .op_arrow(),
                )),
                kGenericWrapperBudget,
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"Smi::ToInt(main_function_data->wrapper_budget()->value()) == kGenericWrapperBudget"
            );
            // Set the generic-wrapper budget to a value that allows for a few
            // more calls through the generic wrapper.
            let remaining_budget: i32 = 2;
            Cell::set_value(
                WasmExportedFunctionData::wrapper_budget(main_function_data.op_arrow().op_arrow().op_arrow())
                    .op_arrow(),
                Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(remaining_budget).base),
                UPDATE_WRITE_BARRIER,
            );
            // Call the exported Wasm function as many times as required to almost
            // exhaust the remaining budget for using the generic wrapper.
            let mut wrapper_before_call = DirectHandle_Code::new();
            let mut i = remaining_budget;
            while i > 0 {
                {
                    // Verify that the wrapper to be used is the generic one.
                    wrapper_before_call = direct_handle_Code(
                        JSFunction::code(
                            main_export.op_arrow().op_arrow().op_arrow() as *const JSFunction,
                            IsolateForSandbox::new_Isolate(isolate),
                        ),
                        isolate,
                    );
                    rt::check!(IsGeneric(wrapper_before_call.op_deref()), V8_Fatal, c"IsGeneric(*wrapper_before_call)");
                    // Call the function.
                    let mut params: [DirectHandle_Object; 1] = [SmiHandle(isolate, i)];
                    SmiCall(
                        isolate,
                        main_export,
                        base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_7ce69(
                            &raw mut params,
                        )
                        .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
                        i,
                    );
                    let _cmp = CmpEQImpl_i32_i32(
                        Smi::ToInt(Cell::value(
                            WasmExportedFunctionData::wrapper_budget(
                                main_function_data.op_arrow().op_arrow().op_arrow(),
                            )
                            .op_arrow(),
                        )),
                        i.wrapping_sub(1),
                    );
                    rt::check!(_cmp, V8_Fatal, c"Smi::ToInt(main_function_data->wrapper_budget()->value()) == i - 1");
                }
                i = i.wrapping_sub(1);
            }
            // Get the wrapper-code object after the wrapper replacement.
            let wrapper_after_call = JSFunction::code(
                main_export.op_arrow().op_arrow().op_arrow() as *const JSFunction,
                IsolateForSandbox::new_Isolate(isolate),
            );
            let _cmp = CmpEQImpl_i32_i32(
                Smi::ToInt(Cell::value(
                    WasmExportedFunctionData::wrapper_budget(main_function_data.op_arrow().op_arrow().op_arrow())
                        .op_arrow(),
                )),
                0,
            );
            rt::check!(_cmp, V8_Fatal, c"Smi::ToInt(main_function_data->wrapper_budget()->value()) == 0");
            // Verify that the wrapper-code object has changed and the wrapper is now a
            // specific one.
            // TODO(saelo): here we have to use full pointer comparison while not all
            // Code objects have been moved into trusted space.
            rt::check!(
                !wrapper_after_call.base.base.SafeEquals_1(wrapper_before_call.op_deref().base.base),
                V8_Fatal,
                c"!wrapper_after_call.SafeEquals(*wrapper_before_call)"
            );
            rt::check!(IsSpecific(wrapper_after_call), V8_Fatal, c"IsSpecific(wrapper_after_call)");
        }
        Cleanup();
    }
}

pub static RunWasmWrappersTest_WrapperReplacement_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmWrappersTest_WrapperReplacement_Test_test_info_() {
    *RunWasmWrappersTest_WrapperReplacement_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ad15);
        string::ctor_0(t_1.p(), c"RunWasmWrappersTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WrapperReplacement".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-wrappers-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    152,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-wrappers-unittest.cc".as_ptr(),
                152,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-wrappers-unittest.cc".as_ptr(),
                152,
            ),
            unique_ptr_ad15::release({
                *t_4.p() = make_unique_0b94();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmWrappersTest_WrapperReplacement_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmWrappersTest_EagerWrapperReplacement_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmWrappersTest_EagerWrapperReplacement_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmWrappersTest_EagerWrapperReplacement_Test),
    pub delete: unsafe fn(*mut RunWasmWrappersTest_EagerWrapperReplacement_Test),
    pub SetUp: unsafe fn(*mut RunWasmWrappersTest_EagerWrapperReplacement_Test),
    pub TearDown: unsafe fn(*mut RunWasmWrappersTest_EagerWrapperReplacement_Test),
    pub TestBody: unsafe fn(*mut RunWasmWrappersTest_EagerWrapperReplacement_Test),
    pub Setup:
        unsafe fn(*mut RunWasmWrappersTest_EagerWrapperReplacement_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmWrappersTest_EagerWrapperReplacement_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmWrappersTest_EagerWrapperReplacement_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmWrappersTest_EagerWrapperReplacement_Test_vtable {
        destroy: RunWasmWrappersTest_EagerWrapperReplacement_Test::dtor,
        delete: |p0| unsafe {
            RunWasmWrappersTest_EagerWrapperReplacement_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmWrappersTest_EagerWrapperReplacement_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmWrappersTest_EagerWrapperReplacement_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmWrappersTest_EagerWrapperReplacement_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            // This test assumes use of the generic wrapper.
            let mut use_wasm_generic_wrapper = rt::room!(FlagScope_bool);
            FlagScope_bool::ctor(
                &raw mut use_wasm_generic_wrapper,
                &raw mut (*v8_flags.p()).wasm_generic_wrapper,
                true,
            );
            let _use_wasm_generic_wrapper = rt::guard(&raw mut use_wasm_generic_wrapper);
            // Initialize the environment and create a module builder.
            let mut allocator = rt::room!(AccountingAllocator);
            AccountingAllocator::ctor(&raw mut allocator);
            let _allocator = rt::guard(&raw mut allocator);
            let mut zone = rt::room!(Zone);
            Zone::ctor(&raw mut zone, &raw mut allocator, c"TestBody".as_ptr());
            let _zone = rt::guard(&raw mut zone);
            let isolate = WasmExecutionTestBase::InitIsolateOnce();
            let _scope = rt::scoped(HandleScope::new(isolate));
            let builder = Zone::New_WasmModuleBuilder_Zone_ptr(&raw mut zone, &mut &raw mut zone);
            // Define three Wasm functions.
            // Two of these functions (add and mult) will share the same signature,
            // while the other one (id) won't.
            let sigs = rt::room!(TestSignatures);
            let add = WasmModuleBuilder::AddFunction(builder, TestSignatures::i_ii());
            WasmModuleBuilder::AddExport(
                WasmFunctionBuilder::builder(add),
                string_view { __data_: c"add".as_ptr(), __size_: 3 },
                add,
            );
            WasmFunctionBuilder::EmitCode(
                add,
                initializer_list_const_u8 {
                    __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, kExprI32Add as u8, kExprEnd as u8]
                        as *const [u8; 6] as *const u8,
                    __size_: 6,
                },
            );
            let mult = WasmModuleBuilder::AddFunction(builder, TestSignatures::i_ii());
            WasmModuleBuilder::AddExport(
                WasmFunctionBuilder::builder(mult),
                string_view { __data_: c"mult".as_ptr(), __size_: 4 },
                mult,
            );
            WasmFunctionBuilder::EmitCode(
                mult,
                initializer_list_const_u8 {
                    __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, kExprI32Mul as u8, kExprEnd as u8]
                        as *const [u8; 6] as *const u8,
                    __size_: 6,
                },
            );
            let id = WasmModuleBuilder::AddFunction(builder, TestSignatures::i_i());
            WasmModuleBuilder::AddExport(
                WasmFunctionBuilder::builder(id),
                string_view { __data_: c"id".as_ptr(), __size_: 2 },
                id,
            );
            WasmFunctionBuilder::EmitCode(
                id,
                initializer_list_const_u8 {
                    __begin_: &[kExprLocalGet as u8, 0, kExprEnd as u8] as *const [u8; 3] as *const u8,
                    __size_: 3,
                },
            );
            // Compile the module.
            let instance = CompileModule(&raw mut zone, isolate, builder);
            // Get the exported functions.
            let add_export: DirectHandle_WasmExportedFunction =
                GetExportedFunction(isolate, instance, c"add".as_ptr()).ToHandleChecked();
            let mult_export: DirectHandle_WasmExportedFunction =
                GetExportedFunction(isolate, instance, c"mult".as_ptr()).ToHandleChecked();
            let id_export: DirectHandle_WasmExportedFunction =
                GetExportedFunction(isolate, instance, c"id".as_ptr()).ToHandleChecked();
            // Get the function data for all exported functions.
            let add_function_data = DirectHandle_WasmExportedFunctionData::new(
                SharedFunctionInfo::wasm_exported_function_data(
                    JSFunction::shared(add_export.op_arrow().op_arrow().op_arrow() as *const JSFunction).op_arrow(),
                ),
                isolate,
            );
            let mult_function_data = DirectHandle_WasmExportedFunctionData::new(
                SharedFunctionInfo::wasm_exported_function_data(
                    JSFunction::shared(mult_export.op_arrow().op_arrow().op_arrow() as *const JSFunction).op_arrow(),
                ),
                isolate,
            );
            let id_function_data = DirectHandle_WasmExportedFunctionData::new(
                SharedFunctionInfo::wasm_exported_function_data(
                    JSFunction::shared(id_export.op_arrow().op_arrow().op_arrow() as *const JSFunction).op_arrow(),
                ),
                isolate,
            );
            // Set the remaining generic-wrapper budget for add to 1,
            // so that the next call to it will cause the function to tier up.
            Cell::set_value(
                WasmExportedFunctionData::wrapper_budget(add_function_data.op_arrow().op_arrow().op_arrow()).op_arrow(),
                Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(1).base),
                UPDATE_WRITE_BARRIER,
            );
            let _cmp = CmpEQImpl_i32_i32(
                Smi::ToInt(Cell::value(
                    WasmExportedFunctionData::wrapper_budget(add_function_data.op_arrow().op_arrow().op_arrow())
                        .op_arrow(),
                )),
                1,
            );
            rt::check!(_cmp, V8_Fatal, c"Smi::ToInt(add_function_data->wrapper_budget()->value()) == 1");
            let _cmp = CmpEQImpl_i32_u32(
                Smi::ToInt(Cell::value(
                    WasmExportedFunctionData::wrapper_budget(mult_function_data.op_arrow().op_arrow().op_arrow())
                        .op_arrow(),
                )),
                kGenericWrapperBudget,
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"Smi::ToInt(mult_function_data->wrapper_budget()->value()) == kGenericWrapperBudget"
            );
            let _cmp = CmpEQImpl_i32_u32(
                Smi::ToInt(Cell::value(
                    WasmExportedFunctionData::wrapper_budget(id_function_data.op_arrow().op_arrow().op_arrow())
                        .op_arrow(),
                )),
                kGenericWrapperBudget,
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"Smi::ToInt(id_function_data->wrapper_budget()->value()) == kGenericWrapperBudget"
            );
            rt::check!(
                IsGeneric(JSFunction::code(
                    add_export.op_arrow().op_arrow().op_arrow() as *const JSFunction,
                    IsolateForSandbox::new_Isolate(isolate)
                )),
                V8_Fatal,
                c"IsGeneric(add_export->code(isolate))"
            );
            rt::check!(
                IsGeneric(JSFunction::code(
                    mult_export.op_arrow().op_arrow().op_arrow() as *const JSFunction,
                    IsolateForSandbox::new_Isolate(isolate)
                )),
                V8_Fatal,
                c"IsGeneric(mult_export->code(isolate))"
            );
            rt::check!(
                IsGeneric(JSFunction::code(
                    id_export.op_arrow().op_arrow().op_arrow() as *const JSFunction,
                    IsolateForSandbox::new_Isolate(isolate)
                )),
                V8_Fatal,
                c"IsGeneric(id_export->code(isolate))"
            );
            // Call the add function to trigger the tier up.
            {
                let mut params: [DirectHandle_Object; 2] = [SmiHandle(isolate, 10), SmiHandle(isolate, 11)];
                SmiCall(
                    isolate,
                    add_export,
                    base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_16f7b(
                        &raw mut params,
                    )
                    .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
                    21,
                );
                let _cmp = CmpEQImpl_i32_i32(
                    Smi::ToInt(Cell::value(
                        WasmExportedFunctionData::wrapper_budget(add_function_data.op_arrow().op_arrow().op_arrow())
                            .op_arrow(),
                    )),
                    0,
                );
                rt::check!(_cmp, V8_Fatal, c"Smi::ToInt(add_function_data->wrapper_budget()->value()) == 0");
                let _cmp = CmpEQImpl_i32_u32(
                    Smi::ToInt(Cell::value(
                        WasmExportedFunctionData::wrapper_budget(mult_function_data.op_arrow().op_arrow().op_arrow())
                            .op_arrow(),
                    )),
                    kGenericWrapperBudget,
                );
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"Smi::ToInt(mult_function_data->wrapper_budget()->value()) == kGenericWrapperBudget"
                );
                let _cmp = CmpEQImpl_i32_u32(
                    Smi::ToInt(Cell::value(
                        WasmExportedFunctionData::wrapper_budget(id_function_data.op_arrow().op_arrow().op_arrow())
                            .op_arrow(),
                    )),
                    kGenericWrapperBudget,
                );
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"Smi::ToInt(id_function_data->wrapper_budget()->value()) == kGenericWrapperBudget"
                );
                rt::check!(
                    IsSpecific(JSFunction::code(
                        add_export.op_arrow().op_arrow().op_arrow() as *const JSFunction,
                        IsolateForSandbox::new_Isolate(isolate)
                    )),
                    V8_Fatal,
                    c"IsSpecific(add_export->code(isolate))"
                );
                rt::check!(
                    IsSpecific(JSFunction::code(
                        mult_export.op_arrow().op_arrow().op_arrow() as *const JSFunction,
                        IsolateForSandbox::new_Isolate(isolate)
                    )),
                    V8_Fatal,
                    c"IsSpecific(mult_export->code(isolate))"
                );
                rt::check!(
                    IsGeneric(JSFunction::code(
                        id_export.op_arrow().op_arrow().op_arrow() as *const JSFunction,
                        IsolateForSandbox::new_Isolate(isolate)
                    )),
                    V8_Fatal,
                    c"IsGeneric(id_export->code(isolate))"
                );
            }
            // Call the mult function to verify that the compiled wrapper is used.
            {
                let mut params: [DirectHandle_Object; 2] = [SmiHandle(isolate, 6), SmiHandle(isolate, 7)];
                SmiCall(
                    isolate,
                    mult_export,
                    base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_16f7b(
                        &raw mut params,
                    )
                    .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
                    42,
                );
                let _cmp = CmpEQImpl_i32_u32(
                    Smi::ToInt(Cell::value(
                        WasmExportedFunctionData::wrapper_budget(mult_function_data.op_arrow().op_arrow().op_arrow())
                            .op_arrow(),
                    )),
                    kGenericWrapperBudget,
                );
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"Smi::ToInt(mult_function_data->wrapper_budget()->value()) == kGenericWrapperBudget"
                );
            }
            // Call the id function to verify that the generic wrapper is used.
            let mut params: [DirectHandle_Object; 1] = [SmiHandle(isolate, 6)];
            SmiCall(
                isolate,
                id_export,
                base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_7ce69(&raw mut params)
                    .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
                6,
            );
            let _cmp = CmpEQImpl_i32_u32(
                Smi::ToInt(Cell::value(
                    WasmExportedFunctionData::wrapper_budget(id_function_data.op_arrow().op_arrow().op_arrow())
                        .op_arrow(),
                )),
                kGenericWrapperBudget - 1,
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"Smi::ToInt(id_function_data->wrapper_budget()->value()) == kGenericWrapperBudget - 1"
            );
        }
        Cleanup();
    }
}

pub static RunWasmWrappersTest_EagerWrapperReplacement_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmWrappersTest_EagerWrapperReplacement_Test_test_info_() {
    *RunWasmWrappersTest_EagerWrapperReplacement_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_43a5_743a5);
        string::ctor_0(t_1.p(), c"RunWasmWrappersTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EagerWrapperReplacement".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-wrappers-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    226,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-wrappers-unittest.cc".as_ptr(),
                226,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-wrappers-unittest.cc".as_ptr(),
                226,
            ),
            __Cr_unique_ptr_43a5_743a5::release({
                *t_4.p() = make_unique_f8e1();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmWrappersTest_EagerWrapperReplacement_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmWrappersTest_WrapperReplacement_IndirectExport_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmWrappersTest_WrapperReplacement_IndirectExport_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmWrappersTest_WrapperReplacement_IndirectExport_Test),
    pub delete: unsafe fn(*mut RunWasmWrappersTest_WrapperReplacement_IndirectExport_Test),
    pub SetUp: unsafe fn(*mut RunWasmWrappersTest_WrapperReplacement_IndirectExport_Test),
    pub TearDown: unsafe fn(*mut RunWasmWrappersTest_WrapperReplacement_IndirectExport_Test),
    pub TestBody: unsafe fn(*mut RunWasmWrappersTest_WrapperReplacement_IndirectExport_Test),
    pub Setup: unsafe fn(
        *mut RunWasmWrappersTest_WrapperReplacement_IndirectExport_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmWrappersTest_WrapperReplacement_IndirectExport_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmWrappersTest_WrapperReplacement_IndirectExport_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmWrappersTest_WrapperReplacement_IndirectExport_Test_vtable {
        destroy: RunWasmWrappersTest_WrapperReplacement_IndirectExport_Test::dtor,
        delete: |p0| unsafe {
            RunWasmWrappersTest_WrapperReplacement_IndirectExport_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmWrappersTest_WrapperReplacement_IndirectExport_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmWrappersTest_WrapperReplacement_IndirectExport_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmWrappersTest_WrapperReplacement_IndirectExport_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            // This test assumes use of the generic wrapper.
            let mut use_wasm_generic_wrapper = rt::room!(FlagScope_bool);
            FlagScope_bool::ctor(
                &raw mut use_wasm_generic_wrapper,
                &raw mut (*v8_flags.p()).wasm_generic_wrapper,
                true,
            );
            let _use_wasm_generic_wrapper = rt::guard(&raw mut use_wasm_generic_wrapper);
            // Initialize the environment and create a module builder.
            let mut allocator = rt::room!(AccountingAllocator);
            AccountingAllocator::ctor(&raw mut allocator);
            let _allocator = rt::guard(&raw mut allocator);
            let mut zone = rt::room!(Zone);
            Zone::ctor(&raw mut zone, &raw mut allocator, c"TestBody".as_ptr());
            let _zone = rt::guard(&raw mut zone);
            let isolate = WasmExecutionTestBase::InitIsolateOnce();
            let _scope = rt::scoped(HandleScope::new(isolate));
            let builder = Zone::New_WasmModuleBuilder_Zone_ptr(&raw mut zone, &mut &raw mut zone);
            // Define a Wasm function, but do not add it to the exports.
            let sigs = rt::room!(TestSignatures);
            let f = WasmModuleBuilder::AddFunction(builder, TestSignatures::i_i());
            WasmFunctionBuilder::EmitCode(
                f,
                initializer_list_const_u8 {
                    __begin_: &[kExprLocalGet as u8, 0, kExprEnd as u8] as *const [u8; 3] as *const u8,
                    __size_: 3,
                },
            );
            let function_index = WasmFunctionBuilder::func_index(f);
            // Export a table of indirect functions.
            let table_size: u32 = 2;
            let table_index = WasmModuleBuilder::AddTable_ValueType_u32_u32_AddressType(
                builder,
                kWasmFuncRef.base.to_ValueType(),
                table_size,
                table_size,
                address_type::kI32,
            );
            WasmModuleBuilder::AddExport_ImportExportKindCode(
                builder,
                string_view { __data_: c"exported_table".as_ptr(), __size_: 14 },
                kExternalTable,
                0,
            );
            // Point from the exported table to the Wasm function.
            WasmModuleBuilder::SetIndirectFunction(builder, table_index, 0, function_index);
            // Compile the module.
            let instance = CompileModule(&raw mut zone, isolate, builder);
            // Get the exported table.
            let table = DirectHandle_WasmTableObject::new_Tagged_WasmTableObject(
                Cast_WasmTableObject_Object_Tagged(
                    TaggedArrayBase_FixedArray_Object::get(
                        WasmTrustedInstanceData::tables(
                            WasmInstanceObject::trusted_data(
                                instance.op_arrow().op_arrow().op_arrow(),
                                IsolateForSandbox::new_Isolate(isolate),
                            )
                            .op_arrow(),
                        )
                        .op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        table_index,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            // Get the Wasm function through the exported table.
            let func_ref = Cast_WasmFuncRef_Object_DirectHandle(
                WasmTableObject::Get(isolate, table, function_index),
                SourceLocation::CurrentIfDebug(),
            );
            let internal_function = DirectHandle_WasmInternalFunction::new(
                WasmFuncRef::internal(
                    func_ref.op_arrow().op_arrow().op_arrow(),
                    IsolateForSandbox::new_Isolate(isolate),
                ),
                isolate,
            );
            let indirect_function = Cast_ac58(
                WasmInternalFunction::GetOrCreateExternal(internal_function),
                SourceLocation::CurrentIfDebug(),
            );
            // Get the function data.
            let indirect_function_data = DirectHandle_WasmExportedFunctionData::new(
                SharedFunctionInfo::wasm_exported_function_data(
                    JSFunction::shared(indirect_function.op_arrow().op_arrow().op_arrow() as *const JSFunction)
                        .op_arrow(),
                ),
                isolate,
            );
            rt::check!(
                IsGeneric(JSFunction::code(
                    indirect_function.op_arrow().op_arrow().op_arrow() as *const JSFunction,
                    IsolateForSandbox::new_Isolate(isolate)
                )),
                V8_Fatal,
                c"IsGeneric(indirect_function->code(isolate))"
            );
            rt::check!(
                Smi::ToInt(Cell::value(
                    WasmExportedFunctionData::wrapper_budget(indirect_function_data.op_arrow().op_arrow().op_arrow())
                        .op_arrow()
                )) as u32
                    == kGenericWrapperBudget,
                V8_Fatal,
                c"Smi::ToInt(indirect_function_data->wrapper_budget()->value()) == kGenericWrapperBudget"
            );
            // Set the remaining generic-wrapper budget for the indirect function to 1,
            // so that the next call to it will cause the function to tier up.
            Cell::set_value(
                WasmExportedFunctionData::wrapper_budget(indirect_function_data.op_arrow().op_arrow().op_arrow())
                    .op_arrow(),
                Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(1).base),
                UPDATE_WRITE_BARRIER,
            );
            // Call the Wasm function.
            let mut params: [DirectHandle_Object; 1] = [SmiHandle(isolate, 6)];
            SmiCall(
                isolate,
                indirect_function,
                base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_7ce69(&raw mut params)
                    .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
                6,
            );
            let _cmp = CmpEQImpl_i32_i32(
                Smi::ToInt(Cell::value(
                    WasmExportedFunctionData::wrapper_budget(indirect_function_data.op_arrow().op_arrow().op_arrow())
                        .op_arrow(),
                )),
                0,
            );
            rt::check!(_cmp, V8_Fatal, c"Smi::ToInt(indirect_function_data->wrapper_budget()->value()) == 0");
            rt::check!(
                IsSpecific(JSFunction::code(
                    indirect_function.op_arrow().op_arrow().op_arrow() as *const JSFunction,
                    IsolateForSandbox::new_Isolate(isolate)
                )),
                V8_Fatal,
                c"IsSpecific(indirect_function->code(isolate))"
            );
        }
        Cleanup();
    }
}

pub static RunWasmWrappersTest_WrapperReplacement_IndirectExport_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmWrappersTest_WrapperReplacement_IndirectExport_Test_test_info_() {
    *RunWasmWrappersTest_WrapperReplacement_IndirectExport_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_62eb);
        string::ctor_0(t_1.p(), c"RunWasmWrappersTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WrapperReplacement_IndirectExport".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-wrappers-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    335,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-wrappers-unittest.cc".as_ptr(),
                335,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-wrappers-unittest.cc".as_ptr(),
                335,
            ),
            unique_ptr_62eb::release({
                *t_4.p() = make_unique_bec8();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmWrappersTest_WrapperReplacement_IndirectExport_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmWrappersTest_JSToWasmWrapperGarbageCollection_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmWrappersTest_JSToWasmWrapperGarbageCollection_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmWrappersTest_JSToWasmWrapperGarbageCollection_Test),
    pub delete: unsafe fn(*mut RunWasmWrappersTest_JSToWasmWrapperGarbageCollection_Test),
    pub SetUp: unsafe fn(*mut RunWasmWrappersTest_JSToWasmWrapperGarbageCollection_Test),
    pub TearDown: unsafe fn(*mut RunWasmWrappersTest_JSToWasmWrapperGarbageCollection_Test),
    pub TestBody: unsafe fn(*mut RunWasmWrappersTest_JSToWasmWrapperGarbageCollection_Test),
    pub Setup: unsafe fn(
        *mut RunWasmWrappersTest_JSToWasmWrapperGarbageCollection_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmWrappersTest_JSToWasmWrapperGarbageCollection_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmWrappersTest_JSToWasmWrapperGarbageCollection_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmWrappersTest_JSToWasmWrapperGarbageCollection_Test_vtable {
        destroy: RunWasmWrappersTest_JSToWasmWrapperGarbageCollection_Test::dtor,
        delete: |p0| unsafe {
            RunWasmWrappersTest_JSToWasmWrapperGarbageCollection_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmWrappersTest_JSToWasmWrapperGarbageCollection_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmWrappersTest_JSToWasmWrapperGarbageCollection_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmWrappersTest_JSToWasmWrapperGarbageCollection_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WasmExecutionTestBase::InitIsolateOnce();
        {
            // Initialize the environment and create a module builder.
            let mut allocator = rt::room!(AccountingAllocator);
            AccountingAllocator::ctor(&raw mut allocator);
            let _allocator = rt::guard(&raw mut allocator);
            let mut zone = rt::room!(Zone);
            Zone::ctor(&raw mut zone, &raw mut allocator, c"TestBody".as_ptr());
            let _zone = rt::guard(&raw mut zone);
            let _scope = rt::scoped(HandleScope::new(isolate));
            rt::large!(builder, WasmModuleBuilder);
            WasmModuleBuilder::ctor(builder, &raw mut zone);
            let _builder = rt::guard(builder);
            // Define an exported Wasm function.
            let sigs = rt::room!(TestSignatures);
            let f = WasmModuleBuilder::AddFunction(builder, TestSignatures::i_v());
            WasmModuleBuilder::AddExport(builder, string_view { __data_: c"main".as_ptr(), __size_: 4 }, f);
            WasmFunctionBuilder::EmitCode(
                f,
                initializer_list_const_u8 {
                    __begin_: &[kExprI32Const as u8, (1i32 & ((1 << 7) - 1)) as u8, kExprEnd as u8] as *const [u8; 3]
                        as *const u8,
                    __size_: 3,
                },
            );
            let _cmp = CmpEQImpl_i32_i32(0, WasmExportWrapperCache::CountWrappersForTesting(isolate));
            rt::check!(_cmp, V8_Fatal, c"0 == WasmExportWrapperCache::CountWrappersForTesting(isolate)");
            // Compile the module.
            let instance = CompileModule(&raw mut zone, isolate, builder);
            let _cmp = CmpEQImpl_i32_i32(
                if (*v8_flags.p()).wasm_generic_wrapper.to_bool() { 0 } else { 1 },
                WasmExportWrapperCache::CountWrappersForTesting(isolate),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"v8_flags.wasm_generic_wrapper ? 0 : 1 == WasmExportWrapperCache::CountWrappersForTesting(isolate)"
            );
            // Get the exported function and the function data.
            let main_function: DirectHandle_WasmExportedFunction =
                GetExportedFunction(isolate, instance, c"main".as_ptr()).ToHandleChecked();
            let main_function_data = DirectHandle_WasmExportedFunctionData::new(
                SharedFunctionInfo::wasm_exported_function_data(
                    JSFunction::shared(main_function.op_arrow().op_arrow().op_arrow() as *const JSFunction).op_arrow(),
                ),
                isolate,
            );
            // Set the remaining generic-wrapper budget for add to 1,
            // so that the next call to it will cause the function to tier up.
            Cell::set_value(
                WasmExportedFunctionData::wrapper_budget(main_function_data.op_arrow().op_arrow().op_arrow())
                    .op_arrow(),
                Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(1).base),
                UPDATE_WRITE_BARRIER,
            );
            // Call the Wasm function.
            SmiCall(isolate, main_function, Vector_const_DirectHandle_Object::new(), 1);
            let _cmp = CmpEQImpl_i32_i32(1, WasmExportWrapperCache::CountWrappersForTesting(isolate));
            rt::check!(_cmp, V8_Fatal, c"1 == WasmExportWrapperCache::CountWrappersForTesting(isolate)");
        }
        // After GC all compiled wrappers must be cleared again.
        {
            // Disable stack scanning in case CSS is being used to prevent references
            // that leaked to the C++ stack from keeping the wrapper alive.
            let mut no_stack_scanning = rt::room!(DisableConservativeStackScanningScopeForTesting);
            DisableConservativeStackScanningScopeForTesting::ctor(&raw mut no_stack_scanning, Isolate::heap(isolate));
            let _no_stack_scanning = rt::guard(&raw mut no_stack_scanning);
            Cleanup();
        }
        let _cmp = CmpEQImpl_i32_i32(0, WasmExportWrapperCache::CountWrappersForTesting(isolate));
        rt::check!(_cmp, V8_Fatal, c"0 == WasmExportWrapperCache::CountWrappersForTesting(isolate)");
    }
}

pub static RunWasmWrappersTest_JSToWasmWrapperGarbageCollection_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmWrappersTest_JSToWasmWrapperGarbageCollection_Test_test_info_() {
    *RunWasmWrappersTest_JSToWasmWrapperGarbageCollection_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c3c9);
        string::ctor_0(t_1.p(), c"RunWasmWrappersTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSToWasmWrapperGarbageCollection".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-wrappers-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    407,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-wrappers-unittest.cc".as_ptr(),
                407,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-wrappers-unittest.cc".as_ptr(),
                407,
            ),
            unique_ptr_c3c9::release({
                *t_4.p() = make_unique_ebb7();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmWrappersTest_JSToWasmWrapperGarbageCollection_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}
