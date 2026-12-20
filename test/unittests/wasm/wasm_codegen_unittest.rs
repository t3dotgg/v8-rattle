// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-codegen-unittest.cc

use crate::imports::stderr;
use crate::include::v8_isolate;
use crate::include::v8_array_buffer::{ArrayBuffer, ArrayBufferBase, BackingStore, BackingStoreInitializationMode};
use crate::include::v8_context::Context;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_object::Object;
use crate::include::v8_primitive::{NewStringType, String};
use crate::include::v8_value::Value;
use crate::lib::memory::{
    UniquePtrWasmCodegenTestPropertiesOfCodegenCallbacksTest,
    UniquePtrWasmCodegenTestWasmModuleObjectCompileFailureTest, allocator, make_unique,
};
use crate::lib::span::span;
use crate::lib::string::basic_string;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, check_eq_4};
use crate::src::base::macros::arraysize_2;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::HandleScope;
use crate::src::objects::contexts::NativeContext;
use crate::src::wasm::wasm_module_builder::{WasmModuleBuilder, ZoneBuffer};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_codegen_test;
use crate::test_::unittests::heap::heap_utils::WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin;
use crate::test_::unittests::test_utils::{
    WithContextMixinVtable, WithIsolateMixinTestWithPlatformWithCppHeap, WithIsolateScopeMixinVtable,
};
use crate::test_::unittests::wasm::wasm_runner::WithWasmTrapHandlerMixin;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

// Tests effects of (CSP) "unsafe-eval" and "wasm-eval" callback functions.
//
// Note: These tests are in a separate test file because the tests dynamically
// change the isolate in terms of allow_wasm_code_gen_callback.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodegenTest {
    pub base: WithWasmTrapHandlerMixin<
        WithContextMixinVtable<
            WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
        >,
    >,
}

impl WasmCodegenTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithWasmTrapHandlerMixin::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::construct(this as *mut WithWasmTrapHandlerMixin<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>);
        *(this as *mut *const rt::Table) = &raw const WASM_CODEGEN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithWasmTrapHandlerMixin::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::destroy(this as *mut WithWasmTrapHandlerMixin<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>);
    }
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
    type_info: std::ptr::null(),
    slots: WasmCodegenTestVtable {
        destroy: WasmCodegenTest::destroy,
        delete: |p0| unsafe {
            WasmCodegenTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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

pub static TEST_VALUE_NAME: rt::Global<[*const i8; NUM_TEST_VALUES as usize]> =
    rt::Global::new([c"null".as_ptr(), c"false".as_ptr(), c"true".as_ptr()]);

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
    rt::Global::new([
        None,
        Some(false_callback_plain as unsafe fn(usize, usize) -> bool),
        Some(true_callback_plain as unsafe fn(usize, usize) -> bool),
    ]);

pub unsafe fn build_trivial_module(zone: *mut Zone, buffer: *mut ZoneBuffer) {
    let builder = Zone::make_zone::<WasmModuleBuilder>(zone, zone);
    WasmModuleBuilder::write_to(builder, buffer);
}

pub unsafe fn test_module(isolate: *mut Isolate, wire_bytes: span<u8, *const u8>) -> bool {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let v8_isolate = isolate as *mut v8_isolate::Isolate;
    let context = Utils::to_local::<NativeContext, Context>(Isolate::native_context(isolate));
    // Get the "WebAssembly.Module" function.
    let get_property = TestModuleClosure { context, v8_isolate };
    let wasm_class = TestModuleClosure::call(
        &raw const get_property,
        Context::global(Local::<Context>::arrow(&raw const context)),
        c"WebAssembly".as_ptr(),
    );
    let module_class = TestModuleClosure::call(&raw const get_property, wasm_class, c"Module".as_ptr());
    // Create an arraybuffer with the wire bytes.
    let buf = ArrayBuffer::make_usize(v8_isolate, wire_bytes.size(), BackingStoreInitializationMode::ZeroInitialized);
    rt::memcpy(
        BackingStore::data(
            rt::scoped(ArrayBufferBase::get_backing_store(
                Local::<ArrayBuffer>::arrow(&raw const buf) as *mut ArrayBufferBase
            ))
            .0
            .arrow(),
        ),
        wire_bytes.data() as *const rt::c_void,
        wire_bytes.size(),
    );
    // Now call the "WebAssembly.Module" function with the array buffer. Return
    // true if this succeeded, false otherwise.
    rt::object!(try_catch = TryCatch::construct(v8_isolate));
    let mut args: [Local<Value>; 1] = [Local::<Value>::from_local_array_buffer(buf)];
    let module_object = Object::call_as_constructor(
        Local::<Object>::arrow(&raw const module_class),
        context,
        arraysize_2!(args),
        &raw mut args as *mut Local<Value>,
    );
    check_eq_4!(
        TryCatch::has_caught(try_catch),
        module_object.is_empty(),
        c"try_catch.HasCaught() == module_object.IsEmpty()"
    );
    !module_object.is_empty()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestModuleClosure {
    pub context: Local<Context>,
    pub v8_isolate: *mut v8_isolate::Isolate,
}

impl TestModuleClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: Local<Object>, property_name: *const i8) -> Local<Object> {
        let name = MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
            (*this).v8_isolate,
            property_name,
            NewStringType::Internalized,
            -1,
        ));
        MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&raw const obj),
            (*this).context,
            Local::<Value>::from_local(name),
        ))
        .as_()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodegenTestPropertiesOfCodegenCallbacksTest {
    pub base: WasmCodegenTest,
}

impl WasmCodegenTestPropertiesOfCodegenCallbacksTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(allocator, c"TestBody".as_ptr()));
        let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE);
        build_trivial_module(zone, &raw mut buffer);
        let wire_bytes = span::<u8, *const u8>::from_r_zone_buffer(&raw mut buffer);
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
            this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
        );
        let _scope = rt::scoped(HandleScope::new(isolate));
        for wasm_codegen in rt::values_in(ALL_TEST_VALUES.p()) {
            rt::fprintf(
                *stderr.p(),
                c"Test wasm_codegen = %s\n".as_ptr(),
                rt::va!(*(TEST_VALUE_NAME.p() as *mut *const i8).offset(wasm_codegen as isize)),
            );
            v8_isolate::Isolate::set_allow_wasm_code_generation_callback(
                WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                    this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
                ),
                *(CALLBACK.p() as *mut Option<unsafe fn(usize, usize) -> bool>).offset(wasm_codegen as isize),
            );
            let found = test_module(isolate, wire_bytes);
            let expected = *(EXPECTED_RESULTS.p() as *const bool).offset(wasm_codegen as isize);
            check_eq_4!(expected, found, c"expected == found");
            WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_memory_reducing_major_gcs(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmCodegenTestPropertiesOfCodegenCallbacksTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmCodegenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PropertiesOfCodegenCallbacks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-codegen-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    99,
                );
                t_2.live()
            },
            get_type_id_wasm_codegen_test(),
            SuiteApiResolver::<WasmCodegenTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-codegen-unittest.cc".as_ptr(),
                99,
            ),
            SuiteApiResolver::<WasmCodegenTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-codegen-unittest.cc".as_ptr(),
                99,
            ),
            UniquePtrWasmCodegenTestPropertiesOfCodegenCallbacksTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmCodegenTestPropertiesOfCodegenCallbacksTest>>(TestFactoryImplVtable::<WasmCodegenTestPropertiesOfCodegenCallbacksTest>::new_wasm_codegen_test_properties_of_codegen_callbacks_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmCodegenTestPropertiesOfCodegenCallbacksTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmCodegenTest::construct(this as *mut WasmCodegenTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_CODEGEN_TEST_PROPERTIES_OF_CODEGEN_CALLBACKS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmCodegenTest::destroy(this as *mut WasmCodegenTest); }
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
    type_info: std::ptr::null(),
    slots: WasmCodegenTestPropertiesOfCodegenCallbacksTestVtable {
        destroy: WasmCodegenTestPropertiesOfCodegenCallbacksTest::destroy,
        delete: |p0| unsafe {
            WasmCodegenTestPropertiesOfCodegenCallbacksTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmCodegenTestPropertiesOfCodegenCallbacksTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodegenTestWasmModuleObjectCompileFailureTest {
    pub base: WasmCodegenTest,
}

impl WasmCodegenTestWasmModuleObjectCompileFailureTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
            this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
        );
        let _scope = rt::scoped(HandleScope::new(isolate));
        check!(
            !test_module(isolate, span::<u8, *const u8>::from_arr::<4>(WIRE_BYTES.p())),
            c"!TestModule(isolate, wire_bytes)"
        );
    }
}

pub static WASM_CODEGEN_TEST_WASM_MODULE_OBJECT_COMPILE_FAILURE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_codegen_test_wasm_module_object_compile_failure_test_test_info() {
    *WASM_CODEGEN_TEST_WASM_MODULE_OBJECT_COMPILE_FAILURE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmCodegenTestWasmModuleObjectCompileFailureTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmCodegenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WasmModuleObjectCompileFailure".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-codegen-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    118,
                );
                t_2.live()
            },
            get_type_id_wasm_codegen_test(),
            SuiteApiResolver::<WasmCodegenTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-codegen-unittest.cc".as_ptr(),
                118,
            ),
            SuiteApiResolver::<WasmCodegenTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-codegen-unittest.cc".as_ptr(),
                118,
            ),
            UniquePtrWasmCodegenTestWasmModuleObjectCompileFailureTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmCodegenTestWasmModuleObjectCompileFailureTest>>(TestFactoryImplVtable::<WasmCodegenTestWasmModuleObjectCompileFailureTest>::new_wasm_codegen_test_wasm_module_object_compile_failure_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static WIRE_BYTES: rt::Const<[u8; 4]> = rt::Const::new([0xDE, 0xAD, 0xBE, 0xEF]);

impl WasmCodegenTestWasmModuleObjectCompileFailureTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmCodegenTest::construct(this as *mut WasmCodegenTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_CODEGEN_TEST_WASM_MODULE_OBJECT_COMPILE_FAILURE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmCodegenTest::destroy(this as *mut WasmCodegenTest); }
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
    type_info: std::ptr::null(),
    slots: WasmCodegenTestWasmModuleObjectCompileFailureTestVtable {
        destroy: WasmCodegenTestWasmModuleObjectCompileFailureTest::destroy,
        delete: |p0| unsafe {
            WasmCodegenTestWasmModuleObjectCompileFailureTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmCodegenTestWasmModuleObjectCompileFailureTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
