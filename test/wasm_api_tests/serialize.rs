// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/wasm-api-tests/serialize.cc

use crate::include::v8_callbacks::kNoGCCallbackFlags;
use crate::include::v8_isolate::{Isolate, Isolate_Scope};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_3dab3, make_unique_T_712, unique_ptr_ffb6};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::flags::Flags;
use crate::src::codegen::signature::Signature;
use crate::src::common::globals::garbage_collection_reason;
use crate::src::heap::heap::{DisableConservativeStackScanningScopeForTesting, Heap, gc_flag};
use crate::src::wasm::c_api::StoreImpl;
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_module_builder::{WasmModuleBuilder, wasm_module_builder_import_encoding};
use crate::src::wasm::wasm_opcodes::kExprCallFunction;
use crate::test_::common::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_WasmCapiTest;
use crate::test_::wasm_api_tests::wasm_api_test::WasmCapiTest;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};
use crate::third_party::wasm_api::wasm::{
    Extern, Func, FuncType, Instance, Module, Trap, Val, destroyer, vec, vec_unique_ptr_Extern_destroyer,
    vec_unique_ptr_ValType_destroyer,
};

pub static g_callback_called: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn Callback(args: *const vec<Val>, results: *mut vec<Val>) -> __Cr_unique_ptr_3dab3<Trap, destroyer> {
    *g_callback_called.p() = true;
    __Cr_unique_ptr_3dab3::<Trap, destroyer>::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTest_Serialize_Test {
    pub base: WasmCapiTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTest_Serialize_Test_vtable {
    pub destroy: unsafe fn(*mut WasmCapiTest_Serialize_Test),
    pub delete: unsafe fn(*mut WasmCapiTest_Serialize_Test),
    pub SetUp: unsafe fn(*mut WasmCapiTest_Serialize_Test),
    pub TearDown: unsafe fn(*mut WasmCapiTest_Serialize_Test),
    pub TestBody: unsafe fn(*mut WasmCapiTest_Serialize_Test),
    pub Setup: unsafe fn(*mut WasmCapiTest_Serialize_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmCapiTest_Serialize_Test_VTABLE: rt::Const<(rt::VTable<WasmCapiTest_Serialize_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmCapiTest_Serialize_Test_vtable {
            destroy: WasmCapiTest_Serialize_Test::dtor,
            delete: |p0| unsafe {
                WasmCapiTest_Serialize_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: WasmCapiTest_Serialize_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WasmCapiTest_Serialize_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut sig = Signature::<ValueType>::new(0, 0, std::ptr::null::<ValueType>());
        let callback_index = WasmModuleBuilder::AddImport_FunctionSig_ptr(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"callback".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
            &raw const sig,
            basic_string_view::<i8, char_traits_i8>::new(),
            false,
            wasm_module_builder_import_encoding::kRegular,
        );
        let mut code: [u8; 2] = [kExprCallFunction as u8, callback_index as u8];
        WasmCapiTest::AddExportedFunction(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"run".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
            &raw mut code as *mut u8,
            size_of::<[u8; 2]>(),
            &raw mut sig,
        );
        WasmCapiTest::Compile(this as *mut WasmCapiTest);
        rt::local!(serialized, vec<i8>);
        Module::serialize(serialized, WasmCapiTest::module(this as *mut WasmCapiTest));
        let _serialized = rt::guard(serialized);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_Name_ref_0(serialized),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/wasm-api-tests/serialize.cc".as_ptr(),
                            __size_: 38,
                            _of: std::marker::PhantomData,
                        },
                        33,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"serialized".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        // We reset the module and collect it to make sure the NativeModuleCache does
        // not contain it anymore. Otherwise deserialization will not happen.
        WasmCapiTest::ResetModule(this as *mut WasmCapiTest);
        {
            let isolate = StoreImpl::i_isolate(WasmCapiTest::store(this as *mut WasmCapiTest) as *const StoreImpl);
            let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate as *mut Isolate));
            // This method might be called on a thread that's not bound to any Isolate
            // and thus pointer compression schemes might have cage base value unset.
            // Ensure cage bases are initialized so that the V8 heap can be accessed.
            let heap = crate::src::execution::isolate::Isolate::heap(isolate);
            // We need to invoke GC without stack, otherwise the native module may
            // survive.
            rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
            DisableConservativeStackScanningScopeForTesting::ctor(no_stack_scanning, heap);
            let _no_stack_scanning = rt::guard(no_stack_scanning);
            Heap::PreciseCollectAllGarbage(
                heap,
                <Flags<u8>>::base_new_T_a7beb(gc_flag::kForced),
                garbage_collection_reason::kTesting,
                kNoGCCallbackFlags,
            );
            Heap::PreciseCollectAllGarbage(
                heap,
                <Flags<u8>>::base_new_T_a7beb(gc_flag::kForced),
                garbage_collection_reason::kTesting,
                kNoGCCallbackFlags,
            );
        }
        let mut deserialized = Module::deserialize(WasmCapiTest::store(this as *mut WasmCapiTest), serialized);
        let _deserialized = rt::guard(&raw mut deserialized);
        // Try to serialize the module again. This can fail if deserialization does
        // not set up a clean state.
        {
            rt::temp!(t_5, vec<i8>);
            Module::serialize(t_5.p(), deserialized.op_arrow());
            t_5.live();
        }
        let mut callback_type: __Cr_unique_ptr_3dab3<FuncType, destroyer> = {
            rt::temp!(t_6, vec_unique_ptr_ValType_destroyer);
            rt::temp!(t_7, vec_unique_ptr_ValType_destroyer);
            vec_unique_ptr_ValType_destroyer::wasm_make_096d5(t_6.p());
            FuncType::make(t_6.live(), {
                vec_unique_ptr_ValType_destroyer::wasm_make_096d5(t_7.p());
                t_7.live()
            })
        };
        let _callback_type = rt::guard(&raw mut callback_type);
        let mut callback =
            Func::make(WasmCapiTest::store(this as *mut WasmCapiTest), callback_type.get(), Some(Callback));
        let _callback = rt::guard(&raw mut callback);
        let mut imports = rt::room!(vec<*mut Extern>);
        vec::<*mut Extern>::make_Func_ptr(&raw mut imports, callback.get());
        let _imports = rt::guard(&raw mut imports);
        let mut instance = Instance::make(
            WasmCapiTest::store(this as *mut WasmCapiTest),
            deserialized.get(),
            &raw const imports,
            std::ptr::null_mut::<__Cr_unique_ptr_3dab3<Trap, destroyer>>(),
        );
        let _instance = rt::guard(&raw mut instance);
        rt::local!(exports, vec_unique_ptr_Extern_destroyer);
        Instance::exports(exports, instance.op_arrow());
        let _exports = rt::guard(exports);
        let run = Extern::func((*vec_unique_ptr_Extern_destroyer::wasm_op_index_usize_9cb95(exports, 0)).op_arrow());
        *g_callback_called.p() = false;
        let mut rets = rt::room!(vec<Val>);
        vec::<Val>::wasm_make_uninitialized_usize_b94ff(&raw mut rets, 0);
        let _rets = rt::guard(&raw mut rets);
        {
            rt::temp!(t_8, vec<Val>);
            rt::temp!(t_9, __Cr_unique_ptr_3dab3<Trap, destroyer>);
            vec::<Val>::wasm_make_uninitialized_usize_b94ff(t_8.p(), 0);
            *t_9.p() = Func::call(run, t_8.live(), &raw mut rets);
            t_9.live();
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(*g_callback_called.p()),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_13, basic_string<i8>);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/wasm-api-tests/serialize.cc".as_ptr(),
                            __size_: 38,
                            _of: std::marker::PhantomData,
                        },
                        72,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_13.p(),
                                &raw const gtest_are_.assertion_result,
                                c"g_callback_called".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_13.live()
                        }),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmCapiTest::ctor(this as *mut WasmCapiTest);
        (*this).base.base.vptr = &raw const WasmCapiTest_Serialize_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmCapiTest_Serialize_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmCapiTest_Serialize_Test_test_info_() {
    *WasmCapiTest_Serialize_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ffb6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmCapiTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Serialize".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/wasm-api-tests/serialize.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    25,
                );
                t_2.live()
            },
            GetTypeId_WasmCapiTest(),
            SuiteApiResolver::<WasmCapiTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/wasm-api-tests/serialize.cc".as_ptr(),
                25,
            ),
            SuiteApiResolver::<WasmCapiTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/wasm-api-tests/serialize.cc".as_ptr(),
                25,
            ),
            unique_ptr_ffb6::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmCapiTest_Serialize_Test>>(TestFactoryImpl::<
                    WasmCapiTest_Serialize_Test,
                >::internal_new_fe12b(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmCapiTest_Serialize_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmCapiTest::dtor(this as *mut WasmCapiTest); }
}
