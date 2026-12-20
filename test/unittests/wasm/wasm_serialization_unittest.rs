// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-serialization-unittest.cc

use crate::imports::now_2;
use crate::include::{v8_local_handle, v8_object, v8_primitive, v8_wasm};
use crate::include::v8_array_buffer::ArrayBufferAllocator;
use crate::include::v8_context::{Context, ContextScope, ExtensionConfiguration};
use crate::include::v8_isolate::{CreateParams, GarbageCollectionType, Isolate, IsolateScope};
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::include::v8_wasm::{CompiledWasmModule, OwnedBuffer};
use crate::lib::atomic::AtomicBaseTrue;
use crate::lib::chrono::{DurationI64Nano, DurationI64Ratio, steady_clock, time_point};
use crate::lib::compare::{CmpUnspecifiedParam, gt_strong_ordering_2};
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrArrayBufferAllocator, UniquePtrI8ArrayConst, UniquePtrU8ArrayU8,
    UniquePtrWasmSerializationTestBlockWasmCodeGenAtDeserializationTest,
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
    UniquePtrWasmSerializationUninitializedTestCompiledWasmModulesTransferTest, allocator, make_unique, weak_ptr,
};
use crate::lib::span::span;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::{VectorCanonicalTypeIndex, VectorCompiledWasmModule, VectorWasmFunction};
use crate::src::api::api::Utils;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::logging::{
    check, check_eq, check_eq_2, check_eq_3, check_not_null, check_null, cmp_eq_impl_8, cmp_eq_impl_i32_usize, fatal,
    v8_fatal,
};
use crate::src::base::macros::arraysize;
use crate::src::base::unique_array::{UniqueArray, unique_copy_of, unique_copy_of_2};
use crate::src::base::vector::{ConstVector, Vector, array_vector, vector_of_u8};
use crate::src::codegen::reloc_info::{RelocInfo, RelocInfoMode, RelocIterator, RelocIteratorBase};
use crate::src::execution::isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, HandleScope, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::heap::DisableConservativeStackScanningScopeForTesting;
use crate::src::objects::casting::cast;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::managed::CppGCManagedPtr;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::script::Script;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi};
use crate::src::trap_handler::handler_outside::G_IS_TRAP_HANDLER_ENABLED;
use crate::src::utils::version::Version;
use crate::src::wasm::canonical_types::{TypeCanonicalizer, get_type_canonicalizer};
use crate::src::wasm::compilation_environment::CompilationState;
use crate::src::wasm::value_type::{CanonicalTypeIndex, NO_SUPER_TYPE, TypeIndex, WASM_FUNC_REF};
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode, WasmCodeRefScope};
use crate::src::wasm::wasm_constants::I32_CODE;
use crate::src::wasm::wasm_engine::{WasmEngine, get_wasm_engine};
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
    cmp_eq_impl_canonical_type_index, cmp_eq_impl_execution_tier, cmp_eq_impl_i8_ptr, cmp_eq_impl_u32_atomic,
    cmp_eq_impl_wasm_detected_features,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_wasm_execution_test_base, get_type_id_wasm_uninitialized_test_base_with_wasm_trap_handler_mixin,
};
use crate::test_::unittests::heap::heap_utils::invoke_memory_reducing_major_gcs;
use crate::test_::unittests::test_utils::WithDefaultPlatformMixinVtable;
use crate::test_::unittests::wasm::wasm_runner::{WasmExecutionTestBase, WithWasmTrapHandlerMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, SuiteApiResolverWasmUninitializedTestBase, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTester {
    pub allocator: AccountingAllocator,
    pub zone: Zone,
    /// TODO(14179): Add tests for de/serializing modules with compile-time
    /// imports.
    pub compile_imports: CompileTimeImports,
    pub data: OwnedBuffer,
    pub wire_bytes: span<u8, *const u8>,
    pub serialized_bytes: span<u8, *const u8>,
    pub tier_up_quickly: FlagScope<i32>,
}

impl WasmSerializationTester {
    #[inline]
    pub unsafe fn construct(this: *mut Self, embedder_string: *const i8) {
        AccountingAllocator::construct(&raw mut (*this).allocator);
        Zone::construct(&raw mut (*this).zone, &raw mut (*this).allocator, c"WasmSerializationTester".as_ptr());
        CompileTimeImports::construct(&raw mut (*this).compile_imports);
        (*this).data = OwnedBuffer::new();
        (*this).wire_bytes = span::<u8, *const u8>::new();
        (*this).serialized_bytes = span::<u8, *const u8>::new();
        FlagScope::<i32>::construct(
            &raw mut (*this).tier_up_quickly,
            &raw mut (*V8_FLAGS.p()).wasm_tiering_budget,
            1000,
        );
        Self::set_up(this, embedder_string);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        while Isolate::in_context(WasmExecutionTestBase::current_isolate()) {
            Context::exit(Local::<Context>::arrow(&Isolate::get_current_context(
                WasmExecutionTestBase::current_isolate(),
            )));
        }
        FlagScope::<i32>::destroy(&raw mut (*this).tier_up_quickly);
        OwnedBuffer::destroy(&raw mut (*this).data);
        CompileTimeImports::destroy(&raw mut (*this).compile_imports);
        Zone::destroy(&raw mut (*this).zone);
        AccountingAllocator::destroy(&raw mut (*this).allocator);
    }
}

pub static FUNCTION_NAME: rt::Const<*const i8> = rt::Const::new(c"increment".as_ptr());

impl WasmSerializationTester {
    #[inline]
    pub unsafe fn build_wire_bytes(zone: *mut Zone, buffer: *mut ZoneBuffer) {
        let builder = Zone::make_zone::<WasmModuleBuilder>(zone, zone);
        let sigs = rt::room!(TestSignatures);
        // Generate 3 functions, and export the last one with the name "increment".
        let mut f = std::ptr::null_mut::<WasmFunctionBuilder>();
        for _ in 0..3i32 {
            f = WasmModuleBuilder::add_function(builder, TestSignatures::i_i());
            WasmFunctionBuilder::emit_code(
                f,
                initializer_list::<u8> {
                    __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_I32_CONST as u8, 1, EXPR_I32_ADD as u8, EXPR_END as u8]
                        as *const [u8; 6] as *const u8,
                    __size: 6,
                },
            );
        }
        WasmModuleBuilder::add_export(builder, basic_string_view::<i8, CharTraitsI8>::from_s(*FUNCTION_NAME.p()), f);
        WasmModuleBuilder::write_to(builder, buffer);
    }

    #[inline]
    pub unsafe fn clear_serialized_data(this: *mut Self) { (*this).serialized_bytes = span::<u8, *const u8>::new(); }

    #[inline]
    pub unsafe fn invalidate_version(this: *mut Self) {
        let slot = ((*this).serialized_bytes.data() as *mut u8).add(WasmSerializer::VERSION_HASH_OFFSET) as *mut u32;
        *slot = Version::hash().wrapping_add(1);
    }

    #[inline]
    pub unsafe fn invalidate_wire_bytes(this: *mut Self) {
        rt::memset((*this).wire_bytes.data() as *mut rt::c_void, 0i32, (*this).wire_bytes.size() / 2);
    }

    #[inline]
    pub unsafe fn deserialize(
        this: *mut Self,
        source_url: basic_string_view<i8, CharTraitsI8>,
    ) -> MaybeDirectHandle<WasmModuleObject> {
        // Create a separate copy because some tests want to deserialize multiple
        // times.
        rt::local!(wire_bytes_copy, UniqueArray<u8, *const u8>);
        {
            rt::temp!(t, UniqueArray<u8>);
            unique_copy_of::<u8, span<u8, *const u8>, span<u8, *const u8>>(t.p(), (*this).wire_bytes);
            UniqueArray::<u8, *const u8>::construct_2(wire_bytes_copy, t.live());
        }
        let _wire_bytes_copy = rt::guard(wire_bytes_copy);
        deserialize_native_module(
            WasmExecutionTestBase::current_i_isolate(),
            WasmEnabledFeatures::from_isolate(WasmExecutionTestBase::current_i_isolate()),
            vector_of_u8((*this).serialized_bytes),
            wire_bytes_copy,
            &raw const (*this).compile_imports,
            source_url,
        )
    }

    #[inline]
    pub unsafe fn deserialize_and_run(this: *mut Self) {
        rt::object!(thrower = ErrorThrower::construct(WasmExecutionTestBase::current_i_isolate(), rt::EMPTY.as_ptr()));
        let mut module_object = DirectHandle::<WasmModuleObject>::new();
        check!(
            Self::deserialize(this, basic_string_view::<i8, CharTraitsI8>::new()).to_handle(&raw mut module_object),
            c"Deserialize().ToHandle(&module_object)"
        );
        {
            rt::scoped!(
                CppGCManagedPtr<NativeModule>,
                native_module = WasmModuleObject::native_module(module_object.arrow().arrow().arrow())
            );
            let deserialized_module_wire_bytes =
                NativeModule::wire_bytes(CppGCManagedPtr::<NativeModule>::arrow(&raw mut native_module));
            check_eq_3!(
                deserialized_module_wire_bytes.size(),
                (*this).wire_bytes.size(),
                c"deserialized_module_wire_bytes.size() == wire_bytes_.size()"
            );
            check_eq!(
                rt::memcmp(
                    deserialized_module_wire_bytes.begin() as *const rt::c_void,
                    (*this).wire_bytes.data() as *const rt::c_void,
                    (*this).wire_bytes.size()
                ),
                0,
                c"memcmp(deserialized_module_wire_bytes.begin(), wire_bytes_.data(), wire_bytes_.size()) == 0"
            );
        }
        let instance = WasmEngine::sync_instantiate(
            get_wasm_engine(),
            WasmExecutionTestBase::current_i_isolate(),
            thrower,
            module_object,
            MaybeDirectHandle::<JSReceiver>::from_direct_handle(DirectHandle::<JSReceiver>::null()),
            MaybeDirectHandle::<Map>::new(),
        )
        .to_handle_checked();
        let mut params: [DirectHandle<Object>; 1] = [DirectHandle::<Object>::from_direct_handle_smi(
            direct_handle_tagged::<TaggedSmi, Smi>(Smi::from_int(41), WasmExecutionTestBase::current_i_isolate()),
        )];
        let result = call_wasm_function_for_testing(
            WasmExecutionTestBase::current_i_isolate(),
            instance,
            *FUNCTION_NAME.p(),
            array_vector::<DirectHandle<Object>, 1>(&raw mut params).to_object_direct_handle_vector(),
            std::ptr::null_mut::<UniquePtrI8ArrayConst>(),
        );
        check_eq!(42, result, c"42 == result");
    }

    #[inline]
    pub unsafe fn collect_garbage(this: *mut Self) {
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
    pub unsafe fn wire_bytes(this: *const Self) -> span<u8, *const u8> { (*this).wire_bytes }

    #[inline]
    pub unsafe fn make_compile_time_imports(ret: *mut CompileTimeImports, this: *mut Self) {
        CompileTimeImports::construct(ret);
    }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { &raw mut (*this).zone }

    #[inline]
    pub unsafe fn set_up(this: *mut Self, embedder_string: *const i8) {
        WasmExecutionTestBase::init_isolate_once();
        let mut buffer = ZoneBuffer::new(&raw mut (*this).zone, ZoneBuffer::INITIAL_SIZE);
        Self::build_wire_bytes(Self::zone(this), &raw mut buffer);
        rt::object!(create_params = CreateParams::construct());
        (*create_params).array_buffer_allocator =
            isolate::Isolate::array_buffer_allocator(WasmExecutionTestBase::current_i_isolate());
        let serialization_v8_isolate = Isolate::make(create_params);
        let serialization_isolate = serialization_v8_isolate as *mut isolate::Isolate;
        rt::object!(thrower = ErrorThrower::construct(serialization_isolate, rt::EMPTY.as_ptr()));
        // Keep a weak pointer so we can check that the native module dies after
        // serialization (when the isolate is disposed).
        rt::scoped!(weak_ptr<NativeModule>, weak_native_module = weak_ptr::<NativeModule>::new());
        {
            let _isolate_scope = rt::scoped(IsolateScope::new(serialization_v8_isolate));
            let _scope = rt::scoped(HandleScope::new(serialization_isolate));
            let serialization_context = Context::make(
                serialization_v8_isolate,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            Context::enter(Local::<Context>::arrow(&raw const serialization_context));
            let maybe_module_object: MaybeDirectHandle<WasmModuleObject> = {
                rt::temp!(t, CompileTimeImports);
                rt::temp!(t_3, UniqueArray<u8>);
                rt::temp!(t_2, UniqueArray<u8, *const u8>);
                WasmEngine::sync_compile(
                    get_wasm_engine(),
                    serialization_isolate,
                    WasmEnabledFeatures::from_isolate(serialization_isolate),
                    {
                        Self::make_compile_time_imports(t.p(), this);
                        t.live()
                    },
                    thrower,
                    {
                        UniqueArray::<u8, *const u8>::construct_2(t_2.p(), {
                            unique_copy_of_2::<u8, *const ZoneBuffer, ZoneBuffer>(t_3.p(), &raw const buffer);
                            t_3.live()
                        });
                        t_2.live()
                    },
                    basic_string_view::<i8, CharTraitsI8>::new(),
                    MaybeDirectHandle::<Map>::new(),
                )
            };
            let module_object = maybe_module_object.to_handle_checked();
            weak_ptr::<NativeModule>::assign(
                &raw mut weak_native_module,
                rt::scoped(CppGCManagedPtr::<NativeModule>::as_shared_ptr_2(
                    &mut rt::scoped(WasmModuleObject::native_module(module_object.arrow().arrow().arrow())).0,
                ))
                .0,
            );
            // Check that the native module exists at this point.
            rt::check!(
                rt::scoped(weak_ptr::<NativeModule>::lock(&raw const weak_native_module)).0.to_bool(),
                v8_fatal,
                c"weak_native_module.lock()"
            );
            let v8_module_obj = Utils::to_local_js_object(cast::<
                DirectHandle<WasmModuleObject>,
                DirectHandle<JSObject>,
                JSObject,
                WasmModuleObject,
            >(module_object));
            check!(
                Value::is_wasm_module_object(
                    Local::<v8_object::Object>::arrow(&raw const v8_module_obj) as *const Value
                ),
                c"v8_module_obj->IsWasmModuleObject()"
            );
            let v8_module_object = v8_module_obj.as_wasm_module_object();
            rt::object!(
                CompiledWasmModule,
                compiled_module = v8_wasm::WasmModuleObject::get_compiled_module(
                    Local::<v8_wasm::WasmModuleObject>::arrow(&raw const v8_module_object)
                )
            );
            let uncompiled_bytes = CompiledWasmModule::get_wire_bytes_ref(compiled_module);
            let bytes_copy = Zone::allocate_array_2::<u8>(Self::zone(this), uncompiled_bytes.size());
            rt::memcpy(
                bytes_copy as *mut rt::c_void,
                uncompiled_bytes.data() as *const rt::c_void,
                uncompiled_bytes.size(),
            );
            (*this).wire_bytes = span::<u8, *const u8>::with_first_ptr_2(bytes_copy, uncompiled_bytes.size());
            // Run the code until tier-up (of the single function) was observed.
            let instance = WasmEngine::sync_instantiate(
                get_wasm_engine(),
                serialization_isolate,
                thrower,
                module_object,
                MaybeDirectHandle::<JSReceiver>::new(),
                MaybeDirectHandle::<Map>::new(),
            )
            .to_handle_checked();
            check!(OwnedBuffer::empty(&raw const (*this).data), c"data_.empty()");
            while OwnedBuffer::empty(&raw const (*this).data) {
                call_wasm_function_for_testing(
                    serialization_isolate,
                    instance,
                    *FUNCTION_NAME.p(),
                    ConstVector::<DirectHandle<Object>>::new(),
                    std::ptr::null_mut::<UniquePtrI8ArrayConst>(),
                );
                let _embedder = rt::scoped(ScopedVersionEmbedderString::new(embedder_string));
                {
                    rt::temp!(t, OwnedBuffer);
                    CompiledWasmModule::serialize(t.p(), compiled_module);
                    OwnedBuffer::assign_move(&raw mut (*this).data, t.live());
                }
            }
            check!(!OwnedBuffer::empty(&raw const (*this).data), c"!data_.empty()");
        }
        // Dispose of serialization isolate to destroy the reference to the
        // NativeModule, which removes it from the module cache in the wasm engine
        // and forces de-serialization in the new isolate.
        Isolate::dispose(serialization_v8_isolate);
        // Busy-wait for the NativeModule to really die. Background threads might
        // temporarily keep it alive (happens very rarely, see
        // https://crbug.com/v8/10148).
        while rt::scoped(weak_ptr::<NativeModule>::lock(&raw const weak_native_module)).0.to_bool() {}
        (*this).serialized_bytes = OwnedBuffer::as_span(&raw const (*this).data);
        let _new_scope = rt::scoped(v8_local_handle::HandleScope::new(WasmExecutionTestBase::current_isolate()));
        let deserialization_context = Context::make(
            WasmExecutionTestBase::current_isolate(),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        Context::enter(Local::<Context>::arrow(&raw const deserialization_context));
    }
}

impl rt::Destroy for WasmSerializationTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmSerializationTester) { WasmSerializationTester::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTestDeserializeValidModuleTest {
    pub base: WasmExecutionTestBase,
}

impl WasmSerializationTestDeserializeValidModuleTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(test = WasmSerializationTester::construct(Version::get_embedder()));
        {
            let _scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::current_i_isolate()));
            WasmSerializationTester::deserialize_and_run(test);
        }
        WasmSerializationTester::collect_garbage(test);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmSerializationTestDeserializeValidModuleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmSerializationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DeserializeValidModule".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    236,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                236,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                236,
            ),
            UniquePtrWasmSerializationTestDeserializeValidModuleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmSerializationTestDeserializeValidModuleTest>>(TestFactoryImplVtable::<WasmSerializationTestDeserializeValidModuleTest>::new_wasm_serialization_test_deserialize_valid_module_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSerializationTestDeserializeValidModuleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_SERIALIZATION_TEST_DESERIALIZE_VALID_MODULE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: WasmSerializationTestDeserializeValidModuleTestVtable {
        destroy: WasmSerializationTestDeserializeValidModuleTest::destroy,
        delete: |p0| unsafe {
            WasmSerializationTestDeserializeValidModuleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmSerializationTestDeserializeValidModuleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTestDeserializeWithSourceUrlTest {
    pub base: WasmExecutionTestBase,
}

impl WasmSerializationTestDeserializeWithSourceUrlTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(test = WasmSerializationTester::construct(Version::get_embedder()));
        {
            let _scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::current_i_isolate()));
            rt::object!(
                basic_string<i8>,
                url = <basic_string<i8>>::construct_with_s(
                    c"http://example.com/example.wasm".as_ptr(),
                    rt::zeroed!(allocator<i8>)
                )
            );
            let mut module_object = DirectHandle::<WasmModuleObject>::new();
            check!(
                WasmSerializationTester::deserialize(test, <basic_string<i8>>::to_string_view(url))
                    .to_handle(&raw mut module_object),
                c"test.Deserialize(url).ToHandle(&module_object)"
            );
            let url_str = cast::<TaggedObject, Tagged<String>, String, Object>(Script::name(
                WasmModuleObject::script(module_object.arrow().arrow().arrow()).arrow(),
            ));
            let _cmp = cmp_eq_impl_i8_ptr(
                url,
                rt::scoped(String::to_c_string(url_str.arrow(), std::ptr::null_mut::<usize>())).0.get(),
            );
            rt::check!(_cmp, v8_fatal, c"url == url_str->ToCString().get()");
        }
        WasmSerializationTester::collect_garbage(test);
    }
}

pub static WASM_SERIALIZATION_TEST_DESERIALIZE_WITH_SOURCE_URL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_serialization_test_deserialize_with_source_url_test_test_info() {
    *WASM_SERIALIZATION_TEST_DESERIALIZE_WITH_SOURCE_URL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmSerializationTestDeserializeWithSourceUrlTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmSerializationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DeserializeWithSourceUrl".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    245,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                245,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                245,
            ),
            UniquePtrWasmSerializationTestDeserializeWithSourceUrlTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmSerializationTestDeserializeWithSourceUrlTest>>(TestFactoryImplVtable::<WasmSerializationTestDeserializeWithSourceUrlTest>::new_wasm_serialization_test_deserialize_with_source_url_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSerializationTestDeserializeWithSourceUrlTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_SERIALIZATION_TEST_DESERIALIZE_WITH_SOURCE_URL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: WasmSerializationTestDeserializeWithSourceUrlTestVtable {
        destroy: WasmSerializationTestDeserializeWithSourceUrlTest::destroy,
        delete: |p0| unsafe {
            WasmSerializationTestDeserializeWithSourceUrlTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmSerializationTestDeserializeWithSourceUrlTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTestDeserializeMismatchingVersionTest {
    pub base: WasmExecutionTestBase,
}

impl WasmSerializationTestDeserializeMismatchingVersionTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(test = WasmSerializationTester::construct(Version::get_embedder()));
        {
            let _scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::current_i_isolate()));
            WasmSerializationTester::invalidate_version(test);
            check!(
                WasmSerializationTester::deserialize(test, basic_string_view::<i8, CharTraitsI8>::new()).is_null(),
                c"test.Deserialize().is_null()"
            );
        }
        WasmSerializationTester::collect_garbage(test);
    }
}

pub static WASM_SERIALIZATION_TEST_DESERIALIZE_MISMATCHING_VERSION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_serialization_test_deserialize_mismatching_version_test_test_info() {
    *WASM_SERIALIZATION_TEST_DESERIALIZE_MISMATCHING_VERSION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmSerializationTestDeserializeMismatchingVersionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmSerializationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DeserializeMismatchingVersion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    258,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                258,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                258,
            ),
            UniquePtrWasmSerializationTestDeserializeMismatchingVersionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmSerializationTestDeserializeMismatchingVersionTest>>(TestFactoryImplVtable::<WasmSerializationTestDeserializeMismatchingVersionTest>::new_wasm_serialization_test_deserialize_mismatching_version_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSerializationTestDeserializeMismatchingVersionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_SERIALIZATION_TEST_DESERIALIZE_MISMATCHING_VERSION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: WasmSerializationTestDeserializeMismatchingVersionTestVtable {
        destroy: WasmSerializationTestDeserializeMismatchingVersionTest::destroy,
        delete: |p0| unsafe {
            WasmSerializationTestDeserializeMismatchingVersionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmSerializationTestDeserializeMismatchingVersionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTestDeserializeEmbedderStringTest {
    pub base: WasmExecutionTestBase,
}

impl WasmSerializationTestDeserializeEmbedderStringTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::object!(test = WasmSerializationTester::construct(rt::EMPTY.as_ptr()));
            {
                let _scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::current_i_isolate()));
                let _embedder = rt::scoped(ScopedVersionEmbedderString::new(rt::EMPTY.as_ptr()));
                check!(
                    !WasmSerializationTester::deserialize(test, basic_string_view::<i8, CharTraitsI8>::new()).is_null(),
                    c"!test.Deserialize().is_null()"
                );
                let _mismatching_embedder = rt::scoped(ScopedVersionEmbedderString::new(c"-test".as_ptr()));
                check!(
                    WasmSerializationTester::deserialize(test, basic_string_view::<i8, CharTraitsI8>::new()).is_null(),
                    c"test.Deserialize().is_null()"
                );
            }
            WasmSerializationTester::collect_garbage(test);
        }
        {
            rt::object!(test = WasmSerializationTester::construct(c"-test".as_ptr()));
            {
                let _scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::current_i_isolate()));
                let _embedder = rt::scoped(ScopedVersionEmbedderString::new(c"-test".as_ptr()));
                check!(
                    !WasmSerializationTester::deserialize(test, basic_string_view::<i8, CharTraitsI8>::new()).is_null(),
                    c"!test.Deserialize().is_null()"
                );
                let _mismatching_embedder = rt::scoped(ScopedVersionEmbedderString::new(c"-test.2".as_ptr()));
                check!(
                    WasmSerializationTester::deserialize(test, basic_string_view::<i8, CharTraitsI8>::new()).is_null(),
                    c"test.Deserialize().is_null()"
                );
            }
            WasmSerializationTester::collect_garbage(test);
        }
    }
}

pub static WASM_SERIALIZATION_TEST_DESERIALIZE_EMBEDDER_STRING_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_serialization_test_deserialize_embedder_string_test_test_info() {
    *WASM_SERIALIZATION_TEST_DESERIALIZE_EMBEDDER_STRING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmSerializationTestDeserializeEmbedderStringTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmSerializationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DeserializeEmbedderString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    268,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                268,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                268,
            ),
            UniquePtrWasmSerializationTestDeserializeEmbedderStringTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmSerializationTestDeserializeEmbedderStringTest>>(TestFactoryImplVtable::<WasmSerializationTestDeserializeEmbedderStringTest>::new_wasm_serialization_test_deserialize_embedder_string_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSerializationTestDeserializeEmbedderStringTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_SERIALIZATION_TEST_DESERIALIZE_EMBEDDER_STRING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: WasmSerializationTestDeserializeEmbedderStringTestVtable {
        destroy: WasmSerializationTestDeserializeEmbedderStringTest::destroy,
        delete: |p0| unsafe {
            WasmSerializationTestDeserializeEmbedderStringTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmSerializationTestDeserializeEmbedderStringTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTestDeserializeNoSerializedDataTest {
    pub base: WasmExecutionTestBase,
}

impl WasmSerializationTestDeserializeNoSerializedDataTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(test = WasmSerializationTester::construct(Version::get_embedder()));
        {
            let _scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::current_i_isolate()));
            WasmSerializationTester::clear_serialized_data(test);
            check!(
                WasmSerializationTester::deserialize(test, basic_string_view::<i8, CharTraitsI8>::new()).is_null(),
                c"test.Deserialize().is_null()"
            );
        }
        WasmSerializationTester::collect_garbage(test);
    }
}

pub static WASM_SERIALIZATION_TEST_DESERIALIZE_NO_SERIALIZED_DATA_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_serialization_test_deserialize_no_serialized_data_test_test_info() {
    *WASM_SERIALIZATION_TEST_DESERIALIZE_NO_SERIALIZED_DATA_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmSerializationTestDeserializeNoSerializedDataTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmSerializationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DeserializeNoSerializedData".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    294,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                294,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                294,
            ),
            UniquePtrWasmSerializationTestDeserializeNoSerializedDataTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmSerializationTestDeserializeNoSerializedDataTest>>(TestFactoryImplVtable::<WasmSerializationTestDeserializeNoSerializedDataTest>::new_wasm_serialization_test_deserialize_no_serialized_data_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSerializationTestDeserializeNoSerializedDataTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_SERIALIZATION_TEST_DESERIALIZE_NO_SERIALIZED_DATA_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: WasmSerializationTestDeserializeNoSerializedDataTestVtable {
        destroy: WasmSerializationTestDeserializeNoSerializedDataTest::destroy,
        delete: |p0| unsafe {
            WasmSerializationTestDeserializeNoSerializedDataTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmSerializationTestDeserializeNoSerializedDataTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTestDeserializeWireBytesAndSerializedDataInvalidTest {
    pub base: WasmExecutionTestBase,
}

impl WasmSerializationTestDeserializeWireBytesAndSerializedDataInvalidTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(test = WasmSerializationTester::construct(Version::get_embedder()));
        {
            let _scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::current_i_isolate()));
            WasmSerializationTester::invalidate_version(test);
            WasmSerializationTester::invalidate_wire_bytes(test);
            check!(
                WasmSerializationTester::deserialize(test, basic_string_view::<i8, CharTraitsI8>::new()).is_null(),
                c"test.Deserialize().is_null()"
            );
        }
        WasmSerializationTester::collect_garbage(test);
    }
}

pub static WASM_SERIALIZATION_TEST_DESERIALIZE_WIRE_BYTES_AND_SERIALIZED_DATA_INVALID_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_wasm_serialization_test_deserialize_wire_bytes_and_serialized_data_invalid_test_test_info() {
    *WASM_SERIALIZATION_TEST_DESERIALIZE_WIRE_BYTES_AND_SERIALIZED_DATA_INVALID_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmSerializationTestDeserializeWireBytesAndSerializedDataInvalidTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmSerializationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DeserializeWireBytesAndSerializedDataInvalid".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    304,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                304,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                304,
            ),
            UniquePtrWasmSerializationTestDeserializeWireBytesAndSerializedDataInvalidTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmSerializationTestDeserializeWireBytesAndSerializedDataInvalidTest>>(TestFactoryImplVtable::<WasmSerializationTestDeserializeWireBytesAndSerializedDataInvalidTest>::new_wasm_serialization_test_deserialize_wire_bytes_and_serialized_data_invalid_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSerializationTestDeserializeWireBytesAndSerializedDataInvalidTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_SERIALIZATION_TEST_DESERIALIZE_WIRE_BYTES_AND_SERIALIZED_DATA_INVALID_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: WasmSerializationTestDeserializeWireBytesAndSerializedDataInvalidTestVtable {
        destroy: WasmSerializationTestDeserializeWireBytesAndSerializedDataInvalidTest::destroy,
        delete: |p0| unsafe {
            WasmSerializationTestDeserializeWireBytesAndSerializedDataInvalidTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmSerializationTestDeserializeWireBytesAndSerializedDataInvalidTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn false_(context: Local<Context>, source: Local<v8_primitive::String>) -> bool { false }

pub unsafe fn false_plain(p0: usize, p1: usize) -> bool { false_(rt::same_bytes(p0), rt::same_bytes(p1)) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTestBlockWasmCodeGenAtDeserializationTest {
    pub base: WasmExecutionTestBase,
}

impl WasmSerializationTestBlockWasmCodeGenAtDeserializationTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(test = WasmSerializationTester::construct(Version::get_embedder()));
        {
            let _scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::current_i_isolate()));
            Isolate::set_allow_wasm_code_generation_callback(
                WasmExecutionTestBase::current_isolate(),
                Some(false_plain),
            );
            check!(
                WasmSerializationTester::deserialize(test, basic_string_view::<i8, CharTraitsI8>::new()).is_null(),
                c"test.Deserialize().is_null()"
            );
        }
        WasmSerializationTester::collect_garbage(test);
    }
}

pub static WASM_SERIALIZATION_TEST_BLOCK_WASM_CODE_GEN_AT_DESERIALIZATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_serialization_test_block_wasm_code_gen_at_deserialization_test_test_info() {
    *WASM_SERIALIZATION_TEST_BLOCK_WASM_CODE_GEN_AT_DESERIALIZATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmSerializationTestBlockWasmCodeGenAtDeserializationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmSerializationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BlockWasmCodeGenAtDeserialization".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    319,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                319,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                319,
            ),
            UniquePtrWasmSerializationTestBlockWasmCodeGenAtDeserializationTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<WasmSerializationTestBlockWasmCodeGenAtDeserializationTest>,
                >(TestFactoryImplVtable::<
                    WasmSerializationTestBlockWasmCodeGenAtDeserializationTest,
                >::new_wasm_serialization_test_block_wasm_code_gen_at_deserialization_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSerializationTestBlockWasmCodeGenAtDeserializationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_SERIALIZATION_TEST_BLOCK_WASM_CODE_GEN_AT_DESERIALIZATION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: WasmSerializationTestBlockWasmCodeGenAtDeserializationTestVtable {
        destroy: WasmSerializationTestBlockWasmCodeGenAtDeserializationTest::destroy,
        delete: |p0| unsafe {
            WasmSerializationTestBlockWasmCodeGenAtDeserializationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmSerializationTestBlockWasmCodeGenAtDeserializationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationUninitializedTestCompiledWasmModulesTransferTest {
    pub base: WithWasmTrapHandlerMixin<WithDefaultPlatformMixinVtable<Test>>,
}

impl WasmSerializationUninitializedTestCompiledWasmModulesTransferTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(allocator, c"TestBody".as_ptr()));
        let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE);
        WasmSerializationTester::build_wire_bytes(zone, &raw mut buffer);
        rt::scoped!(
            UniquePtrArrayBufferAllocator,
            array_buffer_allocator =
                UniquePtrArrayBufferAllocator::with_p(ArrayBufferAllocator::new_default_allocator())
        );
        rt::object!(create_params = CreateParams::construct());
        (*create_params).array_buffer_allocator = array_buffer_allocator.get();
        let from_isolate = Isolate::make(create_params);
        rt::scoped!(VectorCompiledWasmModule, store = VectorCompiledWasmModule::new());
        rt::scoped!(CppGCManagedPtr<NativeModule>, original_native_module = CppGCManagedPtr::<NativeModule>::new());
        {
            let _isolate_scope = rt::scoped(IsolateScope::new(from_isolate));
            let _scope = rt::scoped(v8_local_handle::HandleScope::new(from_isolate));
            let env = Context::make(
                from_isolate,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            rt::object!(context_scope = ContextScope::construct(env));
            let from_i_isolate = from_isolate as *mut isolate::Isolate;
            rt::object!(thrower = ErrorThrower::construct(from_i_isolate, c"TestCompiledWasmModulesTransfer".as_ptr()));
            let maybe_module_object: MaybeDirectHandle<WasmModuleObject> = {
                rt::temp!(t, CompileTimeImports);
                rt::temp!(t_3, UniqueArray<u8>);
                rt::temp!(t_2, UniqueArray<u8, *const u8>);
                WasmEngine::sync_compile(
                    get_wasm_engine(),
                    from_i_isolate,
                    WasmEnabledFeatures::from_isolate(from_i_isolate),
                    {
                        CompileTimeImports::construct(t.p());
                        t.live()
                    },
                    thrower,
                    {
                        UniqueArray::<u8, *const u8>::construct_2(t_2.p(), {
                            unique_copy_of_2::<u8, *const ZoneBuffer, ZoneBuffer>(t_3.p(), &raw const buffer);
                            t_3.live()
                        });
                        t_2.live()
                    },
                    basic_string_view::<i8, CharTraitsI8>::new(),
                    MaybeDirectHandle::<Map>::new(),
                )
            };
            let module_object = maybe_module_object.to_handle_checked();
            let v8_module = Local::<v8_wasm::WasmModuleObject>::cast_object(Utils::to_local_js_object(cast::<
                DirectHandle<WasmModuleObject>,
                DirectHandle<JSObject>,
                JSObject,
                WasmModuleObject,
            >(
                module_object
            )));
            {
                rt::temp!(t, CompiledWasmModule);
                v8_wasm::WasmModuleObject::get_compiled_module(
                    t.p(),
                    Local::<v8_wasm::WasmModuleObject>::arrow(&raw const v8_module),
                );
                VectorCompiledWasmModule::push_back_move_move_3(&raw mut store, t.live());
            }
            CppGCManagedPtr::<NativeModule>::assign_move(
                &raw mut original_native_module,
                &mut rt::scoped(WasmModuleObject::native_module(module_object.arrow().arrow().arrow())).0,
            );
        }
        let to_isolate = Isolate::make(create_params);
        {
            let _isolate_scope = rt::scoped(IsolateScope::new(to_isolate));
            let _scope = rt::scoped(v8_local_handle::HandleScope::new(to_isolate));
            let env = Context::make(
                to_isolate,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            rt::object!(context_scope = ContextScope::construct(env));
            let mut transferred_module = v8_wasm::WasmModuleObject::from_compiled_module(
                to_isolate,
                VectorCompiledWasmModule::index(&raw mut store, 0),
            );
            check!(!transferred_module.is_empty(), c"!transferred_module.IsEmpty()");
            let module_object =
                cast::<DirectHandle<JSReceiver>, DirectHandle<WasmModuleObject>, WasmModuleObject, JSReceiver>(
                    Utils::open_direct_handle_object(Local::<v8_wasm::WasmModuleObject>::deref(&MaybeLocal::<
                        v8_wasm::WasmModuleObject,
                    >::to_local_checked(
                        &raw mut transferred_module,
                    )) as *const v8_object::Object),
                );
            rt::scoped!(
                CppGCManagedPtr<NativeModule>,
                transferred_native_module = WasmModuleObject::native_module(module_object.arrow().arrow().arrow())
            );
            let _cmp = cmp_eq_impl_8::<CppGCManagedPtr<NativeModule>, CppGCManagedPtr<NativeModule>>(
                &raw const original_native_module,
                transferred_native_module,
            );
            rt::check!(_cmp, v8_fatal, c"original_native_module == transferred_native_module");
        }
        Isolate::dispose(to_isolate);
        CppGCManagedPtr::<NativeModule>::reset(&raw mut original_native_module);
        Isolate::dispose(from_isolate);
    }
}

pub static WASM_SERIALIZATION_UNINITIALIZED_TEST_COMPILED_WASM_MODULES_TRANSFER_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_wasm_serialization_uninitialized_test_compiled_wasm_modules_transfer_test_test_info() {
    *WASM_SERIALIZATION_UNINITIALIZED_TEST_COMPILED_WASM_MODULES_TRANSFER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmSerializationUninitializedTestCompiledWasmModulesTransferTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"WasmSerializationUninitializedTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"CompiledWasmModulesTransfer".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    330,
                );
                t_2.live()
            },
            get_type_id_wasm_uninitialized_test_base_with_wasm_trap_handler_mixin(),
            SuiteApiResolverWasmUninitializedTestBase::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                330,
            ),
            SuiteApiResolverWasmUninitializedTestBase::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                330,
            ),
            UniquePtrWasmSerializationUninitializedTestCompiledWasmModulesTransferTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmSerializationUninitializedTestCompiledWasmModulesTransferTest>>(TestFactoryImplVtable::<WasmSerializationUninitializedTestCompiledWasmModulesTransferTest>::new_wasm_serialization_uninitialized_test_compiled_wasm_modules_transfer_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSerializationUninitializedTestCompiledWasmModulesTransferTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithWasmTrapHandlerMixin::<WithDefaultPlatformMixinVtable<Test>>::construct(
            this as *mut WithWasmTrapHandlerMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const WASM_SERIALIZATION_UNINITIALIZED_TEST_COMPILED_WASM_MODULES_TRANSFER_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithWasmTrapHandlerMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(
            this as *mut WithWasmTrapHandlerMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
    }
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
    type_info: std::ptr::null(),
    slots: WasmSerializationUninitializedTestCompiledWasmModulesTransferTestVtable {
        destroy: WasmSerializationUninitializedTestCompiledWasmModulesTransferTest::destroy,
        delete: |p0| unsafe {
            WasmSerializationUninitializedTestCompiledWasmModulesTransferTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmSerializationUninitializedTestCompiledWasmModulesTransferTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTestTierDownAfterDeserializationTest {
    pub base: WasmExecutionTestBase,
}

impl WasmSerializationTestTierDownAfterDeserializationTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(test = WasmSerializationTester::construct(Version::get_embedder()));
        let isolate = WasmExecutionTestBase::current_i_isolate();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut module_object = DirectHandle::<WasmModuleObject>::new();
        check!(
            WasmSerializationTester::deserialize(test, basic_string_view::<i8, CharTraitsI8>::new())
                .to_handle(&raw mut module_object),
            c"test.Deserialize().ToHandle(&module_object)"
        );
        rt::scoped!(
            CppGCManagedPtr<NativeModule>,
            native_module = WasmModuleObject::native_module(module_object.arrow().arrow().arrow())
        );
        let _cmp = cmp_eq_impl_i32_usize(
            3,
            VectorWasmFunction::size(
                &raw const (*NativeModule::module(CppGCManagedPtr::<NativeModule>::arrow(&raw mut native_module)))
                    .functions,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"3 == native_module->module()->functions.size()");
        rt::object!(code_ref_scope = WasmCodeRefScope::construct());
        // The deserialized code must be TurboFan (we wait for tier-up before
        // serializing).
        let turbofan_code = NativeModule::get_code(CppGCManagedPtr::<NativeModule>::arrow(&raw mut native_module), 2);
        check_not_null!(turbofan_code, c"(turbofan_code) != nullptr");
        let _cmp = cmp_eq_impl_execution_tier(ExecutionTier::Turbofan, WasmCode::tier(turbofan_code));
        rt::check!(_cmp, v8_fatal, c"ExecutionTier::kTurbofan == turbofan_code->tier()");
        WasmEngine::enter_debugging_for_isolate(get_wasm_engine(), isolate);
        // Entering debugging should delete all code, so that debug code gets compiled
        // lazily.
        check_null!(
            NativeModule::get_code(CppGCManagedPtr::<NativeModule>::arrow(&raw mut native_module), 0),
            c"(native_module->GetCode(0)) == nullptr"
        );
    }
}

pub static WASM_SERIALIZATION_TEST_TIER_DOWN_AFTER_DESERIALIZATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_serialization_test_tier_down_after_deserialization_test_test_info() {
    *WASM_SERIALIZATION_TEST_TIER_DOWN_AFTER_DESERIALIZATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmSerializationTestTierDownAfterDeserializationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmSerializationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TierDownAfterDeserialization".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    388,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                388,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                388,
            ),
            UniquePtrWasmSerializationTestTierDownAfterDeserializationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmSerializationTestTierDownAfterDeserializationTest>>(TestFactoryImplVtable::<WasmSerializationTestTierDownAfterDeserializationTest>::new_wasm_serialization_test_tier_down_after_deserialization_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSerializationTestTierDownAfterDeserializationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_SERIALIZATION_TEST_TIER_DOWN_AFTER_DESERIALIZATION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: WasmSerializationTestTierDownAfterDeserializationTestVtable {
        destroy: WasmSerializationTestTierDownAfterDeserializationTest::destroy,
        delete: |p0| unsafe {
            WasmSerializationTestTierDownAfterDeserializationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmSerializationTestTierDownAfterDeserializationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTestSerializeLiftoffModuleFailsTest {
    pub base: WasmExecutionTestBase,
}

impl WasmSerializationTestSerializeLiftoffModuleFailsTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Make sure that no function is tiered up to TurboFan.
        if !(*V8_FLAGS.p()).liftoff.to_bool() {
            return;
        }
        rt::object!(no_tier_up = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_tier_up, false));
        rt::object!(allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(allocator, c"test_zone".as_ptr()));
        WasmExecutionTestBase::init_isolate_once();
        let isolate = WasmExecutionTestBase::current_i_isolate();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut wire_bytes_buffer = ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE);
        WasmSerializationTester::build_wire_bytes(zone, &raw mut wire_bytes_buffer);
        rt::object!(thrower = ErrorThrower::construct(isolate, c"Test".as_ptr()));
        let maybe_module_object: MaybeDirectHandle<WasmModuleObject> = {
            rt::temp!(t, CompileTimeImports);
            rt::temp!(t_3, UniqueArray<u8>);
            rt::temp!(t_2, UniqueArray<u8, *const u8>);
            WasmEngine::sync_compile(
                get_wasm_engine(),
                isolate,
                WasmEnabledFeatures::from_isolate(isolate),
                {
                    CompileTimeImports::construct(t.p());
                    t.live()
                },
                thrower,
                {
                    UniqueArray::<u8, *const u8>::construct_2(t_2.p(), {
                        unique_copy_of_2::<u8, *const ZoneBuffer, ZoneBuffer>(t_3.p(), &raw const wire_bytes_buffer);
                        t_3.live()
                    });
                    t_2.live()
                },
                basic_string_view::<i8, CharTraitsI8>::new(),
                MaybeDirectHandle::<Map>::new(),
            )
        };
        let module_object = maybe_module_object.to_handle_checked();
        rt::scoped!(
            CppGCManagedPtr<NativeModule>,
            native_module = WasmModuleObject::native_module(module_object.arrow().arrow().arrow())
        );
        rt::object!(
            wasm_serializer = WasmSerializer::construct(CppGCManagedPtr::<NativeModule>::raw(&raw mut native_module))
        );
        let buffer_size = WasmSerializer::get_serialized_native_module_size(wasm_serializer);
        rt::scoped!(
            UniquePtrU8ArrayU8,
            buffer = UniquePtrU8ArrayU8::with_ptr(rt::operator_new(rt::array_size::<u8>(buffer_size, 0)) as *mut u8)
        );
        // Serialization is expected to fail if there is no TurboFan function to
        // serialize.
        check!(
            !WasmSerializer::serialize_native_module(
                wasm_serializer,
                Vector::<u8>::with_data(buffer.get(), buffer_size)
            ),
            c"!wasm_serializer.SerializeNativeModule({buffer.get(), buffer_size})"
        );
    }
}

pub static WASM_SERIALIZATION_TEST_SERIALIZE_LIFTOFF_MODULE_FAILS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_serialization_test_serialize_liftoff_module_fails_test_test_info() {
    *WASM_SERIALIZATION_TEST_SERIALIZE_LIFTOFF_MODULE_FAILS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmSerializationTestSerializeLiftoffModuleFailsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmSerializationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SerializeLiftoffModuleFails".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    413,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                413,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                413,
            ),
            UniquePtrWasmSerializationTestSerializeLiftoffModuleFailsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmSerializationTestSerializeLiftoffModuleFailsTest>>(TestFactoryImplVtable::<WasmSerializationTestSerializeLiftoffModuleFailsTest>::new_wasm_serialization_test_serialize_liftoff_module_fails_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSerializationTestSerializeLiftoffModuleFailsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_SERIALIZATION_TEST_SERIALIZE_LIFTOFF_MODULE_FAILS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: WasmSerializationTestSerializeLiftoffModuleFailsTestVtable {
        destroy: WasmSerializationTestSerializeLiftoffModuleFailsTest::destroy,
        delete: |p0| unsafe {
            WasmSerializationTestSerializeLiftoffModuleFailsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmSerializationTestSerializeLiftoffModuleFailsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTestSerializeTieringBudgetTest {
    pub base: WasmExecutionTestBase,
}

impl WasmSerializationTestSerializeTieringBudgetTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(test = WasmSerializationTester::construct(Version::get_embedder()));
        let isolate = WasmExecutionTestBase::current_i_isolate();
        rt::scoped!(OwnedBuffer, serialized_bytes = OwnedBuffer::new());
        let mut mock_budget: [u32; 3] = [1, 2, 3];
        {
            let _scope = rt::scoped(HandleScope::new(isolate));
            let mut module_object = DirectHandle::<WasmModuleObject>::new();
            check!(
                WasmSerializationTester::deserialize(test, basic_string_view::<i8, CharTraitsI8>::new())
                    .to_handle(&raw mut module_object),
                c"test.Deserialize().ToHandle(&module_object)"
            );
            rt::scoped!(
                CppGCManagedPtr<NativeModule>,
                native_module = WasmModuleObject::native_module(module_object.arrow().arrow().arrow())
            );
            rt::memcpy_inline(
                NativeModule::tiering_budget_array(CppGCManagedPtr::<NativeModule>::arrow(&raw mut native_module))
                    as *mut rt::c_void,
                &raw mut mock_budget as *const rt::c_void,
                rt::len(&raw const mock_budget) * size_of::<u32>(),
            );
            let v8_module_obj = Utils::to_local_js_object(cast::<
                DirectHandle<WasmModuleObject>,
                DirectHandle<JSObject>,
                JSObject,
                WasmModuleObject,
            >(module_object));
            check!(
                Value::is_wasm_module_object(
                    Local::<v8_object::Object>::arrow(&raw const v8_module_obj) as *const Value
                ),
                c"v8_module_obj->IsWasmModuleObject()"
            );
            let v8_module_object = v8_module_obj.as_wasm_module_object();
            {
                rt::temp!(t, CompiledWasmModule);
                rt::temp!(t_2, OwnedBuffer);
                CompiledWasmModule::serialize(t_2.p(), {
                    v8_wasm::WasmModuleObject::get_compiled_module(
                        t.p(),
                        Local::<v8_wasm::WasmModuleObject>::arrow(&raw const v8_module_object),
                    );
                    t.live()
                });
                OwnedBuffer::assign_move(&raw mut serialized_bytes, t_2.live());
            }
            // Change one entry in the tiering budget after serialization to make sure
            // the module gets deserialized and not just loaded from the module cache.
            AtomicBaseTrue::<u32>::post_inc(
                NativeModule::tiering_budget_array(CppGCManagedPtr::<NativeModule>::arrow(&raw mut native_module))
                    .add(0) as *mut AtomicBaseTrue<u32>,
                0,
            );
        }
        WasmSerializationTester::collect_garbage(test);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut module_object = DirectHandle::<WasmModuleObject>::new();
        let mut compile_imports = rt::room!(CompileTimeImports);
        WasmSerializationTester::make_compile_time_imports(&raw mut compile_imports, test);
        let _compile_imports = rt::guard(&raw mut compile_imports);
        rt::local!(wire_bytes_copy, UniqueArray<u8, *const u8>);
        {
            rt::temp!(t, UniqueArray<u8>);
            unique_copy_of::<u8, span<u8, *const u8>, span<u8, *const u8>>(
                t.p(),
                WasmSerializationTester::wire_bytes(test),
            );
            UniqueArray::<u8, *const u8>::construct_2(wire_bytes_copy, t.live());
        }
        let _wire_bytes_copy = rt::guard(wire_bytes_copy);
        check!(deserialize_native_module(isolate, WasmEnabledFeatures::from_isolate(isolate), ConstVector::<u8>::from_span(OwnedBuffer::as_span(&raw const serialized_bytes)), wire_bytes_copy, &raw const compile_imports, basic_string_view::<i8, CharTraitsI8>::new()).to_handle(&raw mut module_object), c"DeserializeNativeModule( isolate, WasmEnabledFeatures::FromIsolate(isolate), serialized_bytes.as_span(), wire_bytes_copy, compile_imports, {}) .ToHandle(&module_object)");
        rt::scoped!(
            CppGCManagedPtr<NativeModule>,
            native_module = WasmModuleObject::native_module(module_object.arrow().arrow().arrow())
        );
        let mut i: usize = 0;
        while i < arraysize!(mock_budget) {
            let _cmp = cmp_eq_impl_u32_atomic(
                *(&raw mut mock_budget as *mut u32).add(i),
                NativeModule::tiering_budget_array(CppGCManagedPtr::<NativeModule>::arrow(&raw mut native_module))
                    .add(i),
            );
            rt::check!(_cmp, v8_fatal, c"mock_budget[i] == native_module->tiering_budget_array()[i]");
            i += 1;
        }
    }
}

pub static WASM_SERIALIZATION_TEST_SERIALIZE_TIERING_BUDGET_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_serialization_test_serialize_tiering_budget_test_test_info() {
    *WASM_SERIALIZATION_TEST_SERIALIZE_TIERING_BUDGET_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmSerializationTestSerializeTieringBudgetTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmSerializationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SerializeTieringBudget".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    445,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                445,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                445,
            ),
            UniquePtrWasmSerializationTestSerializeTieringBudgetTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmSerializationTestSerializeTieringBudgetTest>>(TestFactoryImplVtable::<WasmSerializationTestSerializeTieringBudgetTest>::new_wasm_serialization_test_serialize_tiering_budget_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSerializationTestSerializeTieringBudgetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_SERIALIZATION_TEST_SERIALIZE_TIERING_BUDGET_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: WasmSerializationTestSerializeTieringBudgetTestVtable {
        destroy: WasmSerializationTestSerializeTieringBudgetTest::destroy,
        delete: |p0| unsafe {
            WasmSerializationTestSerializeTieringBudgetTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmSerializationTestSerializeTieringBudgetTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTestSerializationFailsOnChangedFlagsTest {
    pub base: WasmExecutionTestBase,
}

impl WasmSerializationTestSerializationFailsOnChangedFlagsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(test = WasmSerializationTester::construct(Version::get_embedder()));
        {
            let _scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::current_i_isolate()));
            rt::object!(
                no_bounds_checks = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_bounds_checks, false)
            );
            check!(
                WasmSerializationTester::deserialize(test, basic_string_view::<i8, CharTraitsI8>::new()).is_null(),
                c"test.Deserialize().is_null()"
            );
            rt::object!(
                bounds_checks = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_bounds_checks, true)
            );
            check!(
                !WasmSerializationTester::deserialize(test, basic_string_view::<i8, CharTraitsI8>::new()).is_null(),
                c"!test.Deserialize().is_null()"
            );
        }
    }
}

pub static WASM_SERIALIZATION_TEST_SERIALIZATION_FAILS_ON_CHANGED_FLAGS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_serialization_test_serialization_fails_on_changed_flags_test_test_info() {
    *WASM_SERIALIZATION_TEST_SERIALIZATION_FAILS_ON_CHANGED_FLAGS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmSerializationTestSerializationFailsOnChangedFlagsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmSerializationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SerializationFailsOnChangedFlags".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    490,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                490,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                490,
            ),
            UniquePtrWasmSerializationTestSerializationFailsOnChangedFlagsTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<WasmSerializationTestSerializationFailsOnChangedFlagsTest>,
                >(TestFactoryImplVtable::<
                    WasmSerializationTestSerializationFailsOnChangedFlagsTest,
                >::new_wasm_serialization_test_serialization_fails_on_changed_flags_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSerializationTestSerializationFailsOnChangedFlagsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_SERIALIZATION_TEST_SERIALIZATION_FAILS_ON_CHANGED_FLAGS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: WasmSerializationTestSerializationFailsOnChangedFlagsTestVtable {
        destroy: WasmSerializationTestSerializationFailsOnChangedFlagsTest::destroy,
        delete: |p0| unsafe {
            WasmSerializationTestSerializationFailsOnChangedFlagsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmSerializationTestSerializationFailsOnChangedFlagsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
        *G_IS_TRAP_HANDLER_ENABLED.p() = enabled;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { *G_IS_TRAP_HANDLER_ENABLED.p() = (*this).previous_value; }
}

impl rt::Destroy for TrapHandlerScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut TrapHandlerScope) { TrapHandlerScope::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTestSerializationFailsOnChangedTrapHandlerTest {
    pub base: WasmExecutionTestBase,
}

impl WasmSerializationTestSerializationFailsOnChangedTrapHandlerTest {
    pub unsafe fn test_body(this: *mut Self) {
        // The trap handler can only be enabled once per process, and embedders
        // decide whether to enable it independently of the flags. Emulate
        // deserializing in a process that decided differently.
        if !true {
            return;
        }
        rt::object!(test = WasmSerializationTester::construct(Version::get_embedder()));
        {
            let _scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::current_i_isolate()));
            {
                let _flipped = rt::scoped(TrapHandlerScope::new(!*G_IS_TRAP_HANDLER_ENABLED.p()));
                check!(
                    WasmSerializationTester::deserialize(test, basic_string_view::<i8, CharTraitsI8>::new()).is_null(),
                    c"test.Deserialize().is_null()"
                );
            }
            check!(
                !WasmSerializationTester::deserialize(test, basic_string_view::<i8, CharTraitsI8>::new()).is_null(),
                c"!test.Deserialize().is_null()"
            );
        }
    }
}

pub static WASM_SERIALIZATION_TEST_SERIALIZATION_FAILS_ON_CHANGED_TRAP_HANDLER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_serialization_test_serialization_fails_on_changed_trap_handler_test_test_info() {
    *WASM_SERIALIZATION_TEST_SERIALIZATION_FAILS_ON_CHANGED_TRAP_HANDLER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmSerializationTestSerializationFailsOnChangedTrapHandlerTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmSerializationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SerializationFailsOnChangedTrapHandler".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    523,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                523,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                523,
            ),
            UniquePtrWasmSerializationTestSerializationFailsOnChangedTrapHandlerTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmSerializationTestSerializationFailsOnChangedTrapHandlerTest>>(TestFactoryImplVtable::<WasmSerializationTestSerializationFailsOnChangedTrapHandlerTest>::new_wasm_serialization_test_serialization_fails_on_changed_trap_handler_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSerializationTestSerializationFailsOnChangedTrapHandlerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_SERIALIZATION_TEST_SERIALIZATION_FAILS_ON_CHANGED_TRAP_HANDLER_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: WasmSerializationTestSerializationFailsOnChangedTrapHandlerTestVtable {
        destroy: WasmSerializationTestSerializationFailsOnChangedTrapHandlerTest::destroy,
        delete: |p0| unsafe {
            WasmSerializationTestSerializationFailsOnChangedTrapHandlerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmSerializationTestSerializationFailsOnChangedTrapHandlerTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTestSerializationFailsOnChangedFeaturesTest {
    pub base: WasmExecutionTestBase,
}

impl WasmSerializationTestSerializationFailsOnChangedFeaturesTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(test = WasmSerializationTester::construct(Version::get_embedder()));
        {
            let _scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::current_i_isolate()));
            Isolate::set_wasm_custom_descriptors_enabled_callback(
                WasmExecutionTestBase::current_isolate(),
                WasmSerializationTestSerializationFailsOnChangedFeaturesTestTestBodyClosure::to_fn(
                    &WasmSerializationTestSerializationFailsOnChangedFeaturesTestTestBodyClosure { _empty: 0 },
                ),
            );
            check!(
                WasmSerializationTester::deserialize(test, basic_string_view::<i8, CharTraitsI8>::new()).is_null(),
                c"test.Deserialize().is_null()"
            );
            Isolate::set_wasm_custom_descriptors_enabled_callback(
                WasmExecutionTestBase::current_isolate(),
                WasmSerializationTestSerializationFailsOnChangedFeaturesTestTestBodyClosure_2::to_fn(
                    &WasmSerializationTestSerializationFailsOnChangedFeaturesTestTestBodyClosure_2 { _empty: 0 },
                ),
            );
            check!(
                !WasmSerializationTester::deserialize(test, basic_string_view::<i8, CharTraitsI8>::new()).is_null(),
                c"!test.Deserialize().is_null()"
            );
        }
    }
}

pub static WASM_SERIALIZATION_TEST_SERIALIZATION_FAILS_ON_CHANGED_FEATURES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_serialization_test_serialization_fails_on_changed_features_test_test_info() {
    *WASM_SERIALIZATION_TEST_SERIALIZATION_FAILS_ON_CHANGED_FEATURES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmSerializationTestSerializationFailsOnChangedFeaturesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmSerializationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SerializationFailsOnChangedFeatures".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    540,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                540,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                540,
            ),
            UniquePtrWasmSerializationTestSerializationFailsOnChangedFeaturesTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<WasmSerializationTestSerializationFailsOnChangedFeaturesTest>,
                >(TestFactoryImplVtable::<
                    WasmSerializationTestSerializationFailsOnChangedFeaturesTest,
                >::new_wasm_serialization_test_serialization_fails_on_changed_features_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTestSerializationFailsOnChangedFeaturesTestTestBodyClosure {
    pub _empty: u8,
}

impl WasmSerializationTestSerializationFailsOnChangedFeaturesTestTestBodyClosure {
    #[inline]
    pub unsafe fn __invoke(p1: Local<Context>) -> bool { Self::call(std::ptr::null::<Self>(), p1) }

    pub unsafe fn __invoke_plain(p0: usize) -> bool { Self::__invoke(rt::same_bytes(p0)) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize) -> bool> { Some(Self::__invoke_plain) }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: Local<Context>) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTestSerializationFailsOnChangedFeaturesTestTestBodyClosure_2 {
    pub _empty: u8,
}

impl WasmSerializationTestSerializationFailsOnChangedFeaturesTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn __invoke(p1: Local<Context>) -> bool { Self::call(std::ptr::null::<Self>(), p1) }

    pub unsafe fn __invoke_plain(p0: usize) -> bool { Self::__invoke(rt::same_bytes(p0)) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(usize) -> bool> { Some(Self::__invoke_plain) }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: Local<Context>) -> bool { false }
}

impl WasmSerializationTestSerializationFailsOnChangedFeaturesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_SERIALIZATION_TEST_SERIALIZATION_FAILS_ON_CHANGED_FEATURES_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: WasmSerializationTestSerializationFailsOnChangedFeaturesTestVtable {
        destroy: WasmSerializationTestSerializationFailsOnChangedFeaturesTest::destroy,
        delete: |p0| unsafe {
            WasmSerializationTestSerializationFailsOnChangedFeaturesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmSerializationTestSerializationFailsOnChangedFeaturesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTestDeserializeIndirectCallWithDifferentCanonicalIdTest {
    pub base: WasmExecutionTestBase,
}

impl WasmSerializationTestDeserializeIndirectCallWithDifferentCanonicalIdTest {
    pub unsafe fn test_body(this: *mut Self) {
        // This test compiles and serializes a module with an indirect call, then
        // resets the type canonicalizer, compiles another module, and then
        // deserializes the original module. This ensures that a different canonical
        // signature ID is used for the indirect call.
        // We then call the deserialized module to check that the right canonical
        // signature ID is being used.

        // Compile with Turbofan right away.
        rt::object!(no_liftoff = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).liftoff, false));
        rt::object!(
            no_lazy_compilation = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_lazy_compilation, false)
        );
        rt::object!(expose_gc = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).expose_gc, true));
        let i_isolate = WasmExecutionTestBase::init_isolate_once();
        let v8_isolate = WasmExecutionTestBase::current_isolate();
        rt::object!(allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(allocator, c"TestBody".as_ptr()));
        let _handle_scope = rt::scoped(HandleScope::new(i_isolate));
        // Build a small module with an indirect call.
        let mut zone_buffer = ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE);
        {
            rt::object!(builder = WasmModuleBuilder::construct(zone));
            let sigs = rt::room!(TestSignatures);
            // Add the "call_indirect" function which calls table0[0].
            let sig_id = WasmModuleBuilder::add_signature(builder, TestSignatures::i_i(), true, NO_SUPER_TYPE);
            let f = WasmModuleBuilder::add_function_module_type_index(builder, sig_id);
            // (i) => i != 0 ? f(i-1) : 42
            // cond:
            // if_true:
            // if_false:
            WasmFunctionBuilder::emit_code(
                f,
                initializer_list::<u8> {
                    __begin: &[
                        EXPR_LOCAL_GET as u8,
                        0u8,
                        EXPR_IF as u8,
                        I32_CODE,
                        EXPR_LOCAL_GET as u8,
                        0u8,
                        EXPR_I32_CONST as u8,
                        1 & (1u8 << 7).wrapping_sub(1),
                        EXPR_I32_SUB as u8,
                        EXPR_I32_CONST as u8,
                        0 & (1u8 << 7).wrapping_sub(1),
                        EXPR_CALL_INDIRECT as u8,
                        to_byte((sig_id.base.index & (1u32 << 7).wrapping_sub(1)) as u8 as i32),
                        0u8,
                        EXPR_ELSE as u8,
                        EXPR_I32_CONST as u8,
                        42 & (1u8 << 7).wrapping_sub(1),
                        EXPR_END as u8,
                        EXPR_END as u8,
                    ] as *const [u8; 19] as *const u8,
                    __size: 19,
                },
            );
            WasmModuleBuilder::add_export(
                builder,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"call_indirect".as_ptr(),
                    __size: 13,
                    _of: std::marker::PhantomData,
                },
                f,
            );
            // Add a function table.
            let table_id = WasmModuleBuilder::add_table(builder, WASM_FUNC_REF.base.to_value_type(), 1);
            WasmModuleBuilder::set_indirect_function(builder, table_id, 0, WasmFunctionBuilder::func_index(f));
            // Write the final module into {buffer}.
            WasmModuleBuilder::write_to(builder, &raw mut zone_buffer);
        }
        // Compile the module and serialize it.
        // Keep a weak pointer so we can check that the original native module died.
        rt::scoped!(weak_ptr<NativeModule>, weak_native_module = weak_ptr::<NativeModule>::new());
        rt::scoped!(OwnedBuffer, serialized_module = OwnedBuffer::new());
        let canonical_sig_id_before_serialization: CanonicalTypeIndex;
        {
            rt::object!(thrower = ErrorThrower::construct(i_isolate, rt::EMPTY.as_ptr()));
            {
                let _isolate_scope = rt::scoped(IsolateScope::new(v8_isolate));
                let _scope = rt::scoped(HandleScope::new(i_isolate));
                let serialization_context = Context::make(
                    v8_isolate,
                    std::ptr::null_mut::<ExtensionConfiguration>(),
                    MaybeLocal::<ObjectTemplate>::new(),
                    MaybeLocal::<Value>::new(),
                    DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                    std::ptr::null_mut::<MicrotaskQueue>(),
                    DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                    DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                );
                Context::enter(Local::<Context>::arrow(&raw const serialization_context));
                let module_object: DirectHandle<WasmModuleObject> = {
                    rt::temp!(t, CompileTimeImports);
                    rt::temp!(t_3, UniqueArray<u8>);
                    rt::temp!(t_2, UniqueArray<u8, *const u8>);
                    WasmEngine::sync_compile(
                        get_wasm_engine(),
                        i_isolate,
                        WasmEnabledFeatures::from_isolate(i_isolate),
                        {
                            CompileTimeImports::construct(t.p());
                            t.live()
                        },
                        thrower,
                        {
                            UniqueArray::<u8, *const u8>::construct_2(t_2.p(), {
                                unique_copy_of_2::<u8, *const ZoneBuffer, ZoneBuffer>(t_3.p(), &raw const zone_buffer);
                                t_3.live()
                            });
                            t_2.live()
                        },
                        basic_string_view::<i8, CharTraitsI8>::new(),
                        MaybeDirectHandle::<Map>::new(),
                    )
                    .to_handle_checked()
                };
                rt::scoped!(
                    CppGCManagedPtr<NativeModule>,
                    native_module = WasmModuleObject::native_module(module_object.arrow().arrow().arrow())
                );
                weak_ptr::<NativeModule>::assign(
                    &raw mut weak_native_module,
                    rt::scoped(CppGCManagedPtr::<NativeModule>::as_shared_ptr(&raw mut native_module)).0,
                );
                // Retrieve the canonicalized signature ID.
                let canonical_type_ids =
                    &raw const (*NativeModule::module(CppGCManagedPtr::<NativeModule>::arrow(&raw mut native_module)))
                        .isorecursive_canonical_type_ids;
                let _cmp = cmp_eq_impl_i32_usize(1, VectorCanonicalTypeIndex::size(canonical_type_ids));
                rt::check!(_cmp, v8_fatal, c"1 == canonical_type_ids.size()");
                canonical_sig_id_before_serialization = *VectorCanonicalTypeIndex::index_const(canonical_type_ids, 0);
                // Check that the embedded constant in the code is right.
                rt::object!(code_ref_scope = WasmCodeRefScope::construct());
                let code = NativeModule::get_code(CppGCManagedPtr::<NativeModule>::arrow(&raw mut native_module), 0);
                rt::local!(
                    reloc_it = RelocIterator::construct_with_instructions(
                        WasmCode::instructions(code),
                        WasmCode::reloc_info(code),
                        WasmCode::constant_pool(code),
                        RelocInfo::mode_mask(RelocInfoMode::WASM_CANONICAL_SIG_ID)
                    )
                );
                check!(
                    !RelocIteratorBase::<RelocInfo>::done(reloc_it as *const RelocIteratorBase<RelocInfo>),
                    c"!reloc_it.done()"
                );
                check_eq_2!(
                    canonical_sig_id_before_serialization.base.index,
                    RelocInfo::wasm_canonical_sig_id(RelocIteratorBase::<RelocInfo>::rinfo(
                        reloc_it as *mut RelocIteratorBase<RelocInfo>
                    )),
                    c"canonical_sig_id_before_serialization.index == reloc_it.rinfo()->wasm_canonical_sig_id()"
                );
                RelocIteratorBase::<RelocInfo>::next(reloc_it as *mut RelocIteratorBase<RelocInfo>);
                check!(
                    RelocIteratorBase::<RelocInfo>::done(reloc_it as *const RelocIteratorBase<RelocInfo>),
                    c"reloc_it.done()"
                );
                // Convert to API objects and serialize.
                let v8_module_object = Utils::to_local_wasm_module_object(module_object);
                {
                    rt::temp!(t, CompiledWasmModule);
                    rt::temp!(t_2, OwnedBuffer);
                    CompiledWasmModule::serialize(t_2.p(), {
                        v8_wasm::WasmModuleObject::get_compiled_module(
                            t.p(),
                            Local::<v8_wasm::WasmModuleObject>::arrow(&raw const v8_module_object),
                        );
                        t.live()
                    });
                    OwnedBuffer::assign_move(&raw mut serialized_module, t_2.live());
                }
            }
            check!(!OwnedBuffer::empty(&raw const serialized_module), c"!serialized_module.empty()");
            // Run GC until the NativeModule died. Add a manual timeout of 60 seconds to
            // get a better error message than just a test timeout if this fails.
            let start_time: time_point<steady_clock, DurationI64Nano> = rt::same_bytes(now_2());
            let end_time = add_steady_clock(start_time, DurationI64Ratio::from_i32(60));
            while rt::scoped(weak_ptr::<NativeModule>::lock(&raw const weak_native_module)).0.to_bool() {
                // We need to invoke GC without stack, otherwise the native module may
                // survive.
                rt::object!(
                    no_stack_scanning =
                        DisableConservativeStackScanningScopeForTesting::construct(isolate::Isolate::heap(i_isolate))
                );
                Isolate::request_garbage_collection_for_testing(
                    v8_isolate,
                    GarbageCollectionType::FullGarbageCollection,
                );
                if gt_strong_ordering_2(cmp(rt::same_bytes(now_2()), end_time), CmpUnspecifiedParam { _empty: 0 }) {
                    fatal!(c"NativeModule did not die within 60 seconds");
                }
            }
        }
        // Clear canonicalized types, then compile another module which adds a
        // canonical type at the same index we used in the previous module.
        TypeCanonicalizer::empty_storage_for_testing(get_type_canonicalizer());
        {
            let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE);
            rt::object!(builder = WasmModuleBuilder::construct(zone));
            let sigs = rt::room!(TestSignatures);
            let sig_id = WasmModuleBuilder::add_signature(builder, TestSignatures::v_v(), true, NO_SUPER_TYPE);
            let f = WasmModuleBuilder::add_function_module_type_index(builder, sig_id);
            WasmFunctionBuilder::emit_byte(f, EXPR_END as u8);
            WasmModuleBuilder::write_to(builder, &raw mut buffer);
            rt::object!(thrower = ErrorThrower::construct(i_isolate, rt::EMPTY.as_ptr()));
            {
                rt::temp!(t, CompileTimeImports);
                rt::temp!(t_2, UniqueArray<u8>);
                rt::temp!(t_3, UniqueArray<u8, *const u8>);
                WasmEngine::sync_compile(
                    get_wasm_engine(),
                    i_isolate,
                    WasmEnabledFeatures::from_isolate(i_isolate),
                    {
                        CompileTimeImports::construct(t.p());
                        t.live()
                    },
                    thrower,
                    {
                        UniqueArray::<u8, *const u8>::construct_2(t_3.p(), {
                            unique_copy_of_2::<u8, *const ZoneBuffer, ZoneBuffer>(t_2.p(), &raw const buffer);
                            t_2.live()
                        });
                        t_3.live()
                    },
                    basic_string_view::<i8, CharTraitsI8>::new(),
                    MaybeDirectHandle::<Map>::new(),
                )
                .to_handle_checked();
            }
        }
        // Now deserialize the previous module.
        let canonical_sig_id_after_deserialization = CanonicalTypeIndex {
            base: TypeIndex { index: canonical_sig_id_before_serialization.base.index.wrapping_add(1) },
        };
        {
            let deserialization_context = Context::make(
                WasmExecutionTestBase::current_isolate(),
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            Context::enter(Local::<Context>::arrow(&raw const deserialization_context));
            rt::object!(thrower = ErrorThrower::construct(i_isolate, rt::EMPTY.as_ptr()));
            let no_source_url = basic_string_view::<i8, CharTraitsI8>::new();
            rt::local!(wire_bytes_copy, UniqueArray<u8, *const u8>);
            {
                rt::temp!(t, UniqueArray<u8>);
                unique_copy_of_2::<u8, *const ZoneBuffer, ZoneBuffer>(t.p(), &raw const zone_buffer);
                UniqueArray::<u8, *const u8>::construct_2(wire_bytes_copy, t.live());
            }
            let _wire_bytes_copy = rt::guard(wire_bytes_copy);
            let module_object: DirectHandle<WasmModuleObject> = {
                rt::temp!(t, CompileTimeImports);
                deserialize_native_module(
                    i_isolate,
                    WasmEnabledFeatures::from_isolate(i_isolate),
                    ConstVector::<u8>::from_span(OwnedBuffer::as_span(&raw const serialized_module)),
                    wire_bytes_copy,
                    {
                        CompileTimeImports::construct(t.p());
                        t.live()
                    },
                    no_source_url,
                )
                .to_handle_checked()
            };
            // Check that the signature ID got canonicalized to index 1.
            rt::scoped!(
                CppGCManagedPtr<NativeModule>,
                native_module = WasmModuleObject::native_module(module_object.arrow().arrow().arrow())
            );
            let canonical_type_ids =
                &raw const (*NativeModule::module(CppGCManagedPtr::<NativeModule>::arrow(&raw mut native_module)))
                    .isorecursive_canonical_type_ids;
            let _cmp = cmp_eq_impl_i32_usize(1, VectorCanonicalTypeIndex::size(canonical_type_ids));
            rt::check!(_cmp, v8_fatal, c"1 == canonical_type_ids.size()");
            let _cmp = cmp_eq_impl_canonical_type_index(
                canonical_sig_id_after_deserialization,
                *VectorCanonicalTypeIndex::index_const(canonical_type_ids, 0),
            );
            rt::check!(_cmp, v8_fatal, c"canonical_sig_id_after_deserialization == canonical_type_ids[0]");
            // Check that the embedded constant in the code is right.
            rt::object!(code_ref_scope = WasmCodeRefScope::construct());
            let code = NativeModule::get_code(CppGCManagedPtr::<NativeModule>::arrow(&raw mut native_module), 0);
            rt::local!(
                reloc_it = RelocIterator::construct_with_instructions(
                    WasmCode::instructions(code),
                    WasmCode::reloc_info(code),
                    WasmCode::constant_pool(code),
                    RelocInfo::mode_mask(RelocInfoMode::WASM_CANONICAL_SIG_ID)
                )
            );
            check!(
                !RelocIteratorBase::<RelocInfo>::done(reloc_it as *const RelocIteratorBase<RelocInfo>),
                c"!reloc_it.done()"
            );
            check_eq_2!(
                canonical_sig_id_after_deserialization.base.index,
                RelocInfo::wasm_canonical_sig_id(RelocIteratorBase::<RelocInfo>::rinfo(
                    reloc_it as *mut RelocIteratorBase<RelocInfo>
                )),
                c"canonical_sig_id_after_deserialization.index == reloc_it.rinfo()->wasm_canonical_sig_id()"
            );
            RelocIteratorBase::<RelocInfo>::next(reloc_it as *mut RelocIteratorBase<RelocInfo>);
            check!(
                RelocIteratorBase::<RelocInfo>::done(reloc_it as *const RelocIteratorBase<RelocInfo>),
                c"reloc_it.done()"
            );
            // Now call the function.
            let instance = WasmEngine::sync_instantiate(
                get_wasm_engine(),
                i_isolate,
                thrower,
                module_object,
                MaybeDirectHandle::<JSReceiver>::from_direct_handle(DirectHandle::<JSReceiver>::null()),
                MaybeDirectHandle::<Map>::new(),
            )
            .to_handle_checked();
            let mut params: [DirectHandle<Object>; 1] = [DirectHandle::<Object>::from_direct_handle_smi(
                direct_handle_tagged::<TaggedSmi, Smi>(Smi::from_int(1), i_isolate),
            )];
            let result = call_wasm_function_for_testing(
                i_isolate,
                instance,
                c"call_indirect".as_ptr(),
                array_vector::<DirectHandle<Object>, 1>(&raw mut params).to_object_direct_handle_vector(),
                std::ptr::null_mut::<UniquePtrI8ArrayConst>(),
            );
            check_eq!(42, result, c"42 == result");
        }
    }
}

pub static WASM_SERIALIZATION_TEST_DESERIALIZE_INDIRECT_CALL_WITH_DIFFERENT_CANONICAL_ID_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_wasm_serialization_test_deserialize_indirect_call_with_different_canonical_id_test_test_info() {
    *WASM_SERIALIZATION_TEST_DESERIALIZE_INDIRECT_CALL_WITH_DIFFERENT_CANONICAL_ID_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmSerializationTestDeserializeIndirectCallWithDifferentCanonicalIdTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmSerializationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DeserializeIndirectCallWithDifferentCanonicalId".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    555,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                555,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                555,
            ),
            UniquePtrWasmSerializationTestDeserializeIndirectCallWithDifferentCanonicalIdTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmSerializationTestDeserializeIndirectCallWithDifferentCanonicalIdTest>>(TestFactoryImplVtable::<WasmSerializationTestDeserializeIndirectCallWithDifferentCanonicalIdTest>::new_wasm_serialization_test_deserialize_indirect_call_with_different_canonical_id_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSerializationTestDeserializeIndirectCallWithDifferentCanonicalIdTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_SERIALIZATION_TEST_DESERIALIZE_INDIRECT_CALL_WITH_DIFFERENT_CANONICAL_ID_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: WasmSerializationTestDeserializeIndirectCallWithDifferentCanonicalIdTestVtable {
        destroy: WasmSerializationTestDeserializeIndirectCallWithDifferentCanonicalIdTest::destroy,
        delete: |p0| unsafe {
            WasmSerializationTestDeserializeIndirectCallWithDifferentCanonicalIdTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmSerializationTestDeserializeIndirectCallWithDifferentCanonicalIdTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Regression test for https://crbug.com/372840600 /
/// https://crbug.com/369793713 / https://crbug.com/369869947.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTestSerializeDetectedFeaturesTest {
    pub base: WasmExecutionTestBase,
}

impl WasmSerializationTestSerializeDetectedFeaturesTest {
    pub unsafe fn test_body(this: *mut Self) {
        // This test compiles and serializes a module which uses a use-counter-tracked
        // feature (tail calls). We check that the set of detected features is
        // preserved across serialization and deserialization. Otherwise we would
        // fail a DCHECK in lazy compilation later.

        rt::object!(tier_up_quickly = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 10));
        rt::object!(expose_gc = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).expose_gc, true));
        let i_isolate = WasmExecutionTestBase::init_isolate_once();
        let v8_isolate = WasmExecutionTestBase::current_isolate();
        rt::object!(allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(allocator, c"TestBody".as_ptr()));
        let _handle_scope = rt::scoped(HandleScope::new(i_isolate));
        // Build a small module with a tail call.
        let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE);
        {
            rt::object!(builder = WasmModuleBuilder::construct(zone));
            // Add a function which is tail-called by another one.
            let sig_i_v = WasmModuleBuilder::add_signature(builder, TestSignatures::i_v(), true, NO_SUPER_TYPE);
            let a = WasmModuleBuilder::add_function_module_type_index(builder, sig_i_v);
            WasmFunctionBuilder::emit_code(
                a,
                initializer_list::<u8> {
                    __begin: &[EXPR_I32_CONST as u8, 11 & (1u8 << 7).wrapping_sub(1), EXPR_END as u8] as *const [u8; 3]
                        as *const u8,
                    __size: 3,
                },
            );
            WasmModuleBuilder::add_export(
                builder,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"a".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
                a,
            );
            // Add the function which tail-calls the first one.
            let b = WasmModuleBuilder::add_function_module_type_index(builder, sig_i_v);
            WasmFunctionBuilder::emit_code(
                b,
                initializer_list::<u8> {
                    __begin: &[EXPR_RETURN_CALL as u8, WasmFunctionBuilder::func_index(a) as u8, EXPR_END as u8]
                        as *const [u8; 3] as *const u8,
                    __size: 3,
                },
            );
            WasmModuleBuilder::add_export(
                builder,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"b".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
                b,
            );
            // Write the final module into {buffer}.
            WasmModuleBuilder::write_to(builder, &raw mut buffer);
        }
        // Compile and initialize the module and serialize it.
        // Keep a weak pointer so we can check that the original native module died.
        rt::scoped!(weak_ptr<NativeModule>, weak_native_module = weak_ptr::<NativeModule>::new());
        rt::scoped!(OwnedBuffer, serialized_module = OwnedBuffer::new());
        {
            rt::object!(thrower = ErrorThrower::construct(i_isolate, rt::EMPTY.as_ptr()));
            {
                let _isolate_scope = rt::scoped(IsolateScope::new(v8_isolate));
                let _scope = rt::scoped(HandleScope::new(i_isolate));
                let serialization_context = Context::make(
                    v8_isolate,
                    std::ptr::null_mut::<ExtensionConfiguration>(),
                    MaybeLocal::<ObjectTemplate>::new(),
                    MaybeLocal::<Value>::new(),
                    DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                    std::ptr::null_mut::<MicrotaskQueue>(),
                    DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                    DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                );
                Context::enter(Local::<Context>::arrow(&raw const serialization_context));
                let module_object: DirectHandle<WasmModuleObject> = {
                    rt::temp!(t, CompileTimeImports);
                    rt::temp!(t_3, UniqueArray<u8>);
                    rt::temp!(t_2, UniqueArray<u8, *const u8>);
                    WasmEngine::sync_compile(
                        get_wasm_engine(),
                        i_isolate,
                        WasmEnabledFeatures::from_isolate(i_isolate),
                        {
                            CompileTimeImports::construct(t.p());
                            t.live()
                        },
                        thrower,
                        {
                            UniqueArray::<u8, *const u8>::construct_2(t_2.p(), {
                                unique_copy_of_2::<u8, *const ZoneBuffer, ZoneBuffer>(t_3.p(), &raw const buffer);
                                t_3.live()
                            });
                            t_2.live()
                        },
                        basic_string_view::<i8, CharTraitsI8>::new(),
                        MaybeDirectHandle::<Map>::new(),
                    )
                    .to_handle_checked()
                };
                // Check that "return_call" is in the set of detected features.
                let _cmp = cmp_eq_impl_wasm_detected_features(
                    WasmDetectedFeatures::from_wasm_detected_feature(EnumSet::<WasmDetectedFeature, usize> {
                        bits: 262144,
                        _of: std::marker::PhantomData,
                    }),
                    CompilationState::detected_features(NativeModule::compilation_state(
                        CppGCManagedPtr::<NativeModule>::arrow(
                            &mut rt::scoped(WasmModuleObject::native_module(module_object.arrow().arrow().arrow())).0,
                        ),
                    )),
                );
                rt::check!(_cmp, v8_fatal, c"WasmDetectedFeatures{{WasmDetectedFeature::return_call}} == module_object->native_module() ->compilation_state() ->detected_features()");
                weak_ptr::<NativeModule>::assign(
                    &raw mut weak_native_module,
                    rt::scoped(CppGCManagedPtr::<NativeModule>::as_shared_ptr_2(
                        &mut rt::scoped(WasmModuleObject::native_module(module_object.arrow().arrow().arrow())).0,
                    ))
                    .0,
                );
                // Now call the tail-calling function "b". This triggers lazy compilation,
                // which should not DCHECK because of a new detected feature.
                let instance = WasmEngine::sync_instantiate(
                    get_wasm_engine(),
                    i_isolate,
                    thrower,
                    module_object,
                    MaybeDirectHandle::<JSReceiver>::from_direct_handle(DirectHandle::<JSReceiver>::null()),
                    MaybeDirectHandle::<Map>::new(),
                )
                .to_handle_checked();
                let v8_module_object = Utils::to_local_wasm_module_object(module_object);
                // Call function "a" until serialization succeeds (once we have TF code).
                let start_time: time_point<steady_clock, DurationI64Nano> = rt::same_bytes(now_2());
                let end_time = add_steady_clock(start_time, DurationI64Ratio::from_i32(60));
                loop {
                    let result = call_wasm_function_for_testing(
                        i_isolate,
                        instance,
                        c"a".as_ptr(),
                        ConstVector::<DirectHandle<Object>>::new(),
                        std::ptr::null_mut::<UniquePtrI8ArrayConst>(),
                    );
                    check_eq!(11, result, c"11 == result");
                    {
                        rt::temp!(t, CompiledWasmModule);
                        rt::temp!(t_2, OwnedBuffer);
                        CompiledWasmModule::serialize(t_2.p(), {
                            v8_wasm::WasmModuleObject::get_compiled_module(
                                t.p(),
                                Local::<v8_wasm::WasmModuleObject>::arrow(&raw const v8_module_object),
                            );
                            t.live()
                        });
                        OwnedBuffer::assign_move(&raw mut serialized_module, t_2.live());
                    }
                    if !OwnedBuffer::empty(&raw const serialized_module) {
                        break;
                    }
                    Isolate::request_garbage_collection_for_testing(
                        v8_isolate,
                        GarbageCollectionType::FullGarbageCollection,
                    );
                    if gt_strong_ordering_2(cmp(rt::same_bytes(now_2()), end_time), CmpUnspecifiedParam { _empty: 0 }) {
                        fatal!(c"Tier-up didn't complete within 60 seconds");
                    }
                }
            }
            check!(!OwnedBuffer::empty(&raw const serialized_module), c"!serialized_module.empty()");
            // Run GC until the NativeModule died. Add a manual timeout of 60 seconds to
            // get a better error message than just a test timeout if this fails.
            let start_time: time_point<steady_clock, DurationI64Nano> = rt::same_bytes(now_2());
            let end_time = add_steady_clock(start_time, DurationI64Ratio::from_i32(60));
            while rt::scoped(weak_ptr::<NativeModule>::lock(&raw const weak_native_module)).0.to_bool() {
                // We need to invoke GC without stack, otherwise the native module may
                // survive.
                rt::object!(
                    no_stack_scanning =
                        DisableConservativeStackScanningScopeForTesting::construct(isolate::Isolate::heap(i_isolate))
                );
                Isolate::request_garbage_collection_for_testing(
                    v8_isolate,
                    GarbageCollectionType::FullGarbageCollection,
                );
                if gt_strong_ordering_2(cmp(rt::same_bytes(now_2()), end_time), CmpUnspecifiedParam { _empty: 0 }) {
                    fatal!(c"NativeModule did not die within 60 seconds");
                }
            }
        }
        // Now deserialize the module and check the detected features again.
        {
            let deserialization_context = Context::make(
                WasmExecutionTestBase::current_isolate(),
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            Context::enter(Local::<Context>::arrow(&raw const deserialization_context));
            rt::object!(thrower = ErrorThrower::construct(i_isolate, rt::EMPTY.as_ptr()));
            let no_source_url = basic_string_view::<i8, CharTraitsI8>::new();
            rt::local!(wire_bytes_copy, UniqueArray<u8, *const u8>);
            {
                rt::temp!(t, UniqueArray<u8>);
                unique_copy_of_2::<u8, *const ZoneBuffer, ZoneBuffer>(t.p(), &raw const buffer);
                UniqueArray::<u8, *const u8>::construct_2(wire_bytes_copy, t.live());
            }
            let _wire_bytes_copy = rt::guard(wire_bytes_copy);
            let module_object: DirectHandle<WasmModuleObject> = {
                rt::temp!(t, CompileTimeImports);
                deserialize_native_module(
                    i_isolate,
                    WasmEnabledFeatures::from_isolate(i_isolate),
                    ConstVector::<u8>::from_span(OwnedBuffer::as_span(&raw const serialized_module)),
                    wire_bytes_copy,
                    {
                        CompileTimeImports::construct(t.p());
                        t.live()
                    },
                    no_source_url,
                )
                .to_handle_checked()
            };
            let _cmp = cmp_eq_impl_wasm_detected_features(
                WasmDetectedFeatures::from_wasm_detected_feature(EnumSet::<WasmDetectedFeature, usize> {
                    bits: 262144,
                    _of: std::marker::PhantomData,
                }),
                CompilationState::detected_features(NativeModule::compilation_state(
                    CppGCManagedPtr::<NativeModule>::arrow(
                        &mut rt::scoped(WasmModuleObject::native_module(module_object.arrow().arrow().arrow())).0,
                    ),
                )),
            );
            rt::check!(_cmp, v8_fatal, c"WasmDetectedFeatures{{WasmDetectedFeature::return_call}} == module_object->native_module() ->compilation_state() ->detected_features()");
            // Now call the tail-calling function "b". This triggers lazy compilation,
            // which should not DCHECK because of a new detected feature.
            let instance = WasmEngine::sync_instantiate(
                get_wasm_engine(),
                i_isolate,
                thrower,
                module_object,
                MaybeDirectHandle::<JSReceiver>::from_direct_handle(DirectHandle::<JSReceiver>::null()),
                MaybeDirectHandle::<Map>::new(),
            )
            .to_handle_checked();
            let result = call_wasm_function_for_testing(
                i_isolate,
                instance,
                c"b".as_ptr(),
                ConstVector::<DirectHandle<Object>>::new(),
                std::ptr::null_mut::<UniquePtrI8ArrayConst>(),
            );
            check_eq!(11, result, c"11 == result");
        }
    }
}

pub static WASM_SERIALIZATION_TEST_SERIALIZE_DETECTED_FEATURES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_serialization_test_serialize_detected_features_test_test_info() {
    *WASM_SERIALIZATION_TEST_SERIALIZE_DETECTED_FEATURES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmSerializationTestSerializeDetectedFeaturesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmSerializationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SerializeDetectedFeatures".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    744,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                744,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                744,
            ),
            UniquePtrWasmSerializationTestSerializeDetectedFeaturesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmSerializationTestSerializeDetectedFeaturesTest>>(TestFactoryImplVtable::<WasmSerializationTestSerializeDetectedFeaturesTest>::new_wasm_serialization_test_serialize_detected_features_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSerializationTestSerializeDetectedFeaturesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_SERIALIZATION_TEST_SERIALIZE_DETECTED_FEATURES_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Regression test for https://crbug.com/372840600 /
        // https://crbug.com/369793713 / https://crbug.com/369869947.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: WasmSerializationTestSerializeDetectedFeaturesTestVtable {
        destroy: WasmSerializationTestSerializeDetectedFeaturesTest::destroy,
        delete: |p0| unsafe {
            WasmSerializationTestSerializeDetectedFeaturesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmSerializationTestSerializeDetectedFeaturesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
