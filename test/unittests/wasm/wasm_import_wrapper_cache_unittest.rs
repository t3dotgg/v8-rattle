// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-import-wrapper-cache-unittest.cc

use crate::lib::memory::{
    UniquePtrWasmImportWrapperCacheTestCacheHitMissSigTest, UniquePtrWasmImportWrapperCacheTestCacheHitTest,
    UniquePtrWasmImportWrapperCacheTestCacheMissKindTest, UniquePtrWasmImportWrapperCacheTestCacheMissSigTest,
    allocator, eq_x, make_shared_2, make_unique, shared_ptr,
};
use crate::lib::string::basic_string;
use crate::src::base::logging::{check, cmp_eq_impl_7, v8_fatal};
use crate::src::base::unique_array::UniqueArray;
use crate::src::codegen::signature::Signature;
use crate::src::copies::base::logging::cmp_eq_impl_wasm_code_kind;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::stack_guard::{InterruptLevel, StackGuard};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::wasm::canonical_types::{TypeCanonicalizer, get_type_canonicalizer};
use crate::src::wasm::module_compiler::compile_import_wrapper_for_test;
use crate::src::wasm::module_instantiate::{ImportCallKind, Suspend};
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode, WasmCodeKind, WasmCodeRefScope};
use crate::src::wasm::wasm_engine::{WasmEngine, get_wasm_engine, get_wasm_import_wrapper_cache};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_import_wrapper_cache::{ImportWrapperCacheKey, WasmImportWrapperCache};
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperHandle;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::unittests::copies::src::base::logging::cmp_ne_impl_wasm_wrapper_handle;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_wasm_trap_handler_mixin;
use crate::test_::unittests::test_utils::{
    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters, WithIsolateScopeMixinVtable,
};
use crate::test_::unittests::wasm::wasm_runner::WithWasmTrapHandlerMixinTestWithIsolate;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

pub unsafe fn new_module(isolate: *mut Isolate) -> shared_ptr<NativeModule> {
    rt::scoped!(shared_ptr<WasmModule>, module = make_shared_2::<WasmModule>());
    let code_size_estimate: usize = 0;
    let mut native_module: shared_ptr<NativeModule> = {
        rt::temp!(t, CompileTimeImports);
        WasmEngine::new_native_module(
            get_wasm_engine(),
            isolate,
            WasmEnabledFeatures::all(),
            WasmDetectedFeatures::new(),
            {
                CompileTimeImports::construct(t.p());
                t.live()
            },
            shared_ptr::<WasmModule, *const WasmModule>::from_shared_ptr_move(&raw mut module),
            code_size_estimate,
        )
    };
    let _native_module = rt::guard(&raw mut native_module);
    NativeModule::set_wire_bytes(native_module.arrow(), &mut rt::scoped(UniqueArray::<u8, *const u8>::new()).0);
    core::mem::forget(_native_module);
    native_module
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmImportWrapperCacheTestCacheHitTest {
    pub base: WithWasmTrapHandlerMixinTestWithIsolate,
}

impl WasmImportWrapperCacheTestCacheHitTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            cleanup_immediately = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).stress_wasm_code_gc, true)
        );
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _module = rt::scoped(new_module(isolate));
        let sigs = rt::room!(TestSignatures);
        let kind = ImportCallKind::JSFunction;
        let sig = TestSignatures::i_i();
        let type_index = TypeCanonicalizer::add_recursive_group(get_type_canonicalizer(), sig);
        let expected_arity = Signature::<ValueType>::parameter_count(sig) as i32;
        let canonical_sig = TypeCanonicalizer::lookup_function_signature(get_type_canonicalizer(), type_index);
        {
            rt::scoped!(
                shared_ptr<WasmWrapperHandle>,
                c1 = compile_import_wrapper_for_test(isolate, kind, canonical_sig, expected_arity, Suspend::NoSuspend)
            );
            check!(WasmWrapperHandle::has_code(c1.arrow()), c"c1->has_code()");
            let _cmp = cmp_eq_impl_wasm_code_kind(
                WasmCodeKind::WasmToJsWrapper,
                WasmCode::kind(WasmWrapperHandle::code(c1.arrow())),
            );
            rt::check!(_cmp, v8_fatal, c"WasmCode::Kind::kWasmToJsWrapper == c1->code()->kind()");
            rt::scoped!(
                shared_ptr<WasmWrapperHandle>,
                c2 = WasmImportWrapperCache::get(
                    get_wasm_import_wrapper_cache(),
                    isolate,
                    &ImportWrapperCacheKey::new(kind, canonical_sig, expected_arity, Suspend::NoSuspend)
                )
            );
            check!(WasmWrapperHandle::has_code(c2.arrow()), c"c2->has_code()");
            let _cmp = cmp_eq_impl_7::<shared_ptr<WasmWrapperHandle>, WasmWrapperHandle, WasmWrapperHandle>(c1, c2);
            rt::check!(_cmp, v8_fatal, c"c1 == c2");
        }
        // Ending the lifetime of the {WasmCodeRefScope} should drop the refcount
        // of the wrapper to zero, causing its cleanup at the next Wasm Code GC
        // (requested via interrupt).
        StackGuard::handle_interrupts(Isolate::stack_guard(isolate), InterruptLevel::AnyEffect);
        check!(
            !WasmImportWrapperCache::has_code_for_testing(
                get_wasm_import_wrapper_cache(),
                kind,
                canonical_sig,
                expected_arity,
                Suspend::NoSuspend
            ),
            c"!GetWasmImportWrapperCache()->HasCodeForTesting( kind, canonical_sig, expected_arity, kNoSuspend)"
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmImportWrapperCacheTestCacheHitTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmImportWrapperCacheTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CacheHit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_wasm_trap_handler_mixin(),
            SuiteApiResolver::<WithWasmTrapHandlerMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-import-wrapper-cache-unittest.cc".as_ptr(),
                35,
            ),
            SuiteApiResolver::<WithWasmTrapHandlerMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-import-wrapper-cache-unittest.cc".as_ptr(),
                35,
            ),
            UniquePtrWasmImportWrapperCacheTestCacheHitTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmImportWrapperCacheTestCacheHitTest>>(TestFactoryImplVtable::<WasmImportWrapperCacheTestCacheHitTest>::new_wasm_import_wrapper_cache_test_cache_hit_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmImportWrapperCacheTestCacheHitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithWasmTrapHandlerMixinTestWithIsolate::construct(this as *mut WithWasmTrapHandlerMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const WASM_IMPORT_WRAPPER_CACHE_TEST_CACHE_HIT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithWasmTrapHandlerMixinTestWithIsolate::destroy(this as *mut WithWasmTrapHandlerMixinTestWithIsolate);
    }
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
    type_info: std::ptr::null(),
    slots: WasmImportWrapperCacheTestCacheHitTestVtable {
        destroy: WasmImportWrapperCacheTestCacheHitTest::destroy,
        delete: |p0| unsafe {
            WasmImportWrapperCacheTestCacheHitTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmImportWrapperCacheTestCacheHitTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmImportWrapperCacheTestCacheMissSigTest {
    pub base: WithWasmTrapHandlerMixinTestWithIsolate,
}

impl WasmImportWrapperCacheTestCacheMissSigTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _module = rt::scoped(new_module(isolate));
        let sigs = rt::room!(TestSignatures);
        rt::object!(wasm_code_ref_scope = WasmCodeRefScope::construct());
        let kind = ImportCallKind::JSFunction;
        let sig1 = TestSignatures::i_i();
        let expected_arity1 = Signature::<ValueType>::parameter_count(sig1) as i32;
        let type_index1 = TypeCanonicalizer::add_recursive_group(get_type_canonicalizer(), sig1);
        let canonical_sig1 = TypeCanonicalizer::lookup_function_signature(get_type_canonicalizer(), type_index1);
        let sig2 = TestSignatures::i_ii();
        let expected_arity2 = Signature::<ValueType>::parameter_count(sig2) as i32;
        let type_index2 = TypeCanonicalizer::add_recursive_group(get_type_canonicalizer(), sig2);
        let canonical_sig2 = TypeCanonicalizer::lookup_function_signature(get_type_canonicalizer(), type_index2);
        rt::scoped!(
            shared_ptr<WasmWrapperHandle>,
            c1 = compile_import_wrapper_for_test(isolate, kind, canonical_sig1, expected_arity1, Suspend::NoSuspend)
        );
        check!(WasmWrapperHandle::has_code(c1.arrow()), c"c1->has_code()");
        let _cmp = cmp_eq_impl_wasm_code_kind(
            WasmCodeKind::WasmToJsWrapper,
            WasmCode::kind(WasmWrapperHandle::code(c1.arrow())),
        );
        rt::check!(_cmp, v8_fatal, c"WasmCode::Kind::kWasmToJsWrapper == c1->code()->kind()");
        check!(
            !WasmImportWrapperCache::has_code_for_testing(
                get_wasm_import_wrapper_cache(),
                kind,
                canonical_sig2,
                expected_arity2,
                Suspend::NoSuspend
            ),
            c"!GetWasmImportWrapperCache()->HasCodeForTesting( kind, canonical_sig2, expected_arity2, kNoSuspend)"
        );
    }
}

pub static WASM_IMPORT_WRAPPER_CACHE_TEST_CACHE_MISS_SIG_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_import_wrapper_cache_test_cache_miss_sig_test_test_info() {
    *WASM_IMPORT_WRAPPER_CACHE_TEST_CACHE_MISS_SIG_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmImportWrapperCacheTestCacheMissSigTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmImportWrapperCacheTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CacheMissSig".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_wasm_trap_handler_mixin(),
            SuiteApiResolver::<WithWasmTrapHandlerMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-import-wrapper-cache-unittest.cc".as_ptr(),
                70,
            ),
            SuiteApiResolver::<WithWasmTrapHandlerMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-import-wrapper-cache-unittest.cc".as_ptr(),
                70,
            ),
            UniquePtrWasmImportWrapperCacheTestCacheMissSigTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmImportWrapperCacheTestCacheMissSigTest>>(TestFactoryImplVtable::<WasmImportWrapperCacheTestCacheMissSigTest>::new_wasm_import_wrapper_cache_test_cache_miss_sig_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmImportWrapperCacheTestCacheMissSigTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithWasmTrapHandlerMixinTestWithIsolate::construct(this as *mut WithWasmTrapHandlerMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const WASM_IMPORT_WRAPPER_CACHE_TEST_CACHE_MISS_SIG_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithWasmTrapHandlerMixinTestWithIsolate::destroy(this as *mut WithWasmTrapHandlerMixinTestWithIsolate);
    }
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
    type_info: std::ptr::null(),
    slots: WasmImportWrapperCacheTestCacheMissSigTestVtable {
        destroy: WasmImportWrapperCacheTestCacheMissSigTest::destroy,
        delete: |p0| unsafe {
            WasmImportWrapperCacheTestCacheMissSigTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmImportWrapperCacheTestCacheMissSigTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmImportWrapperCacheTestCacheMissKindTest {
    pub base: WithWasmTrapHandlerMixinTestWithIsolate,
}

impl WasmImportWrapperCacheTestCacheMissKindTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _module = rt::scoped(new_module(isolate));
        let sigs = rt::room!(TestSignatures);
        rt::object!(wasm_code_ref_scope = WasmCodeRefScope::construct());
        let kind1 = ImportCallKind::JSFunction;
        let kind2 = ImportCallKind::UseCallBuiltin;
        let sig = TestSignatures::i_i();
        let expected_arity = Signature::<ValueType>::parameter_count(sig) as i32;
        let type_index = TypeCanonicalizer::add_recursive_group(get_type_canonicalizer(), sig);
        let canonical_sig = TypeCanonicalizer::lookup_function_signature(get_type_canonicalizer(), type_index);
        rt::scoped!(
            shared_ptr<WasmWrapperHandle>,
            c1 = compile_import_wrapper_for_test(isolate, kind1, canonical_sig, expected_arity, Suspend::NoSuspend)
        );
        check!(WasmWrapperHandle::has_code(c1.arrow()), c"c1->has_code()");
        let _cmp = cmp_eq_impl_wasm_code_kind(
            WasmCodeKind::WasmToJsWrapper,
            WasmCode::kind(WasmWrapperHandle::code(c1.arrow())),
        );
        rt::check!(_cmp, v8_fatal, c"WasmCode::Kind::kWasmToJsWrapper == c1->code()->kind()");
        check!(
            !WasmImportWrapperCache::has_code_for_testing(
                get_wasm_import_wrapper_cache(),
                kind2,
                canonical_sig,
                expected_arity,
                Suspend::NoSuspend
            ),
            c"!GetWasmImportWrapperCache()->HasCodeForTesting( kind2, canonical_sig, expected_arity, kNoSuspend)"
        );
    }
}

pub static WASM_IMPORT_WRAPPER_CACHE_TEST_CACHE_MISS_KIND_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_import_wrapper_cache_test_cache_miss_kind_test_test_info() {
    *WASM_IMPORT_WRAPPER_CACHE_TEST_CACHE_MISS_KIND_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmImportWrapperCacheTestCacheMissKindTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmImportWrapperCacheTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CacheMissKind".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_wasm_trap_handler_mixin(),
            SuiteApiResolver::<WithWasmTrapHandlerMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-import-wrapper-cache-unittest.cc".as_ptr(),
                100,
            ),
            SuiteApiResolver::<WithWasmTrapHandlerMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-import-wrapper-cache-unittest.cc".as_ptr(),
                100,
            ),
            UniquePtrWasmImportWrapperCacheTestCacheMissKindTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmImportWrapperCacheTestCacheMissKindTest>>(TestFactoryImplVtable::<WasmImportWrapperCacheTestCacheMissKindTest>::new_wasm_import_wrapper_cache_test_cache_miss_kind_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmImportWrapperCacheTestCacheMissKindTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithWasmTrapHandlerMixinTestWithIsolate::construct(this as *mut WithWasmTrapHandlerMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const WASM_IMPORT_WRAPPER_CACHE_TEST_CACHE_MISS_KIND_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithWasmTrapHandlerMixinTestWithIsolate::destroy(this as *mut WithWasmTrapHandlerMixinTestWithIsolate);
    }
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
    type_info: std::ptr::null(),
    slots: WasmImportWrapperCacheTestCacheMissKindTestVtable {
        destroy: WasmImportWrapperCacheTestCacheMissKindTest::destroy,
        delete: |p0| unsafe {
            WasmImportWrapperCacheTestCacheMissKindTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmImportWrapperCacheTestCacheMissKindTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmImportWrapperCacheTestCacheHitMissSigTest {
    pub base: WithWasmTrapHandlerMixinTestWithIsolate,
}

impl WasmImportWrapperCacheTestCacheHitMissSigTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _module = rt::scoped(new_module(isolate));
        let sigs = rt::room!(TestSignatures);
        rt::object!(wasm_code_ref_scope = WasmCodeRefScope::construct());
        let kind = ImportCallKind::JSFunction;
        let sig1 = TestSignatures::i_i();
        let expected_arity1 = Signature::<ValueType>::parameter_count(sig1) as i32;
        let type_index1 = TypeCanonicalizer::add_recursive_group(get_type_canonicalizer(), sig1);
        let canonical_sig1 = TypeCanonicalizer::lookup_function_signature(get_type_canonicalizer(), type_index1);
        let sig2 = TestSignatures::i_ii();
        let expected_arity2 = Signature::<ValueType>::parameter_count(sig2) as i32;
        let type_index2 = TypeCanonicalizer::add_recursive_group(get_type_canonicalizer(), sig2);
        let canonical_sig2 = TypeCanonicalizer::lookup_function_signature(get_type_canonicalizer(), type_index2);
        rt::scoped!(
            shared_ptr<WasmWrapperHandle>,
            c1 = compile_import_wrapper_for_test(isolate, kind, canonical_sig1, expected_arity1, Suspend::NoSuspend)
        );
        rt::check!(!eq_x::<WasmWrapperHandle>(c1, std::ptr::null_mut::<rt::c_void>()), v8_fatal, c"(c1) != nullptr");
        let _cmp = cmp_eq_impl_wasm_code_kind(
            WasmCodeKind::WasmToJsWrapper,
            WasmCode::kind(WasmWrapperHandle::code(c1.arrow())),
        );
        rt::check!(_cmp, v8_fatal, c"WasmCode::Kind::kWasmToJsWrapper == c1->code()->kind()");
        check!(
            !WasmImportWrapperCache::has_code_for_testing(
                get_wasm_import_wrapper_cache(),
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
            c3 = WasmImportWrapperCache::get(
                get_wasm_import_wrapper_cache(),
                isolate,
                &ImportWrapperCacheKey::new(kind, canonical_sig1, expected_arity1, Suspend::NoSuspend)
            )
        );
        check!(WasmWrapperHandle::has_code(c3.arrow()), c"c3->has_code()");
        let _cmp = cmp_eq_impl_7::<shared_ptr<WasmWrapperHandle>, WasmWrapperHandle, WasmWrapperHandle>(c1, c3);
        rt::check!(_cmp, v8_fatal, c"c1 == c3");
        rt::scoped!(
            shared_ptr<WasmWrapperHandle>,
            c4 = WasmImportWrapperCache::get(
                get_wasm_import_wrapper_cache(),
                isolate,
                &ImportWrapperCacheKey::new(kind, canonical_sig2, expected_arity2, Suspend::NoSuspend)
            )
        );
        check!(WasmWrapperHandle::has_code(c4.arrow()), c"c4->has_code()");
        let _cmp = cmp_eq_impl_7::<shared_ptr<WasmWrapperHandle>, WasmWrapperHandle, WasmWrapperHandle>(c2, c4);
        rt::check!(_cmp, v8_fatal, c"c2 == c4");
    }
}

pub static WASM_IMPORT_WRAPPER_CACHE_TEST_CACHE_HIT_MISS_SIG_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_import_wrapper_cache_test_cache_hit_miss_sig_test_test_info() {
    *WASM_IMPORT_WRAPPER_CACHE_TEST_CACHE_HIT_MISS_SIG_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmImportWrapperCacheTestCacheHitMissSigTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmImportWrapperCacheTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CacheHitMissSig".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_wasm_trap_handler_mixin(),
            SuiteApiResolver::<WithWasmTrapHandlerMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-import-wrapper-cache-unittest.cc".as_ptr(),
                125,
            ),
            SuiteApiResolver::<WithWasmTrapHandlerMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-import-wrapper-cache-unittest.cc".as_ptr(),
                125,
            ),
            UniquePtrWasmImportWrapperCacheTestCacheHitMissSigTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmImportWrapperCacheTestCacheHitMissSigTest>>(TestFactoryImplVtable::<WasmImportWrapperCacheTestCacheHitMissSigTest>::new_wasm_import_wrapper_cache_test_cache_hit_miss_sig_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmImportWrapperCacheTestCacheHitMissSigTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithWasmTrapHandlerMixinTestWithIsolate::construct(this as *mut WithWasmTrapHandlerMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const WASM_IMPORT_WRAPPER_CACHE_TEST_CACHE_HIT_MISS_SIG_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithWasmTrapHandlerMixinTestWithIsolate::destroy(this as *mut WithWasmTrapHandlerMixinTestWithIsolate);
    }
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
    type_info: std::ptr::null(),
    slots: WasmImportWrapperCacheTestCacheHitMissSigTestVtable {
        destroy: WasmImportWrapperCacheTestCacheHitMissSigTest::destroy,
        delete: |p0| unsafe {
            WasmImportWrapperCacheTestCacheHitMissSigTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmImportWrapperCacheTestCacheHitMissSigTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
