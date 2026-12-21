// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-import-wrapper-cache-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrWasmImportWrapperCacheTestCacheHitMissSigTest, UniquePtrWasmImportWrapperCacheTestCacheHitTest,
    UniquePtrWasmImportWrapperCacheTestCacheMissKindTest, UniquePtrWasmImportWrapperCacheTestCacheMissSigTest,
    allocator, eq_value_ptrrtcvoid, make_shared, make_unique, shared_ptr,
};
use crate::lib::string::string;
use crate::src::base::logging::{check, cmp_eq_impl_3, v8_fatal};
use crate::src::base::unique_array::UniqueArray;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::stack_guard::InterruptLevel;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::wasm::canonical_types::get_type_canonicalizer;
use crate::src::wasm::module_compiler::compile_import_wrapper_for_test;
use crate::src::wasm::module_instantiate::{ImportCallKind, Suspend};
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCodeKind, WasmCodeRefScope};
use crate::src::wasm::wasm_engine::{get_wasm_engine, get_wasm_import_wrapper_cache};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_import_wrapper_cache::ImportWrapperCacheKey;
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperHandle;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::unittests::copies::src::base::logging::cmp_ne_impl_wasm_wrapper_handle;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_wasm_trap_handler_mixin;
use crate::test_::unittests::test_utils::{InternalTestWithIsolate, TestWithIsolate};
use crate::test_::unittests::wasm::wasm_runner::WithWasmTrapHandlerMixin;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn new_module(isolate: Ptr<Isolate>) -> shared_ptr<NativeModule> {
    rt::scoped!(shared_ptr<WasmModule>, module = make_shared::<WasmModule>());
    let code_size_estimate: usize = 0;
    let mut native_module = get_wasm_engine().new_native_module(
        isolate,
        WasmEnabledFeatures::all(),
        WasmDetectedFeatures::new(),
        Ptr::to(&mut rt::scoped(CompileTimeImports::new()).0),
        shared_ptr::from_shared_ptr_2(module.p()),
        code_size_estimate,
    );
    let _native_module = rt::guard(native_module.p());
    native_module.set_wire_bytes(Ptr::to(&mut rt::scoped(UniqueArray::<u8>::new()).0));
    core::mem::forget(_native_module);
    native_module
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmImportWrapperCacheTestCacheHitTest {
    pub base: WithWasmTrapHandlerMixin<InternalTestWithIsolate>,
}

rt::derives!(WasmImportWrapperCacheTestCacheHitTest, base: WithWasmTrapHandlerMixin<InternalTestWithIsolate>);

impl WasmImportWrapperCacheTestCacheHitTest {
    pub unsafe fn test_body(&self) {
        rt::object!(cleanup_immediately = FlagScope::<bool>::construct(V8_FLAGS.p().stress_wasm_code_gc.p(), true));
        let isolate = TestWithIsolate::i_isolate(self);
        let _module = rt::scoped(new_module(isolate));
        let sigs = rt::room!(TestSignatures);
        let kind = ImportCallKind::JSFunction;
        let sig = TestSignatures::i_i();
        let type_index = get_type_canonicalizer().add_recursive_group(sig);
        let expected_arity = sig.parameter_count() as i32;
        let canonical_sig = get_type_canonicalizer().lookup_function_signature(type_index);
        {
            rt::scoped!(
                shared_ptr<WasmWrapperHandle>,
                c1 = compile_import_wrapper_for_test(isolate, kind, canonical_sig, expected_arity, Suspend::NoSuspend)
            );
            check!(c1.has_code(), c"c1->has_code()");
            let _cmp = matches!(c1.code().kind(), WasmCodeKind::WasmToJsWrapper);
            rt::check!(_cmp, v8_fatal, c"WasmCode::Kind::kWasmToJsWrapper == c1->code()->kind()");
            rt::scoped!(
                shared_ptr<WasmWrapperHandle>,
                c2 = get_wasm_import_wrapper_cache().get(
                    isolate,
                    Ptr::to(&mut ImportWrapperCacheKey::new(kind, canonical_sig, expected_arity, Suspend::NoSuspend))
                )
            );
            check!(c2.has_code(), c"c2->has_code()");
            let _cmp = cmp_eq_impl_3::<_, WasmWrapperHandle, WasmWrapperHandle>(c1, c2);
            rt::check!(_cmp, v8_fatal, c"c1 == c2");
        }
        // Ending the lifetime of the {WasmCodeRefScope} should drop the refcount
        // of the wrapper to zero, causing its cleanup at the next Wasm Code GC
        // (requested via interrupt).
        isolate.stack_guard().handle_interrupts(InterruptLevel::AnyEffect);
        check!(
            !get_wasm_import_wrapper_cache().has_code_for_testing(
                kind,
                canonical_sig,
                expected_arity,
                Suspend::NoSuspend
            ),
            c"!GetWasmImportWrapperCache()->HasCodeForTesting( kind, canonical_sig, expected_arity, kNoSuspend)"
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmImportWrapperCacheTest".p(), rt::zeroed!(allocator<i8>))).0), c"CacheHit".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-import-wrapper-cache-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 35)).0), get_type_id_test_with_isolate_with_wasm_trap_handler_mixin(), SuiteApiResolver::<WithWasmTrapHandlerMixin<InternalTestWithIsolate>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-import-wrapper-cache-unittest.cc".p(), 35), SuiteApiResolver::<WithWasmTrapHandlerMixin<InternalTestWithIsolate>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-import-wrapper-cache-unittest.cc".p(), 35), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmImportWrapperCacheTestCacheHitTest>(TestFactoryImpl::<WasmImportWrapperCacheTestCacheHitTest>::new_wasm_import_wrapper_cache_test_cache_hit_test())).0).release().cast())
    };
}

impl WasmImportWrapperCacheTestCacheHitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithWasmTrapHandlerMixin::<InternalTestWithIsolate>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_IMPORT_WRAPPER_CACHE_TEST_CACHE_HIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WithWasmTrapHandlerMixin::<InternalTestWithIsolate>::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmImportWrapperCacheTestCacheHitTestVtable {
    pub destroy: unsafe fn(*mut WasmImportWrapperCacheTestCacheHitTest),
    pub delete: unsafe fn(*mut WasmImportWrapperCacheTestCacheHitTest),
    pub set_up: unsafe fn(*mut WasmImportWrapperCacheTestCacheHitTest),
    pub tear_down: unsafe fn(*mut WasmImportWrapperCacheTestCacheHitTest),
    pub test_body: unsafe fn(*mut WasmImportWrapperCacheTestCacheHitTest),
    pub setup: unsafe fn(*mut WasmImportWrapperCacheTestCacheHitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_IMPORT_WRAPPER_CACHE_TEST_CACHE_HIT_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmImportWrapperCacheTestCacheHitTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmImportWrapperCacheTestCacheHitTestVtable {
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
pub struct WasmImportWrapperCacheTestCacheMissSigTest {
    pub base: WithWasmTrapHandlerMixin<InternalTestWithIsolate>,
}

rt::derives!(WasmImportWrapperCacheTestCacheMissSigTest, base: WithWasmTrapHandlerMixin<InternalTestWithIsolate>);

impl WasmImportWrapperCacheTestCacheMissSigTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let _module = rt::scoped(new_module(isolate));
        let sigs = rt::room!(TestSignatures);
        rt::object!(wasm_code_ref_scope = WasmCodeRefScope::construct());
        let kind = ImportCallKind::JSFunction;
        let sig1 = TestSignatures::i_i();
        let expected_arity1 = sig1.parameter_count() as i32;
        let type_index1 = get_type_canonicalizer().add_recursive_group(sig1);
        let canonical_sig1 = get_type_canonicalizer().lookup_function_signature(type_index1);
        let sig2 = TestSignatures::i_ii();
        let expected_arity2 = sig2.parameter_count() as i32;
        let type_index2 = get_type_canonicalizer().add_recursive_group(sig2);
        let canonical_sig2 = get_type_canonicalizer().lookup_function_signature(type_index2);
        rt::scoped!(
            shared_ptr<WasmWrapperHandle>,
            c1 = compile_import_wrapper_for_test(isolate, kind, canonical_sig1, expected_arity1, Suspend::NoSuspend)
        );
        check!(c1.has_code(), c"c1->has_code()");
        let _cmp = matches!(c1.code().kind(), WasmCodeKind::WasmToJsWrapper);
        rt::check!(_cmp, v8_fatal, c"WasmCode::Kind::kWasmToJsWrapper == c1->code()->kind()");
        check!(
            !get_wasm_import_wrapper_cache().has_code_for_testing(
                kind,
                canonical_sig2,
                expected_arity2,
                Suspend::NoSuspend
            ),
            c"!GetWasmImportWrapperCache()->HasCodeForTesting( kind, canonical_sig2, expected_arity2, kNoSuspend)"
        );
    }
}

pub static WASM_IMPORT_WRAPPER_CACHE_TEST_CACHE_MISS_SIG_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_import_wrapper_cache_test_cache_miss_sig_test_test_info() {
    *WASM_IMPORT_WRAPPER_CACHE_TEST_CACHE_MISS_SIG_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmImportWrapperCacheTest".p(), rt::zeroed!(allocator<i8>))).0), c"CacheMissSig".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-import-wrapper-cache-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 70)).0), get_type_id_test_with_isolate_with_wasm_trap_handler_mixin(), SuiteApiResolver::<WithWasmTrapHandlerMixin<InternalTestWithIsolate>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-import-wrapper-cache-unittest.cc".p(), 70), SuiteApiResolver::<WithWasmTrapHandlerMixin<InternalTestWithIsolate>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-import-wrapper-cache-unittest.cc".p(), 70), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmImportWrapperCacheTestCacheMissSigTest>(TestFactoryImpl::<WasmImportWrapperCacheTestCacheMissSigTest>::new_wasm_import_wrapper_cache_test_cache_miss_sig_test())).0).release().cast())
    };
}

impl WasmImportWrapperCacheTestCacheMissSigTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithWasmTrapHandlerMixin::<InternalTestWithIsolate>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_IMPORT_WRAPPER_CACHE_TEST_CACHE_MISS_SIG_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WithWasmTrapHandlerMixin::<InternalTestWithIsolate>::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmImportWrapperCacheTestCacheMissSigTestVtable {
    pub destroy: unsafe fn(*mut WasmImportWrapperCacheTestCacheMissSigTest),
    pub delete: unsafe fn(*mut WasmImportWrapperCacheTestCacheMissSigTest),
    pub set_up: unsafe fn(*mut WasmImportWrapperCacheTestCacheMissSigTest),
    pub tear_down: unsafe fn(*mut WasmImportWrapperCacheTestCacheMissSigTest),
    pub test_body: unsafe fn(*mut WasmImportWrapperCacheTestCacheMissSigTest),
    pub setup: unsafe fn(*mut WasmImportWrapperCacheTestCacheMissSigTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_IMPORT_WRAPPER_CACHE_TEST_CACHE_MISS_SIG_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmImportWrapperCacheTestCacheMissSigTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmImportWrapperCacheTestCacheMissSigTestVtable {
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
pub struct WasmImportWrapperCacheTestCacheMissKindTest {
    pub base: WithWasmTrapHandlerMixin<InternalTestWithIsolate>,
}

rt::derives!(WasmImportWrapperCacheTestCacheMissKindTest, base: WithWasmTrapHandlerMixin<InternalTestWithIsolate>);

impl WasmImportWrapperCacheTestCacheMissKindTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let _module = rt::scoped(new_module(isolate));
        let sigs = rt::room!(TestSignatures);
        rt::object!(wasm_code_ref_scope = WasmCodeRefScope::construct());
        let kind1 = ImportCallKind::JSFunction;
        let kind2 = ImportCallKind::UseCallBuiltin;
        let sig = TestSignatures::i_i();
        let expected_arity = sig.parameter_count() as i32;
        let type_index = get_type_canonicalizer().add_recursive_group(sig);
        let canonical_sig = get_type_canonicalizer().lookup_function_signature(type_index);
        rt::scoped!(
            shared_ptr<WasmWrapperHandle>,
            c1 = compile_import_wrapper_for_test(isolate, kind1, canonical_sig, expected_arity, Suspend::NoSuspend)
        );
        check!(c1.has_code(), c"c1->has_code()");
        let _cmp = matches!(c1.code().kind(), WasmCodeKind::WasmToJsWrapper);
        rt::check!(_cmp, v8_fatal, c"WasmCode::Kind::kWasmToJsWrapper == c1->code()->kind()");
        check!(
            !get_wasm_import_wrapper_cache().has_code_for_testing(
                kind2,
                canonical_sig,
                expected_arity,
                Suspend::NoSuspend
            ),
            c"!GetWasmImportWrapperCache()->HasCodeForTesting( kind2, canonical_sig, expected_arity, kNoSuspend)"
        );
    }
}

pub static WASM_IMPORT_WRAPPER_CACHE_TEST_CACHE_MISS_KIND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_import_wrapper_cache_test_cache_miss_kind_test_test_info() {
    *WASM_IMPORT_WRAPPER_CACHE_TEST_CACHE_MISS_KIND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmImportWrapperCacheTest".p(), rt::zeroed!(allocator<i8>))).0), c"CacheMissKind".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-import-wrapper-cache-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 100)).0), get_type_id_test_with_isolate_with_wasm_trap_handler_mixin(), SuiteApiResolver::<WithWasmTrapHandlerMixin<InternalTestWithIsolate>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-import-wrapper-cache-unittest.cc".p(), 100), SuiteApiResolver::<WithWasmTrapHandlerMixin<InternalTestWithIsolate>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-import-wrapper-cache-unittest.cc".p(), 100), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmImportWrapperCacheTestCacheMissKindTest>(TestFactoryImpl::<WasmImportWrapperCacheTestCacheMissKindTest>::new_wasm_import_wrapper_cache_test_cache_miss_kind_test())).0).release().cast())
    };
}

impl WasmImportWrapperCacheTestCacheMissKindTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithWasmTrapHandlerMixin::<InternalTestWithIsolate>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_IMPORT_WRAPPER_CACHE_TEST_CACHE_MISS_KIND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WithWasmTrapHandlerMixin::<InternalTestWithIsolate>::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmImportWrapperCacheTestCacheMissKindTestVtable {
    pub destroy: unsafe fn(*mut WasmImportWrapperCacheTestCacheMissKindTest),
    pub delete: unsafe fn(*mut WasmImportWrapperCacheTestCacheMissKindTest),
    pub set_up: unsafe fn(*mut WasmImportWrapperCacheTestCacheMissKindTest),
    pub tear_down: unsafe fn(*mut WasmImportWrapperCacheTestCacheMissKindTest),
    pub test_body: unsafe fn(*mut WasmImportWrapperCacheTestCacheMissKindTest),
    pub setup: unsafe fn(*mut WasmImportWrapperCacheTestCacheMissKindTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_IMPORT_WRAPPER_CACHE_TEST_CACHE_MISS_KIND_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmImportWrapperCacheTestCacheMissKindTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmImportWrapperCacheTestCacheMissKindTestVtable {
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
pub struct WasmImportWrapperCacheTestCacheHitMissSigTest {
    pub base: WithWasmTrapHandlerMixin<InternalTestWithIsolate>,
}

rt::derives!(WasmImportWrapperCacheTestCacheHitMissSigTest, base: WithWasmTrapHandlerMixin<InternalTestWithIsolate>);

impl WasmImportWrapperCacheTestCacheHitMissSigTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let _module = rt::scoped(new_module(isolate));
        let sigs = rt::room!(TestSignatures);
        rt::object!(wasm_code_ref_scope = WasmCodeRefScope::construct());
        let kind = ImportCallKind::JSFunction;
        let sig1 = TestSignatures::i_i();
        let expected_arity1 = sig1.parameter_count() as i32;
        let type_index1 = get_type_canonicalizer().add_recursive_group(sig1);
        let canonical_sig1 = get_type_canonicalizer().lookup_function_signature(type_index1);
        let sig2 = TestSignatures::i_ii();
        let expected_arity2 = sig2.parameter_count() as i32;
        let type_index2 = get_type_canonicalizer().add_recursive_group(sig2);
        let canonical_sig2 = get_type_canonicalizer().lookup_function_signature(type_index2);
        rt::scoped!(
            shared_ptr<WasmWrapperHandle>,
            c1 = compile_import_wrapper_for_test(isolate, kind, canonical_sig1, expected_arity1, Suspend::NoSuspend)
        );
        rt::check!(!eq_value_ptrrtcvoid(c1, Ptr::null()), v8_fatal, c"(c1) != nullptr");
        let _cmp = matches!(c1.code().kind(), WasmCodeKind::WasmToJsWrapper);
        rt::check!(_cmp, v8_fatal, c"WasmCode::Kind::kWasmToJsWrapper == c1->code()->kind()");
        check!(
            !get_wasm_import_wrapper_cache().has_code_for_testing(
                kind,
                canonical_sig2,
                expected_arity2,
                Suspend::NoSuspend
            ),
            c"!GetWasmImportWrapperCache()->HasCodeForTesting( kind, canonical_sig2, expected_arity2, kNoSuspend)"
        );
        rt::scoped!(
            shared_ptr<WasmWrapperHandle>,
            c2 = compile_import_wrapper_for_test(isolate, kind, canonical_sig2, expected_arity2, Suspend::NoSuspend)
        );
        let _cmp = cmp_ne_impl_wasm_wrapper_handle(c1, c2);
        rt::check!(_cmp, v8_fatal, c"c1 != c2");
        rt::scoped!(
            shared_ptr<WasmWrapperHandle>,
            c3 = get_wasm_import_wrapper_cache().get(
                isolate,
                Ptr::to(&mut ImportWrapperCacheKey::new(kind, canonical_sig1, expected_arity1, Suspend::NoSuspend))
            )
        );
        check!(c3.has_code(), c"c3->has_code()");
        let _cmp = cmp_eq_impl_3::<_, WasmWrapperHandle, WasmWrapperHandle>(c1, c3);
        rt::check!(_cmp, v8_fatal, c"c1 == c3");
        rt::scoped!(
            shared_ptr<WasmWrapperHandle>,
            c4 = get_wasm_import_wrapper_cache().get(
                isolate,
                Ptr::to(&mut ImportWrapperCacheKey::new(kind, canonical_sig2, expected_arity2, Suspend::NoSuspend))
            )
        );
        check!(c4.has_code(), c"c4->has_code()");
        let _cmp = cmp_eq_impl_3::<_, WasmWrapperHandle, WasmWrapperHandle>(c2, c4);
        rt::check!(_cmp, v8_fatal, c"c2 == c4");
    }
}

pub static WASM_IMPORT_WRAPPER_CACHE_TEST_CACHE_HIT_MISS_SIG_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_import_wrapper_cache_test_cache_hit_miss_sig_test_test_info() {
    *WASM_IMPORT_WRAPPER_CACHE_TEST_CACHE_HIT_MISS_SIG_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmImportWrapperCacheTest".p(), rt::zeroed!(allocator<i8>))).0), c"CacheHitMissSig".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-import-wrapper-cache-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 125)).0), get_type_id_test_with_isolate_with_wasm_trap_handler_mixin(), SuiteApiResolver::<WithWasmTrapHandlerMixin<InternalTestWithIsolate>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-import-wrapper-cache-unittest.cc".p(), 125), SuiteApiResolver::<WithWasmTrapHandlerMixin<InternalTestWithIsolate>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-import-wrapper-cache-unittest.cc".p(), 125), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmImportWrapperCacheTestCacheHitMissSigTest>(TestFactoryImpl::<WasmImportWrapperCacheTestCacheHitMissSigTest>::new_wasm_import_wrapper_cache_test_cache_hit_miss_sig_test())).0).release().cast())
    };
}

impl WasmImportWrapperCacheTestCacheHitMissSigTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithWasmTrapHandlerMixin::<InternalTestWithIsolate>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_IMPORT_WRAPPER_CACHE_TEST_CACHE_HIT_MISS_SIG_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WithWasmTrapHandlerMixin::<InternalTestWithIsolate>::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmImportWrapperCacheTestCacheHitMissSigTestVtable {
    pub destroy: unsafe fn(*mut WasmImportWrapperCacheTestCacheHitMissSigTest),
    pub delete: unsafe fn(*mut WasmImportWrapperCacheTestCacheHitMissSigTest),
    pub set_up: unsafe fn(*mut WasmImportWrapperCacheTestCacheHitMissSigTest),
    pub tear_down: unsafe fn(*mut WasmImportWrapperCacheTestCacheHitMissSigTest),
    pub test_body: unsafe fn(*mut WasmImportWrapperCacheTestCacheHitMissSigTest),
    pub setup: unsafe fn(*mut WasmImportWrapperCacheTestCacheHitMissSigTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_IMPORT_WRAPPER_CACHE_TEST_CACHE_HIT_MISS_SIG_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmImportWrapperCacheTestCacheHitMissSigTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmImportWrapperCacheTestCacheHitMissSigTestVtable {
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
