// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/wasm-api-tests/serialize.cc

use std::ptr;
use crate::include::v8_callbacks::NO_GC_CALLBACK_FLAGS;
use crate::include::v8_isolate::IsolateScope;
use crate::lib::memory::{UniquePtrWasmCapiTestSerializeTest, allocator, make_unique, unique_ptr};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::flags::GCFlags;
use crate::src::codegen::signature::FunctionSig;
use crate::src::common::globals::GarbageCollectionReason;
use crate::src::heap::heap::{DisableConservativeStackScanningScopeForTesting, GCFlag};
use crate::src::wasm::c_api::StoreImpl;
use crate::src::wasm::wasm_module_builder::ImportEncoding;
use crate::src::wasm::wasm_opcodes::EXPR_CALL_FUNCTION;
use crate::test_::wasm_api_tests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_capi_test;
use crate::test_::wasm_api_tests::wasm_api_test::WasmCapiTest;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};
use crate::third_party::wasm_api::wasm::{
    Extern, Func, FuncType, Instance, Module, Name, Trap, Val, ValType, destroyer, vec,
};
use rt::{Place as _, Ptr, Text as _};

pub static G_CALLBACK_CALLED: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn callback(args: Ptr<vec<Val>>, results: Ptr<vec<Val>>) -> unique_ptr<Trap, destroyer> {
    *G_CALLBACK_CALLED.p().m() = true;
    unique_ptr::from_ptrrtcvoid(Ptr::null())
}

pub unsafe fn callback_plain(p0: *const vec<Val>, p1: *mut vec<Val>) -> unique_ptr<Trap, destroyer> {
    callback(Ptr::new(p0), Ptr::new(p1))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTestSerializeTest {
    pub base: WasmCapiTest,
}

rt::derives!(WasmCapiTestSerializeTest, base: WasmCapiTest);

impl WasmCapiTestSerializeTest {
    pub unsafe fn test_body(&self) {
        let mut sig = FunctionSig::new(0, 0, Ptr::null());
        let callback_index = self.builder().add_import_function_sig(
            string_view::of(c"callback"),
            sig.p(),
            string_view::new(),
            false,
            ImportEncoding::Regular,
        );
        let mut code: [u8; 2] = [EXPR_CALL_FUNCTION as u8, callback_index as u8];
        self.add_exported_function(string_view::of(c"run"), code.p().cast(), rt::len(code.p()), sig.p());
        self.compile();
        rt::object!(Name, serialized = self.module().serialize());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_name(serialized),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/wasm-api-tests/serialize.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"serialized".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        33,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        // We reset the module and collect it to make sure the NativeModuleCache does
        // not contain it anymore. Otherwise deserialization will not happen.
        self.reset_module();
        {
            let isolate = self.store().cast::<StoreImpl>().i_isolate();
            let _isolate_scope = rt::scoped(IsolateScope::new(isolate.cast()));
            // This method might be called on a thread that's not bound to any Isolate
            // and thus pointer compression schemes might have cage base value unset.
            // Ensure cage bases are initialized so that the V8 heap can be accessed.
            let heap = isolate.heap_mut();
            // We need to invoke GC without stack, otherwise the native module may
            // survive.
            rt::object!(no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(heap));
            heap.precise_collect_all_garbage(
                GCFlags::from_flag_gc_flag(GCFlag::Forced),
                GarbageCollectionReason::Testing,
                NO_GC_CALLBACK_FLAGS,
            );
            heap.precise_collect_all_garbage(
                GCFlags::from_flag_gc_flag(GCFlag::Forced),
                GarbageCollectionReason::Testing,
                NO_GC_CALLBACK_FLAGS,
            );
        }
        rt::scoped!(unique_ptr<Module, destroyer>, deserialized = Module::deserialize(self.store(), serialized));
        // Try to serialize the module again. This can fail if deserialization does
        // not set up a clean state.
        {
            rt::object!(Name, t = deserialized.serialize());
        }
        rt::scoped!(unique_ptr<FuncType, destroyer>, callback_type = {
            rt::object!(t = vec::<unique_ptr<ValType, destroyer>>::make());
            rt::object!(t_2 = vec::<unique_ptr<ValType, destroyer>>::make());
            FuncType::make(t, t_2)
        });
        rt::scoped!(unique_ptr<Func, destroyer>, callback = Func::make(self.store(), callback_type.get(), Some(callback_plain)));
        rt::object!(mut imports = vec::<Ptr<Extern>>::make_with_args_func(callback.get()));
        rt::scoped!(unique_ptr<Instance, destroyer>, instance = Instance::make(self.store(), deserialized.get(), imports.p(), Ptr::null()));
        rt::object!(vec<unique_ptr<Extern, destroyer>>, exports = instance.exports());
        let run = exports.index_mut(0).func_mut();
        *G_CALLBACK_CALLED.p().m() = false;
        rt::object!(mut rets = vec::<Val>::make_uninitialized(0));
        {
            rt::object!(t = vec::<Val>::make_uninitialized(0));
            rt::scoped!(unique_ptr<Trap, destroyer>, t_2 = run.call(t, rets.p()));
        }
        expect_true_2!(*G_CALLBACK_CALLED.p(), c"../../test/wasm-api-tests/serialize.cc", c"g_callback_called", 72);
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"WasmCapiTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Serialize".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/wasm-api-tests/serialize.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    25,
                ))
                .0,
            ),
            get_type_id_wasm_capi_test(),
            SuiteApiResolver::<WasmCapiTest>::get_set_up_case_or_suite(
                c"../../test/wasm-api-tests/serialize.cc".p(),
                25,
            ),
            SuiteApiResolver::<WasmCapiTest>::get_tear_down_case_or_suite(
                c"../../test/wasm-api-tests/serialize.cc".p(),
                25,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrWasmCapiTestSerializeTest>(
                    TestFactoryImpl::<WasmCapiTestSerializeTest>::new_wasm_capi_test_serialize_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl WasmCapiTestSerializeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmCapiTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_CAPI_TEST_SERIALIZE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmCapiTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: WasmCapiTestSerializeTestVtable {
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
