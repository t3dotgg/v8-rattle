// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-codegen-unittest.cc

use crate::imports::stderr;
use crate::include::v8_array_buffer::{ArrayBuffer, ArrayBufferBase, BackingStore, backing_store_initialization_mode};
use crate::include::v8_context::Context;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_local_handle::{
    Local_ArrayBuffer, Local_Context, Local_Object, Local_String_, Local_Value, MaybeLocal_String_, MaybeLocal_Value,
};
use crate::include::v8_object::Object;
use crate::include::v8_primitive::{String_, new_string_type};
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::src::api::api::Utils;
use crate::src::base::logging::{CmpEQImpl_bool_bool, V8_Fatal};
use crate::src::copies::lib::span::span_const_u8;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::HandleScope;
use crate::src::wasm::wasm_module_builder::{WasmModuleBuilder, ZoneBuffer};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    make_unique_46f7, make_unique_a81b, unique_ptr_072e, unique_ptr_3798,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_WasmCodegenTest, SuiteApiResolver_WasmCodegenTest,
};
use crate::test_::unittests::heap::heap_utils::TestWithHeapInternals;
use crate::test_::unittests::test_utils::{WithIsolateMixin_WithCppHeap_TestWithPlatform, WithIsolateScopeMixin_0583};
use crate::test_::unittests::wasm::wasm_runner::WithWasmTrapHandlerMixin_TestWithHeapInternalsAndContext;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodegenTest {
    pub base: WithWasmTrapHandlerMixin_TestWithHeapInternalsAndContext,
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
        WithWasmTrapHandlerMixin_TestWithHeapInternalsAndContext::ctor(
            this as *mut WithWasmTrapHandlerMixin_TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) = &raw const WasmCodegenTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithWasmTrapHandlerMixin_TestWithHeapInternalsAndContext::dtor(
            this as *mut WithWasmTrapHandlerMixin_TestWithHeapInternalsAndContext,
        );
    }
}

// Possible values for callback pointers.
pub type TestValue = u32;
pub const kTestUsingNull: TestValue = 0;
pub const kTestUsingFalse: TestValue = 1;
pub const kTestUsingTrue: TestValue = 2;

pub static TestValueName: rt::Global<[*const i8; 3]> =
    rt::Global::new([c"null".as_ptr(), c"false".as_ptr(), c"true".as_ptr()]);

// Defined to simplify iterating over TestValues;
pub static AllTestValues: rt::Const<[TestValue; 3]> = rt::Const::new([kTestUsingNull, kTestUsingFalse, kTestUsingTrue]);

// This list holds the results of setting allow_wasm_code_gen_callback using
// TestValue's. The value in the list is true if code gen is
// allowed, and false otherwise.
pub static ExpectedResults: rt::Const<[bool; 3]> = rt::Const::new([true, false, true]);

pub unsafe fn TrueCallback_plain(p0: usize, p1: usize) -> bool { TrueCallback(rt::same_bytes(p0), rt::same_bytes(p1)) }

pub unsafe fn TrueCallback(p1: Local_Context, p2: Local_String_) -> bool { true }

pub unsafe fn FalseCallback_plain(p0: usize, p1: usize) -> bool {
    FalseCallback(rt::same_bytes(p0), rt::same_bytes(p1))
}

pub unsafe fn FalseCallback(p1: Local_Context, p2: Local_String_) -> bool { false }

// Defines the Callback to use for the corresponding TestValue.
pub static Callback: rt::Global<[Option<unsafe fn(usize, usize) -> bool>; 3]> = rt::Global::new([
    None,
    Some(FalseCallback_plain as unsafe fn(usize, usize) -> bool),
    Some(TrueCallback_plain as unsafe fn(usize, usize) -> bool),
]);

pub unsafe fn BuildTrivialModule(mut zone: *mut Zone, buffer: *mut ZoneBuffer) {
    let builder = Zone::New_WasmModuleBuilder_Zone_ptr_ref(zone, &raw mut zone);
    WasmModuleBuilder::WriteTo(builder, buffer);
}

pub unsafe fn TestModule(isolate: *mut Isolate, wire_bytes: span_const_u8) -> bool {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let v8_isolate = isolate as *mut crate::include::v8_isolate::Isolate;
    let context = Utils::ToLocal_Handle_NativeContext(Isolate::native_context(isolate));
    // Get the "WebAssembly.Module" function.
    let get_property = TestModule_Lambda { context, v8_isolate };
    let wasm_class = TestModule_Lambda::call(
        &raw const get_property,
        Context::Global(Local_Context::op_arrow(&raw const context)),
        c"WebAssembly".as_ptr(),
    );
    let module_class = TestModule_Lambda::call(&raw const get_property, wasm_class, c"Module".as_ptr());
    // Create an arraybuffer with the wire bytes.
    let buf =
        ArrayBuffer::New_usize(v8_isolate, wire_bytes.size(), backing_store_initialization_mode::kZeroInitialized);
    rt::memcpy(
        BackingStore::Data(
            rt::scoped(ArrayBufferBase::GetBackingStore(
                Local_ArrayBuffer::op_arrow(&raw const buf) as *mut ArrayBufferBase
            ))
            .0
            .op_arrow(),
        ),
        wire_bytes.data() as *const rt::c_void,
        wire_bytes.size(),
    );
    // Now call the "WebAssembly.Module" function with the array buffer. Return
    // true if this succeeded, false otherwise.
    let mut try_catch = rt::room!(TryCatch);
    TryCatch::ctor(&raw mut try_catch, v8_isolate);
    let _try_catch = rt::guard(&raw mut try_catch);
    let mut args: [Local_Value; 1] = [Local_Value::new_ArrayBuffer(buf)];
    let module_object = Object::CallAsConstructor(
        Local_Object::op_arrow(&raw const module_class),
        context,
        size_of::<[i8; 1]>() as i32,
        &raw mut args as *mut Local_Value,
    );
    let _cmp = CmpEQImpl_bool_bool(TryCatch::HasCaught(&raw const try_catch), module_object.IsEmpty());
    rt::check!(_cmp, V8_Fatal, c"try_catch.HasCaught() == module_object.IsEmpty()");
    !module_object.IsEmpty()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestModule_Lambda {
    pub context: Local_Context,
    pub v8_isolate: *mut crate::include::v8_isolate::Isolate,
}

impl TestModule_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: Local_Object, property_name: *const i8) -> Local_Object {
        let name = MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
            (*this).v8_isolate,
            property_name,
            new_string_type::kInternalized,
            -1,
        ));
        MaybeLocal_Value::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local_Object::op_arrow(&raw const obj),
            (*this).context,
            Local_Value::new_String_(name),
        ))
        .As_Object()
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
        let mut allocator = rt::room!(AccountingAllocator);
        AccountingAllocator::ctor(&raw mut allocator);
        let _allocator = rt::guard(&raw mut allocator);
        let mut zone = rt::room!(Zone);
        Zone::ctor(&raw mut zone, &raw mut allocator, c"TestBody".as_ptr());
        let _zone = rt::guard(&raw mut zone);
        let mut buffer = ZoneBuffer::new(&raw mut zone, ZoneBuffer::kInitialSize);
        BuildTrivialModule(&raw mut zone, &raw mut buffer);
        let wire_bytes = span_const_u8::new_ZoneBuffer_ref(&raw mut buffer);
        let isolate = WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583);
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_072e);
        string::ctor_0(t_1.p(), c"WasmCodegenTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PropertiesOfCodegenCallbacks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-codegen-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    99,
                );
                t_2.live()
            },
            GetTypeId_WasmCodegenTest(),
            SuiteApiResolver_WasmCodegenTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/wasm-codegen-unittest.cc".as_ptr(),
                99,
            ),
            SuiteApiResolver_WasmCodegenTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/wasm-codegen-unittest.cc".as_ptr(),
                99,
            ),
            unique_ptr_072e::release({
                *t_4.p() = make_unique_46f7();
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
        let isolate = WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583);
        let _scope = rt::scoped(HandleScope::new(isolate));
        rt::check!(
            !TestModule(
                isolate,
                span_const_u8::new_4(WasmCodegenTest_WasmModuleObjectCompileFailure_Test_TestBody_wire_bytes.p())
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3798);
        string::ctor_0(t_1.p(), c"WasmCodegenTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WasmModuleObjectCompileFailure".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-codegen-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    118,
                );
                t_2.live()
            },
            GetTypeId_WasmCodegenTest(),
            SuiteApiResolver_WasmCodegenTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/wasm-codegen-unittest.cc".as_ptr(),
                118,
            ),
            SuiteApiResolver_WasmCodegenTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/wasm-codegen-unittest.cc".as_ptr(),
                118,
            ),
            unique_ptr_3798::release({
                *t_4.p() = make_unique_a81b();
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
