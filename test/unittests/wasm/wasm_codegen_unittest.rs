// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-codegen-unittest.cc

use std::ptr;
use crate::imports::stderr;
use crate::include::v8_isolate;
use crate::include::v8_array_buffer::{ArrayBuffer, BackingStoreInitializationMode};
use crate::include::v8_context::Context;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::Object;
use crate::include::v8_primitive::{NewStringType, String};
use crate::include::v8_value::Value;
use crate::lib::memory::{
    UniquePtrWasmCodegenTestPropertiesOfCodegenCallbacksTest,
    UniquePtrWasmCodegenTestWasmModuleObjectCompileFailureTest, allocator, make_unique,
};
use crate::lib::span::span;
use crate::lib::string::string;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, check_eq};
use crate::src::base::macros::arraysize_2;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::HandleScope;
use crate::src::objects::contexts::NativeContext;
use crate::src::wasm::wasm_module_builder::ZoneBuffer;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_codegen_test;
use crate::test_::unittests::heap::heap_utils::{TestWithHeapInternals, WithCppHeap};
use crate::test_::unittests::test_utils::{
    CountersMode, TestWithHeapInternalsAndContext, TestWithPlatform, WithIsolateMixin, WithIsolateScopeMixin,
};
use crate::test_::unittests::wasm::wasm_runner::WithWasmTrapHandlerMixin;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

// Tests effects of (CSP) "unsafe-eval" and "wasm-eval" callback functions.
//
// Note: These tests are in a separate test file because the tests dynamically
// change the isolate in terms of allow_wasm_code_gen_callback.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodegenTest {
    pub base: WithWasmTrapHandlerMixin<TestWithHeapInternalsAndContext>,
}

rt::derives!(WasmCodegenTest, base: WithWasmTrapHandlerMixin<TestWithHeapInternalsAndContext>);

impl WasmCodegenTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithWasmTrapHandlerMixin::<TestWithHeapInternalsAndContext>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_CODEGEN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WithWasmTrapHandlerMixin::<TestWithHeapInternalsAndContext>::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodegenTestVtable {
    pub destroy: unsafe fn(*mut WasmCodegenTest),
    pub delete: unsafe fn(*mut WasmCodegenTest),
    pub set_up: unsafe fn(*mut WasmCodegenTest),
    pub tear_down: unsafe fn(*mut WasmCodegenTest),
    pub test_body: unsafe fn(*mut WasmCodegenTest),
    pub setup: unsafe fn(*mut WasmCodegenTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_CODEGEN_TEST_VTABLE: rt::Const<(rt::VTable<WasmCodegenTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmCodegenTestVtable {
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

/// Possible values for callback pointers.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TestValue {
    /// no callback.
    TestUsingNull,
    /// callback returning false.
    TestUsingFalse,
    /// callbacl returning true.
    TestUsingTrue,
}

pub const NUM_TEST_VALUES: i32 = 3;

pub static TEST_VALUE_NAME: rt::Global<[Ptr<i8>; NUM_TEST_VALUES as usize]> =
    rt::Global::new([Ptr::new(c"null".as_ptr()), Ptr::new(c"false".as_ptr()), Ptr::new(c"true".as_ptr())]);

/// Defined to simplify iterating over TestValues;
pub static ALL_TEST_VALUES: rt::Const<[TestValue; NUM_TEST_VALUES as usize]> =
    rt::Const::new([TestValue::TestUsingNull, TestValue::TestUsingFalse, TestValue::TestUsingTrue]);

/// This list holds the results of setting allow_wasm_code_gen_callback using
/// TestValue's. The value in the list is true if code gen is
/// allowed, and false otherwise.
pub static EXPECTED_RESULTS: rt::Const<[bool; NUM_TEST_VALUES as usize]> = rt::Const::new([true, false, true]);

pub unsafe fn true_callback_plain(p0: usize, p1: usize) -> bool {
    true_callback(rt::same_bytes(p0), rt::same_bytes(p1))
}

pub unsafe fn true_callback(p1: Local<Context>, p2: Local<String>) -> bool { true }

pub unsafe fn false_callback_plain(p0: usize, p1: usize) -> bool {
    false_callback(rt::same_bytes(p0), rt::same_bytes(p1))
}

pub unsafe fn false_callback(p1: Local<Context>, p2: Local<String>) -> bool { false }

/// Defines the Callback to use for the corresponding TestValue.
pub static CALLBACK: rt::Global<[Option<unsafe fn(usize, usize) -> bool>; NUM_TEST_VALUES as usize]> =
    rt::Global::new([None, Some(false_callback_plain), Some(true_callback_plain)]);

pub unsafe fn build_trivial_module(zone: Ptr<Zone>, buffer: Ptr<ZoneBuffer>) {
    let builder = zone.make_wasm_module_builder(zone);
    builder.write_to(buffer);
}

pub unsafe fn test_module(isolate: Ptr<Isolate>, wire_bytes: span<u8>) -> bool {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let v8_isolate = isolate.cast::<v8_isolate::Isolate>();
    let context = Utils::to_local::<NativeContext, _, Context>(isolate.native_context());
    // Get the "WebAssembly.Module" function.
    let get_property = move |obj: Local<Object>, property_name: Ptr<i8>| -> Local<Object> {
        let name = Ptr::to(&mut String::new_from_utf8(v8_isolate, property_name, NewStringType::Internalized, -1))
            .to_local_checked();
        Ptr::to(&mut obj.get(context, Local::from_local(name))).to_local_checked().as_()
    };
    let wasm_class: Local<Object> = get_property(context.global(), c"WebAssembly".p());
    let module_class: Local<Object> = get_property(wasm_class, c"Module".p());
    // Create an arraybuffer with the wire bytes.
    let buf = ArrayBuffer::make_usize(v8_isolate, wire_bytes.size(), BackingStoreInitializationMode::ZeroInitialized);
    rt::memcpy(rt::scoped(buf.get_backing_store()).0.data(), wire_bytes.data().cast::<rt::c_void>(), wire_bytes.size());
    // Now call the "WebAssembly.Module" function with the array buffer. Return
    // true if this succeeded, false otherwise.
    rt::object!(try_catch = TryCatch::construct(v8_isolate));
    let mut args: [Local<Value>; 1] = [Local::<Value>::from_local_array_buffer(buf)];
    let module_object = module_class.call_as_constructor(context, arraysize_2!(args), args.p().cast());
    check_eq!(try_catch.has_caught(), module_object.is_empty(), c"try_catch.HasCaught() == module_object.IsEmpty()");
    !module_object.is_empty()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodegenTestPropertiesOfCodegenCallbacksTest {
    pub base: WasmCodegenTest,
}

rt::derives!(WasmCodegenTestPropertiesOfCodegenCallbacksTest, base: WasmCodegenTest);

impl WasmCodegenTestPropertiesOfCodegenCallbacksTest {
    pub unsafe fn test_body(&self) {
        rt::object!(allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(allocator, c"TestBody".p()));
        let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE);
        build_trivial_module(zone, buffer.p());
        let wire_bytes = span::<u8>::from_value_zone_buffer(buffer.p());
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self);
        let _scope = rt::scoped(HandleScope::new(isolate));
        for wasm_codegen in rt::values_in(ALL_TEST_VALUES.p()) {
            rt::fprintf(
                *stderr.p(),
                c"Test wasm_codegen = %s\n".p(),
                rt::va!(*TEST_VALUE_NAME.p().cast::<Ptr<i8>>().offset(wasm_codegen as isize)),
            );
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self)
                .set_allow_wasm_code_generation_callback(
                    *CALLBACK.p().cast::<Option<unsafe fn(usize, usize) -> bool>>().offset(wasm_codegen as isize),
                );
            let found = test_module(isolate, wire_bytes);
            let expected = *EXPECTED_RESULTS.p().cast::<bool>().offset(wasm_codegen as isize);
            check_eq!(expected, found, c"expected == found");
            TestWithHeapInternals::invoke_memory_reducing_major_gcs(self);
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmCodegenTest".p(), rt::zeroed!(allocator<i8>))).0), c"PropertiesOfCodegenCallbacks".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-codegen-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 99)).0), get_type_id_wasm_codegen_test(), SuiteApiResolver::<WasmCodegenTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-codegen-unittest.cc".p(), 99), SuiteApiResolver::<WasmCodegenTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-codegen-unittest.cc".p(), 99), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmCodegenTestPropertiesOfCodegenCallbacksTest>(TestFactoryImpl::<WasmCodegenTestPropertiesOfCodegenCallbacksTest>::new_wasm_codegen_test_properties_of_codegen_callbacks_test())).0).release().cast())
    };
}

impl WasmCodegenTestPropertiesOfCodegenCallbacksTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmCodegenTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_CODEGEN_TEST_PROPERTIES_OF_CODEGEN_CALLBACKS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmCodegenTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodegenTestPropertiesOfCodegenCallbacksTestVtable {
    pub destroy: unsafe fn(*mut WasmCodegenTestPropertiesOfCodegenCallbacksTest),
    pub delete: unsafe fn(*mut WasmCodegenTestPropertiesOfCodegenCallbacksTest),
    pub set_up: unsafe fn(*mut WasmCodegenTestPropertiesOfCodegenCallbacksTest),
    pub tear_down: unsafe fn(*mut WasmCodegenTestPropertiesOfCodegenCallbacksTest),
    pub test_body: unsafe fn(*mut WasmCodegenTestPropertiesOfCodegenCallbacksTest),
    pub setup: unsafe fn(*mut WasmCodegenTestPropertiesOfCodegenCallbacksTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_CODEGEN_TEST_PROPERTIES_OF_CODEGEN_CALLBACKS_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmCodegenTestPropertiesOfCodegenCallbacksTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmCodegenTestPropertiesOfCodegenCallbacksTestVtable {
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
pub struct WasmCodegenTestWasmModuleObjectCompileFailureTest {
    pub base: WasmCodegenTest,
}

rt::derives!(WasmCodegenTestWasmModuleObjectCompileFailureTest, base: WasmCodegenTest);

impl WasmCodegenTestWasmModuleObjectCompileFailureTest {
    pub unsafe fn test_body(&self) {
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self);
        let _scope = rt::scoped(HandleScope::new(isolate));
        check!(!test_module(isolate, span::from_arr::<4>(WIRE_BYTES.p())), c"!TestModule(isolate, wire_bytes)");
    }
}

pub static WASM_CODEGEN_TEST_WASM_MODULE_OBJECT_COMPILE_FAILURE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_codegen_test_wasm_module_object_compile_failure_test_test_info() {
    *WASM_CODEGEN_TEST_WASM_MODULE_OBJECT_COMPILE_FAILURE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmCodegenTest".p(), rt::zeroed!(allocator<i8>))).0), c"WasmModuleObjectCompileFailure".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-codegen-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 118)).0), get_type_id_wasm_codegen_test(), SuiteApiResolver::<WasmCodegenTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-codegen-unittest.cc".p(), 118), SuiteApiResolver::<WasmCodegenTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-codegen-unittest.cc".p(), 118), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmCodegenTestWasmModuleObjectCompileFailureTest>(TestFactoryImpl::<WasmCodegenTestWasmModuleObjectCompileFailureTest>::new_wasm_codegen_test_wasm_module_object_compile_failure_test())).0).release().cast())
    };
}

pub static WIRE_BYTES: rt::Const<[u8; 4]> = rt::Const::new([0xDE, 0xAD, 0xBE, 0xEF]);

impl WasmCodegenTestWasmModuleObjectCompileFailureTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmCodegenTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_CODEGEN_TEST_WASM_MODULE_OBJECT_COMPILE_FAILURE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmCodegenTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodegenTestWasmModuleObjectCompileFailureTestVtable {
    pub destroy: unsafe fn(*mut WasmCodegenTestWasmModuleObjectCompileFailureTest),
    pub delete: unsafe fn(*mut WasmCodegenTestWasmModuleObjectCompileFailureTest),
    pub set_up: unsafe fn(*mut WasmCodegenTestWasmModuleObjectCompileFailureTest),
    pub tear_down: unsafe fn(*mut WasmCodegenTestWasmModuleObjectCompileFailureTest),
    pub test_body: unsafe fn(*mut WasmCodegenTestWasmModuleObjectCompileFailureTest),
    pub setup: unsafe fn(*mut WasmCodegenTestWasmModuleObjectCompileFailureTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_CODEGEN_TEST_WASM_MODULE_OBJECT_COMPILE_FAILURE_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmCodegenTestWasmModuleObjectCompileFailureTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmCodegenTestWasmModuleObjectCompileFailureTestVtable {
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
