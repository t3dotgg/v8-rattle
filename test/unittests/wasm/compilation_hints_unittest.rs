// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/compilation-hints-unittest.cc

use crate::include::v8_isolate;
use crate::include::v8_context::{Context, ExtensionConfiguration};
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::{MapCompilationPriority, MapU32PairVectorCallTargetVector, MapU32PairVectorU8, __map_const_iterator};
use crate::lib::memory::{UniquePtrWasmCompilationHintsUnittestRecoverCompilationHintsTest, allocator, make_unique};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tree::{
    TreeConstIteratorU32ValueTypeCompilationPriority, TreeConstIteratorU32ValueTypeU32PairVectorCallTargetVector,
    TreeConstIteratorU32ValueTypeU32PairVectorU8,
};
use crate::lib::vector::{VectorU32PairAllocatorCallTargetVector, VectorU32PairAllocatorU8, VectorWasmFunction};
use crate::opaque::SharedFlagTag;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{Vector, vector_of_ref};
use crate::src::codegen::signature::Signature;
use crate::src::compiler::wasm_compiler::compile_c_wasm_entry;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, direct_handle_tagged};
use crate::src::objects::code::Code;
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::Tagged;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::wasm::canonical_types::{TypeCanonicalizer, get_type_canonicalizer};
use crate::src::wasm::compilation_hints_generation::emit_compilation_hints_to_buffer;
use crate::src::wasm::module_compiler::TransitiveTypeFeedbackProcessor;
use crate::src::wasm::value_type::{
    CanonicalSig, Exactness, HeapType, ModuleTypeIndex, NO_SUPER_TYPE, RefTypeKind, ValueType,
};
use crate::src::wasm::wasm_arguments::CWasmArgumentsPacker;
use crate::src::wasm::wasm_code_manager::WasmCodeRefScope;
use crate::src::wasm::wasm_constants::{
    EXTERNAL_FUNCTION, OPTIMIZATION_PRIORITY_NOT_SPECIFIED_SENTINEL_STATIC, VOID_CODE, WASM_MAGIC, WASM_VERSION,
};
use crate::src::wasm::wasm_module::{CallTarget, WasmModule};
use crate::src::wasm::wasm_module_builder::{WasmFunctionBuilder, WasmModuleBuilder, ZoneBuffer};
use crate::src::wasm::wasm_objects::{WasmInstanceObject, WasmTrustedInstanceData};
use crate::src::wasm::wasm_opcodes::{
    EXPR_CALL_FUNCTION, EXPR_CALL_REF, EXPR_ELSE, EXPR_END, EXPR_I32_ADD, EXPR_I32_CONST, EXPR_I32_SUB, EXPR_IF,
    EXPR_LOCAL_GET, EXPR_LOCAL_SET, EXPR_REF_FUNC,
};
use crate::src::wasm::wasm_result::ErrorThrower;
use crate::src::zone::zone::Zone;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::common::wasm::wasm_module_runner::compile_and_instantiate_for_testing;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_compilation_hints_unittest;
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixin, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable, WithZoneMixinTestWithIsolate,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCompilationHintsBuilder {
    pub sigs: TestSignatures,
    pub isolate: *mut Isolate,
    pub zone: *mut Zone,
    pub builder: WasmModuleBuilder,
    pub thrower: ErrorThrower,
    pub instance_object: DirectHandle<WasmInstanceObject>,
    pub trusted_instance_data: DirectHandle<WasmTrustedInstanceData>,
}

impl WasmCompilationHintsBuilder {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ErrorThrower::destroy(&raw mut (*this).thrower);
        WasmModuleBuilder::destroy(&raw mut (*this).builder);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        (*this).isolate = isolate;
        (*this).zone = zone;
        WasmModuleBuilder::construct(&raw mut (*this).builder, zone);
        ErrorThrower::construct(&raw mut (*this).thrower, isolate, c"test wasm compilation hints".as_ptr());
        (*this).instance_object = DirectHandle::<WasmInstanceObject>::new();
        (*this).trusted_instance_data = DirectHandle::<WasmTrustedInstanceData>::new();
    }

    #[inline]
    pub unsafe fn define_signature(
        this: *mut Self,
        sig: *mut Signature<ValueType>,
        supertype: ModuleTypeIndex,
        is_final: bool,
    ) -> HeapType {
        HeapType::index(
            WasmModuleBuilder::force_add_signature(&raw mut (*this).builder, sig, is_final, supertype),
            StrongAlias::<SharedFlagTag, bool>::from_move(false),
            RefTypeKind::Function,
            Exactness::AnySubtype,
        )
    }

    #[inline]
    pub unsafe fn define_function(
        this: *mut Self,
        sig: *mut Signature<ValueType>,
        locals: initializer_list<ValueType>,
        code: initializer_list<u8>,
    ) -> u8 {
        Self::define_function_impl(this, WasmModuleBuilder::add_function(&raw mut (*this).builder, sig), locals, code)
    }

    #[inline]
    pub unsafe fn define_function_module_type_index(
        this: *mut Self,
        sig_index: ModuleTypeIndex,
        locals: initializer_list<ValueType>,
        code: initializer_list<u8>,
    ) -> u8 {
        Self::define_function_impl(
            this,
            WasmModuleBuilder::add_function_module_type_index(&raw mut (*this).builder, sig_index),
            locals,
            code,
        )
    }

    #[inline]
    pub unsafe fn add_export(this: *mut Self, name: *const i8, index: u32) {
        WasmModuleBuilder::add_export_import_export_kind_code(
            &raw mut (*this).builder,
            basic_string_view::<i8, CharTraitsI8>::from_s(name),
            EXTERNAL_FUNCTION,
            index,
        );
    }

    #[inline]
    pub unsafe fn compile_module(this: *mut Self) {
        let mut buffer = ZoneBuffer::new((*this).zone, ZoneBuffer::INITIAL_SIZE);
        WasmModuleBuilder::write_to(&raw const (*this).builder, &raw mut buffer);
        let maybe_instance = compile_and_instantiate_for_testing(
            (*this).isolate,
            &raw mut (*this).thrower,
            vector_of_ref::<ZoneBuffer, Vector<u8>, *mut u8>(&raw mut buffer).to_u8_vector(),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ErrorThrower::error(&raw const (*this).thrower)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/compilation-hints-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        58,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"thrower_.error()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        (*this).instance_object = maybe_instance.to_handle_checked();
        (*this).trusted_instance_data = direct_handle_tagged::<Tagged<WasmTrustedInstanceData>, WasmTrustedInstanceData>(
            WasmInstanceObject::trusted_data(
                (*this).instance_object.arrow().arrow().arrow(),
                IsolateForSandbox::new::<Isolate>((*this).isolate),
            ),
            (*this).isolate,
        );
    }

    #[inline]
    pub unsafe fn check_result(this: *mut Self, function_index: u32, expected: i32, arg0: i32, arg1: i32) {
        let sig = Self::lookup_canonical_sig_for(this, function_index);
        rt::object!(packer = CWasmArgumentsPacker::construct(CWasmArgumentsPacker::total_size(sig) as usize));
        CWasmArgumentsPacker::push::<i32>(packer, arg0);
        CWasmArgumentsPacker::push::<i32>(packer, arg1);
        Self::check_result_impl(this, function_index, sig, packer, expected);
    }

    #[inline]
    pub unsafe fn trusted_instance_data(this: *mut Self) -> DirectHandle<WasmTrustedInstanceData> {
        (*this).trusted_instance_data
    }

    #[inline]
    pub unsafe fn define_function_impl(
        this: *mut Self,
        fun: *mut WasmFunctionBuilder,
        locals: initializer_list<ValueType>,
        code: initializer_list<u8>,
    ) -> u8 {
        for local in rt::values(locals.begin(), locals.end()) {
            WasmFunctionBuilder::add_local(fun, local);
        }
        WasmFunctionBuilder::emit_code(fun, code);
        WasmFunctionBuilder::func_index(fun) as u8
    }

    #[inline]
    pub unsafe fn call_function_impl(
        this: *mut Self,
        function_index: u32,
        sig: *const CanonicalSig,
        packer: *mut CWasmArgumentsPacker,
    ) {
        // The signature must be canonicalized.
        rt::object!(code_ref_scope = WasmCodeRefScope::construct());
        let wasm_call_target = WasmTrustedInstanceData::get_call_target(
            (*this).trusted_instance_data.arrow().arrow().arrow(),
            function_index,
        );
        let object_ref = DirectHandle::<Object>::from_direct_handle_wasm_instance_object((*this).instance_object);
        let c_wasm_entry = DirectHandle::<Code>::from_handle(compile_c_wasm_entry((*this).isolate, sig));
        Execution::call_wasm(
            (*this).isolate,
            c_wasm_entry,
            wasm_call_target,
            object_ref,
            CWasmArgumentsPacker::argv(packer),
        );
    }

    #[inline]
    pub unsafe fn check_result_impl(
        this: *mut Self,
        function_index: u32,
        sig: *const CanonicalSig,
        packer: *mut CWasmArgumentsPacker,
        expected: i32,
    ) {
        Self::call_function_impl(this, function_index, sig, packer);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Isolate::has_exception((*this).isolate)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/compilation-hints-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        111,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"isolate_->has_exception()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        CWasmArgumentsPacker::reset(packer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"packer->Pop<int32_t>()".as_ptr(),
                &raw const expected,
                &CWasmArgumentsPacker::pop::<i32>(packer),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/compilation-hints-unittest.cc".as_ptr(),
                        113,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn lookup_canonical_sig_for(this: *const Self, function_index: u32) -> *const CanonicalSig {
        let module = WasmTrustedInstanceData::module(
            WasmInstanceObject::trusted_data(
                (*this).instance_object.arrow().arrow().arrow(),
                IsolateForSandbox::new::<Isolate>((*this).isolate),
            )
            .arrow(),
        );
        let sig_id = WasmModule::canonical_sig_id(
            module,
            (*VectorWasmFunction::index_const(&raw const (*module).functions, function_index as usize)).sig_index,
        );
        TypeCanonicalizer::lookup_function_signature(get_type_canonicalizer(), sig_id)
    }
}

impl rt::Destroy for WasmCompilationHintsBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmCompilationHintsBuilder) { WasmCompilationHintsBuilder::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCompilationHintsUnittest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl WasmCompilationHintsUnittest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const WASM_COMPILATION_HINTS_UNITTEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCompilationHintsUnittestVtable {
    pub destroy: unsafe fn(*mut WasmCompilationHintsUnittest),
    pub delete: unsafe fn(*mut WasmCompilationHintsUnittest),
    pub set_up: unsafe fn(*mut WasmCompilationHintsUnittest),
    pub tear_down: unsafe fn(*mut WasmCompilationHintsUnittest),
    pub test_body: unsafe fn(*mut WasmCompilationHintsUnittest),
    pub setup: unsafe fn(*mut WasmCompilationHintsUnittest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_COMPILATION_HINTS_UNITTEST_VTABLE: rt::Const<(rt::VTable<WasmCompilationHintsUnittestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmCompilationHintsUnittestVtable {
            destroy: WasmCompilationHintsUnittest::destroy,
            delete: |p0| unsafe {
                WasmCompilationHintsUnittest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCompilationHintsUnittestRecoverCompilationHintsTest {
    pub base: WasmCompilationHintsUnittest,
}

impl WasmCompilationHintsUnittestRecoverCompilationHintsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            compilation_hints_scope =
                FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_compilation_hints, true)
        );
        rt::object!(
            wasm_generate_compilation_hints_scope =
                FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_generate_compilation_hints, true)
        );
        rt::object!(
            wasm_tiering_budget_scope = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).wasm_tiering_budget, 5)
        );
        Context::enter(Local::<Context>::arrow(&Context::make(
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ) as *mut v8_isolate::Isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        )));
        rt::object!(
            builder = WasmCompilationHintsBuilder::construct(
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)
            )
        );
        let module_sig_i_i =
            WasmCompilationHintsBuilder::define_signature(builder, TestSignatures::i_i(), NO_SUPER_TYPE, false);
        let inc = WasmCompilationHintsBuilder::define_function_module_type_index(
            builder,
            module_sig_i_i.ref_index(),
            initializer_list::<ValueType>::new(),
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    0,
                    EXPR_I32_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                    EXPR_I32_ADD as u8,
                    EXPR_END as u8,
                ] as *const [u8; 6] as *const u8,
                __size: 6,
            },
        );
        let dec = WasmCompilationHintsBuilder::define_function_module_type_index(
            builder,
            module_sig_i_i.ref_index(),
            initializer_list::<ValueType>::new(),
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    0,
                    EXPR_I32_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                    EXPR_I32_SUB as u8,
                    EXPR_END as u8,
                ] as *const [u8; 6] as *const u8,
                __size: 6,
            },
        );
        // clang-format off
        let caller = WasmCompilationHintsBuilder::define_function(
            builder,
            TestSignatures::i_ii(),
            initializer_list::<ValueType> {
                __begin: &[ValueType::ref_null(module_sig_i_i)] as *const [ValueType; 1] as *const ValueType,
                __size: 1,
            },
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    0u8,
                    EXPR_IF as u8,
                    VOID_CODE,
                    EXPR_REF_FUNC as u8,
                    inc,
                    EXPR_LOCAL_SET as u8,
                    2u8,
                    EXPR_ELSE as u8,
                    EXPR_REF_FUNC as u8,
                    dec,
                    EXPR_LOCAL_SET as u8,
                    2u8,
                    EXPR_END as u8,
                    EXPR_LOCAL_GET as u8,
                    1u8,
                    EXPR_LOCAL_GET as u8,
                    2u8,
                    EXPR_CALL_REF as u8,
                    module_sig_i_i.ref_index().base.index as u8,
                    EXPR_LOCAL_GET as u8,
                    0u8,
                    EXPR_IF as u8,
                    module_sig_i_i.ref_index().base.index as u8,
                    EXPR_LOCAL_GET as u8,
                    1u8,
                    EXPR_CALL_FUNCTION as u8,
                    inc,
                    EXPR_I32_ADD as u8,
                    EXPR_END as u8,
                    EXPR_END as u8,
                ] as *const [u8; 31] as *const u8,
                __size: 31,
            },
        );
        // clang-format on

        WasmCompilationHintsBuilder::add_export(builder, c"inc".as_ptr(), inc as u32);
        WasmCompilationHintsBuilder::add_export(builder, c"dec".as_ptr(), dec as u32);
        WasmCompilationHintsBuilder::add_export(builder, c"caller".as_ptr(), caller as u32);
        WasmCompilationHintsBuilder::compile_module(builder);
        WasmCompilationHintsBuilder::check_result(builder, caller as u32, 9, 0, 10);
        WasmCompilationHintsBuilder::check_result(builder, caller as u32, 9, 0, 10);
        WasmCompilationHintsBuilder::check_result(builder, caller as u32, 9, 0, 10);
        WasmCompilationHintsBuilder::check_result(builder, caller as u32, 9, 0, 10);
        WasmCompilationHintsBuilder::check_result(builder, caller as u32, 22, 1, 10);
        WasmCompilationHintsBuilder::check_result(builder, caller as u32, 22, 1, 10);
        // Emit compilation hints to a buffer.
        let mut buffer = ZoneBuffer::new(
            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
            ZoneBuffer::INITIAL_SIZE,
        );
        TransitiveTypeFeedbackProcessor::process_all(
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            WasmCompilationHintsBuilder::trusted_instance_data(builder).deref(),
        );
        ZoneBuffer::write_u32(&raw mut buffer, WASM_MAGIC);
        ZoneBuffer::write_u32(&raw mut buffer, WASM_VERSION);
        emit_compilation_hints_to_buffer(
            &raw mut buffer,
            WasmTrustedInstanceData::native_module(
                WasmCompilationHintsBuilder::trusted_instance_data(builder).arrow().arrow().arrow(),
            ),
        );
        // Now compile the new module emitted in {buffer}.
        rt::object!(
            thrower = ErrorThrower::construct(
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                c"test wasm compilation hints".as_ptr()
            )
        );
        let maybe_instance = compile_and_instantiate_for_testing(
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            thrower,
            vector_of_ref::<ZoneBuffer, Vector<u8>, *mut u8>(&raw mut buffer).to_u8_vector(),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ErrorThrower::error(thrower)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/compilation-hints-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        200,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"thrower.error()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let module = WasmTrustedInstanceData::module(
            WasmInstanceObject::trusted_data(
                maybe_instance.to_handle_checked().arrow().arrow().arrow(),
                IsolateForSandbox::new::<Isolate>(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                )),
            )
            .arrow(),
        );
        // Check compilation priorities.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"size_t{3}".as_ptr(),
                c"module->compilation_priorities.size()".as_ptr(),
                &3,
                &MapCompilationPriority::size(&raw const (*module).compilation_priorities),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/compilation-hints-unittest.cc".as_ptr(),
                        206,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut i: u32 = 0;
        while (i as usize) < MapCompilationPriority::size(&raw const (*module).compilation_priorities) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_u32(
                    &raw mut gtest_ar,
                    c"uint32_t{0}".as_ptr(),
                    c"module->compilation_priorities.find(i)->second.compilation_priority".as_ptr(),
                    &0,
                    &raw const (*__map_const_iterator::<TreeConstIteratorU32ValueTypeCompilationPriority>::arrow(
                        &MapCompilationPriority::find_const_u32(
                            &raw const (*module).compilation_priorities,
                            &raw const i,
                        ),
                    ))
                    .second
                    .compilation_priority,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/compilation-hints-unittest.cc".as_ptr(),
                            210,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"kOptimizationPriorityNotSpecifiedSentinel".as_ptr(),
                c"module->compilation_priorities.find(inc)->second.optimization_priority".as_ptr(),
                OPTIMIZATION_PRIORITY_NOT_SPECIFIED_SENTINEL_STATIC.p(),
                &raw const (*__map_const_iterator::<TreeConstIteratorU32ValueTypeCompilationPriority>::arrow(
                    &MapCompilationPriority::find_const_u32(&raw const (*module).compilation_priorities, &(inc as u32)),
                ))
                .second
                .optimization_priority,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/compilation-hints-unittest.cc".as_ptr(),
                        214,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"kOptimizationPriorityNotSpecifiedSentinel".as_ptr(),
                c"module->compilation_priorities.find(dec)->second.optimization_priority".as_ptr(),
                OPTIMIZATION_PRIORITY_NOT_SPECIFIED_SENTINEL_STATIC.p(),
                &raw const (*__map_const_iterator::<TreeConstIteratorU32ValueTypeCompilationPriority>::arrow(
                    &MapCompilationPriority::find_const_u32(&raw const (*module).compilation_priorities, &(dec as u32)),
                ))
                .second
                .optimization_priority,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/compilation-hints-unittest.cc".as_ptr(),
                        217,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"module->compilation_priorities.find(caller) ->second.optimization_priority".as_ptr(),
                &0,
                &raw const (*__map_const_iterator::<TreeConstIteratorU32ValueTypeCompilationPriority>::arrow(
                    &MapCompilationPriority::find_const_u32(
                        &raw const (*module).compilation_priorities,
                        &(caller as u32),
                    ),
                ))
                .second
                .optimization_priority,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/compilation-hints-unittest.cc".as_ptr(),
                        219,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Check instruction frequencies.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"size_t{1}".as_ptr(),
                c"module->instruction_frequencies.size()".as_ptr(),
                &1,
                &MapU32PairVectorU8::size(&raw const (*module).instruction_frequencies),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/compilation-hints-unittest.cc".as_ptr(),
                        222,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let caller_frequencies =
            &raw const (*__map_const_iterator::<TreeConstIteratorU32ValueTypeU32PairVectorU8>::arrow(
                &MapU32PairVectorU8::find_const(&raw const (*module).instruction_frequencies, &(caller as u32)),
            ))
            .second;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"size_t{2}".as_ptr(),
                c"caller_frequencies.size()".as_ptr(),
                &2,
                &VectorU32PairAllocatorU8::size(caller_frequencies),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/compilation-hints-unittest.cc".as_ptr(),
                        225,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"uint32_t{22}".as_ptr(),
                c"caller_frequencies[0].first".as_ptr(),
                &22,
                &raw const (*VectorU32PairAllocatorU8::index_const(caller_frequencies, 0)).first,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/compilation-hints-unittest.cc".as_ptr(),
                        226,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, u8>(
                &raw mut gtest_ar,
                c"uint8_t{32}".as_ptr(),
                c"caller_frequencies[0].second".as_ptr(),
                &32,
                &raw const (*VectorU32PairAllocatorU8::index_const(caller_frequencies, 0)).second,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/compilation-hints-unittest.cc".as_ptr(),
                        227,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"uint32_t{30}".as_ptr(),
                c"caller_frequencies[1].first".as_ptr(),
                &30,
                &raw const (*VectorU32PairAllocatorU8::index_const(caller_frequencies, 1)).first,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/compilation-hints-unittest.cc".as_ptr(),
                        228,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, u8>(
                &raw mut gtest_ar,
                c"uint8_t{30}".as_ptr(),
                c"caller_frequencies[1].second".as_ptr(),
                &30,
                &raw const (*VectorU32PairAllocatorU8::index_const(caller_frequencies, 1)).second,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/compilation-hints-unittest.cc".as_ptr(),
                        229,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Check call targets.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"size_t{1}".as_ptr(),
                c"module->call_targets.size()".as_ptr(),
                &1,
                &MapU32PairVectorCallTargetVector::size(&raw const (*module).call_targets),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/compilation-hints-unittest.cc".as_ptr(),
                        232,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let caller_targets =
            &raw const (*__map_const_iterator::<TreeConstIteratorU32ValueTypeU32PairVectorCallTargetVector>::arrow(
                &MapU32PairVectorCallTargetVector::find_const(&raw const (*module).call_targets, &(caller as u32)),
            ))
            .second;
        // No call targets for direct calls.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"size_t{1}".as_ptr(),
                c"caller_targets.size()".as_ptr(),
                &1,
                &VectorU32PairAllocatorCallTargetVector::size(caller_targets),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/compilation-hints-unittest.cc".as_ptr(),
                        236,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"uint32_t{22}".as_ptr(),
                c"caller_targets[0].first".as_ptr(),
                &22,
                &raw const (*VectorU32PairAllocatorCallTargetVector::index_const(caller_targets, 0)).first,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/compilation-hints-unittest.cc".as_ptr(),
                        237,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let call_targets_at_offset =
            &raw const (*VectorU32PairAllocatorCallTargetVector::index_const(caller_targets, 0)).second;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, u32>(
                &raw mut gtest_ar,
                c"dec".as_ptr(),
                c"call_targets_at_offset[0].function_index".as_ptr(),
                &raw const dec,
                &raw const (*<SmallVector<CallTarget, 4>>::index_const(call_targets_at_offset, 0)).function_index,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/compilation-hints-unittest.cc".as_ptr(),
                        239,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"uint32_t{66}".as_ptr(),
                c"call_targets_at_offset[0].call_frequency_percent".as_ptr(),
                &66,
                &raw const (*<SmallVector<CallTarget, 4>>::index_const(call_targets_at_offset, 0))
                    .call_frequency_percent,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/compilation-hints-unittest.cc".as_ptr(),
                        240,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, u32>(
                &raw mut gtest_ar,
                c"inc".as_ptr(),
                c"call_targets_at_offset[1].function_index".as_ptr(),
                &raw const inc,
                &raw const (*<SmallVector<CallTarget, 4>>::index_const(call_targets_at_offset, 1)).function_index,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/compilation-hints-unittest.cc".as_ptr(),
                        241,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"uint32_t{33}".as_ptr(),
                c"call_targets_at_offset[1].call_frequency_percent".as_ptr(),
                &33,
                &raw const (*<SmallVector<CallTarget, 4>>::index_const(call_targets_at_offset, 1))
                    .call_frequency_percent,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/compilation-hints-unittest.cc".as_ptr(),
                        242,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmCompilationHintsUnittestRecoverCompilationHintsTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"WasmCompilationHintsUnittest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RecoverCompilationHints".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/compilation-hints-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    133,
                );
                t_2.live()
            },
            get_type_id_wasm_compilation_hints_unittest(),
            SuiteApiResolver::<WasmCompilationHintsUnittest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/compilation-hints-unittest.cc".as_ptr(),
                133,
            ),
            SuiteApiResolver::<WasmCompilationHintsUnittest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/compilation-hints-unittest.cc".as_ptr(),
                133,
            ),
            UniquePtrWasmCompilationHintsUnittestRecoverCompilationHintsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmCompilationHintsUnittestRecoverCompilationHintsTest>>(TestFactoryImplVtable::<WasmCompilationHintsUnittestRecoverCompilationHintsTest>::new_wasm_compilation_hints_unittest_recover_compilation_hints_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmCompilationHintsUnittestRecoverCompilationHintsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmCompilationHintsUnittest::construct(this as *mut WasmCompilationHintsUnittest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_COMPILATION_HINTS_UNITTEST_RECOVER_COMPILATION_HINTS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmCompilationHintsUnittest::destroy(this as *mut WasmCompilationHintsUnittest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCompilationHintsUnittestRecoverCompilationHintsTestVtable {
    pub destroy: unsafe fn(*mut WasmCompilationHintsUnittestRecoverCompilationHintsTest),
    pub delete: unsafe fn(*mut WasmCompilationHintsUnittestRecoverCompilationHintsTest),
    pub set_up: unsafe fn(*mut WasmCompilationHintsUnittestRecoverCompilationHintsTest),
    pub tear_down: unsafe fn(*mut WasmCompilationHintsUnittestRecoverCompilationHintsTest),
    pub test_body: unsafe fn(*mut WasmCompilationHintsUnittestRecoverCompilationHintsTest),
    pub setup:
        unsafe fn(*mut WasmCompilationHintsUnittestRecoverCompilationHintsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_COMPILATION_HINTS_UNITTEST_RECOVER_COMPILATION_HINTS_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmCompilationHintsUnittestRecoverCompilationHintsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmCompilationHintsUnittestRecoverCompilationHintsTestVtable {
        destroy: WasmCompilationHintsUnittestRecoverCompilationHintsTest::destroy,
        delete: |p0| unsafe {
            WasmCompilationHintsUnittestRecoverCompilationHintsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmCompilationHintsUnittestRecoverCompilationHintsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
