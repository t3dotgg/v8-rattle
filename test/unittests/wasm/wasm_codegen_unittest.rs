// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-codegen-unittest.cc

use crate::imports::stderr;
use crate::include::v8_array_buffer::{ArrayBuffer, ArrayBufferBase, BackingStore, backing_store_initialization_mode};
use crate::include::v8_context::Context;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_object::Object;
use crate::include::v8_primitive::{String_, new_string_type};
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_072e, unique_ptr_3798};
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::basic_string;
use crate::src::api::api::Utils;
use crate::src::base::logging::{CmpEQImpl_bool_bool, V8_Fatal};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::HandleScope;
use crate::src::wasm::wasm_module_builder::{WasmModuleBuilder, ZoneBuffer};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_WasmCodegenTest;
use crate::test_::unittests::heap::heap_utils::TestWithHeapInternals;
use crate::test_::unittests::test_utils::{
    WithContextMixin, WithIsolateMixin_WithCppHeap_TestWithPlatform, WithIsolateScopeMixin,
};
use crate::test_::unittests::wasm::wasm_runner::WithWasmTrapHandlerMixin;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

// Tests effects of (CSP) "unsafe-eval" and "wasm-eval" callback functions.
//
// Note: These tests are in a separate test file because the tests dynamically
// change the isolate in terms of allow_wasm_code_gen_callback.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodegenTest {
    pub base: WithWasmTrapHandlerMixin<WithContextMixin<TestWithHeapInternals>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodegenTest_vtable {
    pub destroy: unsafe fn(*mut WasmCodegenTest),
    pub delete: unsafe fn(*mut WasmCodegenTest),
    pub SetUp: unsafe fn(*mut WasmCodegenTest),
    pub TearDown: unsafe fn(*mut WasmCodegenTest),
    pub TestBody: unsafe fn(*mut WasmCodegenTest),
    pub Setup: unsafe fn(*mut WasmCodegenTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmCodegenTest_VTABLE: rt::Const<(rt::VTable<WasmCodegenTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmCodegenTest_vtable {
        destroy: WasmCodegenTest::dtor,
        delete: |p0| unsafe {
            WasmCodegenTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmCodegenTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithWasmTrapHandlerMixin::<WithContextMixin<TestWithHeapInternals>>::wasm_ctor_b331d(
            this as *mut WithWasmTrapHandlerMixin<WithContextMixin<TestWithHeapInternals>>,
        );
        *(this as *mut *const rt::Table) = &raw const WasmCodegenTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithWasmTrapHandlerMixin::<WithContextMixin<TestWithHeapInternals>>::wasm_dtor_1556d(
            this as *mut WithWasmTrapHandlerMixin<WithContextMixin<TestWithHeapInternals>>,
        );
    }
}

/// Possible values for callback pointers.
pub type TestValue = u32;
/// no callback.
pub const kTestUsingNull: TestValue = 0;
/// callback returning false.
pub const kTestUsingFalse: TestValue = 1;
/// callbacl returning true.
pub const kTestUsingTrue: TestValue = 2;

pub const kNumTestValues: i32 = 3;

pub static TestValueName: rt::Global<[*const i8; kNumTestValues as usize]> =
    rt::Global::new([c"null".as_ptr(), c"false".as_ptr(), c"true".as_ptr()]);

/// Defined to simplify iterating over TestValues;
pub static AllTestValues: rt::Const<[TestValue; kNumTestValues as usize]> =
    rt::Const::new([kTestUsingNull, kTestUsingFalse, kTestUsingTrue]);

/// This list holds the results of setting allow_wasm_code_gen_callback using
/// TestValue's. The value in the list is true if code gen is
/// allowed, and false otherwise.
pub static ExpectedResults: rt::Const<[bool; kNumTestValues as usize]> = rt::Const::new([true, false, true]);

pub unsafe fn TrueCallback_plain(p0: usize, p1: usize) -> bool { TrueCallback(rt::same_bytes(p0), rt::same_bytes(p1)) }

pub unsafe fn TrueCallback(p1: Local<Context>, p2: Local<String_>) -> bool { true }

pub unsafe fn FalseCallback_plain(p0: usize, p1: usize) -> bool {
    FalseCallback(rt::same_bytes(p0), rt::same_bytes(p1))
}

pub unsafe fn FalseCallback(p1: Local<Context>, p2: Local<String_>) -> bool { false }

/// Defines the Callback to use for the corresponding TestValue.
pub static Callback: rt::Global<[Option<unsafe fn(usize, usize) -> bool>; kNumTestValues as usize]> =
    rt::Global::new([
        None,
        Some(FalseCallback_plain as unsafe fn(usize, usize) -> bool),
        Some(TrueCallback_plain as unsafe fn(usize, usize) -> bool),
    ]);

pub unsafe fn BuildTrivialModule(zone: *mut Zone, buffer: *mut ZoneBuffer) {
    let builder = Zone::New_WasmModuleBuilder(zone, zone);
    WasmModuleBuilder::WriteTo(builder, buffer);
}

pub unsafe fn TestModule(isolate: *mut Isolate, wire_bytes: __Cr_span_af3c9<u8, *const u8>) -> bool {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let v8_isolate = isolate as *mut crate::include::v8_isolate::Isolate;
    let context = Utils::ToLocal_Handle_NativeContext(Isolate::native_context(isolate));
    // Get the "WebAssembly.Module" function.
    let get_property = TestModule_Lambda { context, v8_isolate };
    let wasm_class = TestModule_Lambda::call(
        &raw const get_property,
        Context::Global(Local::<Context>::op_arrow(&raw const context)),
        c"WebAssembly".as_ptr(),
    );
    let module_class = TestModule_Lambda::call(&raw const get_property, wasm_class, c"Module".as_ptr());
    // Create an arraybuffer with the wire bytes.
    let buf =
        ArrayBuffer::New_usize(v8_isolate, wire_bytes.size(), backing_store_initialization_mode::kZeroInitialized);
    rt::memcpy(
        BackingStore::Data(
            rt::scoped(ArrayBufferBase::GetBackingStore(
                Local::<ArrayBuffer>::op_arrow(&raw const buf) as *mut ArrayBufferBase
            ))
            .0
            .op_arrow(),
        ),
        wire_bytes.data() as *const rt::c_void,
        wire_bytes.size(),
    );
    // Now call the "WebAssembly.Module" function with the array buffer. Return
    // true if this succeeded, false otherwise.
    rt::local!(try_catch, TryCatch);
    TryCatch::ctor(try_catch, v8_isolate);
    let _try_catch = rt::guard(try_catch);
    let mut args: [Local<Value>; 1] = [Local::<Value>::new_T_373::<ArrayBuffer>(buf)];
    let module_object = Object::CallAsConstructor(
        Local::<Object>::op_arrow(&raw const module_class),
        context,
        rt::len(&raw const args) as i32,
        &raw mut args as *mut Local<Value>,
    );
    let _cmp = CmpEQImpl_bool_bool(TryCatch::HasCaught(try_catch), module_object.IsEmpty());
    rt::check!(_cmp, V8_Fatal, c"try_catch.HasCaught() == module_object.IsEmpty()");
    !module_object.IsEmpty()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestModule_Lambda {
    pub context: Local<Context>,
    pub v8_isolate: *mut crate::include::v8_isolate::Isolate,
}

impl TestModule_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: Local<Object>, property_name: *const i8) -> Local<Object> {
        let name = MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
            (*this).v8_isolate,
            property_name,
            new_string_type::kInternalized,
            -1,
        ));
        MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local::<Object>::op_arrow(&raw const obj),
            (*this).context,
            Local::<Value>::new_T_373::<String_>(name),
        ))
        .v8_As_const_432_fa655::<Object>()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodegenTest_PropertiesOfCodegenCallbacks_Test {
    pub base: WasmCodegenTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodegenTest_PropertiesOfCodegenCallbacks_Test_vtable {
    pub destroy: unsafe fn(*mut WasmCodegenTest_PropertiesOfCodegenCallbacks_Test),
    pub delete: unsafe fn(*mut WasmCodegenTest_PropertiesOfCodegenCallbacks_Test),
    pub SetUp: unsafe fn(*mut WasmCodegenTest_PropertiesOfCodegenCallbacks_Test),
    pub TearDown: unsafe fn(*mut WasmCodegenTest_PropertiesOfCodegenCallbacks_Test),
    pub TestBody: unsafe fn(*mut WasmCodegenTest_PropertiesOfCodegenCallbacks_Test),
    pub Setup:
        unsafe fn(*mut WasmCodegenTest_PropertiesOfCodegenCallbacks_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmCodegenTest_PropertiesOfCodegenCallbacks_Test_VTABLE: rt::Const<(
    rt::VTable<WasmCodegenTest_PropertiesOfCodegenCallbacks_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmCodegenTest_PropertiesOfCodegenCallbacks_Test_vtable {
        destroy: WasmCodegenTest_PropertiesOfCodegenCallbacks_Test::dtor,
        delete: |p0| unsafe {
            WasmCodegenTest_PropertiesOfCodegenCallbacks_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmCodegenTest_PropertiesOfCodegenCallbacks_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmCodegenTest_PropertiesOfCodegenCallbacks_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(allocator, AccountingAllocator);
        AccountingAllocator::ctor(allocator);
        let _allocator = rt::guard(allocator);
        rt::local!(zone, Zone);
        Zone::ctor(zone, allocator, c"TestBody".as_ptr());
        let _zone = rt::guard(zone);
        let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::kInitialSize);
        BuildTrivialModule(zone, &raw mut buffer);
        let wire_bytes = __Cr_span_af3c9::<u8, *const u8>::new_ZoneBuffer_ref(&raw mut buffer);
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        );
        let _scope = rt::scoped(HandleScope::new(isolate));
        for wasm_codegen in rt::values_in(AllTestValues.p()) {
            rt::fprintf(
                *stderr.p(),
                c"Test wasm_codegen = %s\n".as_ptr(),
                rt::va!(*(TestValueName.p() as *mut *const i8).offset(wasm_codegen as isize)),
            );
            crate::include::v8_isolate::Isolate::SetAllowWasmCodeGenerationCallback(
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                *(Callback.p() as *mut Option<unsafe fn(usize, usize) -> bool>).offset(wasm_codegen as isize),
            );
            let found = TestModule(isolate, wire_bytes);
            let expected = *(ExpectedResults.p() as *const bool).offset(wasm_codegen as isize);
            let _cmp = CmpEQImpl_bool_bool(expected, found);
            rt::check!(_cmp, V8_Fatal, c"expected == found");
            TestWithHeapInternals::InvokeMemoryReducingMajorGCs(this as *mut TestWithHeapInternals);
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmCodegenTest::ctor(this as *mut WasmCodegenTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmCodegenTest_PropertiesOfCodegenCallbacks_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmCodegenTest_PropertiesOfCodegenCallbacks_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmCodegenTest_PropertiesOfCodegenCallbacks_Test_test_info_() {
    *WasmCodegenTest_PropertiesOfCodegenCallbacks_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_072e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmCodegenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PropertiesOfCodegenCallbacks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmCodegenTest(),
            SuiteApiResolver::<WasmCodegenTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-codegen-unittest.cc".as_ptr(),
                99,
            ),
            SuiteApiResolver::<WasmCodegenTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-codegen-unittest.cc".as_ptr(),
                99,
            ),
            unique_ptr_072e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmCodegenTest_PropertiesOfCodegenCallbacks_Test>>(
                    TestFactoryImpl::<WasmCodegenTest_PropertiesOfCodegenCallbacks_Test>::internal_new_18750(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmCodegenTest_PropertiesOfCodegenCallbacks_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmCodegenTest::dtor(this as *mut WasmCodegenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodegenTest_WasmModuleObjectCompileFailure_Test {
    pub base: WasmCodegenTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodegenTest_WasmModuleObjectCompileFailure_Test_vtable {
    pub destroy: unsafe fn(*mut WasmCodegenTest_WasmModuleObjectCompileFailure_Test),
    pub delete: unsafe fn(*mut WasmCodegenTest_WasmModuleObjectCompileFailure_Test),
    pub SetUp: unsafe fn(*mut WasmCodegenTest_WasmModuleObjectCompileFailure_Test),
    pub TearDown: unsafe fn(*mut WasmCodegenTest_WasmModuleObjectCompileFailure_Test),
    pub TestBody: unsafe fn(*mut WasmCodegenTest_WasmModuleObjectCompileFailure_Test),
    pub Setup:
        unsafe fn(*mut WasmCodegenTest_WasmModuleObjectCompileFailure_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmCodegenTest_WasmModuleObjectCompileFailure_Test_VTABLE: rt::Const<(
    rt::VTable<WasmCodegenTest_WasmModuleObjectCompileFailure_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmCodegenTest_WasmModuleObjectCompileFailure_Test_vtable {
        destroy: WasmCodegenTest_WasmModuleObjectCompileFailure_Test::dtor,
        delete: |p0| unsafe {
            WasmCodegenTest_WasmModuleObjectCompileFailure_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmCodegenTest_WasmModuleObjectCompileFailure_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmCodegenTest_WasmModuleObjectCompileFailure_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        );
        let _scope = rt::scoped(HandleScope::new(isolate));
        rt::check!(
            !TestModule(
                isolate,
                __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_452_73aef::<4>(
                    WasmCodegenTest_WasmModuleObjectCompileFailure_Test_TestBody_wire_bytes.p()
                )
            ),
            V8_Fatal,
            c"!TestModule(isolate, wire_bytes)"
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmCodegenTest::ctor(this as *mut WasmCodegenTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmCodegenTest_WasmModuleObjectCompileFailure_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmCodegenTest_WasmModuleObjectCompileFailure_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmCodegenTest_WasmModuleObjectCompileFailure_Test_test_info_() {
    *WasmCodegenTest_WasmModuleObjectCompileFailure_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3798);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmCodegenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WasmModuleObjectCompileFailure".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmCodegenTest(),
            SuiteApiResolver::<WasmCodegenTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-codegen-unittest.cc".as_ptr(),
                118,
            ),
            SuiteApiResolver::<WasmCodegenTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-codegen-unittest.cc".as_ptr(),
                118,
            ),
            unique_ptr_3798::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmCodegenTest_WasmModuleObjectCompileFailure_Test>>(
                    TestFactoryImpl::<WasmCodegenTest_WasmModuleObjectCompileFailure_Test>::internal_new_7a53c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmCodegenTest_WasmModuleObjectCompileFailure_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmCodegenTest::dtor(this as *mut WasmCodegenTest); }
}

pub static WasmCodegenTest_WasmModuleObjectCompileFailure_Test_TestBody_wire_bytes: rt::Const<[u8; 4]> =
    rt::Const::new([0xDE, 0xAD, 0xBE, 0xEF]);
