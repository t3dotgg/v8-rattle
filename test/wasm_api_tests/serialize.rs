// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/wasm-api-tests/serialize.cc

use crate::include::v8_callbacks::NO_GC_CALLBACK_FLAGS;
use crate::include::v8_isolate::{Isolate, IsolateScope};
use crate::lib::memory::{UniquePtrWasmCapiTestSerializeTest, allocator, make_unique, unique_ptr};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::base::flags::Flags;
use crate::src::codegen::signature::Signature;
use crate::src::common::globals::GarbageCollectionReason;
use crate::src::execution::isolate;
use crate::src::heap::heap::{DisableConservativeStackScanningScopeForTesting, GCFlag, Heap};
use crate::src::wasm::c_api::StoreImpl;
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_module_builder::{ImportEncoding, WasmModuleBuilder};
use crate::src::wasm::wasm_opcodes::EXPR_CALL_FUNCTION;
use crate::test_::wasm_api_tests::wasm_api_test::WasmCapiTest;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable, get_type_id_wasm_capi_test,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};
use crate::third_party::wasm_api::wasm::{
    Extern, Func, FuncType, Instance, Module, Trap, Val, VecExtern, VecValType, destroyer, vec,
};

pub static G_CALLBACK_CALLED: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn callback(args: *const vec<Val>, results: *mut vec<Val>) -> unique_ptr<Trap, destroyer> {
    *G_CALLBACK_CALLED.p() = true;
    unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTestSerializeTest {
    pub base: WasmCapiTest,
}

impl WasmCapiTestSerializeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut sig = Signature::<ValueType>::new(0, 0, std::ptr::null::<ValueType>());
        let callback_index = WasmModuleBuilder::add_import_function_sig(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"callback".as_ptr(),
                __size: 8,
                _of: std::marker::PhantomData,
            },
            &raw const sig,
            basic_string_view::<i8, CharTraitsI8>::new(),
            false,
            ImportEncoding::Regular,
        );
        let mut code: [u8; 2] = [EXPR_CALL_FUNCTION as u8, callback_index as u8];
        WasmCapiTest::add_exported_function(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, CharTraitsI8> { __data: c"run".as_ptr(), __size: 3, _of: std::marker::PhantomData },
            &raw mut code as *mut u8,
            size_of::<[u8; 2]>(),
            &raw mut sig,
        );
        WasmCapiTest::compile(this as *mut WasmCapiTest);
        rt::object!(vec<i8>, serialized = Module::serialize(WasmCapiTest::module(this as *mut WasmCapiTest)));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new::<vec<i8>>(serialized),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/wasm-api-tests/serialize.cc".as_ptr(),
                            __size: 38,
                            _of: std::marker::PhantomData,
                        },
                        33,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"serialized".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // We reset the module and collect it to make sure the NativeModuleCache does
        // not contain it anymore. Otherwise deserialization will not happen.
        WasmCapiTest::reset_module(this as *mut WasmCapiTest);
        {
            let isolate = StoreImpl::i_isolate(WasmCapiTest::store(this as *mut WasmCapiTest) as *const StoreImpl);
            let _isolate_scope = rt::scoped(IsolateScope::new(isolate as *mut Isolate));
            // This method might be called on a thread that's not bound to any Isolate
            // and thus pointer compression schemes might have cage base value unset.
            // Ensure cage bases are initialized so that the V8 heap can be accessed.
            let heap = isolate::Isolate::heap(isolate);
            // We need to invoke GC without stack, otherwise the native module may
            // survive.
            rt::object!(no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(heap));
            Heap::precise_collect_all_garbage(
                heap,
                <Flags<GCFlag, u8>>::from_flag_gc_flag(GCFlag::Forced),
                GarbageCollectionReason::Testing,
                NO_GC_CALLBACK_FLAGS,
            );
            Heap::precise_collect_all_garbage(
                heap,
                <Flags<GCFlag, u8>>::from_flag_gc_flag(GCFlag::Forced),
                GarbageCollectionReason::Testing,
                NO_GC_CALLBACK_FLAGS,
            );
        }
        rt::scoped!(unique_ptr<Module, destroyer>, deserialized = Module::deserialize(WasmCapiTest::store(this as *mut WasmCapiTest), serialized));
        // Try to serialize the module again. This can fail if deserialization does
        // not set up a clean state.
        {
            rt::temp!(t, vec<i8>);
            Module::serialize(t.p(), deserialized.arrow());
            t.live();
        }
        rt::scoped!(unique_ptr<FuncType, destroyer>, callback_type = {
            rt::temp!(t, VecValType);
            rt::temp!(t_2, VecValType);
            VecValType::make(t.p());
            FuncType::make(t.live(), {
                VecValType::make(t_2.p());
                t_2.live()
            })
        });
        rt::scoped!(unique_ptr<Func, destroyer>, callback = Func::make(WasmCapiTest::store(this as *mut WasmCapiTest), callback_type.get(), Some(self::callback)));
        let mut imports = rt::room!(vec<*mut Extern>);
        vec::<*mut Extern>::make_with_args_extern(&raw mut imports, callback.get());
        let _imports = rt::guard(&raw mut imports);
        rt::scoped!(unique_ptr<Instance, destroyer>, instance = Instance::make(WasmCapiTest::store(this as *mut WasmCapiTest), deserialized.get(), &raw const imports, std::ptr::null_mut::<unique_ptr<Trap, destroyer>>()));
        rt::object!(VecExtern, exports = Instance::exports(instance.arrow()));
        let run = Extern::func((*VecExtern::index(exports, 0)).arrow());
        *G_CALLBACK_CALLED.p() = false;
        let mut rets = rt::room!(vec<Val>);
        vec::<Val>::make_uninitialized(&raw mut rets, 0);
        let _rets = rt::guard(&raw mut rets);
        {
            rt::temp!(t, vec<Val>);
            rt::temp!(t_2, unique_ptr<Trap, destroyer>);
            vec::<Val>::make_uninitialized(t.p(), 0);
            *t_2.p() = Func::call(run, t.live(), &raw mut rets);
            t_2.live();
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(*G_CALLBACK_CALLED.p()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/wasm-api-tests/serialize.cc".as_ptr(),
                            __size: 38,
                            _of: std::marker::PhantomData,
                        },
                        72,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"g_callback_called".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrWasmCapiTestSerializeTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"WasmCapiTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"Serialize".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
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
                get_type_id_wasm_capi_test(),
                SuiteApiResolver::<WasmCapiTest>::get_set_up_case_or_suite(
                    c"../../test/wasm-api-tests/serialize.cc".as_ptr(),
                    25,
                ),
                SuiteApiResolver::<WasmCapiTest>::get_tear_down_case_or_suite(
                    c"../../test/wasm-api-tests/serialize.cc".as_ptr(),
                    25,
                ),
                UniquePtrWasmCapiTestSerializeTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<WasmCapiTestSerializeTest>>(
                        TestFactoryImplVtable::<WasmCapiTestSerializeTest>::new_wasm_capi_test_serialize_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl WasmCapiTestSerializeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmCapiTest::construct(this as *mut WasmCapiTest);
        (*this).base.base.vptr = &raw const WASM_CAPI_TEST_SERIALIZE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmCapiTest::destroy(this as *mut WasmCapiTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTestSerializeTestVtable {
    pub destroy: unsafe fn(*mut WasmCapiTestSerializeTest),
    pub delete: unsafe fn(*mut WasmCapiTestSerializeTest),
    pub set_up: unsafe fn(*mut WasmCapiTestSerializeTest),
    pub tear_down: unsafe fn(*mut WasmCapiTestSerializeTest),
    pub test_body: unsafe fn(*mut WasmCapiTestSerializeTest),
    pub setup: unsafe fn(*mut WasmCapiTestSerializeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_CAPI_TEST_SERIALIZE_TEST_VTABLE: rt::Const<(rt::VTable<WasmCapiTestSerializeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmCapiTestSerializeTestVtable {
            destroy: WasmCapiTestSerializeTest::destroy,
            delete: |p0| unsafe {
                WasmCapiTestSerializeTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: WasmCapiTestSerializeTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
