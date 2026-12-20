// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/compilation-hints-unittest.cc

use crate::include::v8_context::{Context, ExtensionConfiguration};
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_38b2};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{__tree_const_iterator_5075, __tree_const_iterator_54ee, __tree_const_iterator_e556};
use crate::lib::__vector::vector::{vector_WasmFunction, vector_pair_u32_CallTargetVector, vector_pair_u32_u8};
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::{CompilationPriorities, __map_const_iterator, map_u32_8547, map_u32_vector_pair_u32_u8};
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::opaque::SharedFlagTag;
use crate::src::base::small_vector::CallTargetVector;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::signature::Signature;
use crate::src::compiler::wasm_compiler::CompileCWasmEntry;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle, internal_direct_handle_T_Isolate_ptr_140_6c2a3};
use crate::src::objects::code::Code;
use crate::src::objects::objects::Object;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::wasm::canonical_types::{GetTypeCanonicalizer, TypeCanonicalizer};
use crate::src::wasm::compilation_hints_generation::EmitCompilationHintsToBuffer;
use crate::src::wasm::module_compiler::TransitiveTypeFeedbackProcessor;
use crate::src::wasm::value_type::{
    CanonicalSig, HeapType, ModuleTypeIndex, ValueType, kAnySubtype, kNoSuperType, ref_type_kind,
};
use crate::src::wasm::wasm_arguments::CWasmArgumentsPacker;
use crate::src::wasm::wasm_code_manager::WasmCodeRefScope;
use crate::src::wasm::wasm_constants::{
    kExternalFunction, kOptimizationPriorityNotSpecifiedSentinel_, kVoidCode, kWasmMagic, kWasmVersion,
};
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::wasm::wasm_module_builder::{WasmFunctionBuilder, WasmModuleBuilder, ZoneBuffer};
use crate::src::wasm::wasm_objects::{WasmInstanceObject, WasmTrustedInstanceData};
use crate::src::wasm::wasm_opcodes::{
    kExprCallFunction, kExprCallRef, kExprElse, kExprEnd, kExprI32Add, kExprI32Const, kExprI32Sub, kExprIf,
    kExprLocalGet, kExprLocalSet, kExprRefFunc,
};
use crate::src::wasm::wasm_result::ErrorThrower;
use crate::src::zone::zone::Zone;
use crate::test_::common::copies::src::base::vector::VectorOf_ZoneBuffer_ref;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::common::wasm::wasm_module_runner::CompileAndInstantiateForTesting;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_WasmCompilationHintsUnittest;
use crate::test_::unittests::test_utils::{
    TestWithIsolateAndZone, WithDefaultPlatformMixin, WithInternalIsolateMixin, WithIsolateMixin_TestWithPlatform,
    WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCompilationHintsBuilder {
    pub sigs: TestSignatures,
    pub isolate_: *mut Isolate,
    pub zone_: *mut Zone,
    pub builder_: WasmModuleBuilder,
    pub thrower_: ErrorThrower,
    pub instance_object_: DirectHandle<WasmInstanceObject>,
    pub trusted_instance_data_: DirectHandle<WasmTrustedInstanceData>,
}

impl rt::Destroy for WasmCompilationHintsBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmCompilationHintsBuilder) { WasmCompilationHintsBuilder::dtor(this) }
}

impl WasmCompilationHintsBuilder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ErrorThrower::dtor(&raw mut (*this).thrower_);
        WasmModuleBuilder::dtor(&raw mut (*this).builder_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        (*this).isolate_ = isolate;
        (*this).zone_ = zone;
        WasmModuleBuilder::ctor(&raw mut (*this).builder_, zone);
        ErrorThrower::ctor(&raw mut (*this).thrower_, isolate, c"test wasm compilation hints".as_ptr());
        (*this).instance_object_ = DirectHandle::<WasmInstanceObject>::new();
        (*this).trusted_instance_data_ = DirectHandle::<WasmTrustedInstanceData>::new();
    }

    #[inline]
    pub unsafe fn DefineSignature(
        this: *mut Self,
        sig: *mut Signature<ValueType>,
        supertype: ModuleTypeIndex,
        is_final: bool,
    ) -> HeapType {
        HeapType::Index(
            WasmModuleBuilder::ForceAddSignature(&raw mut (*this).builder_, sig, is_final, supertype),
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
            ref_type_kind::kFunction,
            kAnySubtype,
        )
    }

    #[inline]
    pub unsafe fn DefineFunction(
        this: *mut Self,
        sig: *mut Signature<ValueType>,
        locals: initializer_list<ValueType>,
        code: initializer_list<u8>,
    ) -> u8 {
        Self::DefineFunctionImpl(this, WasmModuleBuilder::AddFunction(&raw mut (*this).builder_, sig), locals, code)
    }

    #[inline]
    pub unsafe fn DefineFunction_ModuleTypeIndex(
        this: *mut Self,
        sig_index: ModuleTypeIndex,
        locals: initializer_list<ValueType>,
        code: initializer_list<u8>,
    ) -> u8 {
        Self::DefineFunctionImpl(
            this,
            WasmModuleBuilder::AddFunction_ModuleTypeIndex(&raw mut (*this).builder_, sig_index),
            locals,
            code,
        )
    }

    #[inline]
    pub unsafe fn AddExport(this: *mut Self, name: *const i8, index: u32) {
        WasmModuleBuilder::AddExport_ImportExportKindCode(
            &raw mut (*this).builder_,
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(name),
            kExternalFunction,
            index,
        );
    }

    #[inline]
    pub unsafe fn CompileModule(this: *mut Self) {
        let mut buffer = ZoneBuffer::new((*this).zone_, ZoneBuffer::kInitialSize);
        WasmModuleBuilder::WriteTo(&raw const (*this).builder_, &raw mut buffer);
        let maybe_instance = CompileAndInstantiateForTesting(
            (*this).isolate_,
            &raw mut (*this).thrower_,
            VectorOf_ZoneBuffer_ref(&raw mut buffer).to_Vector_const_u8_u8(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ErrorThrower::error(&raw const (*this).thrower_)),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/compilation-hints-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        58,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"thrower_.error()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        (*this).instance_object_ = maybe_instance.ToHandleChecked();
        (*this).trusted_instance_data_ = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<WasmTrustedInstanceData>(
            WasmInstanceObject::trusted_data(
                (*this).instance_object_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                IsolateForSandbox::new_Isolate((*this).isolate_),
            ),
            (*this).isolate_,
        );
    }

    #[inline]
    pub unsafe fn CheckResult(this: *mut Self, function_index: u32, expected: i32, arg0: i32, arg1: i32) {
        let sig = Self::LookupCanonicalSigFor(this, function_index);
        rt::local!(packer, CWasmArgumentsPacker);
        CWasmArgumentsPacker::ctor(packer, CWasmArgumentsPacker::TotalSize(sig) as usize);
        let _packer = rt::guard(packer);
        CWasmArgumentsPacker::Push::<i32>(packer, arg0);
        CWasmArgumentsPacker::Push::<i32>(packer, arg1);
        Self::CheckResultImpl(this, function_index, sig, packer, expected);
    }

    #[inline]
    pub unsafe fn trusted_instance_data(this: *mut Self) -> DirectHandle<WasmTrustedInstanceData> {
        (*this).trusted_instance_data_
    }

    #[inline]
    pub unsafe fn DefineFunctionImpl(
        this: *mut Self,
        fun: *mut WasmFunctionBuilder,
        locals: initializer_list<ValueType>,
        code: initializer_list<u8>,
    ) -> u8 {
        for local in rt::values(locals.begin(), locals.end()) {
            WasmFunctionBuilder::AddLocal(fun, local);
        }
        WasmFunctionBuilder::EmitCode(fun, code);
        WasmFunctionBuilder::func_index(fun) as u8
    }

    #[inline]
    pub unsafe fn CallFunctionImpl(
        this: *mut Self,
        function_index: u32,
        sig: *const CanonicalSig,
        packer: *mut CWasmArgumentsPacker,
    ) {
        // The signature must be canonicalized.
        rt::local!(code_ref_scope, WasmCodeRefScope);
        WasmCodeRefScope::ctor(code_ref_scope);
        let _code_ref_scope = rt::guard(code_ref_scope);
        let wasm_call_target = WasmTrustedInstanceData::GetCallTarget(
            (*this).trusted_instance_data_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            function_index,
        );
        let object_ref = DirectHandle::<Object>::new_T_669::<WasmInstanceObject>((*this).instance_object_);
        let c_wasm_entry = DirectHandle::<Code>::internal_new_T_674_f08ef(CompileCWasmEntry((*this).isolate_, sig));
        Execution::CallWasm(
            (*this).isolate_,
            c_wasm_entry,
            wasm_call_target,
            object_ref,
            CWasmArgumentsPacker::argv(packer),
        );
    }

    #[inline]
    pub unsafe fn CheckResultImpl(
        this: *mut Self,
        function_index: u32,
        sig: *const CanonicalSig,
        packer: *mut CWasmArgumentsPacker,
        expected: i32,
    ) {
        Self::CallFunctionImpl(this, function_index, sig, packer);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Isolate::has_exception((*this).isolate_)),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/compilation-hints-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        111,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"isolate_->has_exception()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        CWasmArgumentsPacker::Reset(packer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"packer->Pop<int32_t>()".as_ptr(),
                &raw const expected,
                &CWasmArgumentsPacker::Pop::<i32>(packer),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/compilation-hints-unittest.cc".as_ptr(),
                        113,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn LookupCanonicalSigFor(this: *const Self, function_index: u32) -> *const CanonicalSig {
        let module = WasmTrustedInstanceData::module(
            WasmInstanceObject::trusted_data(
                (*this).instance_object_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                IsolateForSandbox::new_Isolate((*this).isolate_),
            )
            .op_arrow(),
        );
        let sig_id = WasmModule::canonical_sig_id(
            module,
            (*vector_WasmFunction::op_index_const(&raw const (*module).functions, function_index as usize)).sig_index,
        );
        TypeCanonicalizer::LookupFunctionSignature(GetTypeCanonicalizer(), sig_id)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCompilationHintsUnittest {
    pub base: TestWithIsolateAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCompilationHintsUnittest_vtable {
    pub destroy: unsafe fn(*mut WasmCompilationHintsUnittest),
    pub delete: unsafe fn(*mut WasmCompilationHintsUnittest),
    pub SetUp: unsafe fn(*mut WasmCompilationHintsUnittest),
    pub TearDown: unsafe fn(*mut WasmCompilationHintsUnittest),
    pub TestBody: unsafe fn(*mut WasmCompilationHintsUnittest),
    pub Setup: unsafe fn(*mut WasmCompilationHintsUnittest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmCompilationHintsUnittest_VTABLE: rt::Const<(rt::VTable<WasmCompilationHintsUnittest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmCompilationHintsUnittest_vtable {
            destroy: WasmCompilationHintsUnittest::dtor,
            delete: |p0| unsafe {
                WasmCompilationHintsUnittest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WasmCompilationHintsUnittest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolateAndZone::internal_ctor_19131(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = &raw const WasmCompilationHintsUnittest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithIsolateAndZone::internal_dtor_8de5d(this as *mut TestWithIsolateAndZone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCompilationHintsUnittest_RecoverCompilationHints_Test {
    pub base: WasmCompilationHintsUnittest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCompilationHintsUnittest_RecoverCompilationHints_Test_vtable {
    pub destroy: unsafe fn(*mut WasmCompilationHintsUnittest_RecoverCompilationHints_Test),
    pub delete: unsafe fn(*mut WasmCompilationHintsUnittest_RecoverCompilationHints_Test),
    pub SetUp: unsafe fn(*mut WasmCompilationHintsUnittest_RecoverCompilationHints_Test),
    pub TearDown: unsafe fn(*mut WasmCompilationHintsUnittest_RecoverCompilationHints_Test),
    pub TestBody: unsafe fn(*mut WasmCompilationHintsUnittest_RecoverCompilationHints_Test),
    pub Setup: unsafe fn(
        *mut WasmCompilationHintsUnittest_RecoverCompilationHints_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmCompilationHintsUnittest_RecoverCompilationHints_Test_VTABLE: rt::Const<(
    rt::VTable<WasmCompilationHintsUnittest_RecoverCompilationHints_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmCompilationHintsUnittest_RecoverCompilationHints_Test_vtable {
        destroy: WasmCompilationHintsUnittest_RecoverCompilationHints_Test::dtor,
        delete: |p0| unsafe {
            WasmCompilationHintsUnittest_RecoverCompilationHints_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmCompilationHintsUnittest_RecoverCompilationHints_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmCompilationHintsUnittest_RecoverCompilationHints_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(compilation_hints_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            compilation_hints_scope,
            &raw mut (*v8_flags.p()).wasm_compilation_hints,
            true,
        );
        let _compilation_hints_scope = rt::guard(compilation_hints_scope);
        rt::local!(wasm_generate_compilation_hints_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            wasm_generate_compilation_hints_scope,
            &raw mut (*v8_flags.p()).wasm_generate_compilation_hints,
            true,
        );
        let _wasm_generate_compilation_hints_scope = rt::guard(wasm_generate_compilation_hints_scope);
        rt::local!(wasm_tiering_budget_scope, FlagScope<i32>);
        FlagScope::<i32>::ctor(wasm_tiering_budget_scope, &raw mut (*v8_flags.p()).wasm_tiering_budget, 5);
        let _wasm_tiering_budget_scope = rt::guard(wasm_tiering_budget_scope);
        Context::Enter(Local::<Context>::op_arrow(&Context::New(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ) as *mut crate::include::v8_isolate::Isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        )));
        rt::local!(builder, WasmCompilationHintsBuilder);
        WasmCompilationHintsBuilder::ctor(
            builder,
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
        );
        let _builder = rt::guard(builder);
        let module_sig_i_i =
            WasmCompilationHintsBuilder::DefineSignature(builder, TestSignatures::i_i(), kNoSuperType, false);
        let inc = WasmCompilationHintsBuilder::DefineFunction_ModuleTypeIndex(
            builder,
            module_sig_i_i.ref_index(),
            initializer_list::<ValueType>::new(),
            initializer_list::<u8> {
                __begin_: &[
                    kExprLocalGet as u8,
                    0,
                    kExprI32Const as u8,
                    (1i32 & ((1 << 7) - 1)) as u8,
                    kExprI32Add as u8,
                    kExprEnd as u8,
                ] as *const [u8; 6] as *const u8,
                __size_: 6,
            },
        );
        let dec = WasmCompilationHintsBuilder::DefineFunction_ModuleTypeIndex(
            builder,
            module_sig_i_i.ref_index(),
            initializer_list::<ValueType>::new(),
            initializer_list::<u8> {
                __begin_: &[
                    kExprLocalGet as u8,
                    0,
                    kExprI32Const as u8,
                    (1i32 & ((1 << 7) - 1)) as u8,
                    kExprI32Sub as u8,
                    kExprEnd as u8,
                ] as *const [u8; 6] as *const u8,
                __size_: 6,
            },
        );
        // clang-format off
        let caller = WasmCompilationHintsBuilder::DefineFunction(
            builder,
            TestSignatures::i_ii(),
            initializer_list::<ValueType> {
                __begin_: &[ValueType::RefNull(module_sig_i_i)] as *const [ValueType; 1] as *const ValueType,
                __size_: 1,
            },
            initializer_list::<u8> {
                __begin_: &[
                    kExprLocalGet as u8,
                    0u8,
                    kExprIf as u8,
                    kVoidCode,
                    kExprRefFunc as u8,
                    inc,
                    kExprLocalSet as u8,
                    2u8,
                    kExprElse as u8,
                    kExprRefFunc as u8,
                    dec,
                    kExprLocalSet as u8,
                    2u8,
                    kExprEnd as u8,
                    kExprLocalGet as u8,
                    1u8,
                    kExprLocalGet as u8,
                    2u8,
                    kExprCallRef as u8,
                    module_sig_i_i.ref_index().base.index as u8,
                    kExprLocalGet as u8,
                    0u8,
                    kExprIf as u8,
                    module_sig_i_i.ref_index().base.index as u8,
                    kExprLocalGet as u8,
                    1u8,
                    kExprCallFunction as u8,
                    inc,
                    kExprI32Add as u8,
                    kExprEnd as u8,
                    kExprEnd as u8,
                ] as *const [u8; 31] as *const u8,
                __size_: 31,
            },
        );
        // clang-format on

        WasmCompilationHintsBuilder::AddExport(builder, c"inc".as_ptr(), inc as u32);
        WasmCompilationHintsBuilder::AddExport(builder, c"dec".as_ptr(), dec as u32);
        WasmCompilationHintsBuilder::AddExport(builder, c"caller".as_ptr(), caller as u32);
        WasmCompilationHintsBuilder::CompileModule(builder);
        WasmCompilationHintsBuilder::CheckResult(builder, caller as u32, 9, 0, 10);
        WasmCompilationHintsBuilder::CheckResult(builder, caller as u32, 9, 0, 10);
        WasmCompilationHintsBuilder::CheckResult(builder, caller as u32, 9, 0, 10);
        WasmCompilationHintsBuilder::CheckResult(builder, caller as u32, 9, 0, 10);
        WasmCompilationHintsBuilder::CheckResult(builder, caller as u32, 22, 1, 10);
        WasmCompilationHintsBuilder::CheckResult(builder, caller as u32, 22, 1, 10);
        // Emit compilation hints to a buffer.
        let mut buffer = ZoneBuffer::new(
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            ZoneBuffer::kInitialSize,
        );
        TransitiveTypeFeedbackProcessor::ProcessAll(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
            WasmCompilationHintsBuilder::trusted_instance_data(builder).internal_op_deref_const_6bcd5(),
        );
        ZoneBuffer::write_u32(&raw mut buffer, kWasmMagic);
        ZoneBuffer::write_u32(&raw mut buffer, kWasmVersion);
        EmitCompilationHintsToBuffer(
            &raw mut buffer,
            WasmTrustedInstanceData::native_module(
                WasmCompilationHintsBuilder::trusted_instance_data(builder)
                    .op_arrow()
                    .internal_op_arrow_const_e867b()
                    .op_arrow(),
            ),
        );
        // Now compile the new module emitted in {buffer}.
        rt::local!(thrower, ErrorThrower);
        ErrorThrower::ctor(
            thrower,
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
            c"test wasm compilation hints".as_ptr(),
        );
        let _thrower = rt::guard(thrower);
        let maybe_instance = CompileAndInstantiateForTesting(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
            thrower,
            VectorOf_ZoneBuffer_ref(&raw mut buffer).to_Vector_const_u8_u8(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ErrorThrower::error(thrower)),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/compilation-hints-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        200,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"thrower.error()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let module = WasmTrustedInstanceData::module(
            WasmInstanceObject::trusted_data(
                maybe_instance.ToHandleChecked().op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                IsolateForSandbox::new_Isolate(WithInternalIsolateMixin::<
                    WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                >::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
                )),
            )
            .op_arrow(),
        );
        // Check compilation priorities.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"size_t{3}".as_ptr(),
                c"module->compilation_priorities.size()".as_ptr(),
                &3,
                &CompilationPriorities::size(&raw const (*module).compilation_priorities),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/compilation-hints-unittest.cc".as_ptr(),
                        206,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        let mut i: u32 = 0;
        while (i as usize) < CompilationPriorities::size(&raw const (*module).compilation_priorities) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_u32(
                    &raw mut gtest_ar,
                    c"uint32_t{0}".as_ptr(),
                    c"module->compilation_priorities.find(i)->second.compilation_priority".as_ptr(),
                    &0,
                    &raw const (*__map_const_iterator::<__tree_const_iterator_e556>::__Cr_op_arrow_const_58c93(
                        &CompilationPriorities::__Cr_find_u32_ref_const_50df9(
                            &raw const (*module).compilation_priorities,
                            &raw const i,
                        ),
                    ))
                    .second
                    .compilation_priority,
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_8, Message);
                        rt::temp!(t_10, AssertHelper);
                        Message::ctor(t_8.p());
                        let a_9 = t_8.live() as *const Message;
                        AssertHelper::ctor(
                            t_10.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/compilation-hints-unittest.cc".as_ptr(),
                            210,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_10.live(), a_9);
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"kOptimizationPriorityNotSpecifiedSentinel".as_ptr(),
                c"module->compilation_priorities.find(inc)->second.optimization_priority".as_ptr(),
                kOptimizationPriorityNotSpecifiedSentinel_.p(),
                &raw const (*__map_const_iterator::<__tree_const_iterator_e556>::__Cr_op_arrow_const_58c93(
                    &CompilationPriorities::__Cr_find_u32_ref_const_50df9(
                        &raw const (*module).compilation_priorities,
                        &(inc as u32),
                    ),
                ))
                .second
                .optimization_priority,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/compilation-hints-unittest.cc".as_ptr(),
                        214,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"kOptimizationPriorityNotSpecifiedSentinel".as_ptr(),
                c"module->compilation_priorities.find(dec)->second.optimization_priority".as_ptr(),
                kOptimizationPriorityNotSpecifiedSentinel_.p(),
                &raw const (*__map_const_iterator::<__tree_const_iterator_e556>::__Cr_op_arrow_const_58c93(
                    &CompilationPriorities::__Cr_find_u32_ref_const_50df9(
                        &raw const (*module).compilation_priorities,
                        &(dec as u32),
                    ),
                ))
                .second
                .optimization_priority,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/compilation-hints-unittest.cc".as_ptr(),
                        217,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"module->compilation_priorities.find(caller) ->second.optimization_priority".as_ptr(),
                &0,
                &raw const (*__map_const_iterator::<__tree_const_iterator_e556>::__Cr_op_arrow_const_58c93(
                    &CompilationPriorities::__Cr_find_u32_ref_const_50df9(
                        &raw const (*module).compilation_priorities,
                        &(caller as u32),
                    ),
                ))
                .second
                .optimization_priority,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/compilation-hints-unittest.cc".as_ptr(),
                        219,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        // Check instruction frequencies.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"size_t{1}".as_ptr(),
                c"module->instruction_frequencies.size()".as_ptr(),
                &1,
                &map_u32_vector_pair_u32_u8::size(&raw const (*module).instruction_frequencies),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor(
                        t_22.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/compilation-hints-unittest.cc".as_ptr(),
                        222,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
        let caller_frequencies =
            &raw const (*__map_const_iterator::<__tree_const_iterator_5075>::__Cr_op_arrow_const_d574b(
                &map_u32_vector_pair_u32_u8::__Cr_find_u32_ref_const_9e35f(
                    &raw const (*module).instruction_frequencies,
                    &(caller as u32),
                ),
            ))
            .second;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"size_t{2}".as_ptr(),
                c"caller_frequencies.size()".as_ptr(),
                &2,
                &vector_pair_u32_u8::size(caller_frequencies),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_23, Message);
                    rt::temp!(t_25, AssertHelper);
                    Message::ctor(t_23.p());
                    let a_24 = t_23.live() as *const Message;
                    AssertHelper::ctor(
                        t_25.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/compilation-hints-unittest.cc".as_ptr(),
                        225,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_25.live(), a_24);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"uint32_t{22}".as_ptr(),
                c"caller_frequencies[0].first".as_ptr(),
                &22,
                &raw const (*vector_pair_u32_u8::op_index_const(caller_frequencies, 0)).first,
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor(
                        t_28.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/compilation-hints-unittest.cc".as_ptr(),
                        226,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_u8(
                &raw mut gtest_ar,
                c"uint8_t{32}".as_ptr(),
                c"caller_frequencies[0].second".as_ptr(),
                &32,
                &raw const (*vector_pair_u32_u8::op_index_const(caller_frequencies, 0)).second,
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/compilation-hints-unittest.cc".as_ptr(),
                        227,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"uint32_t{30}".as_ptr(),
                c"caller_frequencies[1].first".as_ptr(),
                &30,
                &raw const (*vector_pair_u32_u8::op_index_const(caller_frequencies, 1)).first,
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_32, Message);
                    rt::temp!(t_34, AssertHelper);
                    Message::ctor(t_32.p());
                    let a_33 = t_32.live() as *const Message;
                    AssertHelper::ctor(
                        t_34.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/compilation-hints-unittest.cc".as_ptr(),
                        228,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_34.live(), a_33);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_u8(
                &raw mut gtest_ar,
                c"uint8_t{30}".as_ptr(),
                c"caller_frequencies[1].second".as_ptr(),
                &30,
                &raw const (*vector_pair_u32_u8::op_index_const(caller_frequencies, 1)).second,
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_35, Message);
                    rt::temp!(t_37, AssertHelper);
                    Message::ctor(t_35.p());
                    let a_36 = t_35.live() as *const Message;
                    AssertHelper::ctor(
                        t_37.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/compilation-hints-unittest.cc".as_ptr(),
                        229,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_37.live(), a_36);
                }
            }
        }
        // Check call targets.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"size_t{1}".as_ptr(),
                c"module->call_targets.size()".as_ptr(),
                &1,
                &map_u32_8547::size(&raw const (*module).call_targets),
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_38, Message);
                    rt::temp!(t_40, AssertHelper);
                    Message::ctor(t_38.p());
                    let a_39 = t_38.live() as *const Message;
                    AssertHelper::ctor(
                        t_40.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/compilation-hints-unittest.cc".as_ptr(),
                        232,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_40.live(), a_39);
                }
            }
        }
        let caller_targets =
            &raw const (*__map_const_iterator::<__tree_const_iterator_54ee>::__Cr_op_arrow_const_d574b(
                &map_u32_8547::__Cr_find_u32_ref_const_9e35f(&raw const (*module).call_targets, &(caller as u32)),
            ))
            .second;
        // No call targets for direct calls.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"size_t{1}".as_ptr(),
                c"caller_targets.size()".as_ptr(),
                &1,
                &vector_pair_u32_CallTargetVector::size(caller_targets),
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_41, Message);
                    rt::temp!(t_43, AssertHelper);
                    Message::ctor(t_41.p());
                    let a_42 = t_41.live() as *const Message;
                    AssertHelper::ctor(
                        t_43.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/compilation-hints-unittest.cc".as_ptr(),
                        236,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_43.live(), a_42);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"uint32_t{22}".as_ptr(),
                c"caller_targets[0].first".as_ptr(),
                &22,
                &raw const (*vector_pair_u32_CallTargetVector::op_index_const(caller_targets, 0)).first,
            );
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_44, Message);
                    rt::temp!(t_46, AssertHelper);
                    Message::ctor(t_44.p());
                    let a_45 = t_44.live() as *const Message;
                    AssertHelper::ctor(
                        t_46.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/compilation-hints-unittest.cc".as_ptr(),
                        237,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_46.live(), a_45);
                }
            }
        }
        let call_targets_at_offset =
            &raw const (*vector_pair_u32_CallTargetVector::op_index_const(caller_targets, 0)).second;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_u32(
                &raw mut gtest_ar,
                c"dec".as_ptr(),
                c"call_targets_at_offset[0].function_index".as_ptr(),
                &raw const dec,
                &raw const (*CallTargetVector::op_index_const(call_targets_at_offset, 0)).function_index,
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_47, Message);
                    rt::temp!(t_49, AssertHelper);
                    Message::ctor(t_47.p());
                    let a_48 = t_47.live() as *const Message;
                    AssertHelper::ctor(
                        t_49.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/compilation-hints-unittest.cc".as_ptr(),
                        239,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_49.live(), a_48);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"uint32_t{66}".as_ptr(),
                c"call_targets_at_offset[0].call_frequency_percent".as_ptr(),
                &66,
                &raw const (*CallTargetVector::op_index_const(call_targets_at_offset, 0)).call_frequency_percent,
            );
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_50, Message);
                    rt::temp!(t_52, AssertHelper);
                    Message::ctor(t_50.p());
                    let a_51 = t_50.live() as *const Message;
                    AssertHelper::ctor(
                        t_52.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/compilation-hints-unittest.cc".as_ptr(),
                        240,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_52.live(), a_51);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_u32(
                &raw mut gtest_ar,
                c"inc".as_ptr(),
                c"call_targets_at_offset[1].function_index".as_ptr(),
                &raw const inc,
                &raw const (*CallTargetVector::op_index_const(call_targets_at_offset, 1)).function_index,
            );
            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_53, Message);
                    rt::temp!(t_55, AssertHelper);
                    Message::ctor(t_53.p());
                    let a_54 = t_53.live() as *const Message;
                    AssertHelper::ctor(
                        t_55.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/compilation-hints-unittest.cc".as_ptr(),
                        241,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_55.live(), a_54);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"uint32_t{33}".as_ptr(),
                c"call_targets_at_offset[1].call_frequency_percent".as_ptr(),
                &33,
                &raw const (*CallTargetVector::op_index_const(call_targets_at_offset, 1)).call_frequency_percent,
            );
            let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_56, Message);
                    rt::temp!(t_58, AssertHelper);
                    Message::ctor(t_56.p());
                    let a_57 = t_56.live() as *const Message;
                    AssertHelper::ctor(
                        t_58.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/compilation-hints-unittest.cc".as_ptr(),
                        242,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_58.live(), a_57);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmCompilationHintsUnittest::ctor(this as *mut WasmCompilationHintsUnittest);
        *(this as *mut *const rt::Table) =
            &raw const WasmCompilationHintsUnittest_RecoverCompilationHints_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmCompilationHintsUnittest_RecoverCompilationHints_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmCompilationHintsUnittest_RecoverCompilationHints_Test_test_info_() {
    *WasmCompilationHintsUnittest_RecoverCompilationHints_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_38b2);
        string::ctor_0(t_1.p(), c"WasmCompilationHintsUnittest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RecoverCompilationHints".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_WasmCompilationHintsUnittest(),
            SuiteApiResolver::<WasmCompilationHintsUnittest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/compilation-hints-unittest.cc".as_ptr(),
                133,
            ),
            SuiteApiResolver::<WasmCompilationHintsUnittest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/compilation-hints-unittest.cc".as_ptr(),
                133,
            ),
            unique_ptr_38b2::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<WasmCompilationHintsUnittest_RecoverCompilationHints_Test>,
                >(TestFactoryImpl::<
                    WasmCompilationHintsUnittest_RecoverCompilationHints_Test,
                >::internal_new_77e1b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmCompilationHintsUnittest_RecoverCompilationHints_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WasmCompilationHintsUnittest::dtor(this as *mut WasmCompilationHintsUnittest);
    }
}
