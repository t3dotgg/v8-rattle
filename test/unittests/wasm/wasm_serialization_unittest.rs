// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-serialization-unittest.cc

use std::marker::PhantomData;
use std::ptr;
use crate::imports::now_2;
use crate::include::{v8_local_handle, v8_primitive, v8_wasm};
use crate::include::v8_array_buffer::ArrayBufferAllocator;
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_isolate::{CreateParams, GarbageCollectionType, Isolate, IsolateScope};
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_wasm::{CompiledWasmModule, OwnedBuffer};
use crate::lib::chrono::{nanoseconds, seconds, steady_clock, time_point};
use crate::lib::compare::{CmpUnspecifiedParam, gt_strong_ordering_2};
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    DefaultDeleteArray, UniquePtrArray, UniquePtrWasmSerializationTestBlockWasmCodeGenAtDeserializationTest,
    UniquePtrWasmSerializationTestDeserializeEmbedderStringTest,
    UniquePtrWasmSerializationTestDeserializeIndirectCallWithDifferentCanonicalIdTest,
    UniquePtrWasmSerializationTestDeserializeMismatchingVersionTest,
    UniquePtrWasmSerializationTestDeserializeNoSerializedDataTest,
    UniquePtrWasmSerializationTestDeserializeValidModuleTest,
    UniquePtrWasmSerializationTestDeserializeWireBytesAndSerializedDataInvalidTest,
    UniquePtrWasmSerializationTestDeserializeWithSourceUrlTest,
    UniquePtrWasmSerializationTestSerializationFailsOnChangedFeaturesTest,
    UniquePtrWasmSerializationTestSerializationFailsOnChangedFlagsTest,
    UniquePtrWasmSerializationTestSerializationFailsOnChangedTrapHandlerTest,
    UniquePtrWasmSerializationTestSerializeDetectedFeaturesTest,
    UniquePtrWasmSerializationTestSerializeLiftoffModuleFailsTest,
    UniquePtrWasmSerializationTestSerializeTieringBudgetTest,
    UniquePtrWasmSerializationTestTierDownAfterDeserializationTest,
    UniquePtrWasmSerializationUninitializedTestCompiledWasmModulesTransferTest, allocator, default_delete, make_unique,
    unique_ptr, weak_ptr,
};
use crate::lib::span::span;
use crate::lib::string::{CharTraitsI8, string};
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::src::api::api::Utils;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::logging::{check, check_eq, check_eq_2, check_not_null, check_null, cmp_eq_impl_2, fatal, v8_fatal};
use crate::src::base::macros::arraysize;
use crate::src::base::unique_array::{UniqueArray, unique_copy_of, unique_copy_of_zone_buffer};
use crate::src::base::vector::{Vector, array_vector, vector_of_u8};
use crate::src::codegen::reloc_info::{RelocInfo, RelocInfoMode, RelocIterator};
use crate::src::execution::isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::heap::DisableConservativeStackScanningScopeForTesting;
use crate::src::objects::casting::cast;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::managed::CppGCManagedPtr;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::Tagged;
use crate::src::trap_handler::handler_outside::G_IS_TRAP_HANDLER_ENABLED;
use crate::src::utils::version::Version;
use crate::src::wasm::canonical_types::get_type_canonicalizer;
use crate::src::wasm::value_type::{CanonicalTypeIndex, NO_SUPER_TYPE, TypeIndex, WASM_FUNC_REF};
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCodeRefScope};
use crate::src::wasm::wasm_constants::I32_CODE;
use crate::src::wasm::wasm_engine::get_wasm_engine;
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmDetectedFeature, WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_module_builder::{WasmFunctionBuilder, WasmModuleBuilder, ZoneBuffer};
use crate::src::wasm::wasm_objects::WasmModuleObject;
use crate::src::wasm::wasm_opcodes::{
    EXPR_CALL_INDIRECT, EXPR_ELSE, EXPR_END, EXPR_I32_ADD, EXPR_I32_CONST, EXPR_I32_SUB, EXPR_IF, EXPR_LOCAL_GET,
    EXPR_RETURN_CALL,
};
use crate::src::wasm::wasm_result::ErrorThrower;
use crate::src::wasm::wasm_serialization::{WasmSerializer, deserialize_native_module};
use crate::src::wasm::wasm_tier::ExecutionTier;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::common::version_utils::ScopedVersionEmbedderString;
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::common::wasm::wasm_macro_gen::to_byte;
use crate::test_::common::wasm::wasm_module_runner::call_wasm_function_for_testing;
use crate::test_::unittests::copies::lib::chrono::{add_steady_clock, cmp};
use crate::test_::unittests::copies::src::base::logging::{
    cmp_eq_impl_canonical_type_index, cmp_eq_impl_cpp_gc_managed_ptr, cmp_eq_impl_u32_atomic,
    cmp_eq_impl_wasm_detected_features,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_wasm_execution_test_base, get_type_id_wasm_uninitialized_test_base_with_wasm_trap_handler_mixin,
};
use crate::test_::unittests::heap::heap_utils::invoke_memory_reducing_major_gcs;
use crate::test_::unittests::wasm::wasm_runner::{WasmExecutionTestBase, WasmUninitializedTestBase};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTester {
    pub allocator: AccountingAllocator,
    pub zone: Zone,
    /// TODO(14179): Add tests for de/serializing modules with compile-time
    /// imports.
    pub compile_imports: CompileTimeImports,
    pub data: OwnedBuffer,
    pub wire_bytes: span<u8>,
    pub serialized_bytes: span<u8>,
    pub tier_up_quickly: FlagScope<i32>,
}

impl WasmSerializationTester {
    #[inline]
    pub unsafe fn construct(&self, embedder_string: Ptr<i8>) {
        self.allocator.construct();
        self.zone.construct(self.allocator.p(), c"WasmSerializationTester".p());
        self.m().compile_imports = CompileTimeImports::new();
        self.m().data = OwnedBuffer::new();
        self.m().wire_bytes = span::<u8>::new();
        self.m().serialized_bytes = span::<u8>::new();
        self.tier_up_quickly.construct(V8_FLAGS.p().wasm_tiering_budget.p(), 1000);
        self.set_up(embedder_string);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        while WasmExecutionTestBase::current_isolate().in_context() {
            WasmExecutionTestBase::current_isolate().get_current_context().exit();
        }
        self.tier_up_quickly.destroy();
        self.data.destroy();
        self.compile_imports.destroy();
        self.zone.destroy();
        self.allocator.destroy();
    }
}

pub static FUNCTION_NAME: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"increment".as_ptr()));

impl WasmSerializationTester {
    #[inline]
    pub unsafe fn build_wire_bytes(zone: Ptr<Zone>, buffer: Ptr<ZoneBuffer>) {
        let builder = zone.make_wasm_module_builder(zone);
        let sigs = rt::room!(TestSignatures);
        // Generate 3 functions, and export the last one with the name "increment".
        let mut f = Ptr::<WasmFunctionBuilder>::null();
        for _ in 0..3i32 {
            f = builder.add_function(TestSignatures::i_i());
            f.emit_code(initializer_list::of(&[
                EXPR_LOCAL_GET as u8,
                0,
                EXPR_I32_CONST as u8,
                1,
                EXPR_I32_ADD as u8,
                EXPR_END as u8,
            ]));
        }
        builder.add_export(string_view::from_value(*FUNCTION_NAME.p()), f);
        builder.write_to(buffer);
    }

    #[inline]
    pub unsafe fn clear_serialized_data(&self) { self.m().serialized_bytes = span::<u8>::new(); }

    #[inline]
    pub unsafe fn invalidate_version(&self) {
        let slot = self.serialized_bytes.data().add(WasmSerializer::VERSION_HASH_OFFSET).cast::<u32>();
        *slot.m() = Version::hash().wrapping_add(1);
    }

    #[inline]
    pub unsafe fn invalidate_wire_bytes(&self) {
        rt::memset(self.wire_bytes.data().cast::<rt::c_void>(), 0i32, self.wire_bytes.size() / 2);
    }

    #[inline]
    pub unsafe fn deserialize(&self, source_url: string_view) -> MaybeDirectHandle<WasmModuleObject> {
        // Create a separate copy because some tests want to deserialize multiple
        // times.
        rt::local!(wire_bytes_copy, UniqueArray<u8>);
        {
            rt::object!(UniqueArray<u8>, t = unique_copy_of::<span<u8>, u8, span<u8>>(self.wire_bytes));
            wire_bytes_copy.construct_2(t);
        }
        let _wire_bytes_copy = rt::guard(wire_bytes_copy);
        deserialize_native_module(
            WasmExecutionTestBase::current_i_isolate(),
            WasmEnabledFeatures::from_isolate(WasmExecutionTestBase::current_i_isolate()),
            vector_of_u8(self.serialized_bytes),
            wire_bytes_copy,
            self.compile_imports.p(),
            source_url,
        )
    }

    #[inline]
    pub unsafe fn deserialize_and_run(&self) {
        rt::scoped!(
            ErrorThrower,
            thrower = ErrorThrower::new(WasmExecutionTestBase::current_i_isolate(), Ptr::new(rt::EMPTY.as_ptr()))
        );
        let mut module_object = <DirectHandle<WasmModuleObject>>::new();
        check!(
            self.deserialize(string_view::new()).to_handle(module_object.p()),
            c"Deserialize().ToHandle(&module_object)"
        );
        {
            rt::scoped!(CppGCManagedPtr<NativeModule>, native_module = module_object.native_module());
            let deserialized_module_wire_bytes = native_module.arrow_mut().wire_bytes();
            check_eq!(
                deserialized_module_wire_bytes.size(),
                self.wire_bytes.size(),
                c"deserialized_module_wire_bytes.size() == wire_bytes_.size()"
            );
            check_eq!(
                rt::memcmp(
                    deserialized_module_wire_bytes.begin().cast::<rt::c_void>(),
                    self.wire_bytes.data().cast::<rt::c_void>(),
                    self.wire_bytes.size()
                ),
                0,
                c"memcmp(deserialized_module_wire_bytes.begin(), wire_bytes_.data(), wire_bytes_.size()) == 0"
            );
        }
        let instance = get_wasm_engine()
            .sync_instantiate(
                WasmExecutionTestBase::current_i_isolate(),
                thrower.p(),
                module_object,
                MaybeDirectHandle::from_direct_handle(<DirectHandle<JSReceiver>>::null()),
                MaybeDirectHandle::new(),
            )
            .to_handle_checked();
        let mut params: [DirectHandle<Object, Handle<Object>>; 1] =
            [DirectHandle::<Object, Handle<Object>>::from_direct_handle_smi(direct_handle_tagged(
                Smi::from_int(41),
                WasmExecutionTestBase::current_i_isolate(),
            ))];
        let result = call_wasm_function_for_testing(
            WasmExecutionTestBase::current_i_isolate(),
            instance,
            *FUNCTION_NAME.p(),
            array_vector(params.p()).to_vector(),
            Ptr::null(),
        );
        check_eq!(42, result, c"42 == result");
    }

    #[inline]
    pub unsafe fn collect_garbage(&self) {
        // Try hard to collect all garbage and will therefore also invoke all weak
        // callbacks of actually unreachable persistent handles.
        // We need to invoke GC without stack, otherwise some objects may survive.
        rt::object!(
            no_stack_scanning =
                DisableConservativeStackScanningScopeForTesting::construct(WasmExecutionTestBase::current_heap())
        );
        invoke_memory_reducing_major_gcs(WasmExecutionTestBase::current_i_isolate());
    }

    #[inline]
    pub unsafe fn wire_bytes(&self) -> span<u8> { self.wire_bytes }

    #[inline]
    pub unsafe fn make_compile_time_imports(&self, ret: Ptr<CompileTimeImports>) {
        *ret.m() = CompileTimeImports::new();
    }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.zone.p() }

    #[inline]
    pub unsafe fn set_up(&self, embedder_string: Ptr<i8>) {
        WasmExecutionTestBase::init_isolate_once();
        let mut buffer = ZoneBuffer::new(self.zone.p(), ZoneBuffer::INITIAL_SIZE);
        Self::build_wire_bytes(self.zone(), buffer.p());
        rt::object!(create_params = CreateParams::construct());
        create_params.m().array_buffer_allocator = WasmExecutionTestBase::current_i_isolate().array_buffer_allocator();
        let serialization_v8_isolate = Isolate::make(create_params);
        let serialization_isolate = serialization_v8_isolate.cast::<isolate::Isolate>();
        rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(serialization_isolate, Ptr::new(rt::EMPTY.as_ptr())));
        // Keep a weak pointer so we can check that the native module dies after
        // serialization (when the isolate is disposed).
        rt::scoped!(weak_ptr<NativeModule>, weak_native_module = weak_ptr::<NativeModule>::new());
        {
            let _isolate_scope = rt::scoped(IsolateScope::new(serialization_v8_isolate));
            let _scope = rt::scoped(HandleScope::new(serialization_isolate));
            let serialization_context = Context::make(
                serialization_v8_isolate,
                Ptr::null(),
                MaybeLocal::new(),
                MaybeLocal::new(),
                DeserializeInternalFieldsCallback::new(None, Ptr::null()),
                Ptr::null(),
                DeserializeContextDataCallback::new(None, Ptr::null()),
                DeserializeAPIWrapperCallback::new(None, Ptr::null()),
            );
            serialization_context.enter();
            let maybe_module_object: MaybeDirectHandle<WasmModuleObject> = {
                rt::temp!(t, CompileTimeImports);
                rt::temp!(t_3, UniqueArray<u8>);
                rt::temp!(t_2, UniqueArray<u8>);
                get_wasm_engine().sync_compile(
                    serialization_isolate,
                    WasmEnabledFeatures::from_isolate(serialization_isolate),
                    {
                        self.make_compile_time_imports(t.p());
                        t.live()
                    },
                    thrower.p(),
                    {
                        unique_copy_of_zone_buffer(t_3.p(), buffer.p());
                        t_2.p().construct_2(t_3.live());
                        t_2.live()
                    },
                    string_view::new(),
                    MaybeDirectHandle::new(),
                )
            };
            let module_object = maybe_module_object.to_handle_checked();
            weak_native_module
                .assign(rt::scoped(Ptr::to(&mut rt::scoped(module_object.native_module()).0).as_shared_ptr_move()).0);
            // Check that the native module exists at this point.
            rt::check!(rt::scoped(weak_native_module.lock()).0.to_bool(), v8_fatal, c"weak_native_module.lock()");
            let v8_module_obj = Utils::to_local_js_object(cast::<JSObject, WasmModuleObject, _, _>(module_object));
            check!(v8_module_obj.is_wasm_module_object(), c"v8_module_obj->IsWasmModuleObject()");
            let v8_module_object = v8_module_obj.as_wasm_module_object();
            rt::object!(CompiledWasmModule, compiled_module = v8_module_object.get_compiled_module());
            let uncompiled_bytes = compiled_module.get_wire_bytes_ref();
            let bytes_copy = self.zone().allocate_array::<u8>(uncompiled_bytes.size());
            rt::memcpy(
                bytes_copy.cast::<rt::c_void>(),
                uncompiled_bytes.data().cast::<rt::c_void>(),
                uncompiled_bytes.size(),
            );
            self.m().wire_bytes = span::with_first(bytes_copy, uncompiled_bytes.size());
            // Run the code until tier-up (of the single function) was observed.
            let instance = get_wasm_engine()
                .sync_instantiate(
                    serialization_isolate,
                    thrower.p(),
                    module_object,
                    MaybeDirectHandle::new(),
                    MaybeDirectHandle::new(),
                )
                .to_handle_checked();
            check!(self.data.empty(), c"data_.empty()");
            while self.data.empty() {
                call_wasm_function_for_testing(
                    serialization_isolate,
                    instance,
                    *FUNCTION_NAME.p(),
                    Vector::new(),
                    Ptr::null(),
                );
                let _embedder = rt::scoped(ScopedVersionEmbedderString::new(embedder_string));
                rt::object!(OwnedBuffer, t = compiled_module.serialize());
                self.data.assign_move(t);
            }
            check!(!self.data.empty(), c"!data_.empty()");
        }
        // Dispose of serialization isolate to destroy the reference to the
        // NativeModule, which removes it from the module cache in the wasm engine
        // and forces de-serialization in the new isolate.
        serialization_v8_isolate.dispose();
        // Busy-wait for the NativeModule to really die. Background threads might
        // temporarily keep it alive (happens very rarely, see
        // https://crbug.com/v8/10148).
        while rt::scoped(weak_native_module.lock()).0.to_bool() {}
        self.m().serialized_bytes = self.data.as_span();
        let _new_scope = rt::scoped(v8_local_handle::HandleScope::new(WasmExecutionTestBase::current_isolate()));
        let deserialization_context = Context::make(
            WasmExecutionTestBase::current_isolate(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        deserialization_context.enter();
    }
}

impl rt::Destroy for WasmSerializationTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmSerializationTester) { WasmSerializationTester::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTestDeserializeValidModuleTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmSerializationTestDeserializeValidModuleTest, base: WasmExecutionTestBase);

impl WasmSerializationTestDeserializeValidModuleTest {
    pub unsafe fn test_body(&self) {
        rt::object!(test = WasmSerializationTester::construct(Version::get_embedder()));
        {
            let _scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::current_i_isolate()));
            test.deserialize_and_run();
        }
        test.collect_garbage();
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmSerializationTest".p(), rt::zeroed!(allocator<i8>))).0), c"DeserializeValidModule".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-serialization-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 236)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-serialization-unittest.cc".p(), 236), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-serialization-unittest.cc".p(), 236), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmSerializationTestDeserializeValidModuleTest>(TestFactoryImpl::<WasmSerializationTestDeserializeValidModuleTest>::new_wasm_serialization_test_deserialize_valid_module_test())).0).release().cast())
    };
}

impl WasmSerializationTestDeserializeValidModuleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_SERIALIZATION_TEST_DESERIALIZE_VALID_MODULE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTestDeserializeValidModuleTestVtable {
    pub destroy: unsafe fn(*mut WasmSerializationTestDeserializeValidModuleTest),
    pub delete: unsafe fn(*mut WasmSerializationTestDeserializeValidModuleTest),
    pub set_up: unsafe fn(*mut WasmSerializationTestDeserializeValidModuleTest),
    pub tear_down: unsafe fn(*mut WasmSerializationTestDeserializeValidModuleTest),
    pub test_body: unsafe fn(*mut WasmSerializationTestDeserializeValidModuleTest),
    pub setup: unsafe fn(*mut WasmSerializationTestDeserializeValidModuleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_SERIALIZATION_TEST_DESERIALIZE_VALID_MODULE_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmSerializationTestDeserializeValidModuleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmSerializationTestDeserializeValidModuleTestVtable {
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
pub struct WasmSerializationTestDeserializeWithSourceUrlTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmSerializationTestDeserializeWithSourceUrlTest, base: WasmExecutionTestBase);

impl WasmSerializationTestDeserializeWithSourceUrlTest {
    pub unsafe fn test_body(&self) {
        rt::object!(test = WasmSerializationTester::construct(Version::get_embedder()));
        {
            let _scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::current_i_isolate()));
            rt::scoped!(
                string,
                url = string::with_value(c"http://example.com/example.wasm".p(), rt::zeroed!(allocator<i8>))
            );
            let mut module_object = <DirectHandle<WasmModuleObject>>::new();
            check!(
                test.deserialize(url.to_basic_string_view()).to_handle(module_object.p()),
                c"test.Deserialize(url).ToHandle(&module_object)"
            );
            let url_str = cast::<String, Object, _, Tagged<String>>(module_object.script().name());
            let _cmp = cmp_eq_impl_2::<_, _, i8, CharTraitsI8, allocator<i8>>(
                url.p(),
                rt::scoped(url_str.to_c_string(Ptr::null())).0.get(),
            );
            rt::check!(_cmp, v8_fatal, c"url == url_str->ToCString().get()");
        }
        test.collect_garbage();
    }
}

pub static WASM_SERIALIZATION_TEST_DESERIALIZE_WITH_SOURCE_URL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_serialization_test_deserialize_with_source_url_test_test_info() {
    *WASM_SERIALIZATION_TEST_DESERIALIZE_WITH_SOURCE_URL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmSerializationTest".p(), rt::zeroed!(allocator<i8>))).0), c"DeserializeWithSourceUrl".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-serialization-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 245)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-serialization-unittest.cc".p(), 245), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-serialization-unittest.cc".p(), 245), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmSerializationTestDeserializeWithSourceUrlTest>(TestFactoryImpl::<WasmSerializationTestDeserializeWithSourceUrlTest>::new_wasm_serialization_test_deserialize_with_source_url_test())).0).release().cast())
    };
}

impl WasmSerializationTestDeserializeWithSourceUrlTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_SERIALIZATION_TEST_DESERIALIZE_WITH_SOURCE_URL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTestDeserializeWithSourceUrlTestVtable {
    pub destroy: unsafe fn(*mut WasmSerializationTestDeserializeWithSourceUrlTest),
    pub delete: unsafe fn(*mut WasmSerializationTestDeserializeWithSourceUrlTest),
    pub set_up: unsafe fn(*mut WasmSerializationTestDeserializeWithSourceUrlTest),
    pub tear_down: unsafe fn(*mut WasmSerializationTestDeserializeWithSourceUrlTest),
    pub test_body: unsafe fn(*mut WasmSerializationTestDeserializeWithSourceUrlTest),
    pub setup: unsafe fn(*mut WasmSerializationTestDeserializeWithSourceUrlTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_SERIALIZATION_TEST_DESERIALIZE_WITH_SOURCE_URL_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmSerializationTestDeserializeWithSourceUrlTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmSerializationTestDeserializeWithSourceUrlTestVtable {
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
pub struct WasmSerializationTestDeserializeMismatchingVersionTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmSerializationTestDeserializeMismatchingVersionTest, base: WasmExecutionTestBase);

impl WasmSerializationTestDeserializeMismatchingVersionTest {
    pub unsafe fn test_body(&self) {
        rt::object!(test = WasmSerializationTester::construct(Version::get_embedder()));
        {
            let _scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::current_i_isolate()));
            test.invalidate_version();
            check!(test.deserialize(string_view::new()).is_null(), c"test.Deserialize().is_null()");
        }
        test.collect_garbage();
    }
}

pub static WASM_SERIALIZATION_TEST_DESERIALIZE_MISMATCHING_VERSION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_serialization_test_deserialize_mismatching_version_test_test_info() {
    *WASM_SERIALIZATION_TEST_DESERIALIZE_MISMATCHING_VERSION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmSerializationTest".p(), rt::zeroed!(allocator<i8>))).0), c"DeserializeMismatchingVersion".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-serialization-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 258)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-serialization-unittest.cc".p(), 258), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-serialization-unittest.cc".p(), 258), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmSerializationTestDeserializeMismatchingVersionTest>(TestFactoryImpl::<WasmSerializationTestDeserializeMismatchingVersionTest>::new_wasm_serialization_test_deserialize_mismatching_version_test())).0).release().cast())
    };
}

impl WasmSerializationTestDeserializeMismatchingVersionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_SERIALIZATION_TEST_DESERIALIZE_MISMATCHING_VERSION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTestDeserializeMismatchingVersionTestVtable {
    pub destroy: unsafe fn(*mut WasmSerializationTestDeserializeMismatchingVersionTest),
    pub delete: unsafe fn(*mut WasmSerializationTestDeserializeMismatchingVersionTest),
    pub set_up: unsafe fn(*mut WasmSerializationTestDeserializeMismatchingVersionTest),
    pub tear_down: unsafe fn(*mut WasmSerializationTestDeserializeMismatchingVersionTest),
    pub test_body: unsafe fn(*mut WasmSerializationTestDeserializeMismatchingVersionTest),
    pub setup:
        unsafe fn(*mut WasmSerializationTestDeserializeMismatchingVersionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_SERIALIZATION_TEST_DESERIALIZE_MISMATCHING_VERSION_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmSerializationTestDeserializeMismatchingVersionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmSerializationTestDeserializeMismatchingVersionTestVtable {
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
pub struct WasmSerializationTestDeserializeEmbedderStringTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmSerializationTestDeserializeEmbedderStringTest, base: WasmExecutionTestBase);

impl WasmSerializationTestDeserializeEmbedderStringTest {
    pub unsafe fn test_body(&self) {
        {
            rt::object!(test = WasmSerializationTester::construct(Ptr::new(rt::EMPTY.as_ptr())));
            {
                let _scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::current_i_isolate()));
                let _embedder = rt::scoped(ScopedVersionEmbedderString::new(Ptr::new(rt::EMPTY.as_ptr())));
                check!(!test.deserialize(string_view::new()).is_null(), c"!test.Deserialize().is_null()");
                let _mismatching_embedder = rt::scoped(ScopedVersionEmbedderString::new(c"-test".p()));
                check!(test.deserialize(string_view::new()).is_null(), c"test.Deserialize().is_null()");
            }
            test.collect_garbage();
        }
        rt::object!(test = WasmSerializationTester::construct(c"-test".p()));
        {
            let _scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::current_i_isolate()));
            let _embedder = rt::scoped(ScopedVersionEmbedderString::new(c"-test".p()));
            check!(!test.deserialize(string_view::new()).is_null(), c"!test.Deserialize().is_null()");
            let _mismatching_embedder = rt::scoped(ScopedVersionEmbedderString::new(c"-test.2".p()));
            check!(test.deserialize(string_view::new()).is_null(), c"test.Deserialize().is_null()");
        }
        test.collect_garbage();
    }
}

pub static WASM_SERIALIZATION_TEST_DESERIALIZE_EMBEDDER_STRING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_serialization_test_deserialize_embedder_string_test_test_info() {
    *WASM_SERIALIZATION_TEST_DESERIALIZE_EMBEDDER_STRING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmSerializationTest".p(), rt::zeroed!(allocator<i8>))).0), c"DeserializeEmbedderString".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-serialization-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 268)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-serialization-unittest.cc".p(), 268), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-serialization-unittest.cc".p(), 268), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmSerializationTestDeserializeEmbedderStringTest>(TestFactoryImpl::<WasmSerializationTestDeserializeEmbedderStringTest>::new_wasm_serialization_test_deserialize_embedder_string_test())).0).release().cast())
    };
}

impl WasmSerializationTestDeserializeEmbedderStringTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_SERIALIZATION_TEST_DESERIALIZE_EMBEDDER_STRING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTestDeserializeEmbedderStringTestVtable {
    pub destroy: unsafe fn(*mut WasmSerializationTestDeserializeEmbedderStringTest),
    pub delete: unsafe fn(*mut WasmSerializationTestDeserializeEmbedderStringTest),
    pub set_up: unsafe fn(*mut WasmSerializationTestDeserializeEmbedderStringTest),
    pub tear_down: unsafe fn(*mut WasmSerializationTestDeserializeEmbedderStringTest),
    pub test_body: unsafe fn(*mut WasmSerializationTestDeserializeEmbedderStringTest),
    pub setup: unsafe fn(*mut WasmSerializationTestDeserializeEmbedderStringTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_SERIALIZATION_TEST_DESERIALIZE_EMBEDDER_STRING_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmSerializationTestDeserializeEmbedderStringTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmSerializationTestDeserializeEmbedderStringTestVtable {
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
pub struct WasmSerializationTestDeserializeNoSerializedDataTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmSerializationTestDeserializeNoSerializedDataTest, base: WasmExecutionTestBase);

impl WasmSerializationTestDeserializeNoSerializedDataTest {
    pub unsafe fn test_body(&self) {
        rt::object!(test = WasmSerializationTester::construct(Version::get_embedder()));
        {
            let _scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::current_i_isolate()));
            test.clear_serialized_data();
            check!(test.deserialize(string_view::new()).is_null(), c"test.Deserialize().is_null()");
        }
        test.collect_garbage();
    }
}

pub static WASM_SERIALIZATION_TEST_DESERIALIZE_NO_SERIALIZED_DATA_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_serialization_test_deserialize_no_serialized_data_test_test_info() {
    *WASM_SERIALIZATION_TEST_DESERIALIZE_NO_SERIALIZED_DATA_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmSerializationTest".p(), rt::zeroed!(allocator<i8>))).0), c"DeserializeNoSerializedData".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-serialization-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 294)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-serialization-unittest.cc".p(), 294), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-serialization-unittest.cc".p(), 294), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmSerializationTestDeserializeNoSerializedDataTest>(TestFactoryImpl::<WasmSerializationTestDeserializeNoSerializedDataTest>::new_wasm_serialization_test_deserialize_no_serialized_data_test())).0).release().cast())
    };
}

impl WasmSerializationTestDeserializeNoSerializedDataTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_SERIALIZATION_TEST_DESERIALIZE_NO_SERIALIZED_DATA_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTestDeserializeNoSerializedDataTestVtable {
    pub destroy: unsafe fn(*mut WasmSerializationTestDeserializeNoSerializedDataTest),
    pub delete: unsafe fn(*mut WasmSerializationTestDeserializeNoSerializedDataTest),
    pub set_up: unsafe fn(*mut WasmSerializationTestDeserializeNoSerializedDataTest),
    pub tear_down: unsafe fn(*mut WasmSerializationTestDeserializeNoSerializedDataTest),
    pub test_body: unsafe fn(*mut WasmSerializationTestDeserializeNoSerializedDataTest),
    pub setup:
        unsafe fn(*mut WasmSerializationTestDeserializeNoSerializedDataTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_SERIALIZATION_TEST_DESERIALIZE_NO_SERIALIZED_DATA_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmSerializationTestDeserializeNoSerializedDataTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmSerializationTestDeserializeNoSerializedDataTestVtable {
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
pub struct WasmSerializationTestDeserializeWireBytesAndSerializedDataInvalidTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmSerializationTestDeserializeWireBytesAndSerializedDataInvalidTest, base: WasmExecutionTestBase);

impl WasmSerializationTestDeserializeWireBytesAndSerializedDataInvalidTest {
    pub unsafe fn test_body(&self) {
        rt::object!(test = WasmSerializationTester::construct(Version::get_embedder()));
        {
            let _scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::current_i_isolate()));
            test.invalidate_version();
            test.invalidate_wire_bytes();
            check!(test.deserialize(string_view::new()).is_null(), c"test.Deserialize().is_null()");
        }
        test.collect_garbage();
    }
}

pub static WASM_SERIALIZATION_TEST_DESERIALIZE_WIRE_BYTES_AND_SERIALIZED_DATA_INVALID_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_wasm_serialization_test_deserialize_wire_bytes_and_serialized_data_invalid_test_test_info() {
    *WASM_SERIALIZATION_TEST_DESERIALIZE_WIRE_BYTES_AND_SERIALIZED_DATA_INVALID_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmSerializationTest".p(), rt::zeroed!(allocator<i8>))).0), c"DeserializeWireBytesAndSerializedDataInvalid".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-serialization-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 304)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-serialization-unittest.cc".p(), 304), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-serialization-unittest.cc".p(), 304), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmSerializationTestDeserializeWireBytesAndSerializedDataInvalidTest>(TestFactoryImpl::<WasmSerializationTestDeserializeWireBytesAndSerializedDataInvalidTest>::new_wasm_serialization_test_deserialize_wire_bytes_and_serialized_data_invalid_test())).0).release().cast())
    };
}

impl WasmSerializationTestDeserializeWireBytesAndSerializedDataInvalidTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            WASM_SERIALIZATION_TEST_DESERIALIZE_WIRE_BYTES_AND_SERIALIZED_DATA_INVALID_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTestDeserializeWireBytesAndSerializedDataInvalidTestVtable {
    pub destroy: unsafe fn(*mut WasmSerializationTestDeserializeWireBytesAndSerializedDataInvalidTest),
    pub delete: unsafe fn(*mut WasmSerializationTestDeserializeWireBytesAndSerializedDataInvalidTest),
    pub set_up: unsafe fn(*mut WasmSerializationTestDeserializeWireBytesAndSerializedDataInvalidTest),
    pub tear_down: unsafe fn(*mut WasmSerializationTestDeserializeWireBytesAndSerializedDataInvalidTest),
    pub test_body: unsafe fn(*mut WasmSerializationTestDeserializeWireBytesAndSerializedDataInvalidTest),
    pub setup: unsafe fn(
        *mut WasmSerializationTestDeserializeWireBytesAndSerializedDataInvalidTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_SERIALIZATION_TEST_DESERIALIZE_WIRE_BYTES_AND_SERIALIZED_DATA_INVALID_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmSerializationTestDeserializeWireBytesAndSerializedDataInvalidTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmSerializationTestDeserializeWireBytesAndSerializedDataInvalidTestVtable {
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

pub unsafe fn false_(context: Local<Context>, source: Local<v8_primitive::String>) -> bool { false }

pub unsafe fn false_plain(p0: usize, p1: usize) -> bool { false_(rt::same_bytes(p0), rt::same_bytes(p1)) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTestBlockWasmCodeGenAtDeserializationTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmSerializationTestBlockWasmCodeGenAtDeserializationTest, base: WasmExecutionTestBase);

impl WasmSerializationTestBlockWasmCodeGenAtDeserializationTest {
    pub unsafe fn test_body(&self) {
        rt::object!(test = WasmSerializationTester::construct(Version::get_embedder()));
        {
            let _scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::current_i_isolate()));
            WasmExecutionTestBase::current_isolate().set_allow_wasm_code_generation_callback(Some(false_plain));
            check!(test.deserialize(string_view::new()).is_null(), c"test.Deserialize().is_null()");
        }
        test.collect_garbage();
    }
}

pub static WASM_SERIALIZATION_TEST_BLOCK_WASM_CODE_GEN_AT_DESERIALIZATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_serialization_test_block_wasm_code_gen_at_deserialization_test_test_info() {
    *WASM_SERIALIZATION_TEST_BLOCK_WASM_CODE_GEN_AT_DESERIALIZATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmSerializationTest".p(), rt::zeroed!(allocator<i8>))).0), c"BlockWasmCodeGenAtDeserialization".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-serialization-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 319)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-serialization-unittest.cc".p(), 319), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-serialization-unittest.cc".p(), 319), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmSerializationTestBlockWasmCodeGenAtDeserializationTest>(TestFactoryImpl::<WasmSerializationTestBlockWasmCodeGenAtDeserializationTest>::new_wasm_serialization_test_block_wasm_code_gen_at_deserialization_test())).0).release().cast())
    };
}

impl WasmSerializationTestBlockWasmCodeGenAtDeserializationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_SERIALIZATION_TEST_BLOCK_WASM_CODE_GEN_AT_DESERIALIZATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTestBlockWasmCodeGenAtDeserializationTestVtable {
    pub destroy: unsafe fn(*mut WasmSerializationTestBlockWasmCodeGenAtDeserializationTest),
    pub delete: unsafe fn(*mut WasmSerializationTestBlockWasmCodeGenAtDeserializationTest),
    pub set_up: unsafe fn(*mut WasmSerializationTestBlockWasmCodeGenAtDeserializationTest),
    pub tear_down: unsafe fn(*mut WasmSerializationTestBlockWasmCodeGenAtDeserializationTest),
    pub test_body: unsafe fn(*mut WasmSerializationTestBlockWasmCodeGenAtDeserializationTest),
    pub setup: unsafe fn(
        *mut WasmSerializationTestBlockWasmCodeGenAtDeserializationTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_SERIALIZATION_TEST_BLOCK_WASM_CODE_GEN_AT_DESERIALIZATION_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmSerializationTestBlockWasmCodeGenAtDeserializationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmSerializationTestBlockWasmCodeGenAtDeserializationTestVtable {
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
pub struct WasmSerializationUninitializedTestCompiledWasmModulesTransferTest {
    pub base: WasmUninitializedTestBase,
}

rt::derives!(WasmSerializationUninitializedTestCompiledWasmModulesTransferTest, base: WasmUninitializedTestBase);

impl WasmSerializationUninitializedTestCompiledWasmModulesTransferTest {
    pub unsafe fn test_body(&self) {
        rt::object!(allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(allocator, c"TestBody".p()));
        let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE);
        WasmSerializationTester::build_wire_bytes(zone, buffer.p());
        rt::scoped!(unique_ptr<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>, array_buffer_allocator = unique_ptr::<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>::with_ptr(ArrayBufferAllocator::new_default_allocator()));
        rt::object!(create_params = CreateParams::construct());
        create_params.m().array_buffer_allocator = array_buffer_allocator.get();
        let from_isolate = Isolate::make(create_params);
        rt::scoped!(vector<CompiledWasmModule, allocator<CompiledWasmModule>>, store = vector::<CompiledWasmModule, allocator<CompiledWasmModule>>::new());
        rt::scoped!(CppGCManagedPtr<NativeModule>, original_native_module = CppGCManagedPtr::<NativeModule>::new());
        {
            let _isolate_scope = rt::scoped(IsolateScope::new(from_isolate));
            let _scope = rt::scoped(v8_local_handle::HandleScope::new(from_isolate));
            let env = Context::make(
                from_isolate,
                Ptr::null(),
                MaybeLocal::new(),
                MaybeLocal::new(),
                DeserializeInternalFieldsCallback::new(None, Ptr::null()),
                Ptr::null(),
                DeserializeContextDataCallback::new(None, Ptr::null()),
                DeserializeAPIWrapperCallback::new(None, Ptr::null()),
            );
            rt::object!(context_scope = ContextScope::construct(env));
            let from_i_isolate = from_isolate.cast::<isolate::Isolate>();
            rt::scoped!(
                ErrorThrower,
                thrower = ErrorThrower::new(from_i_isolate, c"TestCompiledWasmModulesTransfer".p())
            );
            let maybe_module_object: MaybeDirectHandle<WasmModuleObject> = {
                rt::temp!(t, CompileTimeImports);
                rt::temp!(t_2, UniqueArray<u8>);
                rt::temp!(t_3, UniqueArray<u8>);
                get_wasm_engine().sync_compile(
                    from_i_isolate,
                    WasmEnabledFeatures::from_isolate(from_i_isolate),
                    {
                        *t.p().m() = CompileTimeImports::new();
                        t.live()
                    },
                    thrower.p(),
                    {
                        unique_copy_of_zone_buffer(t_2.p(), buffer.p());
                        t_3.p().construct_2(t_2.live());
                        t_3.live()
                    },
                    string_view::new(),
                    MaybeDirectHandle::new(),
                )
            };
            let module_object = maybe_module_object.to_handle_checked();
            let v8_module = Local::<v8_wasm::WasmModuleObject>::cast_object(Utils::to_local_js_object(cast::<
                JSObject,
                WasmModuleObject,
                _,
                _,
            >(
                module_object
            )));
            {
                rt::object!(CompiledWasmModule, t = v8_module.get_compiled_module());
                store.push_back_move_2(t);
            }
            original_native_module.assign_move(Ptr::to(&mut rt::scoped(module_object.native_module()).0));
        }
        let to_isolate = Isolate::make(create_params);
        {
            let _isolate_scope = rt::scoped(IsolateScope::new(to_isolate));
            let _scope = rt::scoped(v8_local_handle::HandleScope::new(to_isolate));
            let env = Context::make(
                to_isolate,
                Ptr::null(),
                MaybeLocal::new(),
                MaybeLocal::new(),
                DeserializeInternalFieldsCallback::new(None, Ptr::null()),
                Ptr::null(),
                DeserializeContextDataCallback::new(None, Ptr::null()),
                DeserializeAPIWrapperCallback::new(None, Ptr::null()),
            );
            rt::object!(context_scope = ContextScope::construct(env));
            let transferred_module = v8_wasm::WasmModuleObject::from_compiled_module(to_isolate, store.index_mut(0));
            check!(!transferred_module.is_empty(), c"!transferred_module.IsEmpty()");
            let module_object = cast::<WasmModuleObject, JSReceiver, _, DirectHandle<WasmModuleObject>>(
                Utils::open_direct_handle_object(transferred_module.to_local_checked().deref().cast()),
            );
            rt::scoped!(CppGCManagedPtr<NativeModule>, transferred_native_module = module_object.native_module());
            let _cmp = cmp_eq_impl_cpp_gc_managed_ptr(original_native_module.p(), transferred_native_module);
            rt::check!(_cmp, v8_fatal, c"original_native_module == transferred_native_module");
        }
        to_isolate.dispose();
        original_native_module.reset();
        from_isolate.dispose();
    }
}

pub static WASM_SERIALIZATION_UNINITIALIZED_TEST_COMPILED_WASM_MODULES_TRANSFER_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_wasm_serialization_uninitialized_test_compiled_wasm_modules_transfer_test_test_info() {
    *WASM_SERIALIZATION_UNINITIALIZED_TEST_COMPILED_WASM_MODULES_TRANSFER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmSerializationUninitializedTest".p(), rt::zeroed!(allocator<i8>))).0), c"CompiledWasmModulesTransfer".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-serialization-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 330)).0), get_type_id_wasm_uninitialized_test_base_with_wasm_trap_handler_mixin(), SuiteApiResolver::<WasmUninitializedTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-serialization-unittest.cc".p(), 330), SuiteApiResolver::<WasmUninitializedTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-serialization-unittest.cc".p(), 330), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmSerializationUninitializedTestCompiledWasmModulesTransferTest>(TestFactoryImpl::<WasmSerializationUninitializedTestCompiledWasmModulesTransferTest>::new_wasm_serialization_uninitialized_test_compiled_wasm_modules_transfer_test())).0).release().cast())
    };
}

impl WasmSerializationUninitializedTestCompiledWasmModulesTransferTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmUninitializedTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_SERIALIZATION_UNINITIALIZED_TEST_COMPILED_WASM_MODULES_TRANSFER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmUninitializedTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationUninitializedTestCompiledWasmModulesTransferTestVtable {
    pub destroy: unsafe fn(*mut WasmSerializationUninitializedTestCompiledWasmModulesTransferTest),
    pub delete: unsafe fn(*mut WasmSerializationUninitializedTestCompiledWasmModulesTransferTest),
    pub set_up: unsafe fn(*mut WasmSerializationUninitializedTestCompiledWasmModulesTransferTest),
    pub tear_down: unsafe fn(*mut WasmSerializationUninitializedTestCompiledWasmModulesTransferTest),
    pub test_body: unsafe fn(*mut WasmSerializationUninitializedTestCompiledWasmModulesTransferTest),
    pub setup: unsafe fn(
        *mut WasmSerializationUninitializedTestCompiledWasmModulesTransferTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_SERIALIZATION_UNINITIALIZED_TEST_COMPILED_WASM_MODULES_TRANSFER_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmSerializationUninitializedTestCompiledWasmModulesTransferTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmSerializationUninitializedTestCompiledWasmModulesTransferTestVtable {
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
pub struct WasmSerializationTestTierDownAfterDeserializationTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmSerializationTestTierDownAfterDeserializationTest, base: WasmExecutionTestBase);

impl WasmSerializationTestTierDownAfterDeserializationTest {
    pub unsafe fn test_body(&self) {
        rt::object!(test = WasmSerializationTester::construct(Version::get_embedder()));
        let isolate = WasmExecutionTestBase::current_i_isolate();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut module_object = <DirectHandle<WasmModuleObject>>::new();
        check!(
            test.deserialize(string_view::new()).to_handle(module_object.p()),
            c"test.Deserialize().ToHandle(&module_object)"
        );
        rt::scoped!(CppGCManagedPtr<NativeModule>, native_module = module_object.native_module());
        check_eq_2!(
            3,
            native_module.arrow_mut().module().functions.size(),
            c"3 == native_module->module()->functions.size()"
        );
        rt::object!(code_ref_scope = WasmCodeRefScope::construct());
        // The deserialized code must be TurboFan (we wait for tier-up before
        // serializing).
        let turbofan_code = native_module.arrow_mut().get_code(2);
        check_not_null!(turbofan_code, c"(turbofan_code) != nullptr");
        let _cmp = matches!(turbofan_code.tier(), ExecutionTier::Turbofan);
        rt::check!(_cmp, v8_fatal, c"ExecutionTier::kTurbofan == turbofan_code->tier()");
        get_wasm_engine().enter_debugging_for_isolate(isolate);
        // Entering debugging should delete all code, so that debug code gets compiled
        // lazily.
        check_null!(native_module.arrow_mut().get_code(0), c"(native_module->GetCode(0)) == nullptr");
    }
}

pub static WASM_SERIALIZATION_TEST_TIER_DOWN_AFTER_DESERIALIZATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_serialization_test_tier_down_after_deserialization_test_test_info() {
    *WASM_SERIALIZATION_TEST_TIER_DOWN_AFTER_DESERIALIZATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmSerializationTest".p(), rt::zeroed!(allocator<i8>))).0), c"TierDownAfterDeserialization".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-serialization-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 388)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-serialization-unittest.cc".p(), 388), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-serialization-unittest.cc".p(), 388), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmSerializationTestTierDownAfterDeserializationTest>(TestFactoryImpl::<WasmSerializationTestTierDownAfterDeserializationTest>::new_wasm_serialization_test_tier_down_after_deserialization_test())).0).release().cast())
    };
}

impl WasmSerializationTestTierDownAfterDeserializationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_SERIALIZATION_TEST_TIER_DOWN_AFTER_DESERIALIZATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTestTierDownAfterDeserializationTestVtable {
    pub destroy: unsafe fn(*mut WasmSerializationTestTierDownAfterDeserializationTest),
    pub delete: unsafe fn(*mut WasmSerializationTestTierDownAfterDeserializationTest),
    pub set_up: unsafe fn(*mut WasmSerializationTestTierDownAfterDeserializationTest),
    pub tear_down: unsafe fn(*mut WasmSerializationTestTierDownAfterDeserializationTest),
    pub test_body: unsafe fn(*mut WasmSerializationTestTierDownAfterDeserializationTest),
    pub setup:
        unsafe fn(*mut WasmSerializationTestTierDownAfterDeserializationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_SERIALIZATION_TEST_TIER_DOWN_AFTER_DESERIALIZATION_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmSerializationTestTierDownAfterDeserializationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmSerializationTestTierDownAfterDeserializationTestVtable {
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
pub struct WasmSerializationTestSerializeLiftoffModuleFailsTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmSerializationTestSerializeLiftoffModuleFailsTest, base: WasmExecutionTestBase);

impl WasmSerializationTestSerializeLiftoffModuleFailsTest {
    pub unsafe fn test_body(&self) {
        // Make sure that no function is tiered up to TurboFan.
        if !V8_FLAGS.liftoff.to_value() {
            return;
        }
        rt::object!(no_tier_up = FlagScope::<bool>::construct(V8_FLAGS.p().wasm_tier_up.p(), false));
        rt::object!(allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(allocator, c"test_zone".p()));
        WasmExecutionTestBase::init_isolate_once();
        let isolate = WasmExecutionTestBase::current_i_isolate();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut wire_bytes_buffer = ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE);
        WasmSerializationTester::build_wire_bytes(zone, wire_bytes_buffer.p());
        rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(isolate, c"Test".p()));
        let maybe_module_object: MaybeDirectHandle<WasmModuleObject> = {
            rt::temp!(t, CompileTimeImports);
            rt::temp!(t_2, UniqueArray<u8>);
            rt::temp!(t_3, UniqueArray<u8>);
            get_wasm_engine().sync_compile(
                isolate,
                WasmEnabledFeatures::from_isolate(isolate),
                {
                    *t.p().m() = CompileTimeImports::new();
                    t.live()
                },
                thrower.p(),
                {
                    unique_copy_of_zone_buffer(t_2.p(), wire_bytes_buffer.p());
                    t_3.p().construct_2(t_2.live());
                    t_3.live()
                },
                string_view::new(),
                MaybeDirectHandle::new(),
            )
        };
        let module_object = maybe_module_object.to_handle_checked();
        rt::scoped!(CppGCManagedPtr<NativeModule>, native_module = module_object.native_module());
        rt::object!(wasm_serializer = WasmSerializer::construct(native_module.raw()));
        let buffer_size = wasm_serializer.get_serialized_native_module_size();
        rt::scoped!(
            UniquePtrArray<DefaultDeleteArray<[u8; 0]>, u8>,
            buffer = UniquePtrArray::<DefaultDeleteArray<[u8; 0]>, u8>::with_ptr(
                rt::operator_new_array(rt::array_size::<u8>(buffer_size, 0)).cast()
            )
        );
        // Serialization is expected to fail if there is no TurboFan function to
        // serialize.
        check!(
            !wasm_serializer.serialize_native_module(Vector::with_data(buffer.get(), buffer_size)),
            c"!wasm_serializer.SerializeNativeModule({buffer.get(), buffer_size})"
        );
    }
}

pub static WASM_SERIALIZATION_TEST_SERIALIZE_LIFTOFF_MODULE_FAILS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_serialization_test_serialize_liftoff_module_fails_test_test_info() {
    *WASM_SERIALIZATION_TEST_SERIALIZE_LIFTOFF_MODULE_FAILS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmSerializationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SerializeLiftoffModuleFails".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-serialization-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 413)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-serialization-unittest.cc".p(), 413), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-serialization-unittest.cc".p(), 413), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmSerializationTestSerializeLiftoffModuleFailsTest>(TestFactoryImpl::<WasmSerializationTestSerializeLiftoffModuleFailsTest>::new_wasm_serialization_test_serialize_liftoff_module_fails_test())).0).release().cast())
    };
}

impl WasmSerializationTestSerializeLiftoffModuleFailsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_SERIALIZATION_TEST_SERIALIZE_LIFTOFF_MODULE_FAILS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTestSerializeLiftoffModuleFailsTestVtable {
    pub destroy: unsafe fn(*mut WasmSerializationTestSerializeLiftoffModuleFailsTest),
    pub delete: unsafe fn(*mut WasmSerializationTestSerializeLiftoffModuleFailsTest),
    pub set_up: unsafe fn(*mut WasmSerializationTestSerializeLiftoffModuleFailsTest),
    pub tear_down: unsafe fn(*mut WasmSerializationTestSerializeLiftoffModuleFailsTest),
    pub test_body: unsafe fn(*mut WasmSerializationTestSerializeLiftoffModuleFailsTest),
    pub setup:
        unsafe fn(*mut WasmSerializationTestSerializeLiftoffModuleFailsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_SERIALIZATION_TEST_SERIALIZE_LIFTOFF_MODULE_FAILS_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmSerializationTestSerializeLiftoffModuleFailsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmSerializationTestSerializeLiftoffModuleFailsTestVtable {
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
pub struct WasmSerializationTestSerializeTieringBudgetTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmSerializationTestSerializeTieringBudgetTest, base: WasmExecutionTestBase);

impl WasmSerializationTestSerializeTieringBudgetTest {
    pub unsafe fn test_body(&self) {
        rt::object!(test = WasmSerializationTester::construct(Version::get_embedder()));
        let isolate = WasmExecutionTestBase::current_i_isolate();
        rt::scoped!(OwnedBuffer, serialized_bytes = OwnedBuffer::new());
        let mut mock_budget: [u32; 3] = [1, 2, 3];
        {
            let _scope = rt::scoped(HandleScope::new(isolate));
            let mut module_object = <DirectHandle<WasmModuleObject>>::new();
            check!(
                test.deserialize(string_view::new()).to_handle(module_object.p()),
                c"test.Deserialize().ToHandle(&module_object)"
            );
            rt::scoped!(CppGCManagedPtr<NativeModule>, native_module = module_object.native_module());
            rt::memcpy_inline(
                native_module.arrow_mut().tiering_budget_array().cast::<rt::c_void>(),
                mock_budget.p().cast::<rt::c_void>(),
                rt::len(mock_budget.p()) * size_of::<u32>(),
            );
            let v8_module_obj = Utils::to_local_js_object(cast::<JSObject, WasmModuleObject, _, _>(module_object));
            check!(v8_module_obj.is_wasm_module_object(), c"v8_module_obj->IsWasmModuleObject()");
            let v8_module_object = v8_module_obj.as_wasm_module_object();
            {
                rt::object!(CompiledWasmModule, t = v8_module_object.get_compiled_module());
                rt::object!(OwnedBuffer, t_2 = t.serialize());
                serialized_bytes.assign_move(t_2);
            }
            // Change one entry in the tiering budget after serialization to make sure
            // the module gets deserialized and not just loaded from the module cache.
            native_module.arrow_mut().tiering_budget_array().add(0).post_inc(0);
        }
        test.collect_garbage();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut module_object = <DirectHandle<WasmModuleObject>>::new();
        rt::object!(CompileTimeImports, mut compile_imports = test.make_compile_time_imports());
        rt::local!(wire_bytes_copy, UniqueArray<u8>);
        {
            rt::object!(UniqueArray<u8>, t = unique_copy_of::<span<u8>, u8, span<u8>>(test.wire_bytes()));
            wire_bytes_copy.construct_2(t);
        }
        let _wire_bytes_copy = rt::guard(wire_bytes_copy);
        check!(deserialize_native_module(isolate, WasmEnabledFeatures::from_isolate(isolate), Vector::from_span(serialized_bytes.as_span()), wire_bytes_copy, compile_imports.p(), string_view::new()).to_handle(module_object.p()), c"DeserializeNativeModule( isolate, WasmEnabledFeatures::FromIsolate(isolate), serialized_bytes.as_span(), wire_bytes_copy, compile_imports, {}) .ToHandle(&module_object)");
        rt::scoped!(CppGCManagedPtr<NativeModule>, native_module = module_object.native_module());
        let mut i: usize = 0;
        while i < arraysize!(mock_budget) {
            let _cmp = cmp_eq_impl_u32_atomic(
                *mock_budget.p().cast::<u32>().add(i),
                native_module.arrow_mut().tiering_budget_array().add(i),
            );
            rt::check!(_cmp, v8_fatal, c"mock_budget[i] == native_module->tiering_budget_array()[i]");
            i += 1;
        }
    }
}

pub static WASM_SERIALIZATION_TEST_SERIALIZE_TIERING_BUDGET_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_serialization_test_serialize_tiering_budget_test_test_info() {
    *WASM_SERIALIZATION_TEST_SERIALIZE_TIERING_BUDGET_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmSerializationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SerializeTieringBudget".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-serialization-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 445)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-serialization-unittest.cc".p(), 445), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-serialization-unittest.cc".p(), 445), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmSerializationTestSerializeTieringBudgetTest>(TestFactoryImpl::<WasmSerializationTestSerializeTieringBudgetTest>::new_wasm_serialization_test_serialize_tiering_budget_test())).0).release().cast())
    };
}

impl WasmSerializationTestSerializeTieringBudgetTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_SERIALIZATION_TEST_SERIALIZE_TIERING_BUDGET_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTestSerializeTieringBudgetTestVtable {
    pub destroy: unsafe fn(*mut WasmSerializationTestSerializeTieringBudgetTest),
    pub delete: unsafe fn(*mut WasmSerializationTestSerializeTieringBudgetTest),
    pub set_up: unsafe fn(*mut WasmSerializationTestSerializeTieringBudgetTest),
    pub tear_down: unsafe fn(*mut WasmSerializationTestSerializeTieringBudgetTest),
    pub test_body: unsafe fn(*mut WasmSerializationTestSerializeTieringBudgetTest),
    pub setup: unsafe fn(*mut WasmSerializationTestSerializeTieringBudgetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_SERIALIZATION_TEST_SERIALIZE_TIERING_BUDGET_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmSerializationTestSerializeTieringBudgetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmSerializationTestSerializeTieringBudgetTestVtable {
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
pub struct WasmSerializationTestSerializationFailsOnChangedFlagsTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmSerializationTestSerializationFailsOnChangedFlagsTest, base: WasmExecutionTestBase);

impl WasmSerializationTestSerializationFailsOnChangedFlagsTest {
    pub unsafe fn test_body(&self) {
        rt::object!(test = WasmSerializationTester::construct(Version::get_embedder()));
        let _scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::current_i_isolate()));
        rt::object!(no_bounds_checks = FlagScope::<bool>::construct(V8_FLAGS.p().wasm_bounds_checks.p(), false));
        check!(test.deserialize(string_view::new()).is_null(), c"test.Deserialize().is_null()");
        rt::object!(bounds_checks = FlagScope::<bool>::construct(V8_FLAGS.p().wasm_bounds_checks.p(), true));
        check!(!test.deserialize(string_view::new()).is_null(), c"!test.Deserialize().is_null()");
    }
}

pub static WASM_SERIALIZATION_TEST_SERIALIZATION_FAILS_ON_CHANGED_FLAGS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_serialization_test_serialization_fails_on_changed_flags_test_test_info() {
    *WASM_SERIALIZATION_TEST_SERIALIZATION_FAILS_ON_CHANGED_FLAGS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmSerializationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SerializationFailsOnChangedFlags".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-serialization-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 490)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-serialization-unittest.cc".p(), 490), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-serialization-unittest.cc".p(), 490), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmSerializationTestSerializationFailsOnChangedFlagsTest>(TestFactoryImpl::<WasmSerializationTestSerializationFailsOnChangedFlagsTest>::new_wasm_serialization_test_serialization_fails_on_changed_flags_test())).0).release().cast())
    };
}

impl WasmSerializationTestSerializationFailsOnChangedFlagsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_SERIALIZATION_TEST_SERIALIZATION_FAILS_ON_CHANGED_FLAGS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTestSerializationFailsOnChangedFlagsTestVtable {
    pub destroy: unsafe fn(*mut WasmSerializationTestSerializationFailsOnChangedFlagsTest),
    pub delete: unsafe fn(*mut WasmSerializationTestSerializationFailsOnChangedFlagsTest),
    pub set_up: unsafe fn(*mut WasmSerializationTestSerializationFailsOnChangedFlagsTest),
    pub tear_down: unsafe fn(*mut WasmSerializationTestSerializationFailsOnChangedFlagsTest),
    pub test_body: unsafe fn(*mut WasmSerializationTestSerializationFailsOnChangedFlagsTest),
    pub setup:
        unsafe fn(*mut WasmSerializationTestSerializationFailsOnChangedFlagsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_SERIALIZATION_TEST_SERIALIZATION_FAILS_ON_CHANGED_FLAGS_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmSerializationTestSerializationFailsOnChangedFlagsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmSerializationTestSerializationFailsOnChangedFlagsTestVtable {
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

/// {g_is_trap_handler_enabled} is not a {FlagValue}, so {FlagScope} does not
/// apply here.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrapHandlerScope {
    pub previous_value: bool,
}

impl TrapHandlerScope {
    #[inline]
    pub unsafe fn new(enabled: bool) -> Self {
        let this = Self { previous_value: *G_IS_TRAP_HANDLER_ENABLED.p() };
        *G_IS_TRAP_HANDLER_ENABLED.p().m() = enabled;
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { *G_IS_TRAP_HANDLER_ENABLED.p().m() = self.previous_value; }
}

impl rt::Destroy for TrapHandlerScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut TrapHandlerScope) { TrapHandlerScope::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTestSerializationFailsOnChangedTrapHandlerTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmSerializationTestSerializationFailsOnChangedTrapHandlerTest, base: WasmExecutionTestBase);

impl WasmSerializationTestSerializationFailsOnChangedTrapHandlerTest {
    pub unsafe fn test_body(&self) {
        // The trap handler can only be enabled once per process, and embedders
        // decide whether to enable it independently of the flags. Emulate
        // deserializing in a process that decided differently.
        if !true {
            return;
        }
        rt::object!(test = WasmSerializationTester::construct(Version::get_embedder()));
        let _scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::current_i_isolate()));
        {
            let _flipped = rt::scoped(TrapHandlerScope::new(!*G_IS_TRAP_HANDLER_ENABLED.p()));
            check!(test.deserialize(string_view::new()).is_null(), c"test.Deserialize().is_null()");
        }
        check!(!test.deserialize(string_view::new()).is_null(), c"!test.Deserialize().is_null()");
    }
}

pub static WASM_SERIALIZATION_TEST_SERIALIZATION_FAILS_ON_CHANGED_TRAP_HANDLER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_serialization_test_serialization_fails_on_changed_trap_handler_test_test_info() {
    *WASM_SERIALIZATION_TEST_SERIALIZATION_FAILS_ON_CHANGED_TRAP_HANDLER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmSerializationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SerializationFailsOnChangedTrapHandler".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-serialization-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 523)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-serialization-unittest.cc".p(), 523), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-serialization-unittest.cc".p(), 523), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmSerializationTestSerializationFailsOnChangedTrapHandlerTest>(TestFactoryImpl::<WasmSerializationTestSerializationFailsOnChangedTrapHandlerTest>::new_wasm_serialization_test_serialization_fails_on_changed_trap_handler_test())).0).release().cast())
    };
}

impl WasmSerializationTestSerializationFailsOnChangedTrapHandlerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_SERIALIZATION_TEST_SERIALIZATION_FAILS_ON_CHANGED_TRAP_HANDLER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTestSerializationFailsOnChangedTrapHandlerTestVtable {
    pub destroy: unsafe fn(*mut WasmSerializationTestSerializationFailsOnChangedTrapHandlerTest),
    pub delete: unsafe fn(*mut WasmSerializationTestSerializationFailsOnChangedTrapHandlerTest),
    pub set_up: unsafe fn(*mut WasmSerializationTestSerializationFailsOnChangedTrapHandlerTest),
    pub tear_down: unsafe fn(*mut WasmSerializationTestSerializationFailsOnChangedTrapHandlerTest),
    pub test_body: unsafe fn(*mut WasmSerializationTestSerializationFailsOnChangedTrapHandlerTest),
    pub setup: unsafe fn(
        *mut WasmSerializationTestSerializationFailsOnChangedTrapHandlerTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_SERIALIZATION_TEST_SERIALIZATION_FAILS_ON_CHANGED_TRAP_HANDLER_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmSerializationTestSerializationFailsOnChangedTrapHandlerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmSerializationTestSerializationFailsOnChangedTrapHandlerTestVtable {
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
pub struct WasmSerializationTestSerializationFailsOnChangedFeaturesTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmSerializationTestSerializationFailsOnChangedFeaturesTest, base: WasmExecutionTestBase);

impl WasmSerializationTestSerializationFailsOnChangedFeaturesTest {
    pub unsafe fn test_body(&self) {
        rt::object!(test = WasmSerializationTester::construct(Version::get_embedder()));
        let _scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::current_i_isolate()));
        WasmExecutionTestBase::current_isolate().set_wasm_custom_descriptors_enabled_callback(
            WasmSerializationTestSerializationFailsOnChangedFeaturesTestTestBodyClosure { _empty: 0 }.to_ptr(),
        );
        check!(test.deserialize(string_view::new()).is_null(), c"test.Deserialize().is_null()");
        WasmExecutionTestBase::current_isolate().set_wasm_custom_descriptors_enabled_callback(
            WasmSerializationTestSerializationFailsOnChangedFeaturesTestTestBodyClosure_2 { _empty: 0 }.to_ptr(),
        );
        check!(!test.deserialize(string_view::new()).is_null(), c"!test.Deserialize().is_null()");
    }
}

pub static WASM_SERIALIZATION_TEST_SERIALIZATION_FAILS_ON_CHANGED_FEATURES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_serialization_test_serialization_fails_on_changed_features_test_test_info() {
    *WASM_SERIALIZATION_TEST_SERIALIZATION_FAILS_ON_CHANGED_FEATURES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmSerializationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SerializationFailsOnChangedFeatures".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-serialization-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 540)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-serialization-unittest.cc".p(), 540), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-serialization-unittest.cc".p(), 540), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmSerializationTestSerializationFailsOnChangedFeaturesTest>(TestFactoryImpl::<WasmSerializationTestSerializationFailsOnChangedFeaturesTest>::new_wasm_serialization_test_serialization_fails_on_changed_features_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTestSerializationFailsOnChangedFeaturesTestTestBodyClosure {
    pub _empty: u8,
}

impl WasmSerializationTestSerializationFailsOnChangedFeaturesTestTestBodyClosure {
    #[inline]
    pub unsafe fn __invoke(p1: Local<Context>) -> bool { rt::zeroed!(Self).call(p1) }

    pub unsafe fn __invoke_plain(p0: usize) -> bool { Self::__invoke(rt::same_bytes(p0)) }

    #[inline]
    pub unsafe fn to_ptr(&self) -> Option<unsafe fn(usize) -> bool> { Some(Self::__invoke_plain) }

    #[inline]
    pub unsafe fn call(&self, p1: Local<Context>) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTestSerializationFailsOnChangedFeaturesTestTestBodyClosure_2 {
    pub _empty: u8,
}

impl WasmSerializationTestSerializationFailsOnChangedFeaturesTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn __invoke(p1: Local<Context>) -> bool { rt::zeroed!(Self).call(p1) }

    pub unsafe fn __invoke_plain(p0: usize) -> bool { Self::__invoke(rt::same_bytes(p0)) }

    #[inline]
    pub unsafe fn to_ptr(&self) -> Option<unsafe fn(usize) -> bool> { Some(Self::__invoke_plain) }

    #[inline]
    pub unsafe fn call(&self, p1: Local<Context>) -> bool { false }
}

impl WasmSerializationTestSerializationFailsOnChangedFeaturesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_SERIALIZATION_TEST_SERIALIZATION_FAILS_ON_CHANGED_FEATURES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTestSerializationFailsOnChangedFeaturesTestVtable {
    pub destroy: unsafe fn(*mut WasmSerializationTestSerializationFailsOnChangedFeaturesTest),
    pub delete: unsafe fn(*mut WasmSerializationTestSerializationFailsOnChangedFeaturesTest),
    pub set_up: unsafe fn(*mut WasmSerializationTestSerializationFailsOnChangedFeaturesTest),
    pub tear_down: unsafe fn(*mut WasmSerializationTestSerializationFailsOnChangedFeaturesTest),
    pub test_body: unsafe fn(*mut WasmSerializationTestSerializationFailsOnChangedFeaturesTest),
    pub setup: unsafe fn(
        *mut WasmSerializationTestSerializationFailsOnChangedFeaturesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_SERIALIZATION_TEST_SERIALIZATION_FAILS_ON_CHANGED_FEATURES_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmSerializationTestSerializationFailsOnChangedFeaturesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmSerializationTestSerializationFailsOnChangedFeaturesTestVtable {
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
pub struct WasmSerializationTestDeserializeIndirectCallWithDifferentCanonicalIdTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmSerializationTestDeserializeIndirectCallWithDifferentCanonicalIdTest, base: WasmExecutionTestBase);

impl WasmSerializationTestDeserializeIndirectCallWithDifferentCanonicalIdTest {
    pub unsafe fn test_body(&self) {
        // This test compiles and serializes a module with an indirect call, then
        // resets the type canonicalizer, compiles another module, and then
        // deserializes the original module. This ensures that a different canonical
        // signature ID is used for the indirect call.
        // We then call the deserialized module to check that the right canonical
        // signature ID is being used.

        // Compile with Turbofan right away.
        rt::object!(no_liftoff = FlagScope::<bool>::construct(V8_FLAGS.p().liftoff.p(), false));
        rt::object!(no_lazy_compilation = FlagScope::<bool>::construct(V8_FLAGS.p().wasm_lazy_compilation.p(), false));
        rt::object!(expose_gc = FlagScope::<bool>::construct(V8_FLAGS.p().expose_gc.p(), true));
        let i_isolate = WasmExecutionTestBase::init_isolate_once();
        let v8_isolate = WasmExecutionTestBase::current_isolate();
        rt::object!(allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(allocator, c"TestBody".p()));
        let _handle_scope = rt::scoped(HandleScope::new(i_isolate));
        // Build a small module with an indirect call.
        let mut zone_buffer = ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE);
        {
            rt::object!(builder = WasmModuleBuilder::construct(zone));
            let sigs = rt::room!(TestSignatures);
            // Add the "call_indirect" function which calls table0[0].
            let sig_id = builder.add_signature(TestSignatures::i_i(), true, NO_SUPER_TYPE);
            let f = builder.add_function_module_type_index(sig_id);
            // (i) => i != 0 ? f(i-1) : 42
            // cond:
            // if_true:
            // if_false:
            f.emit_code(initializer_list::of(&[
                EXPR_LOCAL_GET as u8,
                0,
                EXPR_IF as u8,
                I32_CODE,
                EXPR_LOCAL_GET as u8,
                0,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_SUB as u8,
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_CALL_INDIRECT as u8,
                to_byte((sig_id.index & (1u32 << 7).wrapping_sub(1)) as u8 as i32),
                0,
                EXPR_ELSE as u8,
                EXPR_I32_CONST as u8,
                42 & (1u8 << 7).wrapping_sub(1),
                EXPR_END as u8,
                EXPR_END as u8,
            ]));
            builder.add_export(string_view::of(c"call_indirect"), f);
            // Add a function table.
            let table_id = builder.add_table(WASM_FUNC_REF.to_value_type(), 1);
            builder.set_indirect_function(table_id, 0, f.func_index());
            // Write the final module into {buffer}.
            builder.write_to(zone_buffer.p());
        }
        // Compile the module and serialize it.
        // Keep a weak pointer so we can check that the original native module died.
        rt::scoped!(weak_ptr<NativeModule>, weak_native_module = weak_ptr::<NativeModule>::new());
        rt::scoped!(OwnedBuffer, serialized_module = OwnedBuffer::new());
        let canonical_sig_id_before_serialization: CanonicalTypeIndex;
        {
            rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(i_isolate, Ptr::new(rt::EMPTY.as_ptr())));
            {
                let _isolate_scope = rt::scoped(IsolateScope::new(v8_isolate));
                let _scope = rt::scoped(HandleScope::new(i_isolate));
                let serialization_context = Context::make(
                    v8_isolate,
                    Ptr::null(),
                    MaybeLocal::new(),
                    MaybeLocal::new(),
                    DeserializeInternalFieldsCallback::new(None, Ptr::null()),
                    Ptr::null(),
                    DeserializeContextDataCallback::new(None, Ptr::null()),
                    DeserializeAPIWrapperCallback::new(None, Ptr::null()),
                );
                serialization_context.enter();
                let module_object: DirectHandle<WasmModuleObject> = {
                    rt::temp!(t, CompileTimeImports);
                    rt::temp!(t_2, UniqueArray<u8>);
                    rt::temp!(t_3, UniqueArray<u8>);
                    get_wasm_engine()
                        .sync_compile(
                            i_isolate,
                            WasmEnabledFeatures::from_isolate(i_isolate),
                            {
                                *t.p().m() = CompileTimeImports::new();
                                t.live()
                            },
                            thrower.p(),
                            {
                                unique_copy_of_zone_buffer(t_2.p(), zone_buffer.p());
                                t_3.p().construct_2(t_2.live());
                                t_3.live()
                            },
                            string_view::new(),
                            MaybeDirectHandle::new(),
                        )
                        .to_handle_checked()
                };
                rt::scoped!(CppGCManagedPtr<NativeModule>, native_module = module_object.native_module());
                weak_native_module.assign(rt::scoped(native_module.as_shared_ptr()).0);
                // Retrieve the canonicalized signature ID.
                let canonical_type_ids = native_module.arrow_mut().module().isorecursive_canonical_type_ids.p();
                check_eq_2!(1, canonical_type_ids.size(), c"1 == canonical_type_ids.size()");
                canonical_sig_id_before_serialization = *canonical_type_ids.index(0);
                // Check that the embedded constant in the code is right.
                rt::object!(code_ref_scope = WasmCodeRefScope::construct());
                let code = native_module.arrow_mut().get_code(0);
                rt::local!(
                    reloc_it = RelocIterator::construct_with_instructions(
                        code.instructions(),
                        code.reloc_info(),
                        code.constant_pool(),
                        RelocInfo::mode_mask(RelocInfoMode::WASM_CANONICAL_SIG_ID)
                    )
                );
                check!(!reloc_it.done(), c"!reloc_it.done()");
                check_eq!(
                    canonical_sig_id_before_serialization.index,
                    reloc_it.rinfo().wasm_canonical_sig_id(),
                    c"canonical_sig_id_before_serialization.index == reloc_it.rinfo()->wasm_canonical_sig_id()"
                );
                reloc_it.next();
                check!(reloc_it.done(), c"reloc_it.done()");
                // Convert to API objects and serialize.
                let v8_module_object = Utils::to_local_wasm_module_object(module_object);
                rt::object!(CompiledWasmModule, t = v8_module_object.get_compiled_module());
                rt::object!(OwnedBuffer, t_2 = t.serialize());
                serialized_module.assign_move(t_2);
            }
            check!(!serialized_module.empty(), c"!serialized_module.empty()");
            // Run GC until the NativeModule died. Add a manual timeout of 60 seconds to
            // get a better error message than just a test timeout if this fails.
            let start_time: time_point<steady_clock, nanoseconds> = rt::same_bytes(now_2());
            let end_time = add_steady_clock(start_time, seconds::from_i32(60));
            while rt::scoped(weak_native_module.lock()).0.to_bool() {
                // We need to invoke GC without stack, otherwise the native module may
                // survive.
                rt::object!(
                    no_stack_scanning =
                        DisableConservativeStackScanningScopeForTesting::construct(i_isolate.heap_mut())
                );
                v8_isolate.request_garbage_collection_for_testing(GarbageCollectionType::FullGarbageCollection);
                if gt_strong_ordering_2(cmp(rt::same_bytes(now_2()), end_time), CmpUnspecifiedParam { _empty: 0 }) {
                    fatal!(c"NativeModule did not die within 60 seconds");
                }
            }
        }
        // Clear canonicalized types, then compile another module which adds a
        // canonical type at the same index we used in the previous module.
        get_type_canonicalizer().empty_storage_for_testing();
        {
            let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE);
            rt::object!(builder = WasmModuleBuilder::construct(zone));
            let sigs = rt::room!(TestSignatures);
            let sig_id = builder.add_signature(TestSignatures::v_v(), true, NO_SUPER_TYPE);
            let f = builder.add_function_module_type_index(sig_id);
            f.emit_byte(EXPR_END as u8);
            builder.write_to(buffer.p());
            rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(i_isolate, Ptr::new(rt::EMPTY.as_ptr())));
            rt::temp!(t, CompileTimeImports);
            rt::temp!(t_2, UniqueArray<u8>);
            rt::temp!(t_3, UniqueArray<u8>);
            get_wasm_engine()
                .sync_compile(
                    i_isolate,
                    WasmEnabledFeatures::from_isolate(i_isolate),
                    {
                        *t.p().m() = CompileTimeImports::new();
                        t.live()
                    },
                    thrower.p(),
                    {
                        unique_copy_of_zone_buffer(t_2.p(), buffer.p());
                        t_3.p().construct_2(t_2.live());
                        t_3.live()
                    },
                    string_view::new(),
                    MaybeDirectHandle::new(),
                )
                .to_handle_checked();
        }
        // Now deserialize the previous module.
        let canonical_sig_id_after_deserialization = CanonicalTypeIndex {
            base: TypeIndex { index: canonical_sig_id_before_serialization.index.wrapping_add(1) },
        };
        let deserialization_context = Context::make(
            WasmExecutionTestBase::current_isolate(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        deserialization_context.enter();
        rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(i_isolate, Ptr::new(rt::EMPTY.as_ptr())));
        let no_source_url = string_view::new();
        rt::local!(wire_bytes_copy, UniqueArray<u8>);
        {
            rt::object!(UniqueArray<u8>, t = unique_copy_of_zone_buffer(zone_buffer.p()));
            wire_bytes_copy.construct_2(t);
        }
        let _wire_bytes_copy = rt::guard(wire_bytes_copy);
        let module_object = deserialize_native_module(
            i_isolate,
            WasmEnabledFeatures::from_isolate(i_isolate),
            Vector::from_span(serialized_module.as_span()),
            wire_bytes_copy,
            Ptr::to(&mut rt::scoped(CompileTimeImports::new()).0),
            no_source_url,
        )
        .to_handle_checked();
        // Check that the signature ID got canonicalized to index 1.
        rt::scoped!(CppGCManagedPtr<NativeModule>, native_module = module_object.native_module());
        let canonical_type_ids = native_module.arrow_mut().module().isorecursive_canonical_type_ids.p();
        check_eq_2!(1, canonical_type_ids.size(), c"1 == canonical_type_ids.size()");
        let _cmp =
            cmp_eq_impl_canonical_type_index(canonical_sig_id_after_deserialization, *canonical_type_ids.index(0));
        rt::check!(_cmp, v8_fatal, c"canonical_sig_id_after_deserialization == canonical_type_ids[0]");
        // Check that the embedded constant in the code is right.
        rt::object!(code_ref_scope = WasmCodeRefScope::construct());
        let code = native_module.arrow_mut().get_code(0);
        rt::local!(
            reloc_it = RelocIterator::construct_with_instructions(
                code.instructions(),
                code.reloc_info(),
                code.constant_pool(),
                RelocInfo::mode_mask(RelocInfoMode::WASM_CANONICAL_SIG_ID)
            )
        );
        check!(!reloc_it.done(), c"!reloc_it.done()");
        check_eq!(
            canonical_sig_id_after_deserialization.index,
            reloc_it.rinfo().wasm_canonical_sig_id(),
            c"canonical_sig_id_after_deserialization.index == reloc_it.rinfo()->wasm_canonical_sig_id()"
        );
        reloc_it.next();
        check!(reloc_it.done(), c"reloc_it.done()");
        // Now call the function.
        let instance = get_wasm_engine()
            .sync_instantiate(
                i_isolate,
                thrower.p(),
                module_object,
                MaybeDirectHandle::from_direct_handle(<DirectHandle<JSReceiver>>::null()),
                MaybeDirectHandle::new(),
            )
            .to_handle_checked();
        let mut params: [DirectHandle<Object, Handle<Object>>; 1] =
            [DirectHandle::<Object, Handle<Object>>::from_direct_handle_smi(direct_handle_tagged(
                Smi::from_int(1),
                i_isolate,
            ))];
        let result = call_wasm_function_for_testing(
            i_isolate,
            instance,
            c"call_indirect".p(),
            array_vector(params.p()).to_vector(),
            Ptr::null(),
        );
        check_eq!(42, result, c"42 == result");
    }
}

pub static WASM_SERIALIZATION_TEST_DESERIALIZE_INDIRECT_CALL_WITH_DIFFERENT_CANONICAL_ID_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_wasm_serialization_test_deserialize_indirect_call_with_different_canonical_id_test_test_info() {
    *WASM_SERIALIZATION_TEST_DESERIALIZE_INDIRECT_CALL_WITH_DIFFERENT_CANONICAL_ID_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmSerializationTest".p(), rt::zeroed!(allocator<i8>))).0), c"DeserializeIndirectCallWithDifferentCanonicalId".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-serialization-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 555)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-serialization-unittest.cc".p(), 555), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-serialization-unittest.cc".p(), 555), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmSerializationTestDeserializeIndirectCallWithDifferentCanonicalIdTest>(TestFactoryImpl::<WasmSerializationTestDeserializeIndirectCallWithDifferentCanonicalIdTest>::new_wasm_serialization_test_deserialize_indirect_call_with_different_canonical_id_test())).0).release().cast())
    };
}

impl WasmSerializationTestDeserializeIndirectCallWithDifferentCanonicalIdTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            WASM_SERIALIZATION_TEST_DESERIALIZE_INDIRECT_CALL_WITH_DIFFERENT_CANONICAL_ID_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTestDeserializeIndirectCallWithDifferentCanonicalIdTestVtable {
    pub destroy: unsafe fn(*mut WasmSerializationTestDeserializeIndirectCallWithDifferentCanonicalIdTest),
    pub delete: unsafe fn(*mut WasmSerializationTestDeserializeIndirectCallWithDifferentCanonicalIdTest),
    pub set_up: unsafe fn(*mut WasmSerializationTestDeserializeIndirectCallWithDifferentCanonicalIdTest),
    pub tear_down: unsafe fn(*mut WasmSerializationTestDeserializeIndirectCallWithDifferentCanonicalIdTest),
    pub test_body: unsafe fn(*mut WasmSerializationTestDeserializeIndirectCallWithDifferentCanonicalIdTest),
    pub setup: unsafe fn(
        *mut WasmSerializationTestDeserializeIndirectCallWithDifferentCanonicalIdTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_SERIALIZATION_TEST_DESERIALIZE_INDIRECT_CALL_WITH_DIFFERENT_CANONICAL_ID_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmSerializationTestDeserializeIndirectCallWithDifferentCanonicalIdTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmSerializationTestDeserializeIndirectCallWithDifferentCanonicalIdTestVtable {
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

/// Regression test for https://crbug.com/372840600 /
/// https://crbug.com/369793713 / https://crbug.com/369869947.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTestSerializeDetectedFeaturesTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmSerializationTestSerializeDetectedFeaturesTest, base: WasmExecutionTestBase);

impl WasmSerializationTestSerializeDetectedFeaturesTest {
    pub unsafe fn test_body(&self) {
        // This test compiles and serializes a module which uses a use-counter-tracked
        // feature (tail calls). We check that the set of detected features is
        // preserved across serialization and deserialization. Otherwise we would
        // fail a DCHECK in lazy compilation later.

        rt::object!(tier_up_quickly = FlagScope::<i32>::construct(V8_FLAGS.p().wasm_tiering_budget.p(), 10));
        rt::object!(expose_gc = FlagScope::<bool>::construct(V8_FLAGS.p().expose_gc.p(), true));
        let i_isolate = WasmExecutionTestBase::init_isolate_once();
        let v8_isolate = WasmExecutionTestBase::current_isolate();
        rt::object!(allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(allocator, c"TestBody".p()));
        let _handle_scope = rt::scoped(HandleScope::new(i_isolate));
        // Build a small module with a tail call.
        let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE);
        {
            rt::object!(builder = WasmModuleBuilder::construct(zone));
            // Add a function which is tail-called by another one.
            let sig_i_v = builder.add_signature(TestSignatures::i_v(), true, NO_SUPER_TYPE);
            let a = builder.add_function_module_type_index(sig_i_v);
            a.emit_code(initializer_list::of(&[EXPR_I32_CONST as u8, 11 & (1u8 << 7).wrapping_sub(1), EXPR_END as u8]));
            builder.add_export(string_view::of(c"a"), a);
            // Add the function which tail-calls the first one.
            let b = builder.add_function_module_type_index(sig_i_v);
            b.emit_code(initializer_list::of(&[EXPR_RETURN_CALL as u8, a.func_index() as u8, EXPR_END as u8]));
            builder.add_export(string_view::of(c"b"), b);
            // Write the final module into {buffer}.
            builder.write_to(buffer.p());
        }
        // Compile and initialize the module and serialize it.
        // Keep a weak pointer so we can check that the original native module died.
        rt::scoped!(weak_ptr<NativeModule>, weak_native_module = weak_ptr::<NativeModule>::new());
        rt::scoped!(OwnedBuffer, serialized_module = OwnedBuffer::new());
        {
            rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(i_isolate, Ptr::new(rt::EMPTY.as_ptr())));
            {
                let _isolate_scope = rt::scoped(IsolateScope::new(v8_isolate));
                let _scope = rt::scoped(HandleScope::new(i_isolate));
                let serialization_context = Context::make(
                    v8_isolate,
                    Ptr::null(),
                    MaybeLocal::new(),
                    MaybeLocal::new(),
                    DeserializeInternalFieldsCallback::new(None, Ptr::null()),
                    Ptr::null(),
                    DeserializeContextDataCallback::new(None, Ptr::null()),
                    DeserializeAPIWrapperCallback::new(None, Ptr::null()),
                );
                serialization_context.enter();
                let module_object: DirectHandle<WasmModuleObject> = {
                    rt::temp!(t, CompileTimeImports);
                    rt::temp!(t_2, UniqueArray<u8>);
                    rt::temp!(t_3, UniqueArray<u8>);
                    get_wasm_engine()
                        .sync_compile(
                            i_isolate,
                            WasmEnabledFeatures::from_isolate(i_isolate),
                            {
                                *t.p().m() = CompileTimeImports::new();
                                t.live()
                            },
                            thrower.p(),
                            {
                                unique_copy_of_zone_buffer(t_2.p(), buffer.p());
                                t_3.p().construct_2(t_2.live());
                                t_3.live()
                            },
                            string_view::new(),
                            MaybeDirectHandle::new(),
                        )
                        .to_handle_checked()
                };
                // Check that "return_call" is in the set of detected features.
                let _cmp = cmp_eq_impl_wasm_detected_features(
                    WasmDetectedFeatures::from_wasm_detected_feature(EnumSet::<WasmDetectedFeature, usize> {
                        bits: 262144,
                        _of: PhantomData,
                    }),
                    Ptr::to(&mut rt::scoped(module_object.native_module()).0)
                        .arrow_mut()
                        .compilation_state()
                        .detected_features(),
                );
                rt::check!(_cmp, v8_fatal, c"WasmDetectedFeatures{{WasmDetectedFeature::return_call}} == module_object->native_module() ->compilation_state() ->detected_features()");
                weak_native_module.assign(
                    rt::scoped(Ptr::to(&mut rt::scoped(module_object.native_module()).0).as_shared_ptr_move()).0,
                );
                // Now call the tail-calling function "b". This triggers lazy compilation,
                // which should not DCHECK because of a new detected feature.
                let instance = get_wasm_engine()
                    .sync_instantiate(
                        i_isolate,
                        thrower.p(),
                        module_object,
                        MaybeDirectHandle::from_direct_handle(<DirectHandle<JSReceiver>>::null()),
                        MaybeDirectHandle::new(),
                    )
                    .to_handle_checked();
                let v8_module_object = Utils::to_local_wasm_module_object(module_object);
                // Call function "a" until serialization succeeds (once we have TF code).
                let start_time: time_point<steady_clock, nanoseconds> = rt::same_bytes(now_2());
                let end_time = add_steady_clock(start_time, seconds::from_i32(60));
                loop {
                    let result =
                        call_wasm_function_for_testing(i_isolate, instance, c"a".p(), Vector::new(), Ptr::null());
                    check_eq!(11, result, c"11 == result");
                    {
                        rt::object!(CompiledWasmModule, t = v8_module_object.get_compiled_module());
                        rt::object!(OwnedBuffer, t_2 = t.serialize());
                        serialized_module.assign_move(t_2);
                    }
                    if !serialized_module.empty() {
                        break;
                    }
                    v8_isolate.request_garbage_collection_for_testing(GarbageCollectionType::FullGarbageCollection);
                    if gt_strong_ordering_2(cmp(rt::same_bytes(now_2()), end_time), CmpUnspecifiedParam { _empty: 0 }) {
                        fatal!(c"Tier-up didn't complete within 60 seconds");
                    }
                }
            }
            check!(!serialized_module.empty(), c"!serialized_module.empty()");
            // Run GC until the NativeModule died. Add a manual timeout of 60 seconds to
            // get a better error message than just a test timeout if this fails.
            let start_time: time_point<steady_clock, nanoseconds> = rt::same_bytes(now_2());
            let end_time = add_steady_clock(start_time, seconds::from_i32(60));
            while rt::scoped(weak_native_module.lock()).0.to_bool() {
                // We need to invoke GC without stack, otherwise the native module may
                // survive.
                rt::object!(
                    no_stack_scanning =
                        DisableConservativeStackScanningScopeForTesting::construct(i_isolate.heap_mut())
                );
                v8_isolate.request_garbage_collection_for_testing(GarbageCollectionType::FullGarbageCollection);
                if gt_strong_ordering_2(cmp(rt::same_bytes(now_2()), end_time), CmpUnspecifiedParam { _empty: 0 }) {
                    fatal!(c"NativeModule did not die within 60 seconds");
                }
            }
        }
        // Now deserialize the module and check the detected features again.
        let deserialization_context = Context::make(
            WasmExecutionTestBase::current_isolate(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        deserialization_context.enter();
        rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(i_isolate, Ptr::new(rt::EMPTY.as_ptr())));
        let no_source_url = string_view::new();
        rt::local!(wire_bytes_copy, UniqueArray<u8>);
        {
            rt::object!(UniqueArray<u8>, t = unique_copy_of_zone_buffer(buffer.p()));
            wire_bytes_copy.construct_2(t);
        }
        let _wire_bytes_copy = rt::guard(wire_bytes_copy);
        let module_object = deserialize_native_module(
            i_isolate,
            WasmEnabledFeatures::from_isolate(i_isolate),
            Vector::from_span(serialized_module.as_span()),
            wire_bytes_copy,
            Ptr::to(&mut rt::scoped(CompileTimeImports::new()).0),
            no_source_url,
        )
        .to_handle_checked();
        let _cmp = cmp_eq_impl_wasm_detected_features(
            WasmDetectedFeatures::from_wasm_detected_feature(EnumSet::<WasmDetectedFeature, usize> {
                bits: 262144,
                _of: PhantomData,
            }),
            Ptr::to(&mut rt::scoped(module_object.native_module()).0)
                .arrow_mut()
                .compilation_state()
                .detected_features(),
        );
        rt::check!(_cmp, v8_fatal, c"WasmDetectedFeatures{{WasmDetectedFeature::return_call}} == module_object->native_module() ->compilation_state() ->detected_features()");
        // Now call the tail-calling function "b". This triggers lazy compilation,
        // which should not DCHECK because of a new detected feature.
        let instance = get_wasm_engine()
            .sync_instantiate(
                i_isolate,
                thrower.p(),
                module_object,
                MaybeDirectHandle::from_direct_handle(<DirectHandle<JSReceiver>>::null()),
                MaybeDirectHandle::new(),
            )
            .to_handle_checked();
        let result = call_wasm_function_for_testing(i_isolate, instance, c"b".p(), Vector::new(), Ptr::null());
        check_eq!(11, result, c"11 == result");
    }
}

pub static WASM_SERIALIZATION_TEST_SERIALIZE_DETECTED_FEATURES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_serialization_test_serialize_detected_features_test_test_info() {
    *WASM_SERIALIZATION_TEST_SERIALIZE_DETECTED_FEATURES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmSerializationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SerializeDetectedFeatures".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-serialization-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 744)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-serialization-unittest.cc".p(), 744), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-serialization-unittest.cc".p(), 744), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmSerializationTestSerializeDetectedFeaturesTest>(TestFactoryImpl::<WasmSerializationTestSerializeDetectedFeaturesTest>::new_wasm_serialization_test_serialize_detected_features_test())).0).release().cast())
    };
}

impl WasmSerializationTestSerializeDetectedFeaturesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_SERIALIZATION_TEST_SERIALIZE_DETECTED_FEATURES_TEST_VTABLE));
        // Regression test for https://crbug.com/372840600 /
        // https://crbug.com/369793713 / https://crbug.com/369869947.
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTestSerializeDetectedFeaturesTestVtable {
    pub destroy: unsafe fn(*mut WasmSerializationTestSerializeDetectedFeaturesTest),
    pub delete: unsafe fn(*mut WasmSerializationTestSerializeDetectedFeaturesTest),
    pub set_up: unsafe fn(*mut WasmSerializationTestSerializeDetectedFeaturesTest),
    pub tear_down: unsafe fn(*mut WasmSerializationTestSerializeDetectedFeaturesTest),
    pub test_body: unsafe fn(*mut WasmSerializationTestSerializeDetectedFeaturesTest),
    pub setup: unsafe fn(*mut WasmSerializationTestSerializeDetectedFeaturesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_SERIALIZATION_TEST_SERIALIZE_DETECTED_FEATURES_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmSerializationTestSerializeDetectedFeaturesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmSerializationTestSerializeDetectedFeaturesTestVtable {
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
