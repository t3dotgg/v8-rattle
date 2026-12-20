// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-import-wrapper-cache-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::{__Cr_op_eq_T_mutrtcvoid_1005_5d793, shared_ptr};
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_a0ce, unique_ptr_afe6, unique_ptr_bd98, unique_ptr_dceb,
};
use crate::lib::string::basic_string;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_cba87};
use crate::src::base::unique_array::UniqueArray;
use crate::src::codegen::signature::Signature;
use crate::src::copies::lib::__memory::shared_ptr::make_shared_WasmModule_0;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::stack_guard::{StackGuard, stack_guard_interrupt_level};
use crate::src::flags::flags::v8_flags;
use crate::src::wasm::canonical_types::{GetTypeCanonicalizer, TypeCanonicalizer};
use crate::src::wasm::module_compiler::CompileImportWrapperForTest;
use crate::src::wasm::module_instantiate::{import_call_kind, kNoSuspend};
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode, WasmCodeRefScope};
use crate::src::wasm::wasm_engine::{GetWasmEngine, GetWasmImportWrapperCache, WasmEngine};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_import_wrapper_cache::{ImportWrapperCacheKey, WasmImportWrapperCache};
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperHandle;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::unittests::copies::src::base::logging::{CmpEQImpl_3d43, CmpNEImpl_f8f3};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_29ef;
use crate::test_::unittests::test_utils::{TestWithIsolate, WithInternalIsolateMixin};
use crate::test_::unittests::wasm::wasm_runner::WithWasmTrapHandlerMixin;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_5e54, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub unsafe fn NewModule(isolate: *mut Isolate) -> shared_ptr<NativeModule> {
    let mut module = make_shared_WasmModule_0();
    let _module = rt::guard(&raw mut module);
    let kCodeSizeEstimate: usize = 0;
    let mut native_module: shared_ptr<NativeModule> = {
        rt::temp!(t_1, CompileTimeImports);
        WasmEngine::NewNativeModule(
            GetWasmEngine(),
            isolate,
            WasmEnabledFeatures::All(),
            WasmDetectedFeatures::new(),
            {
                CompileTimeImports::ctor(t_1.p());
                t_1.live()
            },
            shared_ptr::<WasmModule, *const WasmModule>::__Cr_new_T_418_96f2b(&raw mut module),
            kCodeSizeEstimate,
        )
    };
    let _native_module = rt::guard(&raw mut native_module);
    NativeModule::SetWireBytes(
        native_module.op_arrow(),
        &mut rt::scoped(UniqueArray::<u8, *const u8>::base_new_b2129()).0,
    );
    core::mem::forget(_native_module);
    native_module
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmImportWrapperCacheTest_CacheHit_Test {
    pub base: WithWasmTrapHandlerMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmImportWrapperCacheTest_CacheHit_Test_vtable {
    pub destroy: unsafe fn(*mut WasmImportWrapperCacheTest_CacheHit_Test),
    pub delete: unsafe fn(*mut WasmImportWrapperCacheTest_CacheHit_Test),
    pub SetUp: unsafe fn(*mut WasmImportWrapperCacheTest_CacheHit_Test),
    pub TearDown: unsafe fn(*mut WasmImportWrapperCacheTest_CacheHit_Test),
    pub TestBody: unsafe fn(*mut WasmImportWrapperCacheTest_CacheHit_Test),
    pub Setup: unsafe fn(*mut WasmImportWrapperCacheTest_CacheHit_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmImportWrapperCacheTest_CacheHit_Test_VTABLE: rt::Const<(
    rt::VTable<WasmImportWrapperCacheTest_CacheHit_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmImportWrapperCacheTest_CacheHit_Test_vtable {
        destroy: WasmImportWrapperCacheTest_CacheHit_Test::dtor,
        delete: |p0| unsafe {
            WasmImportWrapperCacheTest_CacheHit_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmImportWrapperCacheTest_CacheHit_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmImportWrapperCacheTest_CacheHit_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(cleanup_immediately, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            cleanup_immediately,
            &raw mut (*v8_flags.p()).stress_wasm_code_gc,
            true,
        );
        let _cleanup_immediately = rt::guard(cleanup_immediately);
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let _module = rt::scoped(NewModule(isolate));
        let sigs = rt::room!(TestSignatures);
        let kind = import_call_kind::kJSFunction;
        let sig = TestSignatures::i_i();
        let type_index = TypeCanonicalizer::AddRecursiveGroup(GetTypeCanonicalizer(), sig);
        let expected_arity = Signature::<ValueType>::parameter_count(sig) as i32;
        let canonical_sig = TypeCanonicalizer::LookupFunctionSignature(GetTypeCanonicalizer(), type_index);
        {
            let mut c1 = CompileImportWrapperForTest(isolate, kind, canonical_sig, expected_arity, kNoSuspend);
            let _c1 = rt::guard(&raw mut c1);
            rt::check!(WasmWrapperHandle::has_code(c1.op_arrow()), V8_Fatal, c"c1->has_code()");
            let _cmp = base_CmpEQImpl_T_T_424_cba87(
                WasmCode::kWasmToJsWrapper,
                WasmCode::kind(WasmWrapperHandle::code(c1.op_arrow())),
            );
            rt::check!(_cmp, V8_Fatal, c"WasmCode::Kind::kWasmToJsWrapper == c1->code()->kind()");
            let mut c2 = WasmImportWrapperCache::Get(
                GetWasmImportWrapperCache(),
                isolate,
                &ImportWrapperCacheKey::new(kind, canonical_sig, expected_arity, kNoSuspend),
            );
            let _c2 = rt::guard(&raw mut c2);
            rt::check!(WasmWrapperHandle::has_code(c2.op_arrow()), V8_Fatal, c"c2->has_code()");
            let _cmp = CmpEQImpl_3d43(c1, c2);
            rt::check!(_cmp, V8_Fatal, c"c1 == c2");
        }
        // Ending the lifetime of the {WasmCodeRefScope} should drop the refcount
        // of the wrapper to zero, causing its cleanup at the next Wasm Code GC
        // (requested via interrupt).
        StackGuard::HandleInterrupts(Isolate::stack_guard(isolate), stack_guard_interrupt_level::kAnyEffect);
        rt::check!(
            !WasmImportWrapperCache::HasCodeForTesting(
                GetWasmImportWrapperCache(),
                kind,
                canonical_sig,
                expected_arity,
                kNoSuspend
            ),
            V8_Fatal,
            c"!GetWasmImportWrapperCache()->HasCodeForTesting( kind, canonical_sig, expected_arity, kNoSuspend)"
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithWasmTrapHandlerMixin::<WithInternalIsolateMixin<TestWithIsolate>>::wasm_ctor_d0668(
            this as *mut WithWasmTrapHandlerMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const WasmImportWrapperCacheTest_CacheHit_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmImportWrapperCacheTest_CacheHit_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmImportWrapperCacheTest_CacheHit_Test_test_info_() {
    *WasmImportWrapperCacheTest_CacheHit_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_afe6);
            <basic_string<i8>>::ctor_0(t_1.p(), c"WasmImportWrapperCacheTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"CacheHit".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/wasm-import-wrapper-cache-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        35,
                    );
                    t_2.live()
                },
                GetTypeId_29ef(),
                SuiteApiResolver_5e54::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/wasm-import-wrapper-cache-unittest.cc".as_ptr(),
                    35,
                ),
                SuiteApiResolver_5e54::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/wasm-import-wrapper-cache-unittest.cc".as_ptr(),
                    35,
                ),
                unique_ptr_afe6::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmImportWrapperCacheTest_CacheHit_Test>>(
                        TestFactoryImpl::<WasmImportWrapperCacheTest_CacheHit_Test>::internal_new_5e0df(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl WasmImportWrapperCacheTest_CacheHit_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithWasmTrapHandlerMixin::<WithInternalIsolateMixin<TestWithIsolate>>::wasm_dtor_0e9ae(
            this as *mut WithWasmTrapHandlerMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmImportWrapperCacheTest_CacheMissSig_Test {
    pub base: WithWasmTrapHandlerMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmImportWrapperCacheTest_CacheMissSig_Test_vtable {
    pub destroy: unsafe fn(*mut WasmImportWrapperCacheTest_CacheMissSig_Test),
    pub delete: unsafe fn(*mut WasmImportWrapperCacheTest_CacheMissSig_Test),
    pub SetUp: unsafe fn(*mut WasmImportWrapperCacheTest_CacheMissSig_Test),
    pub TearDown: unsafe fn(*mut WasmImportWrapperCacheTest_CacheMissSig_Test),
    pub TestBody: unsafe fn(*mut WasmImportWrapperCacheTest_CacheMissSig_Test),
    pub Setup: unsafe fn(*mut WasmImportWrapperCacheTest_CacheMissSig_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmImportWrapperCacheTest_CacheMissSig_Test_VTABLE: rt::Const<(
    rt::VTable<WasmImportWrapperCacheTest_CacheMissSig_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmImportWrapperCacheTest_CacheMissSig_Test_vtable {
        destroy: WasmImportWrapperCacheTest_CacheMissSig_Test::dtor,
        delete: |p0| unsafe {
            WasmImportWrapperCacheTest_CacheMissSig_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmImportWrapperCacheTest_CacheMissSig_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmImportWrapperCacheTest_CacheMissSig_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let _module = rt::scoped(NewModule(isolate));
        let sigs = rt::room!(TestSignatures);
        rt::local!(wasm_code_ref_scope, WasmCodeRefScope);
        WasmCodeRefScope::ctor(wasm_code_ref_scope);
        let _wasm_code_ref_scope = rt::guard(wasm_code_ref_scope);
        let kind = import_call_kind::kJSFunction;
        let sig1 = TestSignatures::i_i();
        let expected_arity1 = Signature::<ValueType>::parameter_count(sig1) as i32;
        let type_index1 = TypeCanonicalizer::AddRecursiveGroup(GetTypeCanonicalizer(), sig1);
        let canonical_sig1 = TypeCanonicalizer::LookupFunctionSignature(GetTypeCanonicalizer(), type_index1);
        let sig2 = TestSignatures::i_ii();
        let expected_arity2 = Signature::<ValueType>::parameter_count(sig2) as i32;
        let type_index2 = TypeCanonicalizer::AddRecursiveGroup(GetTypeCanonicalizer(), sig2);
        let canonical_sig2 = TypeCanonicalizer::LookupFunctionSignature(GetTypeCanonicalizer(), type_index2);
        let mut c1 = CompileImportWrapperForTest(isolate, kind, canonical_sig1, expected_arity1, kNoSuspend);
        let _c1 = rt::guard(&raw mut c1);
        rt::check!(WasmWrapperHandle::has_code(c1.op_arrow()), V8_Fatal, c"c1->has_code()");
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            WasmCode::kWasmToJsWrapper,
            WasmCode::kind(WasmWrapperHandle::code(c1.op_arrow())),
        );
        rt::check!(_cmp, V8_Fatal, c"WasmCode::Kind::kWasmToJsWrapper == c1->code()->kind()");
        rt::check!(
            !WasmImportWrapperCache::HasCodeForTesting(
                GetWasmImportWrapperCache(),
                kind,
                canonical_sig2,
                expected_arity2,
                kNoSuspend
            ),
            V8_Fatal,
            c"!GetWasmImportWrapperCache()->HasCodeForTesting( kind, canonical_sig2, expected_arity2, kNoSuspend)"
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithWasmTrapHandlerMixin::<WithInternalIsolateMixin<TestWithIsolate>>::wasm_ctor_d0668(
            this as *mut WithWasmTrapHandlerMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const WasmImportWrapperCacheTest_CacheMissSig_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmImportWrapperCacheTest_CacheMissSig_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmImportWrapperCacheTest_CacheMissSig_Test_test_info_() {
    *WasmImportWrapperCacheTest_CacheMissSig_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bd98);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmImportWrapperCacheTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CacheMissSig".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-import-wrapper-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    70,
                );
                t_2.live()
            },
            GetTypeId_29ef(),
            SuiteApiResolver_5e54::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-import-wrapper-cache-unittest.cc".as_ptr(),
                70,
            ),
            SuiteApiResolver_5e54::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-import-wrapper-cache-unittest.cc".as_ptr(),
                70,
            ),
            unique_ptr_bd98::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmImportWrapperCacheTest_CacheMissSig_Test>>(
                    TestFactoryImpl::<WasmImportWrapperCacheTest_CacheMissSig_Test>::internal_new_21e0b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmImportWrapperCacheTest_CacheMissSig_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithWasmTrapHandlerMixin::<WithInternalIsolateMixin<TestWithIsolate>>::wasm_dtor_0e9ae(
            this as *mut WithWasmTrapHandlerMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmImportWrapperCacheTest_CacheMissKind_Test {
    pub base: WithWasmTrapHandlerMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmImportWrapperCacheTest_CacheMissKind_Test_vtable {
    pub destroy: unsafe fn(*mut WasmImportWrapperCacheTest_CacheMissKind_Test),
    pub delete: unsafe fn(*mut WasmImportWrapperCacheTest_CacheMissKind_Test),
    pub SetUp: unsafe fn(*mut WasmImportWrapperCacheTest_CacheMissKind_Test),
    pub TearDown: unsafe fn(*mut WasmImportWrapperCacheTest_CacheMissKind_Test),
    pub TestBody: unsafe fn(*mut WasmImportWrapperCacheTest_CacheMissKind_Test),
    pub Setup: unsafe fn(*mut WasmImportWrapperCacheTest_CacheMissKind_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmImportWrapperCacheTest_CacheMissKind_Test_VTABLE: rt::Const<(
    rt::VTable<WasmImportWrapperCacheTest_CacheMissKind_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmImportWrapperCacheTest_CacheMissKind_Test_vtable {
        destroy: WasmImportWrapperCacheTest_CacheMissKind_Test::dtor,
        delete: |p0| unsafe {
            WasmImportWrapperCacheTest_CacheMissKind_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmImportWrapperCacheTest_CacheMissKind_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmImportWrapperCacheTest_CacheMissKind_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let _module = rt::scoped(NewModule(isolate));
        let sigs = rt::room!(TestSignatures);
        rt::local!(wasm_code_ref_scope, WasmCodeRefScope);
        WasmCodeRefScope::ctor(wasm_code_ref_scope);
        let _wasm_code_ref_scope = rt::guard(wasm_code_ref_scope);
        let kind1 = import_call_kind::kJSFunction;
        let kind2 = import_call_kind::kUseCallBuiltin;
        let sig = TestSignatures::i_i();
        let expected_arity = Signature::<ValueType>::parameter_count(sig) as i32;
        let type_index = TypeCanonicalizer::AddRecursiveGroup(GetTypeCanonicalizer(), sig);
        let canonical_sig = TypeCanonicalizer::LookupFunctionSignature(GetTypeCanonicalizer(), type_index);
        let mut c1 = CompileImportWrapperForTest(isolate, kind1, canonical_sig, expected_arity, kNoSuspend);
        let _c1 = rt::guard(&raw mut c1);
        rt::check!(WasmWrapperHandle::has_code(c1.op_arrow()), V8_Fatal, c"c1->has_code()");
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            WasmCode::kWasmToJsWrapper,
            WasmCode::kind(WasmWrapperHandle::code(c1.op_arrow())),
        );
        rt::check!(_cmp, V8_Fatal, c"WasmCode::Kind::kWasmToJsWrapper == c1->code()->kind()");
        rt::check!(
            !WasmImportWrapperCache::HasCodeForTesting(
                GetWasmImportWrapperCache(),
                kind2,
                canonical_sig,
                expected_arity,
                kNoSuspend
            ),
            V8_Fatal,
            c"!GetWasmImportWrapperCache()->HasCodeForTesting( kind2, canonical_sig, expected_arity, kNoSuspend)"
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithWasmTrapHandlerMixin::<WithInternalIsolateMixin<TestWithIsolate>>::wasm_ctor_d0668(
            this as *mut WithWasmTrapHandlerMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const WasmImportWrapperCacheTest_CacheMissKind_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmImportWrapperCacheTest_CacheMissKind_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmImportWrapperCacheTest_CacheMissKind_Test_test_info_() {
    *WasmImportWrapperCacheTest_CacheMissKind_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dceb);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmImportWrapperCacheTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CacheMissKind".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-import-wrapper-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    100,
                );
                t_2.live()
            },
            GetTypeId_29ef(),
            SuiteApiResolver_5e54::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-import-wrapper-cache-unittest.cc".as_ptr(),
                100,
            ),
            SuiteApiResolver_5e54::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-import-wrapper-cache-unittest.cc".as_ptr(),
                100,
            ),
            unique_ptr_dceb::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmImportWrapperCacheTest_CacheMissKind_Test>>(
                    TestFactoryImpl::<WasmImportWrapperCacheTest_CacheMissKind_Test>::internal_new_24527(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmImportWrapperCacheTest_CacheMissKind_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithWasmTrapHandlerMixin::<WithInternalIsolateMixin<TestWithIsolate>>::wasm_dtor_0e9ae(
            this as *mut WithWasmTrapHandlerMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmImportWrapperCacheTest_CacheHitMissSig_Test {
    pub base: WithWasmTrapHandlerMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmImportWrapperCacheTest_CacheHitMissSig_Test_vtable {
    pub destroy: unsafe fn(*mut WasmImportWrapperCacheTest_CacheHitMissSig_Test),
    pub delete: unsafe fn(*mut WasmImportWrapperCacheTest_CacheHitMissSig_Test),
    pub SetUp: unsafe fn(*mut WasmImportWrapperCacheTest_CacheHitMissSig_Test),
    pub TearDown: unsafe fn(*mut WasmImportWrapperCacheTest_CacheHitMissSig_Test),
    pub TestBody: unsafe fn(*mut WasmImportWrapperCacheTest_CacheHitMissSig_Test),
    pub Setup:
        unsafe fn(*mut WasmImportWrapperCacheTest_CacheHitMissSig_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmImportWrapperCacheTest_CacheHitMissSig_Test_VTABLE: rt::Const<(
    rt::VTable<WasmImportWrapperCacheTest_CacheHitMissSig_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmImportWrapperCacheTest_CacheHitMissSig_Test_vtable {
        destroy: WasmImportWrapperCacheTest_CacheHitMissSig_Test::dtor,
        delete: |p0| unsafe {
            WasmImportWrapperCacheTest_CacheHitMissSig_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmImportWrapperCacheTest_CacheHitMissSig_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmImportWrapperCacheTest_CacheHitMissSig_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let _module = rt::scoped(NewModule(isolate));
        let sigs = rt::room!(TestSignatures);
        rt::local!(wasm_code_ref_scope, WasmCodeRefScope);
        WasmCodeRefScope::ctor(wasm_code_ref_scope);
        let _wasm_code_ref_scope = rt::guard(wasm_code_ref_scope);
        let kind = import_call_kind::kJSFunction;
        let sig1 = TestSignatures::i_i();
        let expected_arity1 = Signature::<ValueType>::parameter_count(sig1) as i32;
        let type_index1 = TypeCanonicalizer::AddRecursiveGroup(GetTypeCanonicalizer(), sig1);
        let canonical_sig1 = TypeCanonicalizer::LookupFunctionSignature(GetTypeCanonicalizer(), type_index1);
        let sig2 = TestSignatures::i_ii();
        let expected_arity2 = Signature::<ValueType>::parameter_count(sig2) as i32;
        let type_index2 = TypeCanonicalizer::AddRecursiveGroup(GetTypeCanonicalizer(), sig2);
        let canonical_sig2 = TypeCanonicalizer::LookupFunctionSignature(GetTypeCanonicalizer(), type_index2);
        let mut c1 = CompileImportWrapperForTest(isolate, kind, canonical_sig1, expected_arity1, kNoSuspend);
        let _c1 = rt::guard(&raw mut c1);
        rt::check!(
            !__Cr_op_eq_T_mutrtcvoid_1005_5d793::<WasmWrapperHandle>(c1, std::ptr::null_mut::<rt::c_void>()),
            V8_Fatal,
            c"(c1) != nullptr"
        );
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            WasmCode::kWasmToJsWrapper,
            WasmCode::kind(WasmWrapperHandle::code(c1.op_arrow())),
        );
        rt::check!(_cmp, V8_Fatal, c"WasmCode::Kind::kWasmToJsWrapper == c1->code()->kind()");
        rt::check!(
            !WasmImportWrapperCache::HasCodeForTesting(
                GetWasmImportWrapperCache(),
                kind,
                canonical_sig2,
                expected_arity2,
                kNoSuspend
            ),
            V8_Fatal,
            c"!GetWasmImportWrapperCache()->HasCodeForTesting( kind, canonical_sig2, expected_arity2, kNoSuspend)"
        );
        let mut c2 = CompileImportWrapperForTest(isolate, kind, canonical_sig2, expected_arity2, kNoSuspend);
        let _c2 = rt::guard(&raw mut c2);
        let _cmp = CmpNEImpl_f8f3(c1, c2);
        rt::check!(_cmp, V8_Fatal, c"c1 != c2");
        let mut c3 = WasmImportWrapperCache::Get(
            GetWasmImportWrapperCache(),
            isolate,
            &ImportWrapperCacheKey::new(kind, canonical_sig1, expected_arity1, kNoSuspend),
        );
        let _c3 = rt::guard(&raw mut c3);
        rt::check!(WasmWrapperHandle::has_code(c3.op_arrow()), V8_Fatal, c"c3->has_code()");
        let _cmp = CmpEQImpl_3d43(c1, c3);
        rt::check!(_cmp, V8_Fatal, c"c1 == c3");
        let mut c4 = WasmImportWrapperCache::Get(
            GetWasmImportWrapperCache(),
            isolate,
            &ImportWrapperCacheKey::new(kind, canonical_sig2, expected_arity2, kNoSuspend),
        );
        let _c4 = rt::guard(&raw mut c4);
        rt::check!(WasmWrapperHandle::has_code(c4.op_arrow()), V8_Fatal, c"c4->has_code()");
        let _cmp = CmpEQImpl_3d43(c2, c4);
        rt::check!(_cmp, V8_Fatal, c"c2 == c4");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithWasmTrapHandlerMixin::<WithInternalIsolateMixin<TestWithIsolate>>::wasm_ctor_d0668(
            this as *mut WithWasmTrapHandlerMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const WasmImportWrapperCacheTest_CacheHitMissSig_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmImportWrapperCacheTest_CacheHitMissSig_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmImportWrapperCacheTest_CacheHitMissSig_Test_test_info_() {
    *WasmImportWrapperCacheTest_CacheHitMissSig_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a0ce);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmImportWrapperCacheTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CacheHitMissSig".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-import-wrapper-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    125,
                );
                t_2.live()
            },
            GetTypeId_29ef(),
            SuiteApiResolver_5e54::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-import-wrapper-cache-unittest.cc".as_ptr(),
                125,
            ),
            SuiteApiResolver_5e54::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-import-wrapper-cache-unittest.cc".as_ptr(),
                125,
            ),
            unique_ptr_a0ce::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmImportWrapperCacheTest_CacheHitMissSig_Test>>(
                    TestFactoryImpl::<WasmImportWrapperCacheTest_CacheHitMissSig_Test>::internal_new_08b3f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmImportWrapperCacheTest_CacheHitMissSig_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithWasmTrapHandlerMixin::<WithInternalIsolateMixin<TestWithIsolate>>::wasm_dtor_0e9ae(
            this as *mut WithWasmTrapHandlerMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}
