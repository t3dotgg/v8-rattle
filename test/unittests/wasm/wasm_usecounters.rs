// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-usecounters.cc

use crate::include::v8_isolate::Isolate_UseCounterFeature;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::base::unique_array::{UniqueArray_const_u8, UniqueArray_u8, UniqueCopyOf_ZoneBuffer};
use crate::src::base::vector::Vector_const_u8;
use crate::src::codegen::signature::FunctionSig;
use crate::src::copies::lib::initializer_list::initializer_list_const_u8;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::HandleScope;
use crate::src::wasm::struct_types::StructTypeBase_BuilderImpl_StructType_ValueType_Zone;
use crate::src::wasm::value_type::{HeapType, ValueType, kAnySubtype, kNoSuperType, kWasmAnyRef, kWasmI32, ref_type_kind};
use crate::src::wasm::wasm_constants::kFuncRefCode;
use crate::src::wasm::wasm_module_builder::{WasmFunctionBuilder, WasmModuleBuilder, ZoneBuffer};
use crate::src::wasm::wasm_opcodes::{
    kExprDrop, kExprEnd, kExprI32Const, kExprLocalGet, kExprRefNull, kExprRefTest, kExprStructNew, kGCPrefix,
};
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::common::wasm::wasm_macro_gen::ToByte;
use crate::test_::unittests::copies::lib::__utility::pair::pair_const_UseCounterFeature_i32;
use crate::test_::unittests::copies::lib::initializer_list::initializer_list_pair_const_UseCounterFeature_i32;
use crate::test_::unittests::copies::lib::map::map_UseCounterFeature_i32;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    MakePredicateFormatterFromMatcher_0b89, PredicateFormatterFromMatcher_97e4,
    UnorderedElementsAreArrayMatcher_pair_const_UseCounterFeature_i32,
    UnorderedElementsAreArray_pair_const_UseCounterFeature_i32,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    WithParamInterface_CompileType, WithParamInterface_CompileType_vtable,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{ParamGenerator_CompileType,
    ParameterizedTestSuiteInfo_WasmUseCounterTest, TestMetaFactoryBase_CompileType, TestMetaFactory_23bd, TestMetaFactory_4d20,
    TestMetaFactory_793b, TestMetaFactory_7c0a, TestMetaFactory_WasmUseCounterTest_Memory64_Test, TestMetaFactory_WasmUseCounterTest_RefTest_Test,
TestParamInfo_CompileType, ValueArray_CompileType_0198};
use crate::test_::unittests::test_utils::{WithInternalIsolateMixin_3017, WithZoneMixin_fcdb};
use crate::test_::unittests::wasm::wasm_compile_module::WasmCompileHelper;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, Test_Setup_should_be_spelled_SetUp, UnitTest,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_param_test::Values_CompileType_130d;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{AlwaysFalse, CodeLocation};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::ParameterizedTestSuiteRegistry;

// Execute each test with sync, async, and streaming compilation.
pub type CompileType = u32;
pub const kSync: CompileType = 0;
pub const kAsync: CompileType = 1;
pub const kStreaming: CompileType = 2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmUseCounterTest {
    pub base: WithZoneMixin_fcdb,
    pub buffer_: ZoneBuffer,
    pub scope_: HandleScope,
    pub builder_: WasmModuleBuilder,
    pub sigs_: TestSignatures,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmUseCounterTest_vtable {
    pub destroy: unsafe fn(*mut WasmUseCounterTest),
    pub delete: unsafe fn(*mut WasmUseCounterTest),
    pub SetUp: unsafe fn(*mut WasmUseCounterTest),
    pub TearDown: unsafe fn(*mut WasmUseCounterTest),
    pub TestBody: unsafe fn(*mut WasmUseCounterTest),
    pub Setup: unsafe fn(*mut WasmUseCounterTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmUseCounterTest_VTABLE: rt::Const<(
    rt::VTable<WasmUseCounterTest_vtable>,
    rt::VTable<WithParamInterface_CompileType_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmUseCounterTest_vtable {
            destroy: WasmUseCounterTest::dtor,
            delete: |p0| unsafe {
                WasmUseCounterTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -16,
        type_info: std::ptr::null(),
        slots: WithParamInterface_CompileType_vtable {
            destroy: |p0| unsafe { WasmUseCounterTest::dtor((p0 as *mut u8).sub(16) as *mut WasmUseCounterTest) },
            delete: |p0| unsafe {
                WasmUseCounterTest::dtor((p0 as *mut u8).sub(16) as *mut WasmUseCounterTest);
                rt::operator_delete((p0 as *mut u8).sub(16) as *mut rt::c_void);
            },
        },
    },
));

impl WasmUseCounterTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WasmUseCounterTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base.base.base.base.base.base_WithParamInterface_CompileType.vptr =
            &raw const WasmUseCounterTest_VTABLE.0.1.slots as *const rt::Table;
        WasmModuleBuilder::dtor(&raw mut (*this).builder_);
        HandleScope::dtor(&raw mut (*this).scope_);
        WithZoneMixin_fcdb::dtor(this as *mut WithZoneMixin_fcdb);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin_fcdb::ctor(this as *mut WithZoneMixin_fcdb);
        *(this as *mut *const rt::Table) = &raw const WasmUseCounterTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base.base.base.base.base.base_WithParamInterface_CompileType.vptr =
            &raw const WasmUseCounterTest_VTABLE.0.1.slots as *const rt::Table;
        (*this).buffer_ =
            ZoneBuffer::new(WithZoneMixin_fcdb::zone(this as *mut WithZoneMixin_fcdb), ZoneBuffer::kInitialSize);
        (*this).scope_ =
            HandleScope::new(WithInternalIsolateMixin_3017::isolate(this as *const WithInternalIsolateMixin_3017));
        WasmModuleBuilder::ctor(&raw mut (*this).builder_, WithZoneMixin_fcdb::zone(this as *mut WithZoneMixin_fcdb));
        Isolate::SetUseCounterCallback(
            WithInternalIsolateMixin_3017::isolate(this as *const WithInternalIsolateMixin_3017),
            WasmUseCounterTest_ctor_Lambda::to_fn(&WasmUseCounterTest_ctor_Lambda { _empty: 0 }),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmUseCounterTest_ctor_Lambda {
    pub _empty: u8,
}

impl WasmUseCounterTest_ctor_Lambda {
    #[inline]
    pub unsafe fn __invoke(isolate: *mut crate::include::v8_isolate::Isolate, feature: Isolate_UseCounterFeature) {
        Self::call(std::ptr::null::<Self>(), isolate, feature);
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn(*mut crate::include::v8_isolate::Isolate, Isolate_UseCounterFeature)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        isolate: *mut crate::include::v8_isolate::Isolate,
        feature: Isolate_UseCounterFeature,
    ) {
        let p_1 = map_UseCounterFeature_i32::op_index(WasmUseCounterTest::GetUseCounterMap(), &raw const feature);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl WasmUseCounterTest {
    #[inline]
    pub unsafe fn AddFunction(this: *mut Self, body: initializer_list_const_u8) {
        Self::AddFunction_FunctionSig_ptr(this, TestSignatures::v_i(), body);
    }

    #[inline]
    pub unsafe fn AddFunction_FunctionSig_ptr(
        this: *mut Self,
        sig: *const FunctionSig,
        body: initializer_list_const_u8,
    ) {
        let f = WasmModuleBuilder::AddFunction(&raw mut (*this).builder_, sig);
        WasmFunctionBuilder::EmitCode(f, body);
        WasmModuleBuilder::WriteTo(&raw const (*this).builder_, &raw mut (*this).buffer_);
    }

    #[inline]
    pub unsafe fn Compile(this: *mut Self) {
        let mut bytes = rt::room!(UniqueArray_const_u8);
        {
            rt::temp!(t_1, UniqueArray_u8);
            UniqueCopyOf_ZoneBuffer(t_1.p(), &raw const (*this).buffer_);
            UniqueArray_const_u8::ctor_u8(&raw mut bytes, t_1.live());
        }
        let _bytes = rt::guard(&raw mut bytes);
        match *WithParamInterface_CompileType::GetParam() {
            kSync => {
                rt::temp!(t_2, UniqueArray_const_u8);
                WasmCompileHelper::SyncCompile(
                    WithInternalIsolateMixin_3017::isolate(this as *const WithInternalIsolateMixin_3017),
                    {
                        UniqueArray_const_u8::ctor_const_u8(t_2.p(), &raw mut bytes);
                        t_2.live()
                    },
                );
            }
            kAsync => {
                rt::temp!(t_3, UniqueArray_const_u8);
                WasmCompileHelper::AsyncCompile(
                    WithInternalIsolateMixin_3017::isolate(this as *const WithInternalIsolateMixin_3017),
                    {
                        UniqueArray_const_u8::ctor_const_u8(t_3.p(), &raw mut bytes);
                        t_3.live()
                    },
                );
            }
            kStreaming => {
                WasmCompileHelper::StreamingCompile(
                    WithInternalIsolateMixin_3017::isolate(this as *const WithInternalIsolateMixin_3017),
                    Vector_const_u8::new_const_u8_18446744073709551615(UniqueArray_const_u8::as_span(&raw const bytes)),
                );
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn CheckUseCounters(this: *mut Self, use_counters: initializer_list_pair_const_UseCounterFeature_i32) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_2, UnorderedElementsAreArrayMatcher_pair_const_UseCounterFeature_i32);
                rt::temp!(t_1, PredicateFormatterFromMatcher_97e4);
                MakePredicateFormatterFromMatcher_0b89(t_1.p(), {
                    UnorderedElementsAreArray_pair_const_UseCounterFeature_i32(t_2.p(), use_counters);
                    t_2.live()
                });
                PredicateFormatterFromMatcher_97e4::call_map_UseCounterFeature_i32(
                    &raw mut gtest_ar,
                    t_1.live(),
                    c"GetUseCounterMap()".as_ptr(),
                    Self::GetUseCounterMap(),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-usecounters.cc".as_ptr(),
                        62,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn builder(this: *mut Self) -> *mut WasmModuleBuilder { &raw mut (*this).builder_ }

    #[inline]
    pub unsafe fn GetUseCounterMap() -> *mut map_UseCounterFeature_i32 {
        if WasmUseCounterTest_GetUseCounterMap_global_use_counter_map_guard.begin() {
            map_UseCounterFeature_i32::ctor(WasmUseCounterTest_GetUseCounterMap_global_use_counter_map.p());
            rt::at_exit(WasmUseCounterTest_GetUseCounterMap_global_use_counter_map.p());
            WasmUseCounterTest_GetUseCounterMap_global_use_counter_map_guard.end();
        }
        WasmUseCounterTest_GetUseCounterMap_global_use_counter_map.p()
    }
}

pub static WasmUseCounterTest_GetUseCounterMap_global_use_counter_map: rt::Global<map_UseCounterFeature_i32> =
    rt::Global::zeroed();

pub static WasmUseCounterTest_GetUseCounterMap_global_use_counter_map_guard: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn PrintCompileType(ret: *mut string, compile_type: TestParamInfo_CompileType) {
    match compile_type.param {
        kSync => {
            string::ctor_0(ret, c"Sync".as_ptr(), rt::zeroed!(allocator_i8));
            return;
        }
        kAsync => {
            string::ctor_0(ret, c"Async".as_ptr(), rt::zeroed!(allocator_i8));
            return;
        }
        kStreaming => {
            string::ctor_0(ret, c"Streaming".as_ptr(), rt::zeroed!(allocator_i8));
            return;
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn gtest_CompileTypesWasmUseCounterTest_EvalGenerateName_(
    ret: *mut string,
    info: *const TestParamInfo_CompileType,
) {
    if AlwaysFalse() {}
    PrintCompileType(ret, *info);
}

pub unsafe fn gtest_CompileTypesWasmUseCounterTest_EvalGenerator_(ret: *mut ParamGenerator_CompileType) {
    ValueArray_CompileType_0198::to_ParamGenerator_CompileType_CompileType(
        ret,
        &Values_CompileType_130d(kSync, kAsync, kStreaming),
    );
}

pub static gtest_CompileTypesWasmUseCounterTest_dummy_: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_CompileTypesWasmUseCounterTest_dummy_() {
    *gtest_CompileTypesWasmUseCounterTest_dummy_.p() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, string);
        ParameterizedTestSuiteInfo_WasmUseCounterTest::AddTestSuiteInstantiation(
            ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_WasmUseCounterTest(
                UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                {
                    string::ctor_0(t_1.p(), c"WasmUseCounterTest".as_ptr(), rt::zeroed!(allocator_i8));
                    t_1.live()
                },
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/wasm-usecounters.cc".as_ptr(),
                                rt::zeroed!(allocator_i8),
                            );
                            t_3.live()
                        },
                        97,
                    );
                    t_2.live()
                },
            ),
            {
                string::ctor_0(t_4.p(), c"CompileTypes".as_ptr(), rt::zeroed!(allocator_i8));
                t_4.live()
            },
            Some(gtest_CompileTypesWasmUseCounterTest_EvalGenerator_),
            Some(gtest_CompileTypesWasmUseCounterTest_EvalGenerateName_),
            c"../../test/unittests/wasm/wasm-usecounters.cc".as_ptr(),
            97,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmUseCounterTest_SimpleModule_Test {
    pub base: WasmUseCounterTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmUseCounterTest_SimpleModule_Test_vtable {
    pub destroy: unsafe fn(*mut WasmUseCounterTest_SimpleModule_Test),
    pub delete: unsafe fn(*mut WasmUseCounterTest_SimpleModule_Test),
    pub SetUp: unsafe fn(*mut WasmUseCounterTest_SimpleModule_Test),
    pub TearDown: unsafe fn(*mut WasmUseCounterTest_SimpleModule_Test),
    pub TestBody: unsafe fn(*mut WasmUseCounterTest_SimpleModule_Test),
    pub Setup: unsafe fn(*mut WasmUseCounterTest_SimpleModule_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmUseCounterTest_SimpleModule_Test_VTABLE: rt::Const<(
    rt::VTable<WasmUseCounterTest_SimpleModule_Test_vtable>,
    rt::VTable<WithParamInterface_CompileType_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmUseCounterTest_SimpleModule_Test_vtable {
            destroy: WasmUseCounterTest_SimpleModule_Test::dtor,
            delete: |p0| unsafe {
                WasmUseCounterTest_SimpleModule_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: WasmUseCounterTest_SimpleModule_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -16,
        type_info: std::ptr::null(),
        slots: WithParamInterface_CompileType_vtable {
            destroy: |p0| unsafe {
                WasmUseCounterTest_SimpleModule_Test::dtor(
                    (p0 as *mut u8).sub(16) as *mut WasmUseCounterTest_SimpleModule_Test
                )
            },
            delete: |p0| unsafe {
                WasmUseCounterTest_SimpleModule_Test::dtor(
                    (p0 as *mut u8).sub(16) as *mut WasmUseCounterTest_SimpleModule_Test
                );
                rt::operator_delete((p0 as *mut u8).sub(16) as *mut rt::c_void);
            },
        },
    },
));

impl WasmUseCounterTest_SimpleModule_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, string);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo_WasmUseCounterTest::AddTestPattern(
                ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_WasmUseCounterTest(
                    UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                    {
                        string::ctor_0(t_1.p(), c"WasmUseCounterTest".as_ptr(), rt::zeroed!(allocator_i8));
                        t_1.live()
                    },
                    {
                        CodeLocation::ctor_string(
                            t_2.p(),
                            {
                                string::ctor_0(
                                    t_3.p(),
                                    c"../../test/unittests/wasm/wasm-usecounters.cc".as_ptr(),
                                    rt::zeroed!(allocator_i8),
                                );
                                t_3.live()
                            },
                            99,
                        );
                        t_2.live()
                    },
                ),
                c"WasmUseCounterTest".as_ptr(),
                c"SimpleModule".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory_23bd>()) as *mut TestMetaFactory_23bd,
                    TestMetaFactory_23bd::new(),
                ) as *mut TestMetaFactoryBase_CompileType,
                {
                    CodeLocation::ctor_string(
                        t_5.p(),
                        {
                            string::ctor_0(
                                t_6.p(),
                                c"../../test/unittests/wasm/wasm-usecounters.cc".as_ptr(),
                                rt::zeroed!(allocator_i8),
                            );
                            t_6.live()
                        },
                        99,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    pub unsafe fn TestBody(this: *mut Self) {
        WasmUseCounterTest::AddFunction(
            this as *mut WasmUseCounterTest,
            initializer_list_const_u8 { __begin_: &[kExprEnd as u8] as *const [u8; 1] as *const u8, __size_: 1 },
        );
        WasmUseCounterTest::Compile(this as *mut WasmUseCounterTest);
        WasmUseCounterTest::CheckUseCounters(
            this as *mut WasmUseCounterTest,
            initializer_list_pair_const_UseCounterFeature_i32 {
                __begin_: &[pair_const_UseCounterFeature_i32::new_UseCounterFeature_i32_0(
                    crate::include::v8_isolate::Isolate::kWasmModuleCompilation,
                    1,
                )] as *const [pair_const_UseCounterFeature_i32; 1]
                    as *const pair_const_UseCounterFeature_i32,
                __size_: 1,
            },
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmUseCounterTest::ctor(this as *mut WasmUseCounterTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmUseCounterTest_SimpleModule_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base.base.base.base.base.base.base_WithParamInterface_CompileType.vptr =
            &raw const WasmUseCounterTest_SimpleModule_Test_VTABLE.0.1.slots as *const rt::Table;
    }
}

pub static WasmUseCounterTest_SimpleModule_Test_gtest_registering_dummy_: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_WasmUseCounterTest_SimpleModule_Test_gtest_registering_dummy_() {
    *WasmUseCounterTest_SimpleModule_Test_gtest_registering_dummy_.p() =
        WasmUseCounterTest_SimpleModule_Test::AddToRegistry();
}

impl WasmUseCounterTest_SimpleModule_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmUseCounterTest::dtor(this as *mut WasmUseCounterTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmUseCounterTest_Memory64_Test {
    pub base: WasmUseCounterTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmUseCounterTest_Memory64_Test_vtable {
    pub destroy: unsafe fn(*mut WasmUseCounterTest_Memory64_Test),
    pub delete: unsafe fn(*mut WasmUseCounterTest_Memory64_Test),
    pub SetUp: unsafe fn(*mut WasmUseCounterTest_Memory64_Test),
    pub TearDown: unsafe fn(*mut WasmUseCounterTest_Memory64_Test),
    pub TestBody: unsafe fn(*mut WasmUseCounterTest_Memory64_Test),
    pub Setup: unsafe fn(*mut WasmUseCounterTest_Memory64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmUseCounterTest_Memory64_Test_VTABLE: rt::Const<(
    rt::VTable<WasmUseCounterTest_Memory64_Test_vtable>,
    rt::VTable<WithParamInterface_CompileType_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmUseCounterTest_Memory64_Test_vtable {
            destroy: WasmUseCounterTest_Memory64_Test::dtor,
            delete: |p0| unsafe {
                WasmUseCounterTest_Memory64_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: WasmUseCounterTest_Memory64_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -16,
        type_info: std::ptr::null(),
        slots: WithParamInterface_CompileType_vtable {
            destroy: |p0| unsafe {
                WasmUseCounterTest_Memory64_Test::dtor((p0 as *mut u8).sub(16) as *mut WasmUseCounterTest_Memory64_Test)
            },
            delete: |p0| unsafe {
                WasmUseCounterTest_Memory64_Test::dtor((p0 as *mut u8).sub(16) as *mut WasmUseCounterTest_Memory64_Test);
                rt::operator_delete((p0 as *mut u8).sub(16) as *mut rt::c_void);
            },
        },
    },
));

impl WasmUseCounterTest_Memory64_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, string);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo_WasmUseCounterTest::AddTestPattern(
                ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_WasmUseCounterTest(
                    UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                    {
                        string::ctor_0(t_1.p(), c"WasmUseCounterTest".as_ptr(), rt::zeroed!(allocator_i8));
                        t_1.live()
                    },
                    {
                        CodeLocation::ctor_string(
                            t_2.p(),
                            {
                                string::ctor_0(
                                    t_3.p(),
                                    c"../../test/unittests/wasm/wasm-usecounters.cc".as_ptr(),
                                    rt::zeroed!(allocator_i8),
                                );
                                t_3.live()
                            },
                            105,
                        );
                        t_2.live()
                    },
                ),
                c"WasmUseCounterTest".as_ptr(),
                c"Memory64".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory_WasmUseCounterTest_Memory64_Test>())
                        as *mut TestMetaFactory_WasmUseCounterTest_Memory64_Test,
                    TestMetaFactory_WasmUseCounterTest_Memory64_Test::new(),
                ) as *mut TestMetaFactoryBase_CompileType,
                {
                    CodeLocation::ctor_string(
                        t_5.p(),
                        {
                            string::ctor_0(
                                t_6.p(),
                                c"../../test/unittests/wasm/wasm-usecounters.cc".as_ptr(),
                                rt::zeroed!(allocator_i8),
                            );
                            t_6.live()
                        },
                        105,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    pub unsafe fn TestBody(this: *mut Self) {
        WasmModuleBuilder::AddMemory64_u32(WasmUseCounterTest::builder(this as *mut WasmUseCounterTest), 1, 1);
        WasmUseCounterTest::AddFunction(
            this as *mut WasmUseCounterTest,
            initializer_list_const_u8 { __begin_: &[kExprEnd as u8] as *const [u8; 1] as *const u8, __size_: 1 },
        );
        WasmUseCounterTest::Compile(this as *mut WasmUseCounterTest);
        WasmUseCounterTest::CheckUseCounters(
            this as *mut WasmUseCounterTest,
            initializer_list_pair_const_UseCounterFeature_i32 {
                __begin_: &[
                    pair_const_UseCounterFeature_i32::new_UseCounterFeature_i32_0(
                        crate::include::v8_isolate::Isolate::kWasmModuleCompilation,
                        1,
                    ),
                    pair_const_UseCounterFeature_i32::new_UseCounterFeature_i32_0(
                        crate::include::v8_isolate::Isolate::kWasmMemory64,
                        1,
                    ),
                ] as *const [pair_const_UseCounterFeature_i32; 2]
                    as *const pair_const_UseCounterFeature_i32,
                __size_: 2,
            },
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmUseCounterTest::ctor(this as *mut WasmUseCounterTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmUseCounterTest_Memory64_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base.base.base.base.base.base.base_WithParamInterface_CompileType.vptr =
            &raw const WasmUseCounterTest_Memory64_Test_VTABLE.0.1.slots as *const rt::Table;
    }
}

pub static WasmUseCounterTest_Memory64_Test_gtest_registering_dummy_: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_WasmUseCounterTest_Memory64_Test_gtest_registering_dummy_() {
    *WasmUseCounterTest_Memory64_Test_gtest_registering_dummy_.p() = WasmUseCounterTest_Memory64_Test::AddToRegistry();
}

impl WasmUseCounterTest_Memory64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmUseCounterTest::dtor(this as *mut WasmUseCounterTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmUseCounterTest_Memory64_Twice_Test {
    pub base: WasmUseCounterTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmUseCounterTest_Memory64_Twice_Test_vtable {
    pub destroy: unsafe fn(*mut WasmUseCounterTest_Memory64_Twice_Test),
    pub delete: unsafe fn(*mut WasmUseCounterTest_Memory64_Twice_Test),
    pub SetUp: unsafe fn(*mut WasmUseCounterTest_Memory64_Twice_Test),
    pub TearDown: unsafe fn(*mut WasmUseCounterTest_Memory64_Twice_Test),
    pub TestBody: unsafe fn(*mut WasmUseCounterTest_Memory64_Twice_Test),
    pub Setup: unsafe fn(*mut WasmUseCounterTest_Memory64_Twice_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmUseCounterTest_Memory64_Twice_Test_VTABLE: rt::Const<(
    rt::VTable<WasmUseCounterTest_Memory64_Twice_Test_vtable>,
    rt::VTable<WithParamInterface_CompileType_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmUseCounterTest_Memory64_Twice_Test_vtable {
            destroy: WasmUseCounterTest_Memory64_Twice_Test::dtor,
            delete: |p0| unsafe {
                WasmUseCounterTest_Memory64_Twice_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: WasmUseCounterTest_Memory64_Twice_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -16,
        type_info: std::ptr::null(),
        slots: WithParamInterface_CompileType_vtable {
            destroy: |p0| unsafe {
                WasmUseCounterTest_Memory64_Twice_Test::dtor(
                    (p0 as *mut u8).sub(16) as *mut WasmUseCounterTest_Memory64_Twice_Test
                )
            },
            delete: |p0| unsafe {
                WasmUseCounterTest_Memory64_Twice_Test::dtor(
                    (p0 as *mut u8).sub(16) as *mut WasmUseCounterTest_Memory64_Twice_Test
                );
                rt::operator_delete((p0 as *mut u8).sub(16) as *mut rt::c_void);
            },
        },
    },
));

impl WasmUseCounterTest_Memory64_Twice_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, string);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo_WasmUseCounterTest::AddTestPattern(
                ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_WasmUseCounterTest(
                    UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                    {
                        string::ctor_0(t_1.p(), c"WasmUseCounterTest".as_ptr(), rt::zeroed!(allocator_i8));
                        t_1.live()
                    },
                    {
                        CodeLocation::ctor_string(
                            t_2.p(),
                            {
                                string::ctor_0(
                                    t_3.p(),
                                    c"../../test/unittests/wasm/wasm-usecounters.cc".as_ptr(),
                                    rt::zeroed!(allocator_i8),
                                );
                                t_3.live()
                            },
                            112,
                        );
                        t_2.live()
                    },
                ),
                c"WasmUseCounterTest".as_ptr(),
                c"Memory64_Twice".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory_4d20>()) as *mut TestMetaFactory_4d20,
                    TestMetaFactory_4d20::new(),
                ) as *mut TestMetaFactoryBase_CompileType,
                {
                    CodeLocation::ctor_string(
                        t_5.p(),
                        {
                            string::ctor_0(
                                t_6.p(),
                                c"../../test/unittests/wasm/wasm-usecounters.cc".as_ptr(),
                                rt::zeroed!(allocator_i8),
                            );
                            t_6.live()
                        },
                        112,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    pub unsafe fn TestBody(this: *mut Self) {
        WasmModuleBuilder::AddMemory64_u32(WasmUseCounterTest::builder(this as *mut WasmUseCounterTest), 1, 1);
        WasmUseCounterTest::AddFunction(
            this as *mut WasmUseCounterTest,
            initializer_list_const_u8 { __begin_: &[kExprEnd as u8] as *const [u8; 1] as *const u8, __size_: 1 },
        );
        WasmUseCounterTest::Compile(this as *mut WasmUseCounterTest);
        WasmUseCounterTest::Compile(this as *mut WasmUseCounterTest);
        WasmUseCounterTest::CheckUseCounters(
            this as *mut WasmUseCounterTest,
            initializer_list_pair_const_UseCounterFeature_i32 {
                __begin_: &[
                    pair_const_UseCounterFeature_i32::new_UseCounterFeature_i32_0(
                        crate::include::v8_isolate::Isolate::kWasmModuleCompilation,
                        2,
                    ),
                    pair_const_UseCounterFeature_i32::new_UseCounterFeature_i32_0(
                        crate::include::v8_isolate::Isolate::kWasmMemory64,
                        2,
                    ),
                ] as *const [pair_const_UseCounterFeature_i32; 2]
                    as *const pair_const_UseCounterFeature_i32,
                __size_: 2,
            },
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmUseCounterTest::ctor(this as *mut WasmUseCounterTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmUseCounterTest_Memory64_Twice_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base.base.base.base.base.base.base_WithParamInterface_CompileType.vptr =
            &raw const WasmUseCounterTest_Memory64_Twice_Test_VTABLE.0.1.slots as *const rt::Table;
    }
}

pub static WasmUseCounterTest_Memory64_Twice_Test_gtest_registering_dummy_: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_WasmUseCounterTest_Memory64_Twice_Test_gtest_registering_dummy_() {
    *WasmUseCounterTest_Memory64_Twice_Test_gtest_registering_dummy_.p() =
        WasmUseCounterTest_Memory64_Twice_Test::AddToRegistry();
}

impl WasmUseCounterTest_Memory64_Twice_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmUseCounterTest::dtor(this as *mut WasmUseCounterTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmUseCounterTest_Memory64AndRefTypes_Test {
    pub base: WasmUseCounterTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmUseCounterTest_Memory64AndRefTypes_Test_vtable {
    pub destroy: unsafe fn(*mut WasmUseCounterTest_Memory64AndRefTypes_Test),
    pub delete: unsafe fn(*mut WasmUseCounterTest_Memory64AndRefTypes_Test),
    pub SetUp: unsafe fn(*mut WasmUseCounterTest_Memory64AndRefTypes_Test),
    pub TearDown: unsafe fn(*mut WasmUseCounterTest_Memory64AndRefTypes_Test),
    pub TestBody: unsafe fn(*mut WasmUseCounterTest_Memory64AndRefTypes_Test),
    pub Setup: unsafe fn(*mut WasmUseCounterTest_Memory64AndRefTypes_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmUseCounterTest_Memory64AndRefTypes_Test_VTABLE: rt::Const<(
    rt::VTable<WasmUseCounterTest_Memory64AndRefTypes_Test_vtable>,
    rt::VTable<WithParamInterface_CompileType_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmUseCounterTest_Memory64AndRefTypes_Test_vtable {
            destroy: WasmUseCounterTest_Memory64AndRefTypes_Test::dtor,
            delete: |p0| unsafe {
                WasmUseCounterTest_Memory64AndRefTypes_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: WasmUseCounterTest_Memory64AndRefTypes_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -16,
        type_info: std::ptr::null(),
        slots: WithParamInterface_CompileType_vtable {
            destroy: |p0| unsafe {
                WasmUseCounterTest_Memory64AndRefTypes_Test::dtor(
                    (p0 as *mut u8).sub(16) as *mut WasmUseCounterTest_Memory64AndRefTypes_Test
                )
            },
            delete: |p0| unsafe {
                WasmUseCounterTest_Memory64AndRefTypes_Test::dtor(
                    (p0 as *mut u8).sub(16) as *mut WasmUseCounterTest_Memory64AndRefTypes_Test
                );
                rt::operator_delete((p0 as *mut u8).sub(16) as *mut rt::c_void);
            },
        },
    },
));

impl WasmUseCounterTest_Memory64AndRefTypes_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, string);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo_WasmUseCounterTest::AddTestPattern(
                ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_WasmUseCounterTest(
                    UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                    {
                        string::ctor_0(t_1.p(), c"WasmUseCounterTest".as_ptr(), rt::zeroed!(allocator_i8));
                        t_1.live()
                    },
                    {
                        CodeLocation::ctor_string(
                            t_2.p(),
                            {
                                string::ctor_0(
                                    t_3.p(),
                                    c"../../test/unittests/wasm/wasm-usecounters.cc".as_ptr(),
                                    rt::zeroed!(allocator_i8),
                                );
                                t_3.live()
                            },
                            120,
                        );
                        t_2.live()
                    },
                ),
                c"WasmUseCounterTest".as_ptr(),
                c"Memory64AndRefTypes".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory_793b>()) as *mut TestMetaFactory_793b,
                    TestMetaFactory_793b::new(),
                ) as *mut TestMetaFactoryBase_CompileType,
                {
                    CodeLocation::ctor_string(
                        t_5.p(),
                        {
                            string::ctor_0(
                                t_6.p(),
                                c"../../test/unittests/wasm/wasm-usecounters.cc".as_ptr(),
                                rt::zeroed!(allocator_i8),
                            );
                            t_6.live()
                        },
                        120,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    pub unsafe fn TestBody(this: *mut Self) {
        WasmModuleBuilder::AddMemory64_u32(WasmUseCounterTest::builder(this as *mut WasmUseCounterTest), 1, 1);
        WasmUseCounterTest::AddFunction(
            this as *mut WasmUseCounterTest,
            initializer_list_const_u8 {
                __begin_: &[kExprRefNull as u8, kFuncRefCode, kExprDrop as u8, kExprEnd as u8] as *const [u8; 4]
                    as *const u8,
                __size_: 4,
            },
        );
        WasmUseCounterTest::Compile(this as *mut WasmUseCounterTest);
        WasmUseCounterTest::CheckUseCounters(
            this as *mut WasmUseCounterTest,
            initializer_list_pair_const_UseCounterFeature_i32 {
                __begin_: &[
                    pair_const_UseCounterFeature_i32::new_UseCounterFeature_i32_0(
                        crate::include::v8_isolate::Isolate::kWasmModuleCompilation,
                        1,
                    ),
                    pair_const_UseCounterFeature_i32::new_UseCounterFeature_i32_0(
                        crate::include::v8_isolate::Isolate::kWasmMemory64,
                        1,
                    ),
                    pair_const_UseCounterFeature_i32::new_UseCounterFeature_i32_0(
                        crate::include::v8_isolate::Isolate::kWasmRefTypes,
                        1,
                    ),
                ] as *const [pair_const_UseCounterFeature_i32; 3]
                    as *const pair_const_UseCounterFeature_i32,
                __size_: 3,
            },
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmUseCounterTest::ctor(this as *mut WasmUseCounterTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmUseCounterTest_Memory64AndRefTypes_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base.base.base.base.base.base.base_WithParamInterface_CompileType.vptr =
            &raw const WasmUseCounterTest_Memory64AndRefTypes_Test_VTABLE.0.1.slots as *const rt::Table;
    }
}

pub static WasmUseCounterTest_Memory64AndRefTypes_Test_gtest_registering_dummy_: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_WasmUseCounterTest_Memory64AndRefTypes_Test_gtest_registering_dummy_() {
    *WasmUseCounterTest_Memory64AndRefTypes_Test_gtest_registering_dummy_.p() =
        WasmUseCounterTest_Memory64AndRefTypes_Test::AddToRegistry();
}

impl WasmUseCounterTest_Memory64AndRefTypes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmUseCounterTest::dtor(this as *mut WasmUseCounterTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmUseCounterTest_RefTest_Test {
    pub base: WasmUseCounterTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmUseCounterTest_RefTest_Test_vtable {
    pub destroy: unsafe fn(*mut WasmUseCounterTest_RefTest_Test),
    pub delete: unsafe fn(*mut WasmUseCounterTest_RefTest_Test),
    pub SetUp: unsafe fn(*mut WasmUseCounterTest_RefTest_Test),
    pub TearDown: unsafe fn(*mut WasmUseCounterTest_RefTest_Test),
    pub TestBody: unsafe fn(*mut WasmUseCounterTest_RefTest_Test),
    pub Setup: unsafe fn(*mut WasmUseCounterTest_RefTest_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmUseCounterTest_RefTest_Test_VTABLE: rt::Const<(
    rt::VTable<WasmUseCounterTest_RefTest_Test_vtable>,
    rt::VTable<WithParamInterface_CompileType_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmUseCounterTest_RefTest_Test_vtable {
            destroy: WasmUseCounterTest_RefTest_Test::dtor,
            delete: |p0| unsafe {
                WasmUseCounterTest_RefTest_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: WasmUseCounterTest_RefTest_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -16,
        type_info: std::ptr::null(),
        slots: WithParamInterface_CompileType_vtable {
            destroy: |p0| unsafe {
                WasmUseCounterTest_RefTest_Test::dtor((p0 as *mut u8).sub(16) as *mut WasmUseCounterTest_RefTest_Test)
            },
            delete: |p0| unsafe {
                WasmUseCounterTest_RefTest_Test::dtor((p0 as *mut u8).sub(16) as *mut WasmUseCounterTest_RefTest_Test);
                rt::operator_delete((p0 as *mut u8).sub(16) as *mut rt::c_void);
            },
        },
    },
));

impl WasmUseCounterTest_RefTest_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, string);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo_WasmUseCounterTest::AddTestPattern(
                ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_WasmUseCounterTest(
                    UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                    {
                        string::ctor_0(t_1.p(), c"WasmUseCounterTest".as_ptr(), rt::zeroed!(allocator_i8));
                        t_1.live()
                    },
                    {
                        CodeLocation::ctor_string(
                            t_2.p(),
                            {
                                string::ctor_0(
                                    t_3.p(),
                                    c"../../test/unittests/wasm/wasm-usecounters.cc".as_ptr(),
                                    rt::zeroed!(allocator_i8),
                                );
                                t_3.live()
                            },
                            129,
                        );
                        t_2.live()
                    },
                ),
                c"WasmUseCounterTest".as_ptr(),
                c"RefTest".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory_WasmUseCounterTest_RefTest_Test>())
                        as *mut TestMetaFactory_WasmUseCounterTest_RefTest_Test,
                    TestMetaFactory_WasmUseCounterTest_RefTest_Test::new(),
                ) as *mut TestMetaFactoryBase_CompileType,
                {
                    CodeLocation::ctor_string(
                        t_5.p(),
                        {
                            string::ctor_0(
                                t_6.p(),
                                c"../../test/unittests/wasm/wasm-usecounters.cc".as_ptr(),
                                rt::zeroed!(allocator_i8),
                            );
                            t_6.live()
                        },
                        129,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut type_builder = StructTypeBase_BuilderImpl_StructType_ValueType_Zone::new(
            WithZoneMixin_fcdb::zone(this as *mut WithZoneMixin_fcdb),
            1,
            false,
            SharedFlag::base_new_bool_ref_758fd(false),
        );
        StructTypeBase_BuilderImpl_StructType_ValueType_Zone::AddField(
            &raw mut type_builder,
            kWasmI32.to_ValueType(),
            true,
            0,
        );
        let type_idx = WasmModuleBuilder::AddStructType(
            WasmUseCounterTest::builder(this as *mut WasmUseCounterTest),
            StructTypeBase_BuilderImpl_StructType_ValueType_Zone::Build(
                &raw mut type_builder,
                StructTypeBase_BuilderImpl_StructType_ValueType_Zone::kComputeOffsets,
            ),
            true,
            kNoSuperType,
        );
        let mut reps: [ValueType; 2] = [kWasmI32.to_ValueType(), kWasmAnyRef.base.to_ValueType()];
        let sig = FunctionSig::new(1, 1, &raw mut reps as *const ValueType);
        WasmUseCounterTest::AddFunction_FunctionSig_ptr(
            this as *mut WasmUseCounterTest,
            &raw const sig,
            initializer_list_const_u8 {
                __begin_: &[
                    kExprLocalGet as u8,
                    0,
                    kGCPrefix as u8,
                    kExprRefTest as u8,
                    ToByte(type_idx.base.index as i32),
                    kExprEnd as u8,
                ] as *const [u8; 6] as *const u8,
                __size_: 6,
            },
        );
        WasmUseCounterTest::Compile(this as *mut WasmUseCounterTest);
        WasmUseCounterTest::CheckUseCounters(
            this as *mut WasmUseCounterTest,
            initializer_list_pair_const_UseCounterFeature_i32 {
                __begin_: &[
                    pair_const_UseCounterFeature_i32::new_UseCounterFeature_i32_0(
                        crate::include::v8_isolate::Isolate::kWasmModuleCompilation,
                        1,
                    ),
                    pair_const_UseCounterFeature_i32::new_UseCounterFeature_i32_0(
                        crate::include::v8_isolate::Isolate::kWasmGC,
                        1,
                    ),
                ] as *const [pair_const_UseCounterFeature_i32; 2]
                    as *const pair_const_UseCounterFeature_i32,
                __size_: 2,
            },
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmUseCounterTest::ctor(this as *mut WasmUseCounterTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmUseCounterTest_RefTest_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base.base.base.base.base.base.base_WithParamInterface_CompileType.vptr =
            &raw const WasmUseCounterTest_RefTest_Test_VTABLE.0.1.slots as *const rt::Table;
    }
}

pub static WasmUseCounterTest_RefTest_Test_gtest_registering_dummy_: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_WasmUseCounterTest_RefTest_Test_gtest_registering_dummy_() {
    *WasmUseCounterTest_RefTest_Test_gtest_registering_dummy_.p() = WasmUseCounterTest_RefTest_Test::AddToRegistry();
}

impl WasmUseCounterTest_RefTest_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmUseCounterTest::dtor(this as *mut WasmUseCounterTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmUseCounterTest_StructNew_Test {
    pub base: WasmUseCounterTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmUseCounterTest_StructNew_Test_vtable {
    pub destroy: unsafe fn(*mut WasmUseCounterTest_StructNew_Test),
    pub delete: unsafe fn(*mut WasmUseCounterTest_StructNew_Test),
    pub SetUp: unsafe fn(*mut WasmUseCounterTest_StructNew_Test),
    pub TearDown: unsafe fn(*mut WasmUseCounterTest_StructNew_Test),
    pub TestBody: unsafe fn(*mut WasmUseCounterTest_StructNew_Test),
    pub Setup: unsafe fn(*mut WasmUseCounterTest_StructNew_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmUseCounterTest_StructNew_Test_VTABLE: rt::Const<(
    rt::VTable<WasmUseCounterTest_StructNew_Test_vtable>,
    rt::VTable<WithParamInterface_CompileType_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmUseCounterTest_StructNew_Test_vtable {
            destroy: WasmUseCounterTest_StructNew_Test::dtor,
            delete: |p0| unsafe {
                WasmUseCounterTest_StructNew_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: WasmUseCounterTest_StructNew_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -16,
        type_info: std::ptr::null(),
        slots: WithParamInterface_CompileType_vtable {
            destroy: |p0| unsafe {
                WasmUseCounterTest_StructNew_Test::dtor(
                    (p0 as *mut u8).sub(16) as *mut WasmUseCounterTest_StructNew_Test
                )
            },
            delete: |p0| unsafe {
                WasmUseCounterTest_StructNew_Test::dtor(
                    (p0 as *mut u8).sub(16) as *mut WasmUseCounterTest_StructNew_Test
                );
                rt::operator_delete((p0 as *mut u8).sub(16) as *mut rt::c_void);
            },
        },
    },
));

impl WasmUseCounterTest_StructNew_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, string);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo_WasmUseCounterTest::AddTestPattern(
                ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_WasmUseCounterTest(
                    UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                    {
                        string::ctor_0(t_1.p(), c"WasmUseCounterTest".as_ptr(), rt::zeroed!(allocator_i8));
                        t_1.live()
                    },
                    {
                        CodeLocation::ctor_string(
                            t_2.p(),
                            {
                                string::ctor_0(
                                    t_3.p(),
                                    c"../../test/unittests/wasm/wasm-usecounters.cc".as_ptr(),
                                    rt::zeroed!(allocator_i8),
                                );
                                t_3.live()
                            },
                            142,
                        );
                        t_2.live()
                    },
                ),
                c"WasmUseCounterTest".as_ptr(),
                c"StructNew".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory_7c0a>()) as *mut TestMetaFactory_7c0a,
                    TestMetaFactory_7c0a::new(),
                ) as *mut TestMetaFactoryBase_CompileType,
                {
                    CodeLocation::ctor_string(
                        t_5.p(),
                        {
                            string::ctor_0(
                                t_6.p(),
                                c"../../test/unittests/wasm/wasm-usecounters.cc".as_ptr(),
                                rt::zeroed!(allocator_i8),
                            );
                            t_6.live()
                        },
                        142,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut type_builder = StructTypeBase_BuilderImpl_StructType_ValueType_Zone::new(
            WithZoneMixin_fcdb::zone(this as *mut WithZoneMixin_fcdb),
            1,
            false,
            SharedFlag::base_new_bool_ref_758fd(false),
        );
        StructTypeBase_BuilderImpl_StructType_ValueType_Zone::AddField(
            &raw mut type_builder,
            kWasmI32.to_ValueType(),
            true,
            0,
        );
        let type_idx = WasmModuleBuilder::AddStructType(
            WasmUseCounterTest::builder(this as *mut WasmUseCounterTest),
            StructTypeBase_BuilderImpl_StructType_ValueType_Zone::Build(
                &raw mut type_builder,
                StructTypeBase_BuilderImpl_StructType_ValueType_Zone::kComputeOffsets,
            ),
            true,
            kNoSuperType,
        );
        let struct_heap_type =
            HeapType::Index(type_idx, SharedFlag::base_new_bool_ref_758fd(false), ref_type_kind::kStruct, kAnySubtype);
        let struct_ref = ValueType::Ref(struct_heap_type);
        let mut reps: [ValueType; 1] = [struct_ref];
        let sig = FunctionSig::new(1, 0, &raw mut reps as *const ValueType);
        WasmUseCounterTest::AddFunction_FunctionSig_ptr(
            this as *mut WasmUseCounterTest,
            &raw const sig,
            initializer_list_const_u8 {
                __begin_: &[
                    kExprI32Const as u8,
                    ((42i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                    kGCPrefix as u8,
                    kExprStructNew as u8,
                    ToByte(type_idx.base.index as i32),
                    kExprEnd as u8,
                ] as *const [u8; 10] as *const u8,
                __size_: 10,
            },
        );
        WasmUseCounterTest::Compile(this as *mut WasmUseCounterTest);
        WasmUseCounterTest::CheckUseCounters(
            this as *mut WasmUseCounterTest,
            initializer_list_pair_const_UseCounterFeature_i32 {
                __begin_: &[
                    pair_const_UseCounterFeature_i32::new_UseCounterFeature_i32_0(
                        crate::include::v8_isolate::Isolate::kWasmModuleCompilation,
                        1,
                    ),
                    pair_const_UseCounterFeature_i32::new_UseCounterFeature_i32_0(
                        crate::include::v8_isolate::Isolate::kWasmGC,
                        1,
                    ),
                    pair_const_UseCounterFeature_i32::new_UseCounterFeature_i32_0(
                        crate::include::v8_isolate::Isolate::kWasmGCAllocation,
                        1,
                    ),
                ] as *const [pair_const_UseCounterFeature_i32; 3]
                    as *const pair_const_UseCounterFeature_i32,
                __size_: 3,
            },
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmUseCounterTest::ctor(this as *mut WasmUseCounterTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmUseCounterTest_StructNew_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base.base.base.base.base.base.base_WithParamInterface_CompileType.vptr =
            &raw const WasmUseCounterTest_StructNew_Test_VTABLE.0.1.slots as *const rt::Table;
    }
}

pub static WasmUseCounterTest_StructNew_Test_gtest_registering_dummy_: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_WasmUseCounterTest_StructNew_Test_gtest_registering_dummy_() {
    *WasmUseCounterTest_StructNew_Test_gtest_registering_dummy_.p() =
        WasmUseCounterTest_StructNew_Test::AddToRegistry();
}

impl WasmUseCounterTest_StructNew_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmUseCounterTest::dtor(this as *mut WasmUseCounterTest); }
}
