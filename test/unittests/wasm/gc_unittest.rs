// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/gc-unittest.cc

use crate::include::v8_exception::TryCatch;
use crate::include::v8_local_handle::Local;
use crate::include::v8_message::Message;
use crate::include::v8_primitive::String__Utf8Value;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_2f8a_c2f8a, __Cr_unique_ptr_5a10_c5a10, __Cr_unique_ptr_5e37_e5e37, __Cr_unique_ptr_7ce2_87ce2,
    __Cr_unique_ptr_905f_d905f, __Cr_unique_ptr_a975_6a975, __Cr_unique_ptr_e162_6e162, __Cr_unique_ptr_fc3c_6fc3c,
    make_unique_T_712, unique_ptr_0fbc, unique_ptr_1066, unique_ptr_123c, unique_ptr_12ff, unique_ptr_1505,
    unique_ptr_192a, unique_ptr_1dc3, unique_ptr_2465, unique_ptr_291a, unique_ptr_3e08, unique_ptr_4047,
    unique_ptr_4563, unique_ptr_4b69, unique_ptr_4d3c, unique_ptr_4da8, unique_ptr_5096, unique_ptr_514b,
    unique_ptr_51d4, unique_ptr_5838, unique_ptr_5fb5, unique_ptr_5fd0, unique_ptr_6266, unique_ptr_69fa,
    unique_ptr_6ae4, unique_ptr_6ba6, unique_ptr_6f9d, unique_ptr_71e5, unique_ptr_774f, unique_ptr_7c33,
    unique_ptr_7f18, unique_ptr_8138, unique_ptr_8a08, unique_ptr_915c, unique_ptr_9479, unique_ptr_99ce,
    unique_ptr_ab45, unique_ptr_ad80, unique_ptr_ba89, unique_ptr_bb55, unique_ptr_c417, unique_ptr_cc95,
    unique_ptr_d2cf, unique_ptr_d2ed, unique_ptr_d8de, unique_ptr_db38, unique_ptr_dd14, unique_ptr_de9f,
    unique_ptr_e14c, unique_ptr_e5a9, unique_ptr_eb3c, unique_ptr_ebbc, unique_ptr_f34c, unique_ptr_f371,
    unique_ptr_f99e, unique_ptr_fa16, unique_ptr_fb69, unique_ptr_fbbd, unique_ptr_ffe8,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::vector_WasmFunction;
use crate::lib::initializer_list::{initializer_list, initializer_list_pair_ValueType_bool};
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::opaque::SharedFlagTag;
use crate::src::base::logging::{
    CmpEQImpl_usize_usize, CmpNEImpl_usize_usize, V8_Fatal, base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_T_T_424_88ed3,
    base_CmpEQImpl_T_Tagged_Object_ref_424_b0a97, base_CmpEQImpl_i32_T_443_64a3b,
};
use crate::src::base::macros::base_bit_cast_T_144_2b5b3;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{base_VectorOf_T_256_260ef, base_Vector_d161b};
use crate::src::codegen::cpu_features::{CpuFeatures, SSE4_1};
use crate::src::codegen::signature::{
    FixedSizeSignature_ValueType_0_1, FixedSizeSignature_ValueType_1_1, Signature, internal_FixedSizeSignature_bf14f,
};
use crate::src::common::globals::kMaxRegularHeapObjectSize;
use crate::src::compiler::wasm_compiler::CompileCWasmEntry;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::{ErrorUtils, error_utils_to_string_message_source};
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle, HandleScope, direct_handle_Object, internal_direct_handle_T_Isolate_ptr_140_6c2a3,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::{
    Cast_Smi_Object_Tagged, internal_Cast_T_SourceLocation_520_cef79,
    internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::code::Code;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::heap_object::{HeapObject, IsWasmArray, IsWasmFuncRef, IsWasmStruct};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::map::Map;
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::IsWasmNull;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::wasm::canonical_types::{GetTypeCanonicalizer, TypeCanonicalizer};
use crate::src::wasm::struct_types::{ArrayType, StructTypeBase_BuilderImpl_StructType_ValueType_Zone, kComputeOffsets};
use crate::src::wasm::value_type::{
    CanonicalSig, HeapType, ModuleTypeIndex, TypeIndex, ValueType, kAnySubtype, kNoSuperType, kRef, kWasmAnyRef,
    kWasmArrayRef, kWasmEqRef, kWasmExnRef, kWasmExternRef, kWasmF32, kWasmF64, kWasmFuncRef, kWasmI16, kWasmI31Ref,
    kWasmI32, kWasmI64, kWasmI8, kWasmS128, kWasmStructRef, ref_type_kind,
};
use crate::src::wasm::wasm_arguments::CWasmArgumentsPacker;
use crate::src::wasm::wasm_code_manager::WasmCodeRefScope;
use crate::src::wasm::wasm_constants::{
    ValueTypeCode, kAnyRefCode, kArrayRefCode, kI31RefCode, kI32Code, kNoExnCode, kNoExternCode, kNoFuncCode,
    kNoneCode, kRefCode, kRefNullCode, kStructRefCode, kVoidCode,
};
use crate::src::wasm::wasm_init_expr::WasmInitExpr;
use crate::src::wasm::wasm_module::{WasmModule, address_type};
use crate::src::wasm::wasm_module_builder::{WasmFunctionBuilder, WasmModuleBuilder, ZoneBuffer};
use crate::src::wasm::wasm_objects::{
    WasmArray, WasmExportedFunction, WasmFuncRef, WasmInstanceObject, WasmInternalFunction, WasmTrustedInstanceData,
};
use crate::src::wasm::wasm_opcodes::{
    kExprAnyConvertExtern, kExprArrayCopy, kExprArrayGet, kExprArrayGetS, kExprArrayGetU, kExprArrayLen, kExprArrayNew,
    kExprArrayNewDefault, kExprArrayNewFixed, kExprArraySet, kExprBlock, kExprBr, kExprBrIf, kExprBrOnCast,
    kExprBrOnCastFail, kExprBrOnNonNull, kExprBrOnNull, kExprCallFunction, kExprCallIndirect, kExprCallRef, kExprDrop,
    kExprEnd, kExprExternConvertAny, kExprF32Const, kExprF64Const, kExprGlobalGet, kExprGlobalSet, kExprI32Add,
    kExprI32And, kExprI32Const, kExprI32LtS, kExprI32Ne, kExprI32SConvertF64, kExprI32Shl, kExprI32Xor, kExprI64Const,
    kExprLocalGet, kExprLocalSet, kExprLoop, kExprRefAsNonNull, kExprRefCast, kExprRefEq, kExprRefFunc, kExprRefI31,
    kExprRefIsNull, kExprRefNull, kExprRefTest, kExprReturn, kExprStructGet, kExprStructGetS, kExprStructGetU,
    kExprStructNew, kExprStructNewDefault, kExprStructSet, kExprTableGet, kExprTableSet, kGCPrefix,
};
use crate::src::wasm::wasm_result::ErrorThrower;
use crate::src::wasm::wasm_value::WasmValue;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::common::copies::src::base::vector::VectorOf_ZoneBuffer_ref;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::common::wasm::wasm_macro_gen::{ToByte_ModuleTypeIndex, ToByte_ValueTypeCode};
use crate::test_::common::wasm::wasm_module_runner::{CompileAndInstantiateForTesting, GetExportedFunction};
use crate::test_::common::wasm::wasm_run_utils::{TestExecutionTier, test_execution_tier};
use crate::test_::unittests::copies::src::base::logging::CmpEQImpl_HeapType_ref_HeapType_ref;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_WasmExecutionTestBase;
use crate::test_::unittests::wasm::wasm_runner::WasmExecutionTestBase;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTester {
    pub sigs: TestSignatures,
    pub flag_liftoff: FlagScope<bool>,
    pub flag_liftoff_only: FlagScope<bool>,
    pub flag_wasm_dynamic_tiering: FlagScope<bool>,
    pub flag_tierup: FlagScope<bool>,
    pub flag_wasm_deopt: FlagScope<bool>,
    pub allocator: AccountingAllocator,
    pub zone_: Zone,
    pub builder_: WasmModuleBuilder,
    pub isolate_: *mut Isolate,
    pub scope: HandleScope,
    pub instance_object_: DirectHandle<WasmInstanceObject>,
    pub trusted_instance_data_: DirectHandle<WasmTrustedInstanceData>,
    pub thrower: ErrorThrower,
}

impl rt::Destroy for WasmGCTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmGCTester) { WasmGCTester::dtor(this) }
}

impl WasmGCTester {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ErrorThrower::dtor(&raw mut (*this).thrower);
        HandleScope::dtor(&raw mut (*this).scope);
        WasmModuleBuilder::dtor(&raw mut (*this).builder_);
        Zone::dtor(&raw mut (*this).zone_);
        AccountingAllocator::dtor(&raw mut (*this).allocator);
        FlagScope::<bool>::internal_dtor_04877(&raw mut (*this).flag_wasm_deopt);
        FlagScope::<bool>::internal_dtor_04877(&raw mut (*this).flag_tierup);
        FlagScope::<bool>::internal_dtor_04877(&raw mut (*this).flag_wasm_dynamic_tiering);
        FlagScope::<bool>::internal_dtor_04877(&raw mut (*this).flag_liftoff_only);
        FlagScope::<bool>::internal_dtor_04877(&raw mut (*this).flag_liftoff);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            &raw mut (*this).flag_liftoff,
            &raw mut (*v8_flags.p()).liftoff,
            execution_tier == test_execution_tier::kLiftoff,
        );
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            &raw mut (*this).flag_liftoff_only,
            &raw mut (*v8_flags.p()).liftoff_only,
            execution_tier == test_execution_tier::kLiftoff,
        );
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            &raw mut (*this).flag_wasm_dynamic_tiering,
            &raw mut (*v8_flags.p()).wasm_dynamic_tiering,
            (*v8_flags.p()).liftoff_only.to_bool() != true,
        );
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            &raw mut (*this).flag_tierup,
            &raw mut (*v8_flags.p()).wasm_tier_up,
            false,
        );
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            &raw mut (*this).flag_wasm_deopt,
            &raw mut (*v8_flags.p()).wasm_deopt,
            (*v8_flags.p()).wasm_deopt.to_bool() && (*v8_flags.p()).liftoff.to_bool(),
        );
        AccountingAllocator::ctor(&raw mut (*this).allocator);
        Zone::ctor(&raw mut (*this).zone_, &raw mut (*this).allocator, c"WasmGCTester".as_ptr());
        WasmModuleBuilder::ctor(&raw mut (*this).builder_, &raw mut (*this).zone_);
        (*this).isolate_ = WasmExecutionTestBase::InitIsolateOnce();
        (*this).scope = HandleScope::new((*this).isolate_);
        (*this).instance_object_ = DirectHandle::<WasmInstanceObject>::new();
        (*this).trusted_instance_data_ = DirectHandle::<WasmTrustedInstanceData>::new();
        ErrorThrower::ctor(&raw mut (*this).thrower, (*this).isolate_, c"Test wasm GC".as_ptr());
    }

    #[inline]
    pub unsafe fn AddGlobal(this: *mut Self, type_: ValueType, mutability: bool, init: WasmInitExpr) -> u8 {
        WasmModuleBuilder::AddGlobal(&raw mut (*this).builder_, type_, mutability, init) as u8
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
    pub unsafe fn DefineExportedFunction(
        this: *mut Self,
        name: *const i8,
        sig: *mut Signature<ValueType>,
        code: initializer_list<u8>,
    ) {
        let fun = WasmModuleBuilder::AddFunction(&raw mut (*this).builder_, sig);
        WasmFunctionBuilder::EmitCode(fun, code);
        WasmModuleBuilder::AddExport(
            &raw mut (*this).builder_,
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(name),
            fun,
        );
    }

    #[inline]
    pub unsafe fn CallExportedFunction(
        this: *mut Self,
        name: *const i8,
        args: base_Vector_d161b<DirectHandle<Object>>,
    ) -> MaybeDirectHandle<Object> {
        let func = GetExportedFunction((*this).isolate_, (*this).instance_object_, name).ToHandleChecked();
        MaybeDirectHandle::<Object>::internal_new_T_271_1b3f5(Execution::Call(
            (*this).isolate_,
            DirectHandle::<Object>::new_T_669::<WasmExportedFunction>(func),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                FactoryBase::<Factory>::internal_undefined_value_cd139(
                    Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
                ),
            ),
            args,
        ))
    }

    #[inline]
    pub unsafe fn DefineStruct(
        this: *mut Self,
        fields: initializer_list_pair_ValueType_bool,
        supertype: ModuleTypeIndex,
        is_final: bool,
    ) -> HeapType {
        let mut type_builder = StructTypeBase_BuilderImpl_StructType_ValueType_Zone::new(
            &raw mut (*this).zone_,
            fields.size() as u32,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        for field in rt::values(fields.begin(), fields.end()) {
            StructTypeBase_BuilderImpl_StructType_ValueType_Zone::AddField(
                &raw mut type_builder,
                field.first,
                field.second,
                0,
            );
        }
        HeapType::Index(
            WasmModuleBuilder::AddStructType(
                &raw mut (*this).builder_,
                StructTypeBase_BuilderImpl_StructType_ValueType_Zone::wasm_Build_ComputeOffsets_0acf5(
                    &raw mut type_builder,
                    kComputeOffsets,
                ),
                is_final,
                supertype,
            ),
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
            ref_type_kind::kStruct,
            kAnySubtype,
        )
    }

    #[inline]
    pub unsafe fn DefineArray(
        this: *mut Self,
        element_type: ValueType,
        mutability: bool,
        supertype: ModuleTypeIndex,
        is_final: bool,
    ) -> HeapType {
        HeapType::Index(
            WasmModuleBuilder::AddArrayType(
                &raw mut (*this).builder_,
                Zone::internal_New_T_102_41a51::<ArrayType>(
                    &raw mut (*this).zone_,
                    ArrayType::new(
                        element_type,
                        mutability,
                        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    ),
                ),
                is_final,
                supertype,
            ),
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
            ref_type_kind::kArray,
            kAnySubtype,
        )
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
    pub unsafe fn DefineTable(this: *mut Self, type_: ValueType, min_size: u32, max_size: u32) -> u8 {
        WasmModuleBuilder::AddTable_ValueType_u32_u32_AddressType(
            &raw mut (*this).builder_,
            type_,
            min_size,
            max_size,
            address_type::kI32,
        ) as u8
    }

    #[inline]
    pub unsafe fn CompileModule(this: *mut Self) {
        let mut buffer = ZoneBuffer::new(&raw mut (*this).zone_, ZoneBuffer::kInitialSize);
        WasmModuleBuilder::WriteTo(&raw const (*this).builder_, &raw mut buffer);
        let maybe_instance = CompileAndInstantiateForTesting(
            (*this).isolate_,
            &raw mut (*this).thrower,
            VectorOf_ZoneBuffer_ref(&raw mut buffer).to_Vector_const_u8_u8(),
        );
        if ErrorThrower::error(&raw const (*this).thrower) {
            V8_Fatal(c"%s".as_ptr(), rt::va!(ErrorThrower::error_msg(&raw mut (*this).thrower)));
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
    pub unsafe fn CheckResult(this: *mut Self, function_index: u32, expected: i32) {
        let sig = Self::LookupCanonicalSigFor(this, function_index);
        rt::local!(packer, CWasmArgumentsPacker);
        CWasmArgumentsPacker::ctor(packer, CWasmArgumentsPacker::TotalSize(sig) as usize);
        let _packer = rt::guard(packer);
        Self::CheckResultImpl(this, function_index, sig, packer, expected);
    }

    #[inline]
    pub unsafe fn CheckResult_i32(this: *mut Self, function_index: u32, expected: i32, arg: i32) {
        let sig = Self::LookupCanonicalSigFor(this, function_index);
        rt::local!(packer, CWasmArgumentsPacker);
        CWasmArgumentsPacker::ctor(packer, CWasmArgumentsPacker::TotalSize(sig) as usize);
        let _packer = rt::guard(packer);
        CWasmArgumentsPacker::Push::<i32>(packer, arg);
        Self::CheckResultImpl(this, function_index, sig, packer, expected);
    }

    #[inline]
    pub unsafe fn GetResultObject(this: *mut Self, function_index: u32) -> MaybeDirectHandle<Object> {
        let sig = Self::LookupCanonicalSigFor(this, function_index);
        rt::local!(packer, CWasmArgumentsPacker);
        CWasmArgumentsPacker::ctor(packer, CWasmArgumentsPacker::TotalSize(sig) as usize);
        let _packer = rt::guard(packer);
        Self::CallFunctionImpl(this, function_index, sig, packer);
        rt::check!(!Isolate::has_exception((*this).isolate_), V8_Fatal, c"!isolate_->has_exception()");
        CWasmArgumentsPacker::Reset(packer);
        MaybeDirectHandle::<Object>::new_T_259::<Object>(direct_handle_Object(
            Tagged_Object::new_usize(CWasmArgumentsPacker::Pop::<usize>(packer)),
            (*this).isolate_,
        ))
    }

    #[inline]
    pub unsafe fn GetResultObject_i32(this: *mut Self, function_index: u32, arg: i32) -> MaybeDirectHandle<Object> {
        let sig = Self::LookupCanonicalSigFor(this, function_index);
        rt::local!(packer, CWasmArgumentsPacker);
        CWasmArgumentsPacker::ctor(packer, CWasmArgumentsPacker::TotalSize(sig) as usize);
        let _packer = rt::guard(packer);
        CWasmArgumentsPacker::Push::<i32>(packer, arg);
        Self::CallFunctionImpl(this, function_index, sig, packer);
        rt::check!(!Isolate::has_exception((*this).isolate_), V8_Fatal, c"!isolate_->has_exception()");
        CWasmArgumentsPacker::Reset(packer);
        MaybeDirectHandle::<Object>::new_T_259::<Object>(direct_handle_Object(
            Tagged_Object::new_usize(CWasmArgumentsPacker::Pop::<usize>(packer)),
            (*this).isolate_,
        ))
    }

    #[inline]
    pub unsafe fn CheckHasThrown(this: *mut Self, function_index: u32, expected: *const i8) {
        let sig = Self::LookupCanonicalSigFor(this, function_index);
        rt::local!(packer, CWasmArgumentsPacker);
        CWasmArgumentsPacker::ctor(packer, CWasmArgumentsPacker::TotalSize(sig) as usize);
        let _packer = rt::guard(packer);
        Self::CheckHasThrownImpl(this, function_index, sig, packer, expected);
    }

    #[inline]
    pub unsafe fn CheckHasThrown_i32(this: *mut Self, function_index: u32, arg: i32, expected: *const i8) {
        let sig = Self::LookupCanonicalSigFor(this, function_index);
        rt::local!(packer, CWasmArgumentsPacker);
        CWasmArgumentsPacker::ctor(packer, CWasmArgumentsPacker::TotalSize(sig) as usize);
        let _packer = rt::guard(packer);
        CWasmArgumentsPacker::Push::<i32>(packer, arg);
        Self::CheckHasThrownImpl(this, function_index, sig, packer, expected);
    }

    #[inline]
    pub unsafe fn HasSimdSupport(this: *const Self, tier: TestExecutionTier) -> bool {
        // Liftoff does not have a fallback for executing SIMD instructions if
        // SSE4_1 is not available.
        if tier == test_execution_tier::kLiftoff && !CpuFeatures::IsSupported(SSE4_1) {
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn trusted_instance_data(this: *const Self) -> DirectHandle<WasmTrustedInstanceData> {
        (*this).trusted_instance_data_
    }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate_ }

    #[inline]
    pub unsafe fn builder(this: *mut Self) -> *mut WasmModuleBuilder { &raw mut (*this).builder_ }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { &raw mut (*this).zone_ }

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
    pub unsafe fn CheckResultImpl(
        this: *mut Self,
        function_index: u32,
        sig: *const CanonicalSig,
        packer: *mut CWasmArgumentsPacker,
        expected: i32,
    ) {
        Self::CallFunctionImpl(this, function_index, sig, packer);
        if Isolate::has_exception((*this).isolate_) {
            let message = DirectHandle::<String_>::internal_new_T_674_f08ef(
                ErrorUtils::ToString(
                    (*this).isolate_,
                    direct_handle_Object(Isolate::exception((*this).isolate_), (*this).isolate_),
                    error_utils_to_string_message_source::kCurrentMessageProperty,
                )
                .ToHandleChecked(),
            );
            V8_Fatal(
                c"%s".as_ptr(),
                rt::va!(
                    rt::scoped(String_::ToCString(
                        message.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        std::ptr::null_mut::<usize>()
                    ))
                    .0
                    .get()
                ),
            );
        }
        CWasmArgumentsPacker::Reset(packer);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(expected, CWasmArgumentsPacker::Pop::<i32>(packer));
        rt::check!(_cmp, V8_Fatal, c"expected == packer->Pop<int32_t>()");
    }

    #[inline]
    pub unsafe fn CheckHasThrownImpl(
        this: *mut Self,
        function_index: u32,
        sig: *const CanonicalSig,
        packer: *mut CWasmArgumentsPacker,
        expected: *const i8,
    ) {
        Self::CallFunctionImpl(this, function_index, sig, packer);
        rt::check!(Isolate::has_exception((*this).isolate_), V8_Fatal, c"isolate_->has_exception()");
        let message = DirectHandle::<String_>::internal_new_T_674_f08ef(
            ErrorUtils::ToString(
                (*this).isolate_,
                direct_handle_Object(Isolate::exception((*this).isolate_), (*this).isolate_),
                error_utils_to_string_message_source::kCurrentMessageProperty,
            )
            .ToHandleChecked(),
        );
        rt::local!(message_str, basic_string<i8>);
        <basic_string<i8>>::ctor_0(
            message_str,
            rt::scoped(String_::ToCString(
                message.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                std::ptr::null_mut::<usize>(),
            ))
            .0
            .get(),
            rt::zeroed!(allocator<i8>),
        );
        let _message_str = rt::guard(message_str);
        let _cmp =
            CmpNEImpl_usize_usize(<basic_string<i8>>::find_i8_ptr_usize_const(message_str, expected, 0), usize::MAX);
        rt::check!(_cmp, V8_Fatal, c"message_str.find(expected) != std::string::npos");
        Isolate::clear_exception((*this).isolate_);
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
}

pub unsafe fn ref_(type_index: HeapType) -> ValueType { ValueType::Ref(type_index) }

pub unsafe fn refNull(type_index: HeapType) -> ValueType { ValueType::RefNull(type_index) }

pub unsafe fn RunWasm_WasmBasicStruct(execution_tier: TestExecutionTier) {
    rt::local!(tester, WasmGCTester);
    WasmGCTester::ctor(tester, execution_tier);
    let _tester = rt::guard(tester);
    let type_ = WasmGCTester::DefineStruct(
        tester,
        initializer_list_pair_ValueType_bool {
            __begin_: &[
                pair::<ValueType, bool>::new_IndependentValueType_ref_bool_0(kWasmI32, true),
                pair::<ValueType, bool>::new_IndependentValueType_ref_bool_0(kWasmI32, true),
            ] as *const [pair<ValueType, bool>; 2] as *const pair<ValueType, bool>,
            __size_: 2,
        },
        kNoSuperType,
        false,
    );
    let type_index = type_.ref_index();
    let empty_struct =
        WasmGCTester::DefineStruct(tester, initializer_list_pair_ValueType_bool::new(), kNoSuperType, false);
    let empty_struct_index = empty_struct.ref_index();
    let kRefType = ref_(type_);
    let kEmptyStructType = ref_(empty_struct);
    let kRefNullType = refNull(type_);
    let mut sig_q_v = Signature::<ValueType>::new(1, 0, &raw const kRefType);
    let mut sig_qe_v = Signature::<ValueType>::new(1, 0, &raw const kEmptyStructType);
    // Test struct.new and struct.get.
    let kGet1 = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (64 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((64i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((64i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprStructNew as u8,
                ToByte_ModuleTypeIndex(type_index),
                kGCPrefix as u8,
                kExprStructGet as u8,
                ToByte_ModuleTypeIndex(type_index),
                0u8,
                kExprEnd as u8,
            ] as *const [u8; 20] as *const u8,
            __size_: 20,
        },
    );
    // Test struct.new and struct.get.
    let kGet2 = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (64 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((64i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((64i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprStructNew as u8,
                ToByte_ModuleTypeIndex(type_index),
                kGCPrefix as u8,
                kExprStructGet as u8,
                ToByte_ModuleTypeIndex(type_index),
                1u8,
                kExprEnd as u8,
            ] as *const [u8; 20] as *const u8,
            __size_: 20,
        },
    );
    // Test struct.new, returning struct reference.
    let kGetStruct = WasmGCTester::DefineFunction(
        tester,
        &raw mut sig_q_v,
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (64 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((64i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((64i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprStructNew as u8,
                ToByte_ModuleTypeIndex(type_index),
                kExprEnd as u8,
            ] as *const [u8; 16] as *const u8,
            __size_: 16,
        },
    );
    let kGetStructNominal = WasmGCTester::DefineFunction(
        tester,
        &raw mut sig_q_v,
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kGCPrefix as u8,
                kExprStructNewDefault as u8,
                ToByte_ModuleTypeIndex(type_index),
                kExprDrop as u8,
                kExprI32Const as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (64 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((64i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((64i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprStructNew as u8,
                ToByte_ModuleTypeIndex(type_index),
                kExprEnd as u8,
            ] as *const [u8; 20] as *const u8,
            __size_: 20,
        },
    );
    // Test struct.new, returning reference to an empty struct.
    let kGetEmptyStruct = WasmGCTester::DefineFunction(
        tester,
        &raw mut sig_qe_v,
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kGCPrefix as u8,
                kExprStructNew as u8,
                ToByte_ModuleTypeIndex(empty_struct_index),
                kExprEnd as u8,
            ] as *const [u8; 4] as *const u8,
            __size_: 4,
        },
    );
    // Test struct.set, struct refs types in locals.
    let j_local_index: u8 = 0;
    let j_field_index: u8 = 0;
    let kSet = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[kRefNullType] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (64 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((64i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((64i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprStructNew as u8,
                ToByte_ModuleTypeIndex(type_index),
                kExprLocalSet as u8,
                j_local_index,
                kExprLocalGet as u8,
                j_local_index,
                kExprI32Const as u8,
                (157 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((-99i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((-99i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((-99i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((-99i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprStructSet as u8,
                ToByte_ModuleTypeIndex(type_index),
                j_field_index,
                kExprLocalGet as u8,
                j_local_index,
                kGCPrefix as u8,
                kExprStructGet as u8,
                ToByte_ModuleTypeIndex(type_index),
                j_field_index,
                kExprEnd as u8,
            ] as *const [u8; 36] as *const u8,
            __size_: 36,
        },
    );
    let kNullDereference = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprRefNull as u8,
                ToByte_ModuleTypeIndex(type_index),
                kGCPrefix as u8,
                kExprStructGet as u8,
                ToByte_ModuleTypeIndex(type_index),
                0,
                kExprEnd as u8,
            ] as *const [u8; 7] as *const u8,
            __size_: 7,
        },
    );
    WasmGCTester::CompileModule(tester);
    WasmGCTester::CheckResult(tester, kGet1 as u32, 42);
    WasmGCTester::CheckResult(tester, kGet2 as u32, 64);
    rt::check!(
        IsWasmStruct(
            WasmGCTester::GetResultObject(tester, kGetStruct as u32).ToHandleChecked().internal_op_deref_const_1a7e3()
        ),
        V8_Fatal,
        c"IsWasmStruct(*tester.GetResultObject(kGetStruct).ToHandleChecked())"
    );
    rt::check!(
        IsWasmStruct(
            WasmGCTester::GetResultObject(tester, kGetStructNominal as u32)
                .ToHandleChecked()
                .internal_op_deref_const_1a7e3()
        ),
        V8_Fatal,
        c"IsWasmStruct( *tester.GetResultObject(kGetStructNominal).ToHandleChecked())"
    );
    rt::check!(
        IsWasmStruct(
            WasmGCTester::GetResultObject(tester, kGetEmptyStruct as u32)
                .ToHandleChecked()
                .internal_op_deref_const_1a7e3()
        ),
        V8_Fatal,
        c"IsWasmStruct(*tester.GetResultObject(kGetEmptyStruct).ToHandleChecked())"
    );
    WasmGCTester::CheckResult(tester, kSet as u32, -99);
    WasmGCTester::CheckHasThrown(tester, kNullDereference as u32, rt::EMPTY.as_ptr());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_WasmBasicStruct_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_WasmBasicStruct_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmBasicStruct_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmBasicStruct_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmBasicStruct_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmBasicStruct_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmBasicStruct_Test),
    pub Setup:
        unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmBasicStruct_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmLiftoff_WasmBasicStruct_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmLiftoff_WasmBasicStruct_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmLiftoff_WasmBasicStruct_Test_vtable {
        destroy: WasmGCTest_RunWasmLiftoff_WasmBasicStruct_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmLiftoff_WasmBasicStruct_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmLiftoff_WasmBasicStruct_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmLiftoff_WasmBasicStruct_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_WasmBasicStruct(test_execution_tier::kLiftoff); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmLiftoff_WasmBasicStruct_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmLiftoff_WasmBasicStruct_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmLiftoff_WasmBasicStruct_Test_test_info_() {
    *WasmGCTest_RunWasmLiftoff_WasmBasicStruct_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9479);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_WasmBasicStruct".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    294,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                294,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                294,
            ),
            unique_ptr_9479::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmLiftoff_WasmBasicStruct_Test>>(
                    TestFactoryImpl::<WasmGCTest_RunWasmLiftoff_WasmBasicStruct_Test>::internal_new_fa4a7(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTest_RunWasmLiftoff_WasmBasicStruct_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_WasmBasicStruct_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_WasmBasicStruct_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmBasicStruct_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmBasicStruct_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmBasicStruct_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmBasicStruct_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmBasicStruct_Test),
    pub Setup:
        unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmBasicStruct_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmTurbofan_WasmBasicStruct_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmTurbofan_WasmBasicStruct_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmTurbofan_WasmBasicStruct_Test_vtable {
        destroy: WasmGCTest_RunWasmTurbofan_WasmBasicStruct_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmTurbofan_WasmBasicStruct_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmTurbofan_WasmBasicStruct_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmTurbofan_WasmBasicStruct_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_WasmBasicStruct(test_execution_tier::kTurbofan); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmTurbofan_WasmBasicStruct_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmTurbofan_WasmBasicStruct_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmTurbofan_WasmBasicStruct_Test_test_info_() {
    *WasmGCTest_RunWasmTurbofan_WasmBasicStruct_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1066);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_WasmBasicStruct".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    294,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                294,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                294,
            ),
            unique_ptr_1066::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmTurbofan_WasmBasicStruct_Test>>(
                    TestFactoryImpl::<WasmGCTest_RunWasmTurbofan_WasmBasicStruct_Test>::internal_new_49f1d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTest_RunWasmTurbofan_WasmBasicStruct_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

/// Test struct.get, ref.as_non_null and ref-typed globals.
pub unsafe fn RunWasm_WasmRefAsNonNull(execution_tier: TestExecutionTier) {
    rt::local!(tester, WasmGCTester);
    WasmGCTester::ctor(tester, execution_tier);
    let _tester = rt::guard(tester);
    let type_ = WasmGCTester::DefineStruct(
        tester,
        initializer_list_pair_ValueType_bool {
            __begin_: &[
                pair::<ValueType, bool>::new_IndependentValueType_ref_bool_0(kWasmI32, true),
                pair::<ValueType, bool>::new_IndependentValueType_ref_bool_0(kWasmI32, true),
            ] as *const [pair<ValueType, bool>; 2] as *const pair<ValueType, bool>,
            __size_: 2,
        },
        kNoSuperType,
        false,
    );
    let type_index = type_.ref_index();
    let kRefTypes: [ValueType; 1] = [ref_(type_)];
    let kRefNullType = refNull(type_);
    let global_index = WasmGCTester::AddGlobal(tester, kRefNullType, true, WasmInitExpr::RefNullConst(type_));
    let field_index: u8 = 0;
    let kNonNull = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (55 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((55i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((55i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((55i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((55i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (66 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((66i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((66i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((66i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((66i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprStructNew as u8,
                ToByte_ModuleTypeIndex(type_index),
                kExprGlobalSet as u8,
                global_index,
                kExprGlobalGet as u8,
                global_index,
                kExprRefAsNonNull as u8,
                kGCPrefix as u8,
                kExprStructGet as u8,
                ToByte_ModuleTypeIndex(type_index),
                field_index,
                kExprEnd as u8,
            ] as *const [u8; 25] as *const u8,
            __size_: 25,
        },
    );
    let kNull = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprRefNull as u8,
                ToByte_ModuleTypeIndex(type_index),
                kExprGlobalSet as u8,
                global_index,
                kExprGlobalGet as u8,
                global_index,
                kExprRefAsNonNull as u8,
                kGCPrefix as u8,
                kExprStructGet as u8,
                ToByte_ModuleTypeIndex(type_index),
                field_index,
                kExprEnd as u8,
            ] as *const [u8; 12] as *const u8,
            __size_: 12,
        },
    );
    WasmGCTester::CompileModule(tester);
    WasmGCTester::CheckResult(tester, kNonNull as u32, 55);
    WasmGCTester::CheckHasThrown(tester, kNull as u32, rt::EMPTY.as_ptr());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_WasmRefAsNonNull_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_WasmRefAsNonNull_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmRefAsNonNull_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmRefAsNonNull_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmRefAsNonNull_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmRefAsNonNull_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmRefAsNonNull_Test),
    pub Setup:
        unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmRefAsNonNull_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmLiftoff_WasmRefAsNonNull_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmLiftoff_WasmRefAsNonNull_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmLiftoff_WasmRefAsNonNull_Test_vtable {
        destroy: WasmGCTest_RunWasmLiftoff_WasmRefAsNonNull_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmLiftoff_WasmRefAsNonNull_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmLiftoff_WasmRefAsNonNull_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmLiftoff_WasmRefAsNonNull_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Test struct.get, ref.as_non_null and ref-typed globals.
        RunWasm_WasmRefAsNonNull(test_execution_tier::kLiftoff);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmLiftoff_WasmRefAsNonNull_Test_VTABLE.0.0.slots as *const rt::Table;
        // Test struct.get, ref.as_non_null and ref-typed globals.
    }
}

pub static WasmGCTest_RunWasmLiftoff_WasmRefAsNonNull_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmLiftoff_WasmRefAsNonNull_Test_test_info_() {
    *WasmGCTest_RunWasmLiftoff_WasmRefAsNonNull_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bb55);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_WasmRefAsNonNull".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    369,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                369,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                369,
            ),
            unique_ptr_bb55::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmLiftoff_WasmRefAsNonNull_Test>>(
                    TestFactoryImpl::<WasmGCTest_RunWasmLiftoff_WasmRefAsNonNull_Test>::internal_new_efe8f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTest_RunWasmLiftoff_WasmRefAsNonNull_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_WasmRefAsNonNull_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_WasmRefAsNonNull_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmRefAsNonNull_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmRefAsNonNull_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmRefAsNonNull_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmRefAsNonNull_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmRefAsNonNull_Test),
    pub Setup:
        unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmRefAsNonNull_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmTurbofan_WasmRefAsNonNull_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmTurbofan_WasmRefAsNonNull_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmTurbofan_WasmRefAsNonNull_Test_vtable {
        destroy: WasmGCTest_RunWasmTurbofan_WasmRefAsNonNull_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmTurbofan_WasmRefAsNonNull_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmTurbofan_WasmRefAsNonNull_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmTurbofan_WasmRefAsNonNull_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Test struct.get, ref.as_non_null and ref-typed globals.
        RunWasm_WasmRefAsNonNull(test_execution_tier::kTurbofan);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmTurbofan_WasmRefAsNonNull_Test_VTABLE.0.0.slots as *const rt::Table;
        // Test struct.get, ref.as_non_null and ref-typed globals.
    }
}

pub static WasmGCTest_RunWasmTurbofan_WasmRefAsNonNull_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmTurbofan_WasmRefAsNonNull_Test_test_info_() {
    *WasmGCTest_RunWasmTurbofan_WasmRefAsNonNull_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4d3c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_WasmRefAsNonNull".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    369,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                369,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                369,
            ),
            unique_ptr_4d3c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmTurbofan_WasmRefAsNonNull_Test>>(
                    TestFactoryImpl::<WasmGCTest_RunWasmTurbofan_WasmRefAsNonNull_Test>::internal_new_c49f7(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTest_RunWasmTurbofan_WasmRefAsNonNull_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_WasmRefAsNonNullSkipCheck(execution_tier: TestExecutionTier) {
    rt::local!(no_check, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(no_check, &raw mut (*v8_flags.p()).wasm_skip_null_checks, true);
    let _no_check = rt::guard(no_check);
    rt::local!(tester, WasmGCTester);
    WasmGCTester::ctor(tester, execution_tier);
    let _tester = rt::guard(tester);
    let type_ = WasmGCTester::DefineStruct(
        tester,
        initializer_list_pair_ValueType_bool {
            __begin_: &[
                pair::<ValueType, bool>::new_IndependentValueType_ref_bool_0(kWasmI32, true),
                pair::<ValueType, bool>::new_IndependentValueType_ref_bool_0(kWasmI32, true),
            ] as *const [pair<ValueType, bool>; 2] as *const pair<ValueType, bool>,
            __size_: 2,
        },
        kNoSuperType,
        false,
    );
    let type_index = type_.ref_index();
    let kRefType = ref_(type_);
    let mut sig_q_v = Signature::<ValueType>::new(1, 0, &raw const kRefType);
    let global_index = WasmGCTester::AddGlobal(tester, refNull(type_), true, WasmInitExpr::RefNullConst(type_));
    let kFunc = WasmGCTester::DefineFunction(
        tester,
        &raw mut sig_q_v,
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprRefNull as u8,
                ToByte_ModuleTypeIndex(type_index),
                kExprGlobalSet as u8,
                global_index,
                kExprGlobalGet as u8,
                global_index,
                kExprRefAsNonNull as u8,
                kExprEnd as u8,
            ] as *const [u8; 8] as *const u8,
            __size_: 8,
        },
    );
    WasmGCTester::CompileModule(tester);
    let result = WasmGCTester::GetResultObject(tester, kFunc as u32).ToHandleChecked();
    // Without null checks, ref.as_non_null can actually return null.
    rt::check!(IsWasmNull(result.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsWasmNull(*result)");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_WasmRefAsNonNullSkipCheck_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_WasmRefAsNonNullSkipCheck_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmRefAsNonNullSkipCheck_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmRefAsNonNullSkipCheck_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmRefAsNonNullSkipCheck_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmRefAsNonNullSkipCheck_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmRefAsNonNullSkipCheck_Test),
    pub Setup: unsafe fn(
        *mut WasmGCTest_RunWasmLiftoff_WasmRefAsNonNullSkipCheck_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmLiftoff_WasmRefAsNonNullSkipCheck_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmLiftoff_WasmRefAsNonNullSkipCheck_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmLiftoff_WasmRefAsNonNullSkipCheck_Test_vtable {
        destroy: WasmGCTest_RunWasmLiftoff_WasmRefAsNonNullSkipCheck_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmLiftoff_WasmRefAsNonNullSkipCheck_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmLiftoff_WasmRefAsNonNullSkipCheck_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmLiftoff_WasmRefAsNonNullSkipCheck_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_WasmRefAsNonNullSkipCheck(test_execution_tier::kLiftoff); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmLiftoff_WasmRefAsNonNullSkipCheck_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmLiftoff_WasmRefAsNonNullSkipCheck_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmLiftoff_WasmRefAsNonNullSkipCheck_Test_test_info_() {
    *WasmGCTest_RunWasmLiftoff_WasmRefAsNonNullSkipCheck_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_2f8a_c2f8a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_WasmRefAsNonNullSkipCheck".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    399,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                399,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                399,
            ),
            __Cr_unique_ptr_2f8a_c2f8a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmLiftoff_WasmRefAsNonNullSkipCheck_Test>>(
                    TestFactoryImpl::<WasmGCTest_RunWasmLiftoff_WasmRefAsNonNullSkipCheck_Test>::internal_new_f6c25(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTest_RunWasmLiftoff_WasmRefAsNonNullSkipCheck_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_WasmRefAsNonNullSkipCheck_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_WasmRefAsNonNullSkipCheck_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmRefAsNonNullSkipCheck_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmRefAsNonNullSkipCheck_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmRefAsNonNullSkipCheck_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmRefAsNonNullSkipCheck_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmRefAsNonNullSkipCheck_Test),
    pub Setup: unsafe fn(
        *mut WasmGCTest_RunWasmTurbofan_WasmRefAsNonNullSkipCheck_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmTurbofan_WasmRefAsNonNullSkipCheck_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmTurbofan_WasmRefAsNonNullSkipCheck_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmTurbofan_WasmRefAsNonNullSkipCheck_Test_vtable {
        destroy: WasmGCTest_RunWasmTurbofan_WasmRefAsNonNullSkipCheck_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmTurbofan_WasmRefAsNonNullSkipCheck_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmTurbofan_WasmRefAsNonNullSkipCheck_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmTurbofan_WasmRefAsNonNullSkipCheck_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_WasmRefAsNonNullSkipCheck(test_execution_tier::kTurbofan); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmTurbofan_WasmRefAsNonNullSkipCheck_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmTurbofan_WasmRefAsNonNullSkipCheck_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmTurbofan_WasmRefAsNonNullSkipCheck_Test_test_info_() {
    *WasmGCTest_RunWasmTurbofan_WasmRefAsNonNullSkipCheck_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f371);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_WasmRefAsNonNullSkipCheck".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    399,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                399,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                399,
            ),
            unique_ptr_f371::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<WasmGCTest_RunWasmTurbofan_WasmRefAsNonNullSkipCheck_Test>,
                >(TestFactoryImpl::<
                    WasmGCTest_RunWasmTurbofan_WasmRefAsNonNullSkipCheck_Test,
                >::internal_new_62b72());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTest_RunWasmTurbofan_WasmRefAsNonNullSkipCheck_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_WasmBrOnNull(execution_tier: TestExecutionTier) {
    rt::local!(tester, WasmGCTester);
    WasmGCTester::ctor(tester, execution_tier);
    let _tester = rt::guard(tester);
    let type_ = WasmGCTester::DefineStruct(
        tester,
        initializer_list_pair_ValueType_bool {
            __begin_: &[
                pair::<ValueType, bool>::new_IndependentValueType_ref_bool_0(kWasmI32, true),
                pair::<ValueType, bool>::new_IndependentValueType_ref_bool_0(kWasmI32, true),
            ] as *const [pair<ValueType, bool>; 2] as *const pair<ValueType, bool>,
            __size_: 2,
        },
        kNoSuperType,
        false,
    );
    let type_index = type_.ref_index();
    let kRefTypes: [ValueType; 1] = [ref_(type_)];
    let kRefNullType = refNull(type_);
    let local_index: u8 = 0;
    // Branch will be taken.
    // 42 left on stack outside the block (not 52).
    let kTaken = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[kRefNullType] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprBlock as u8,
                kI32Code,
                kExprI32Const as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                local_index,
                kExprBrOnNull as u8,
                0u8,
                kExprI32Const as u8,
                (52 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((52i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((52i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((52i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((52i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprBr as u8,
                0u8,
                kExprEnd as u8,
                kExprEnd as u8,
            ] as *const [u8; 22] as *const u8,
            __size_: 22,
        },
    );
    let field_index: u8 = 0;
    // Branch will not be taken.
    // 52 left on stack outside the block (not 42).
    let kNotTaken = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprBlock as u8,
                kI32Code,
                kExprI32Const as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (52 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((52i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((52i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((52i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((52i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (62 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((62i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((62i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((62i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((62i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprStructNew as u8,
                ToByte_ModuleTypeIndex(type_index),
                kExprBrOnNull as u8,
                0u8,
                kGCPrefix as u8,
                kExprStructGet as u8,
                ToByte_ModuleTypeIndex(type_index),
                field_index,
                kExprBr as u8,
                0u8,
                kExprEnd as u8,
                kExprEnd as u8,
            ] as *const [u8; 33] as *const u8,
            __size_: 33,
        },
    );
    WasmGCTester::CompileModule(tester);
    WasmGCTester::CheckResult(tester, kTaken as u32, 42);
    WasmGCTester::CheckResult(tester, kNotTaken as u32, 52);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_WasmBrOnNull_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_WasmBrOnNull_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmBrOnNull_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmBrOnNull_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmBrOnNull_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmBrOnNull_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmBrOnNull_Test),
    pub Setup: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmBrOnNull_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmLiftoff_WasmBrOnNull_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmLiftoff_WasmBrOnNull_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmLiftoff_WasmBrOnNull_Test_vtable {
        destroy: WasmGCTest_RunWasmLiftoff_WasmBrOnNull_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmLiftoff_WasmBrOnNull_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmLiftoff_WasmBrOnNull_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmLiftoff_WasmBrOnNull_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_WasmBrOnNull(test_execution_tier::kLiftoff); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmLiftoff_WasmBrOnNull_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmLiftoff_WasmBrOnNull_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmLiftoff_WasmBrOnNull_Test_test_info_() {
    *WasmGCTest_RunWasmLiftoff_WasmBrOnNull_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f99e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_WasmBrOnNull".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    420,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                420,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                420,
            ),
            unique_ptr_f99e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmLiftoff_WasmBrOnNull_Test>>(
                    TestFactoryImpl::<WasmGCTest_RunWasmLiftoff_WasmBrOnNull_Test>::internal_new_faefc(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTest_RunWasmLiftoff_WasmBrOnNull_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_WasmBrOnNull_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_WasmBrOnNull_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmBrOnNull_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmBrOnNull_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmBrOnNull_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmBrOnNull_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmBrOnNull_Test),
    pub Setup: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmBrOnNull_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmTurbofan_WasmBrOnNull_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmTurbofan_WasmBrOnNull_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmTurbofan_WasmBrOnNull_Test_vtable {
        destroy: WasmGCTest_RunWasmTurbofan_WasmBrOnNull_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmTurbofan_WasmBrOnNull_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmTurbofan_WasmBrOnNull_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmTurbofan_WasmBrOnNull_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_WasmBrOnNull(test_execution_tier::kTurbofan); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmTurbofan_WasmBrOnNull_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmTurbofan_WasmBrOnNull_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmTurbofan_WasmBrOnNull_Test_test_info_() {
    *WasmGCTest_RunWasmTurbofan_WasmBrOnNull_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6f9d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_WasmBrOnNull".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    420,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                420,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                420,
            ),
            unique_ptr_6f9d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmTurbofan_WasmBrOnNull_Test>>(
                    TestFactoryImpl::<WasmGCTest_RunWasmTurbofan_WasmBrOnNull_Test>::internal_new_5b17e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTest_RunWasmTurbofan_WasmBrOnNull_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_WasmBrOnNonNull(execution_tier: TestExecutionTier) {
    rt::local!(tester, WasmGCTester);
    WasmGCTester::ctor(tester, execution_tier);
    let _tester = rt::guard(tester);
    let type_ = WasmGCTester::DefineStruct(
        tester,
        initializer_list_pair_ValueType_bool {
            __begin_: &[
                pair::<ValueType, bool>::new_IndependentValueType_ref_bool_0(kWasmI32, true),
                pair::<ValueType, bool>::new_IndependentValueType_ref_bool_0(kWasmI32, true),
            ] as *const [pair<ValueType, bool>; 2] as *const pair<ValueType, bool>,
            __size_: 2,
        },
        kNoSuperType,
        false,
    );
    let type_index = type_.ref_index();
    ref_(type_);
    let kRefNullType = refNull(type_);
    let field_index: u8 = 0;
    // Branch will be taken, and the block will
    // return struct(52, 62).
    let kTaken = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[kRefNullType, kRefNullType] as *const [ValueType; 2] as *const ValueType,
            __size_: 2,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (52 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((52i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((52i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((52i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((52i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (62 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((62i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((62i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((62i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((62i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprStructNew as u8,
                ToByte_ModuleTypeIndex(type_index),
                kExprLocalSet as u8,
                0u8,
                kExprI32Const as u8,
                (11 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((11i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((11i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((11i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((11i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (22 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((22i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((22i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((22i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((22i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprStructNew as u8,
                ToByte_ModuleTypeIndex(type_index),
                kExprLocalSet as u8,
                1u8,
                kExprBlock as u8,
                if ref_(type_).base.kind() == kRef { kRefCode } else { kRefNullCode },
                (HeapType::code(&ref_(type_).heap_type()) & 0x7f) as u8,
                kExprLocalGet as u8,
                0u8,
                kExprBrOnNonNull as u8,
                0u8,
                kExprLocalGet as u8,
                1u8,
                kExprRefAsNonNull as u8,
                kExprEnd as u8,
                kGCPrefix as u8,
                kExprStructGet as u8,
                ToByte_ModuleTypeIndex(type_index),
                field_index,
                kExprEnd as u8,
            ] as *const [u8; 50] as *const u8,
            __size_: 50,
        },
    );
    // Branch will not be taken, and the block
    // will return struct(11, 22).
    let kNotTaken = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[kRefNullType, kRefNullType] as *const [ValueType; 2] as *const ValueType,
            __size_: 2,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprRefNull as u8,
                ToByte_ModuleTypeIndex(type_index),
                kExprLocalSet as u8,
                0u8,
                kExprI32Const as u8,
                (11 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((11i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((11i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((11i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((11i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (22 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((22i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((22i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((22i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((22i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprStructNew as u8,
                ToByte_ModuleTypeIndex(type_index),
                kExprLocalSet as u8,
                1u8,
                kExprBlock as u8,
                if ref_(type_).base.kind() == kRef { kRefCode } else { kRefNullCode },
                (HeapType::code(&ref_(type_).heap_type()) & 0x7f) as u8,
                kExprLocalGet as u8,
                0u8,
                kExprBrOnNonNull as u8,
                0u8,
                kExprLocalGet as u8,
                1u8,
                kExprRefAsNonNull as u8,
                kExprEnd as u8,
                kGCPrefix as u8,
                kExprStructGet as u8,
                ToByte_ModuleTypeIndex(type_index),
                field_index,
                kExprEnd as u8,
            ] as *const [u8; 37] as *const u8,
            __size_: 37,
        },
    );
    WasmGCTester::CompileModule(tester);
    WasmGCTester::CheckResult(tester, kTaken as u32, 52);
    WasmGCTester::CheckResult(tester, kNotTaken as u32, 11);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_WasmBrOnNonNull_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_WasmBrOnNonNull_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmBrOnNonNull_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmBrOnNonNull_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmBrOnNonNull_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmBrOnNonNull_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmBrOnNonNull_Test),
    pub Setup:
        unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmBrOnNonNull_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmLiftoff_WasmBrOnNonNull_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmLiftoff_WasmBrOnNonNull_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmLiftoff_WasmBrOnNonNull_Test_vtable {
        destroy: WasmGCTest_RunWasmLiftoff_WasmBrOnNonNull_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmLiftoff_WasmBrOnNonNull_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmLiftoff_WasmBrOnNonNull_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmLiftoff_WasmBrOnNonNull_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_WasmBrOnNonNull(test_execution_tier::kLiftoff); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmLiftoff_WasmBrOnNonNull_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmLiftoff_WasmBrOnNonNull_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmLiftoff_WasmBrOnNonNull_Test_test_info_() {
    *WasmGCTest_RunWasmLiftoff_WasmBrOnNonNull_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_a975_6a975);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_WasmBrOnNonNull".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    456,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                456,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                456,
            ),
            __Cr_unique_ptr_a975_6a975::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmLiftoff_WasmBrOnNonNull_Test>>(
                    TestFactoryImpl::<WasmGCTest_RunWasmLiftoff_WasmBrOnNonNull_Test>::internal_new_5f8fd(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTest_RunWasmLiftoff_WasmBrOnNonNull_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_WasmBrOnNonNull_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_WasmBrOnNonNull_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmBrOnNonNull_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmBrOnNonNull_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmBrOnNonNull_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmBrOnNonNull_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmBrOnNonNull_Test),
    pub Setup:
        unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmBrOnNonNull_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmTurbofan_WasmBrOnNonNull_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmTurbofan_WasmBrOnNonNull_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmTurbofan_WasmBrOnNonNull_Test_vtable {
        destroy: WasmGCTest_RunWasmTurbofan_WasmBrOnNonNull_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmTurbofan_WasmBrOnNonNull_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmTurbofan_WasmBrOnNonNull_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmTurbofan_WasmBrOnNonNull_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_WasmBrOnNonNull(test_execution_tier::kTurbofan); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmTurbofan_WasmBrOnNonNull_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmTurbofan_WasmBrOnNonNull_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmTurbofan_WasmBrOnNonNull_Test_test_info_() {
    *WasmGCTest_RunWasmTurbofan_WasmBrOnNonNull_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4047);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_WasmBrOnNonNull".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    456,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                456,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                456,
            ),
            unique_ptr_4047::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmTurbofan_WasmBrOnNonNull_Test>>(
                    TestFactoryImpl::<WasmGCTest_RunWasmTurbofan_WasmBrOnNonNull_Test>::internal_new_83cd5(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTest_RunWasmTurbofan_WasmBrOnNonNull_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_RefCast(execution_tier: TestExecutionTier) {
    rt::local!(tester, WasmGCTester);
    WasmGCTester::ctor(tester, execution_tier);
    let _tester = rt::guard(tester);
    let supertype = WasmGCTester::DefineStruct(
        tester,
        initializer_list_pair_ValueType_bool {
            __begin_: &[pair::<ValueType, bool>::new_IndependentValueType_ref_bool_0(kWasmI32, true)]
                as *const [pair<ValueType, bool>; 1] as *const pair<ValueType, bool>,
            __size_: 1,
        },
        kNoSuperType,
        false,
    );
    let supertype_index = supertype.ref_index();
    let subtype1 = WasmGCTester::DefineStruct(
        tester,
        initializer_list_pair_ValueType_bool {
            __begin_: &[
                pair::<ValueType, bool>::new_IndependentValueType_ref_bool_0(kWasmI32, true),
                pair::<ValueType, bool>::new_IndependentValueType_ref_bool_0(kWasmF32, false),
            ] as *const [pair<ValueType, bool>; 2] as *const pair<ValueType, bool>,
            __size_: 2,
        },
        supertype_index,
        false,
    );
    let subtype1_index = subtype1.ref_index();
    let subtype2 = WasmGCTester::DefineStruct(
        tester,
        initializer_list_pair_ValueType_bool {
            __begin_: &[
                pair::<ValueType, bool>::new_IndependentValueType_ref_bool_0(kWasmI32, true),
                pair::<ValueType, bool>::new_IndependentValueType_ref_bool_0(kWasmI64, false),
            ] as *const [pair<ValueType, bool>; 2] as *const pair<ValueType, bool>,
            __size_: 2,
        },
        supertype_index,
        false,
    );
    let subtype2_index = subtype2.ref_index();
    let mut super_sig = rt::room!(FixedSizeSignature_ValueType_1_1);
    {
        let mut t_1 = rt::room!(FixedSizeSignature_ValueType_0_1);
        internal_FixedSizeSignature_bf14f::<ValueType>::Params_ValueType(&raw mut t_1, ValueType::RefNull(subtype1));
        FixedSizeSignature_ValueType_0_1::Returns_ValueType(
            &raw mut super_sig,
            &raw mut t_1,
            ValueType::RefNull(supertype),
        );
    }
    let mut sub_sig1 = rt::room!(FixedSizeSignature_ValueType_1_1);
    {
        let mut t_2 = rt::room!(FixedSizeSignature_ValueType_0_1);
        internal_FixedSizeSignature_bf14f::<ValueType>::Params_ValueType(&raw mut t_2, ValueType::RefNull(supertype));
        FixedSizeSignature_ValueType_0_1::Returns_ValueType(
            &raw mut sub_sig1,
            &raw mut t_2,
            ValueType::RefNull(subtype1),
        );
    }
    let mut sub_sig2 = rt::room!(FixedSizeSignature_ValueType_1_1);
    {
        let mut t_3 = rt::room!(FixedSizeSignature_ValueType_0_1);
        internal_FixedSizeSignature_bf14f::<ValueType>::Params_ValueType(&raw mut t_3, ValueType::RefNull(supertype));
        FixedSizeSignature_ValueType_0_1::Returns_ValueType(
            &raw mut sub_sig2,
            &raw mut t_3,
            ValueType::RefNull(subtype2),
        );
    }
    let function_type =
        WasmGCTester::DefineSignature(tester, &raw mut super_sig as *mut Signature<ValueType>, kNoSuperType, false);
    let function_type_index = function_type.ref_index();
    let function_subtype1 = WasmGCTester::DefineSignature(
        tester,
        &raw mut sub_sig1 as *mut Signature<ValueType>,
        function_type_index,
        false,
    );
    let function_subtype1_index = function_subtype1.ref_index();
    let function_subtype2 = WasmGCTester::DefineSignature(
        tester,
        &raw mut sub_sig2 as *mut Signature<ValueType>,
        function_type_index,
        false,
    );
    let function_subtype2_index = function_subtype2.ref_index();
    let function_index = WasmGCTester::DefineFunction_ModuleTypeIndex(
        tester,
        function_subtype1_index,
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprF32Const as u8,
                base_bit_cast_T_144_2b5b3::<f32, i32>(&2e01) as u8,
                (base_bit_cast_T_144_2b5b3::<f32, u32>(&2e01) >> 8) as u8,
                (base_bit_cast_T_144_2b5b3::<f32, u32>(&2e01) >> 16) as u8,
                (base_bit_cast_T_144_2b5b3::<f32, u32>(&2e01) >> 24) as u8,
                kGCPrefix as u8,
                kExprStructNew as u8,
                ToByte_ModuleTypeIndex(subtype1_index),
                kExprEnd as u8,
            ] as *const [u8; 15] as *const u8,
            __size_: 15,
        },
    );
    // Just so this function counts as "declared".
    WasmGCTester::AddGlobal(
        tester,
        ValueType::RefNull(function_type),
        false,
        WasmInitExpr::RefFuncConst(function_index as u32),
    );
    let kTestSuccessful = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[ValueType::RefNull(supertype)] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprF32Const as u8,
                base_bit_cast_T_144_2b5b3::<f32, i32>(&2e01) as u8,
                (base_bit_cast_T_144_2b5b3::<f32, u32>(&2e01) >> 8) as u8,
                (base_bit_cast_T_144_2b5b3::<f32, u32>(&2e01) >> 16) as u8,
                (base_bit_cast_T_144_2b5b3::<f32, u32>(&2e01) >> 24) as u8,
                kGCPrefix as u8,
                kExprStructNew as u8,
                ToByte_ModuleTypeIndex(subtype1_index),
                kExprLocalSet as u8,
                0u8,
                kExprLocalGet as u8,
                0u8,
                kGCPrefix as u8,
                kExprRefCast as u8,
                ToByte_ModuleTypeIndex(subtype1_index),
                kGCPrefix as u8,
                kExprStructGet as u8,
                ToByte_ModuleTypeIndex(subtype1_index),
                0u8,
                kExprEnd as u8,
            ] as *const [u8; 26] as *const u8,
            __size_: 26,
        },
    );
    let kTestFailed = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[ValueType::RefNull(supertype)] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprF32Const as u8,
                base_bit_cast_T_144_2b5b3::<f32, i32>(&2e01) as u8,
                (base_bit_cast_T_144_2b5b3::<f32, u32>(&2e01) >> 8) as u8,
                (base_bit_cast_T_144_2b5b3::<f32, u32>(&2e01) >> 16) as u8,
                (base_bit_cast_T_144_2b5b3::<f32, u32>(&2e01) >> 24) as u8,
                kGCPrefix as u8,
                kExprStructNew as u8,
                ToByte_ModuleTypeIndex(subtype1_index),
                kExprLocalSet as u8,
                0u8,
                kExprLocalGet as u8,
                0u8,
                kGCPrefix as u8,
                kExprRefCast as u8,
                ToByte_ModuleTypeIndex(subtype2_index),
                kGCPrefix as u8,
                kExprStructGet as u8,
                ToByte_ModuleTypeIndex(subtype2_index),
                0u8,
                kExprEnd as u8,
            ] as *const [u8; 26] as *const u8,
            __size_: 26,
        },
    );
    let kFuncTestSuccessfulSuper = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[ValueType::RefNull(function_type)] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprRefFunc as u8,
                function_index,
                kExprLocalSet as u8,
                0u8,
                kExprLocalGet as u8,
                0u8,
                kGCPrefix as u8,
                kExprRefCast as u8,
                ToByte_ModuleTypeIndex(function_type_index),
                kExprDrop as u8,
                kExprI32Const as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprEnd as u8,
            ] as *const [u8; 17] as *const u8,
            __size_: 17,
        },
    );
    let kFuncTestSuccessfulSub = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[ValueType::RefNull(function_type)] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprRefFunc as u8,
                function_index,
                kExprLocalSet as u8,
                0u8,
                kExprLocalGet as u8,
                0u8,
                kGCPrefix as u8,
                kExprRefCast as u8,
                ToByte_ModuleTypeIndex(function_subtype1_index),
                kExprDrop as u8,
                kExprI32Const as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprEnd as u8,
            ] as *const [u8; 17] as *const u8,
            __size_: 17,
        },
    );
    let kFuncTestFailed = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[ValueType::RefNull(function_type)] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprRefFunc as u8,
                function_index,
                kExprLocalSet as u8,
                0u8,
                kExprLocalGet as u8,
                0u8,
                kGCPrefix as u8,
                kExprRefCast as u8,
                ToByte_ModuleTypeIndex(function_subtype2_index),
                kExprDrop as u8,
                kExprI32Const as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprEnd as u8,
            ] as *const [u8; 17] as *const u8,
            __size_: 17,
        },
    );
    WasmGCTester::CompileModule(tester);
    WasmGCTester::CheckResult(tester, kTestSuccessful as u32, 10);
    WasmGCTester::CheckHasThrown(tester, kTestFailed as u32, rt::EMPTY.as_ptr());
    WasmGCTester::CheckResult(tester, kFuncTestSuccessfulSuper as u32, 0);
    WasmGCTester::CheckResult(tester, kFuncTestSuccessfulSub as u32, 0);
    WasmGCTester::CheckHasThrown(tester, kFuncTestFailed as u32, rt::EMPTY.as_ptr());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_RefCast_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_RefCast_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_RefCast_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_RefCast_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_RefCast_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_RefCast_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_RefCast_Test),
    pub Setup: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_RefCast_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmLiftoff_RefCast_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmLiftoff_RefCast_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmLiftoff_RefCast_Test_vtable {
        destroy: WasmGCTest_RunWasmLiftoff_RefCast_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmLiftoff_RefCast_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmLiftoff_RefCast_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmLiftoff_RefCast_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_RefCast(test_execution_tier::kLiftoff); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmLiftoff_RefCast_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmLiftoff_RefCast_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmLiftoff_RefCast_Test_test_info_() {
    *WasmGCTest_RunWasmLiftoff_RefCast_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_915c);
            <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmLiftoff_RefCast".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        496,
                    );
                    t_2.live()
                },
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                    496,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                    496,
                ),
                unique_ptr_915c::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmLiftoff_RefCast_Test>>(
                        TestFactoryImpl::<WasmGCTest_RunWasmLiftoff_RefCast_Test>::internal_new_5fe90(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl WasmGCTest_RunWasmLiftoff_RefCast_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_RefCast_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_RefCast_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_RefCast_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_RefCast_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_RefCast_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_RefCast_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_RefCast_Test),
    pub Setup: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_RefCast_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmTurbofan_RefCast_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmTurbofan_RefCast_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmTurbofan_RefCast_Test_vtable {
        destroy: WasmGCTest_RunWasmTurbofan_RefCast_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmTurbofan_RefCast_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmTurbofan_RefCast_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmTurbofan_RefCast_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_RefCast(test_execution_tier::kTurbofan); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmTurbofan_RefCast_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmTurbofan_RefCast_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmTurbofan_RefCast_Test_test_info_() {
    *WasmGCTest_RunWasmTurbofan_RefCast_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_5e37_e5e37);
            <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmTurbofan_RefCast".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        496,
                    );
                    t_2.live()
                },
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                    496,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                    496,
                ),
                __Cr_unique_ptr_5e37_e5e37::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmTurbofan_RefCast_Test>>(
                        TestFactoryImpl::<WasmGCTest_RunWasmTurbofan_RefCast_Test>::internal_new_dbb37(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl WasmGCTest_RunWasmTurbofan_RefCast_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_RefCastNoChecks(execution_tier: TestExecutionTier) {
    rt::local!(scope, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(scope, &raw mut (*v8_flags.p()).wasm_assume_ref_cast_succeeds, true);
    let _scope = rt::guard(scope);
    rt::local!(tester, WasmGCTester);
    WasmGCTester::ctor(tester, execution_tier);
    let _tester = rt::guard(tester);
    let supertype = WasmGCTester::DefineStruct(
        tester,
        initializer_list_pair_ValueType_bool {
            __begin_: &[pair::<ValueType, bool>::new_IndependentValueType_ref_bool_0(kWasmI32, true)]
                as *const [pair<ValueType, bool>; 1] as *const pair<ValueType, bool>,
            __size_: 1,
        },
        kNoSuperType,
        false,
    );
    let supertype_index = supertype.ref_index();
    let subtype1 = WasmGCTester::DefineStruct(
        tester,
        initializer_list_pair_ValueType_bool {
            __begin_: &[
                pair::<ValueType, bool>::new_IndependentValueType_ref_bool_0(kWasmI32, true),
                pair::<ValueType, bool>::new_IndependentValueType_ref_bool_0(kWasmF32, true),
            ] as *const [pair<ValueType, bool>; 2] as *const pair<ValueType, bool>,
            __size_: 2,
        },
        supertype_index,
        false,
    );
    let subtype1_index = subtype1.ref_index();
    let kTestSuccessful = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[ValueType::RefNull(supertype)] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kGCPrefix as u8,
                kExprStructNewDefault as u8,
                ToByte_ModuleTypeIndex(subtype1_index),
                kExprLocalSet as u8,
                0,
                kExprLocalGet as u8,
                0,
                kGCPrefix as u8,
                kExprRefCast as u8,
                ToByte_ModuleTypeIndex(subtype1_index),
                kGCPrefix as u8,
                kExprStructGet as u8,
                ToByte_ModuleTypeIndex(subtype1_index),
                0,
                kExprEnd as u8,
            ] as *const [u8; 15] as *const u8,
            __size_: 15,
        },
    );
    WasmGCTester::CompileModule(tester);
    WasmGCTester::CheckResult(tester, kTestSuccessful as u32, 0);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_RefCastNoChecks_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_RefCastNoChecks_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_RefCastNoChecks_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_RefCastNoChecks_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_RefCastNoChecks_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_RefCastNoChecks_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_RefCastNoChecks_Test),
    pub Setup:
        unsafe fn(*mut WasmGCTest_RunWasmLiftoff_RefCastNoChecks_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmLiftoff_RefCastNoChecks_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmLiftoff_RefCastNoChecks_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmLiftoff_RefCastNoChecks_Test_vtable {
        destroy: WasmGCTest_RunWasmLiftoff_RefCastNoChecks_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmLiftoff_RefCastNoChecks_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmLiftoff_RefCastNoChecks_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmLiftoff_RefCastNoChecks_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_RefCastNoChecks(test_execution_tier::kLiftoff); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmLiftoff_RefCastNoChecks_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmLiftoff_RefCastNoChecks_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmLiftoff_RefCastNoChecks_Test_test_info_() {
    *WasmGCTest_RunWasmLiftoff_RefCastNoChecks_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1dc3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_RefCastNoChecks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    573,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                573,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                573,
            ),
            unique_ptr_1dc3::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmLiftoff_RefCastNoChecks_Test>>(
                    TestFactoryImpl::<WasmGCTest_RunWasmLiftoff_RefCastNoChecks_Test>::internal_new_40074(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTest_RunWasmLiftoff_RefCastNoChecks_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_RefCastNoChecks_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_RefCastNoChecks_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_RefCastNoChecks_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_RefCastNoChecks_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_RefCastNoChecks_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_RefCastNoChecks_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_RefCastNoChecks_Test),
    pub Setup:
        unsafe fn(*mut WasmGCTest_RunWasmTurbofan_RefCastNoChecks_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmTurbofan_RefCastNoChecks_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmTurbofan_RefCastNoChecks_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmTurbofan_RefCastNoChecks_Test_vtable {
        destroy: WasmGCTest_RunWasmTurbofan_RefCastNoChecks_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmTurbofan_RefCastNoChecks_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmTurbofan_RefCastNoChecks_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmTurbofan_RefCastNoChecks_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_RefCastNoChecks(test_execution_tier::kTurbofan); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmTurbofan_RefCastNoChecks_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmTurbofan_RefCastNoChecks_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmTurbofan_RefCastNoChecks_Test_test_info_() {
    *WasmGCTest_RunWasmTurbofan_RefCastNoChecks_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8a08);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_RefCastNoChecks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    573,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                573,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                573,
            ),
            unique_ptr_8a08::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmTurbofan_RefCastNoChecks_Test>>(
                    TestFactoryImpl::<WasmGCTest_RunWasmTurbofan_RefCastNoChecks_Test>::internal_new_a334e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTest_RunWasmTurbofan_RefCastNoChecks_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_RefCastAbstractNoChecks(execution_tier: TestExecutionTier) {
    rt::local!(scope, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(scope, &raw mut (*v8_flags.p()).wasm_assume_ref_cast_succeeds, true);
    let _scope = rt::guard(scope);
    rt::local!(tester, WasmGCTester);
    WasmGCTester::ctor(tester, execution_tier);
    let _tester = rt::guard(tester);
    let struct_type = WasmGCTester::DefineStruct(
        tester,
        initializer_list_pair_ValueType_bool {
            __begin_: &[pair::<ValueType, bool>::new_IndependentValueType_ref_bool_0(kWasmI32, true)]
                as *const [pair<ValueType, bool>; 1] as *const pair<ValueType, bool>,
            __size_: 1,
        },
        kNoSuperType,
        false,
    );
    let struct_index = struct_type.ref_index();
    let kTestSuccessful = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[kWasmAnyRef.base.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kGCPrefix as u8,
                kExprStructNewDefault as u8,
                ToByte_ModuleTypeIndex(struct_index),
                kExprLocalSet as u8,
                0u8,
                kExprLocalGet as u8,
                0u8,
                kGCPrefix as u8,
                kExprRefCast as u8,
                ToByte_ValueTypeCode(kStructRefCode),
                kGCPrefix as u8,
                kExprRefCast as u8,
                ToByte_ModuleTypeIndex(struct_index),
                kGCPrefix as u8,
                kExprStructGet as u8,
                ToByte_ModuleTypeIndex(struct_index),
                0u8,
                kExprEnd as u8,
            ] as *const [u8; 18] as *const u8,
            __size_: 18,
        },
    );
    WasmGCTester::CompileModule(tester);
    WasmGCTester::CheckResult(tester, kTestSuccessful as u32, 0);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_RefCastAbstractNoChecks_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_RefCastAbstractNoChecks_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_RefCastAbstractNoChecks_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_RefCastAbstractNoChecks_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_RefCastAbstractNoChecks_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_RefCastAbstractNoChecks_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_RefCastAbstractNoChecks_Test),
    pub Setup: unsafe fn(
        *mut WasmGCTest_RunWasmLiftoff_RefCastAbstractNoChecks_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmLiftoff_RefCastAbstractNoChecks_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmLiftoff_RefCastAbstractNoChecks_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmLiftoff_RefCastAbstractNoChecks_Test_vtable {
        destroy: WasmGCTest_RunWasmLiftoff_RefCastAbstractNoChecks_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmLiftoff_RefCastAbstractNoChecks_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmLiftoff_RefCastAbstractNoChecks_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmLiftoff_RefCastAbstractNoChecks_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_RefCastAbstractNoChecks(test_execution_tier::kLiftoff); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmLiftoff_RefCastAbstractNoChecks_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmLiftoff_RefCastAbstractNoChecks_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmLiftoff_RefCastAbstractNoChecks_Test_test_info_() {
    *WasmGCTest_RunWasmLiftoff_RefCastAbstractNoChecks_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_e162_6e162);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_RefCastAbstractNoChecks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    594,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                594,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                594,
            ),
            __Cr_unique_ptr_e162_6e162::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmLiftoff_RefCastAbstractNoChecks_Test>>(
                    TestFactoryImpl::<WasmGCTest_RunWasmLiftoff_RefCastAbstractNoChecks_Test>::internal_new_0ca95(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTest_RunWasmLiftoff_RefCastAbstractNoChecks_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_RefCastAbstractNoChecks_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_RefCastAbstractNoChecks_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_RefCastAbstractNoChecks_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_RefCastAbstractNoChecks_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_RefCastAbstractNoChecks_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_RefCastAbstractNoChecks_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_RefCastAbstractNoChecks_Test),
    pub Setup: unsafe fn(
        *mut WasmGCTest_RunWasmTurbofan_RefCastAbstractNoChecks_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmTurbofan_RefCastAbstractNoChecks_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmTurbofan_RefCastAbstractNoChecks_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmTurbofan_RefCastAbstractNoChecks_Test_vtable {
        destroy: WasmGCTest_RunWasmTurbofan_RefCastAbstractNoChecks_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmTurbofan_RefCastAbstractNoChecks_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmTurbofan_RefCastAbstractNoChecks_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmTurbofan_RefCastAbstractNoChecks_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_RefCastAbstractNoChecks(test_execution_tier::kTurbofan); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmTurbofan_RefCastAbstractNoChecks_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmTurbofan_RefCastAbstractNoChecks_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmTurbofan_RefCastAbstractNoChecks_Test_test_info_() {
    *WasmGCTest_RunWasmTurbofan_RefCastAbstractNoChecks_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6266);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_RefCastAbstractNoChecks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    594,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                594,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                594,
            ),
            unique_ptr_6266::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmTurbofan_RefCastAbstractNoChecks_Test>>(
                    TestFactoryImpl::<WasmGCTest_RunWasmTurbofan_RefCastAbstractNoChecks_Test>::internal_new_61dc3(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTest_RunWasmTurbofan_RefCastAbstractNoChecks_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_BrOnCast(execution_tier: TestExecutionTier) {
    rt::local!(tester, WasmGCTester);
    WasmGCTester::ctor(tester, execution_tier);
    let _tester = rt::guard(tester);
    let type_ = WasmGCTester::DefineStruct(
        tester,
        initializer_list_pair_ValueType_bool {
            __begin_: &[pair::<ValueType, bool>::new_IndependentValueType_ref_bool_0(kWasmI32, true)]
                as *const [pair<ValueType, bool>; 1] as *const pair<ValueType, bool>,
            __size_: 1,
        },
        kNoSuperType,
        false,
    );
    let type_index = type_.ref_index();
    let other_type = WasmGCTester::DefineStruct(
        tester,
        initializer_list_pair_ValueType_bool {
            __begin_: &[pair::<ValueType, bool>::new_IndependentValueType_ref_bool_0(kWasmF32, true)]
                as *const [pair<ValueType, bool>; 1] as *const pair<ValueType, bool>,
            __size_: 1,
        },
        kNoSuperType,
        false,
    );
    let other_type_index = other_type.ref_index();
    // Pipe a struct through a local so it's statically typed
    // as structref.
    // The type check fails, so this branch isn't taken.
    // This branch is taken.
    // Not executed due to the branch.
    let kTestStructStatic = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[kWasmI32.to_ValueType(), kWasmStructRef.base.to_ValueType()] as *const [ValueType; 2]
                as *const ValueType,
            __size_: 2,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprBlock as u8,
                if ValueType::RefNull(type_).base.kind() == kRef { kRefCode } else { kRefNullCode },
                (HeapType::code(&ValueType::RefNull(type_).heap_type()) & 0x7f) as u8,
                kExprI32Const as u8,
                (111 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((111i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((111i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((111i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((111i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                0u8,
                kExprF32Const as u8,
                base_bit_cast_T_144_2b5b3::<f32, i32>(&(1.0f64 as f32)) as u8,
                (base_bit_cast_T_144_2b5b3::<f32, u32>(&(1.0f64 as f32)) >> 8) as u8,
                (base_bit_cast_T_144_2b5b3::<f32, u32>(&(1.0f64 as f32)) >> 16) as u8,
                (base_bit_cast_T_144_2b5b3::<f32, u32>(&(1.0f64 as f32)) >> 24) as u8,
                kGCPrefix as u8,
                kExprStructNew as u8,
                ToByte_ModuleTypeIndex(other_type_index),
                kExprLocalSet as u8,
                1u8,
                kExprLocalGet as u8,
                1u8,
                kGCPrefix as u8,
                kExprBrOnCast as u8,
                1u8,
                0u8,
                ToByte_ValueTypeCode(kStructRefCode),
                ToByte_ModuleTypeIndex(type_index),
                kExprDrop as u8,
                kExprI32Const as u8,
                (221 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((221i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((221i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((221i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((221i32 >> 28) & ((1 << 7) - 1)) as u8,
                /* (Final result) - 1 */ kExprLocalSet as u8,
                0u8,
                kExprI32Const as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprStructNew as u8,
                ToByte_ModuleTypeIndex(type_index),
                kExprLocalSet as u8,
                1u8,
                kExprLocalGet as u8,
                1u8,
                kGCPrefix as u8,
                kExprBrOnCast as u8,
                1u8,
                0u8,
                ToByte_ValueTypeCode(kStructRefCode),
                ToByte_ModuleTypeIndex(type_index),
                kGCPrefix as u8,
                kExprRefCast as u8,
                ToByte_ModuleTypeIndex(type_index),
                kExprI32Const as u8,
                (77 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((333i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((333i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((333i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((333i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                0u8,
                kExprEnd as u8,
                kGCPrefix as u8,
                kExprStructGet as u8,
                ToByte_ModuleTypeIndex(type_index),
                0u8,
                kExprLocalGet as u8,
                0u8,
                kExprI32Add as u8,
                kExprEnd as u8,
            ] as *const [u8; 77] as *const u8,
            __size_: 77,
        },
    );
    // Pipe a struct through a local so it's statically typed as
    // structref.
    // The type check fails, so this branch isn't taken.
    // This branch is taken.
    // Not executed due to the branch.
    let kTestStructStaticNull = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[kWasmI32.to_ValueType(), kWasmStructRef.base.to_ValueType()] as *const [ValueType; 2]
                as *const ValueType,
            __size_: 2,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprBlock as u8,
                if ValueType::RefNull(type_).base.kind() == kRef { kRefCode } else { kRefNullCode },
                (HeapType::code(&ValueType::RefNull(type_).heap_type()) & 0x7f) as u8,
                kExprI32Const as u8,
                (111 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((111i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((111i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((111i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((111i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                0u8,
                kExprF32Const as u8,
                base_bit_cast_T_144_2b5b3::<f32, i32>(&(1.0f64 as f32)) as u8,
                (base_bit_cast_T_144_2b5b3::<f32, u32>(&(1.0f64 as f32)) >> 8) as u8,
                (base_bit_cast_T_144_2b5b3::<f32, u32>(&(1.0f64 as f32)) >> 16) as u8,
                (base_bit_cast_T_144_2b5b3::<f32, u32>(&(1.0f64 as f32)) >> 24) as u8,
                kGCPrefix as u8,
                kExprStructNew as u8,
                ToByte_ModuleTypeIndex(other_type_index),
                kExprLocalSet as u8,
                1u8,
                kExprLocalGet as u8,
                1u8,
                kGCPrefix as u8,
                kExprBrOnCast as u8,
                1u8,
                0u8,
                ToByte_ValueTypeCode(kStructRefCode),
                ToByte_ModuleTypeIndex(type_index),
                kExprDrop as u8,
                kExprI32Const as u8,
                (221 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((221i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((221i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((221i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((221i32 >> 28) & ((1 << 7) - 1)) as u8,
                /* (Final result) - 1 */ kExprLocalSet as u8,
                0u8,
                kExprI32Const as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprStructNew as u8,
                ToByte_ModuleTypeIndex(type_index),
                kExprLocalSet as u8,
                1u8,
                kExprLocalGet as u8,
                1u8,
                kGCPrefix as u8,
                kExprBrOnCast as u8,
                3u8,
                0u8,
                ToByte_ValueTypeCode(kStructRefCode),
                ToByte_ModuleTypeIndex(type_index),
                kGCPrefix as u8,
                kExprRefCast as u8,
                ToByte_ModuleTypeIndex(type_index),
                kExprI32Const as u8,
                (77 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((333i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((333i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((333i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((333i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                0u8,
                kExprEnd as u8,
                kGCPrefix as u8,
                kExprStructGet as u8,
                ToByte_ModuleTypeIndex(type_index),
                0u8,
                kExprLocalGet as u8,
                0u8,
                kExprI32Add as u8,
                kExprEnd as u8,
            ] as *const [u8; 77] as *const u8,
            __size_: 77,
        },
    );
    // Not taken for nullref.
    let kTestNull = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[kWasmI32.to_ValueType(), kWasmStructRef.base.to_ValueType()] as *const [ValueType; 2]
                as *const ValueType,
            __size_: 2,
        },
        initializer_list::<u8> {
            __begin_: &[
                /* Traps */ kExprBlock as u8,
                if ValueType::RefNull(type_).base.kind() == kRef { kRefCode } else { kRefNullCode },
                (HeapType::code(&ValueType::RefNull(type_).heap_type()) & 0x7f) as u8,
                kExprI32Const as u8,
                (111 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((111i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((111i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((111i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((111i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                0u8,
                /* Put a nullref onto the value stack. */ kExprLocalGet as u8,
                1u8,
                kGCPrefix as u8,
                kExprBrOnCast as u8,
                1u8,
                0u8,
                ToByte_ValueTypeCode(kStructRefCode),
                ToByte_ModuleTypeIndex(type_index),
                kGCPrefix as u8,
                kExprRefCast as u8,
                ToByte_ModuleTypeIndex(type_index),
                kExprEnd as u8,
                kExprDrop as u8,
                kExprLocalGet as u8,
                0u8,
                kExprEnd as u8,
            ] as *const [u8; 27] as *const u8,
            __size_: 27,
        },
    );
    // "br_on_cast null" also branches on null, treating it as a successful cast.
    // Taken for nullref with br_on_cast null.
    let kTestNullNull = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[kWasmI32.to_ValueType(), kWasmStructRef.base.to_ValueType()] as *const [ValueType; 2]
                as *const ValueType,
            __size_: 2,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprBlock as u8,
                if ValueType::RefNull(type_).base.kind() == kRef { kRefCode } else { kRefNullCode },
                (HeapType::code(&ValueType::RefNull(type_).heap_type()) & 0x7f) as u8,
                kExprI32Const as u8,
                (111 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((111i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((111i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((111i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((111i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalSet as u8,
                0u8,
                /* Put a nullref onto the value stack. */ kExprLocalGet as u8,
                1u8,
                kGCPrefix as u8,
                kExprBrOnCast as u8,
                3u8,
                0u8,
                ToByte_ValueTypeCode(kStructRefCode),
                ToByte_ModuleTypeIndex(type_index),
                kGCPrefix as u8,
                kExprRefCast as u8,
                ToByte_ModuleTypeIndex(type_index),
                kExprEnd as u8,
                kExprDrop as u8,
                kExprLocalGet as u8,
                0u8,
                kExprEnd as u8,
            ] as *const [u8; 27] as *const u8,
            __size_: 27,
        },
    );
    // The inner block should take the early branch with a struct
    // on the stack.
    // Returning 123 is the unreachable failure case.
    // The outer block catches the struct left behind by the inner block
    // and reads its field.
    let kTypedAfterBranch = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[kWasmI32.to_ValueType(), kWasmStructRef.base.to_ValueType()] as *const [ValueType; 2]
                as *const ValueType,
            __size_: 2,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprStructNew as u8,
                ToByte_ModuleTypeIndex(type_index),
                kExprLocalSet as u8,
                1u8,
                kExprBlock as u8,
                kI32Code,
                kExprBlock as u8,
                if ValueType::Ref(type_).base.kind() == kRef { kRefCode } else { kRefNullCode },
                (HeapType::code(&ValueType::Ref(type_).heap_type()) & 0x7f) as u8,
                kExprLocalGet as u8,
                1u8,
                kGCPrefix as u8,
                kExprBrOnCast as u8,
                1u8,
                0u8,
                ToByte_ValueTypeCode(kStructRefCode),
                ToByte_ModuleTypeIndex(type_index),
                kExprI32Const as u8,
                (123 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((123i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((123i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((123i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((123i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprBr as u8,
                1u8,
                kExprEnd as u8,
                kGCPrefix as u8,
                kExprStructGet as u8,
                ToByte_ModuleTypeIndex(type_index),
                0u8,
                kExprEnd as u8,
                kExprEnd as u8,
            ] as *const [u8; 39] as *const u8,
            __size_: 39,
        },
    );
    WasmGCTester::CompileModule(tester);
    WasmGCTester::CheckResult(tester, kTestStructStatic as u32, 222);
    WasmGCTester::CheckResult(tester, kTestStructStaticNull as u32, 222);
    WasmGCTester::CheckHasThrown(tester, kTestNull as u32, rt::EMPTY.as_ptr());
    WasmGCTester::CheckResult(tester, kTestNullNull as u32, 111);
    WasmGCTester::CheckResult(tester, kTypedAfterBranch as u32, 42);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_BrOnCast_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_BrOnCast_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_BrOnCast_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_BrOnCast_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_BrOnCast_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_BrOnCast_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_BrOnCast_Test),
    pub Setup: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_BrOnCast_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmLiftoff_BrOnCast_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmLiftoff_BrOnCast_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmLiftoff_BrOnCast_Test_vtable {
        destroy: WasmGCTest_RunWasmLiftoff_BrOnCast_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmLiftoff_BrOnCast_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmLiftoff_BrOnCast_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmLiftoff_BrOnCast_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_BrOnCast(test_execution_tier::kLiftoff); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmLiftoff_BrOnCast_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmLiftoff_BrOnCast_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmLiftoff_BrOnCast_Test_test_info_() {
    *WasmGCTest_RunWasmLiftoff_BrOnCast_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_6ba6);
            <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmLiftoff_BrOnCast".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        614,
                    );
                    t_2.live()
                },
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                    614,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                    614,
                ),
                unique_ptr_6ba6::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmLiftoff_BrOnCast_Test>>(
                        TestFactoryImpl::<WasmGCTest_RunWasmLiftoff_BrOnCast_Test>::internal_new_d556a(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl WasmGCTest_RunWasmLiftoff_BrOnCast_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_BrOnCast_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_BrOnCast_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_BrOnCast_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_BrOnCast_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_BrOnCast_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_BrOnCast_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_BrOnCast_Test),
    pub Setup: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_BrOnCast_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmTurbofan_BrOnCast_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmTurbofan_BrOnCast_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmTurbofan_BrOnCast_Test_vtable {
        destroy: WasmGCTest_RunWasmTurbofan_BrOnCast_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmTurbofan_BrOnCast_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmTurbofan_BrOnCast_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmTurbofan_BrOnCast_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_BrOnCast(test_execution_tier::kTurbofan); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmTurbofan_BrOnCast_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmTurbofan_BrOnCast_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmTurbofan_BrOnCast_Test_test_info_() {
    *WasmGCTest_RunWasmTurbofan_BrOnCast_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_d2ed);
            <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmTurbofan_BrOnCast".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        614,
                    );
                    t_2.live()
                },
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                    614,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                    614,
                ),
                unique_ptr_d2ed::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmTurbofan_BrOnCast_Test>>(
                        TestFactoryImpl::<WasmGCTest_RunWasmTurbofan_BrOnCast_Test>::internal_new_0a337(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl WasmGCTest_RunWasmTurbofan_BrOnCast_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_BrOnCastFail(execution_tier: TestExecutionTier) {
    rt::local!(tester, WasmGCTester);
    WasmGCTester::ctor(tester, execution_tier);
    let _tester = rt::guard(tester);
    let heaptype0 = WasmGCTester::DefineStruct(
        tester,
        initializer_list_pair_ValueType_bool {
            __begin_: &[pair::<ValueType, bool>::new_IndependentValueType_ref_bool_0(kWasmI32, true)]
                as *const [pair<ValueType, bool>; 1] as *const pair<ValueType, bool>,
            __size_: 1,
        },
        kNoSuperType,
        false,
    );
    let type0 = heaptype0.ref_index();
    let heaptype1 = WasmGCTester::DefineStruct(
        tester,
        initializer_list_pair_ValueType_bool {
            __begin_: &[
                pair::<ValueType, bool>::new_IndependentValueType_ref_bool_0(kWasmI64, true),
                pair::<ValueType, bool>::new_IndependentValueType_ref_bool_0(kWasmI32, true),
            ] as *const [pair<ValueType, bool>; 2] as *const pair<ValueType, bool>,
            __size_: 2,
        },
        kNoSuperType,
        false,
    );
    let type1 = heaptype1.ref_index();
    let field0_value: i32 = 5;
    let field1_value: i32 = 25;
    let null_value: i32 = 45;
    let kBranchTaken = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[kWasmStructRef.base.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprI64Const as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10isize >> 63) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                ((field1_value & ((1 << 7) - 1)) | 0x80) as u8,
                (((field1_value >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((field1_value >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((field1_value >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((field1_value >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprStructNew as u8,
                ToByte_ModuleTypeIndex(type1),
                kExprLocalSet as u8,
                0u8,
                kExprBlock as u8,
                kVoidCode,
                kExprBlock as u8,
                if kWasmStructRef.base.base.kind() == kRef { kRefCode } else { kRefNullCode },
                (HeapType::code(&kWasmStructRef.heap_type()) & 0x7f) as u8,
                kExprLocalGet as u8,
                0u8,
                kGCPrefix as u8,
                kExprBrOnCastFail as u8,
                1u8,
                0u8,
                ToByte_ValueTypeCode(kStructRefCode),
                ToByte_ModuleTypeIndex(type0),
                kGCPrefix as u8,
                kExprStructGet as u8,
                ToByte_ModuleTypeIndex(type0),
                0u8,
                kExprReturn as u8,
                kExprEnd as u8,
                kExprBrOnNull as u8,
                0u8,
                kGCPrefix as u8,
                kExprRefCast as u8,
                ToByte_ModuleTypeIndex(type1),
                kGCPrefix as u8,
                kExprStructGet as u8,
                ToByte_ModuleTypeIndex(type1),
                1u8,
                kExprReturn as u8,
                kExprEnd as u8,
                kExprI32Const as u8,
                ((null_value & ((1 << 7) - 1)) | 0x80) as u8,
                (((null_value >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((null_value >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((null_value >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((null_value >> 28) & ((1 << 7) - 1)) as u8,
                kExprEnd as u8,
            ] as *const [u8; 59] as *const u8,
            __size_: 59,
        },
    );
    let kBranchNotTaken = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[kWasmStructRef.base.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                ((field0_value & ((1 << 7) - 1)) | 0x80) as u8,
                (((field0_value >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((field0_value >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((field0_value >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((field0_value >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprStructNew as u8,
                ToByte_ModuleTypeIndex(type0),
                kExprLocalSet as u8,
                0u8,
                kExprBlock as u8,
                kVoidCode,
                kExprBlock as u8,
                if kWasmStructRef.base.base.kind() == kRef { kRefCode } else { kRefNullCode },
                (HeapType::code(&kWasmStructRef.heap_type()) & 0x7f) as u8,
                kExprLocalGet as u8,
                0u8,
                kGCPrefix as u8,
                kExprBrOnCastFail as u8,
                1u8,
                0u8,
                ToByte_ValueTypeCode(kStructRefCode),
                ToByte_ModuleTypeIndex(type0),
                kGCPrefix as u8,
                kExprStructGet as u8,
                ToByte_ModuleTypeIndex(type0),
                0u8,
                kExprReturn as u8,
                kExprEnd as u8,
                kExprBrOnNull as u8,
                0u8,
                kGCPrefix as u8,
                kExprRefCast as u8,
                ToByte_ModuleTypeIndex(type1),
                kGCPrefix as u8,
                kExprStructGet as u8,
                ToByte_ModuleTypeIndex(type1),
                1u8,
                kExprReturn as u8,
                kExprEnd as u8,
                kExprI32Const as u8,
                ((null_value & ((1 << 7) - 1)) | 0x80) as u8,
                (((null_value >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((null_value >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((null_value >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((null_value >> 28) & ((1 << 7) - 1)) as u8,
                kExprEnd as u8,
            ] as *const [u8; 48] as *const u8,
            __size_: 48,
        },
    );
    let kNull = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[kWasmStructRef.base.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprRefNull as u8,
                ToByte_ModuleTypeIndex(type0),
                kExprLocalSet as u8,
                0u8,
                kExprBlock as u8,
                kVoidCode,
                kExprBlock as u8,
                if kWasmStructRef.base.base.kind() == kRef { kRefCode } else { kRefNullCode },
                (HeapType::code(&kWasmStructRef.heap_type()) & 0x7f) as u8,
                kExprLocalGet as u8,
                0u8,
                kGCPrefix as u8,
                kExprBrOnCastFail as u8,
                1u8,
                0u8,
                ToByte_ValueTypeCode(kStructRefCode),
                ToByte_ModuleTypeIndex(type0),
                kGCPrefix as u8,
                kExprStructGet as u8,
                ToByte_ModuleTypeIndex(type0),
                0u8,
                kExprReturn as u8,
                kExprEnd as u8,
                kExprBrOnNull as u8,
                0u8,
                kGCPrefix as u8,
                kExprRefCast as u8,
                ToByte_ModuleTypeIndex(type1),
                kGCPrefix as u8,
                kExprStructGet as u8,
                ToByte_ModuleTypeIndex(type1),
                1u8,
                kExprReturn as u8,
                kExprEnd as u8,
                kExprI32Const as u8,
                ((null_value & ((1 << 7) - 1)) | 0x80) as u8,
                (((null_value >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((null_value >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((null_value >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((null_value >> 28) & ((1 << 7) - 1)) as u8,
                kExprEnd as u8,
            ] as *const [u8; 41] as *const u8,
            __size_: 41,
        },
    );
    let kUnrelatedTypes = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[ValueType::RefNull(heaptype1)] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprI64Const as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10isize >> 63) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                ((field1_value & ((1 << 7) - 1)) | 0x80) as u8,
                (((field1_value >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((field1_value >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((field1_value >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((field1_value >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprStructNew as u8,
                ToByte_ModuleTypeIndex(type1),
                kExprLocalSet as u8,
                0u8,
                kExprBlock as u8,
                kVoidCode,
                kExprBlock as u8,
                if kWasmStructRef.base.base.kind() == kRef { kRefCode } else { kRefNullCode },
                (HeapType::code(&kWasmStructRef.heap_type()) & 0x7f) as u8,
                kExprLocalGet as u8,
                0u8,
                kGCPrefix as u8,
                kExprBrOnCastFail as u8,
                1u8,
                0u8,
                ToByte_ValueTypeCode(kStructRefCode),
                ToByte_ModuleTypeIndex(type0),
                kGCPrefix as u8,
                kExprStructGet as u8,
                ToByte_ModuleTypeIndex(type0),
                0u8,
                kExprReturn as u8,
                kExprEnd as u8,
                kExprBrOnNull as u8,
                0u8,
                kGCPrefix as u8,
                kExprRefCast as u8,
                ToByte_ModuleTypeIndex(type1),
                kGCPrefix as u8,
                kExprStructGet as u8,
                ToByte_ModuleTypeIndex(type1),
                1u8,
                kExprReturn as u8,
                kExprEnd as u8,
                kExprI32Const as u8,
                ((null_value & ((1 << 7) - 1)) | 0x80) as u8,
                (((null_value >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((null_value >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((null_value >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((null_value >> 28) & ((1 << 7) - 1)) as u8,
                kExprEnd as u8,
            ] as *const [u8; 59] as *const u8,
            __size_: 59,
        },
    );
    let kBranchTakenStatic = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[kWasmStructRef.base.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprI64Const as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10isize >> 63) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                ((field1_value & ((1 << 7) - 1)) | 0x80) as u8,
                (((field1_value >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((field1_value >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((field1_value >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((field1_value >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprStructNew as u8,
                ToByte_ModuleTypeIndex(type1),
                kExprLocalSet as u8,
                0u8,
                kExprBlock as u8,
                kVoidCode,
                kExprBlock as u8,
                if kWasmStructRef.base.base.kind() == kRef { kRefCode } else { kRefNullCode },
                (HeapType::code(&kWasmStructRef.heap_type()) & 0x7f) as u8,
                kExprLocalGet as u8,
                0u8,
                kGCPrefix as u8,
                kExprBrOnCastFail as u8,
                1u8,
                0u8,
                ToByte_ValueTypeCode(kStructRefCode),
                ToByte_ModuleTypeIndex(type0),
                kGCPrefix as u8,
                kExprStructGet as u8,
                ToByte_ModuleTypeIndex(type0),
                0u8,
                kExprReturn as u8,
                kExprEnd as u8,
                kExprBrOnNull as u8,
                0u8,
                kGCPrefix as u8,
                kExprRefCast as u8,
                ToByte_ModuleTypeIndex(type1),
                kGCPrefix as u8,
                kExprStructGet as u8,
                ToByte_ModuleTypeIndex(type1),
                1u8,
                kExprReturn as u8,
                kExprEnd as u8,
                kExprI32Const as u8,
                ((null_value & ((1 << 7) - 1)) | 0x80) as u8,
                (((null_value >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((null_value >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((null_value >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((null_value >> 28) & ((1 << 7) - 1)) as u8,
                kExprEnd as u8,
            ] as *const [u8; 59] as *const u8,
            __size_: 59,
        },
    );
    WasmGCTester::CompileModule(tester);
    WasmGCTester::CheckResult(tester, kBranchTaken as u32, field1_value);
    WasmGCTester::CheckResult(tester, kBranchTakenStatic as u32, field1_value);
    WasmGCTester::CheckResult(tester, kBranchNotTaken as u32, field0_value);
    WasmGCTester::CheckResult(tester, kNull as u32, null_value);
    WasmGCTester::CheckResult(tester, kUnrelatedTypes as u32, field1_value);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_BrOnCastFail_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_BrOnCastFail_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_BrOnCastFail_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_BrOnCastFail_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_BrOnCastFail_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_BrOnCastFail_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_BrOnCastFail_Test),
    pub Setup: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_BrOnCastFail_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmLiftoff_BrOnCastFail_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmLiftoff_BrOnCastFail_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmLiftoff_BrOnCastFail_Test_vtable {
        destroy: WasmGCTest_RunWasmLiftoff_BrOnCastFail_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmLiftoff_BrOnCastFail_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmLiftoff_BrOnCastFail_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmLiftoff_BrOnCastFail_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_BrOnCastFail(test_execution_tier::kLiftoff); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmLiftoff_BrOnCastFail_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmLiftoff_BrOnCastFail_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmLiftoff_BrOnCastFail_Test_test_info_() {
    *WasmGCTest_RunWasmLiftoff_BrOnCastFail_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_7ce2_87ce2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_BrOnCastFail".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    710,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                710,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                710,
            ),
            __Cr_unique_ptr_7ce2_87ce2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmLiftoff_BrOnCastFail_Test>>(
                    TestFactoryImpl::<WasmGCTest_RunWasmLiftoff_BrOnCastFail_Test>::internal_new_bcca8(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTest_RunWasmLiftoff_BrOnCastFail_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_BrOnCastFail_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_BrOnCastFail_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_BrOnCastFail_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_BrOnCastFail_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_BrOnCastFail_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_BrOnCastFail_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_BrOnCastFail_Test),
    pub Setup: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_BrOnCastFail_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmTurbofan_BrOnCastFail_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmTurbofan_BrOnCastFail_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmTurbofan_BrOnCastFail_Test_vtable {
        destroy: WasmGCTest_RunWasmTurbofan_BrOnCastFail_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmTurbofan_BrOnCastFail_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmTurbofan_BrOnCastFail_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmTurbofan_BrOnCastFail_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_BrOnCastFail(test_execution_tier::kTurbofan); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmTurbofan_BrOnCastFail_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmTurbofan_BrOnCastFail_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmTurbofan_BrOnCastFail_Test_test_info_() {
    *WasmGCTest_RunWasmTurbofan_BrOnCastFail_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7f18);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_BrOnCastFail".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    710,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                710,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                710,
            ),
            unique_ptr_7f18::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmTurbofan_BrOnCastFail_Test>>(
                    TestFactoryImpl::<WasmGCTest_RunWasmTurbofan_BrOnCastFail_Test>::internal_new_1d593(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTest_RunWasmTurbofan_BrOnCastFail_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_WasmRefEq(execution_tier: TestExecutionTier) {
    rt::local!(tester, WasmGCTester);
    WasmGCTester::ctor(tester, execution_tier);
    let _tester = rt::guard(tester);
    let type_ = WasmGCTester::DefineStruct(
        tester,
        initializer_list_pair_ValueType_bool {
            __begin_: &[
                pair::<ValueType, bool>::new_IndependentValueType_ref_bool_0(kWasmI32, true),
                pair::<ValueType, bool>::new_IndependentValueType_ref_bool_0(kWasmI32, true),
            ] as *const [pair<ValueType, bool>; 2] as *const pair<ValueType, bool>,
            __size_: 2,
        },
        kNoSuperType,
        false,
    );
    let type_index = type_.ref_index();
    let kRefTypes: [ValueType; 1] = [ref_(type_)];
    let kRefNullType = refNull(type_);
    let local_index: u8 = 0;
    // true
    // false
    // false
    // true
    let kFunc = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[kRefNullType] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (55 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((55i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((55i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((55i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((55i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (66 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((66i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((66i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((66i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((66i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprStructNew as u8,
                ToByte_ModuleTypeIndex(type_index),
                kExprLocalSet as u8,
                local_index,
                kExprLocalGet as u8,
                local_index,
                kExprLocalGet as u8,
                local_index,
                kExprRefEq as u8,
                kExprI32Const as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Shl as u8,
                kExprLocalGet as u8,
                local_index,
                kExprI32Const as u8,
                (55 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((55i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((55i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((55i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((55i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (66 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((66i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((66i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((66i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((66i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprStructNew as u8,
                ToByte_ModuleTypeIndex(type_index),
                kExprRefEq as u8,
                kExprI32Const as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Shl as u8,
                kExprLocalGet as u8,
                local_index,
                kExprRefNull as u8,
                ToByte_ModuleTypeIndex(type_index),
                kExprRefEq as u8,
                kExprI32Const as u8,
                (2 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((2i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((2i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Shl as u8,
                kExprRefNull as u8,
                ToByte_ModuleTypeIndex(type_index),
                kExprRefNull as u8,
                ToByte_ModuleTypeIndex(type_index),
                kExprRefEq as u8,
                kExprI32Const as u8,
                (3 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((3i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((3i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((3i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((3i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Shl as u8,
                kExprI32Add as u8,
                kExprI32Add as u8,
                kExprI32Add as u8,
                kExprEnd as u8,
            ] as *const [u8; 82] as *const u8,
            __size_: 82,
        },
    );
    WasmGCTester::CompileModule(tester);
    WasmGCTester::CheckResult(tester, kFunc as u32, 9);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_WasmRefEq_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_WasmRefEq_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmRefEq_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmRefEq_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmRefEq_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmRefEq_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmRefEq_Test),
    pub Setup: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmRefEq_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmLiftoff_WasmRefEq_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmLiftoff_WasmRefEq_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmLiftoff_WasmRefEq_Test_vtable {
        destroy: WasmGCTest_RunWasmLiftoff_WasmRefEq_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmLiftoff_WasmRefEq_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmLiftoff_WasmRefEq_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmLiftoff_WasmRefEq_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_WasmRefEq(test_execution_tier::kLiftoff); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmLiftoff_WasmRefEq_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmLiftoff_WasmRefEq_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmLiftoff_WasmRefEq_Test_test_info_() {
    *WasmGCTest_RunWasmLiftoff_WasmRefEq_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_ebbc);
            <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmLiftoff_WasmRefEq".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        779,
                    );
                    t_2.live()
                },
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                    779,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                    779,
                ),
                unique_ptr_ebbc::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmLiftoff_WasmRefEq_Test>>(
                        TestFactoryImpl::<WasmGCTest_RunWasmLiftoff_WasmRefEq_Test>::internal_new_8df7a(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl WasmGCTest_RunWasmLiftoff_WasmRefEq_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_WasmRefEq_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_WasmRefEq_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmRefEq_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmRefEq_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmRefEq_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmRefEq_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmRefEq_Test),
    pub Setup: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmRefEq_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmTurbofan_WasmRefEq_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmTurbofan_WasmRefEq_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmTurbofan_WasmRefEq_Test_vtable {
        destroy: WasmGCTest_RunWasmTurbofan_WasmRefEq_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmTurbofan_WasmRefEq_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmTurbofan_WasmRefEq_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmTurbofan_WasmRefEq_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_WasmRefEq(test_execution_tier::kTurbofan); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmTurbofan_WasmRefEq_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmTurbofan_WasmRefEq_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmTurbofan_WasmRefEq_Test_test_info_() {
    *WasmGCTest_RunWasmTurbofan_WasmRefEq_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_c417);
            <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmTurbofan_WasmRefEq".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        779,
                    );
                    t_2.live()
                },
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                    779,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                    779,
                ),
                unique_ptr_c417::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmTurbofan_WasmRefEq_Test>>(
                        TestFactoryImpl::<WasmGCTest_RunWasmTurbofan_WasmRefEq_Test>::internal_new_2bd95(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl WasmGCTest_RunWasmTurbofan_WasmRefEq_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_WasmPackedStructU(execution_tier: TestExecutionTier) {
    rt::local!(tester, WasmGCTester);
    WasmGCTester::ctor(tester, execution_tier);
    let _tester = rt::guard(tester);
    let type_ = WasmGCTester::DefineStruct(
        tester,
        initializer_list_pair_ValueType_bool {
            __begin_: &[
                pair::<ValueType, bool>::new_IndependentValueType_ref_bool_0(kWasmI8, true),
                pair::<ValueType, bool>::new_IndependentValueType_ref_bool_0(kWasmI16, true),
                pair::<ValueType, bool>::new_IndependentValueType_ref_bool_0(kWasmI32, true),
            ] as *const [pair<ValueType, bool>; 3] as *const pair<ValueType, bool>,
            __size_: 3,
        },
        kNoSuperType,
        false,
    );
    let type_index = type_.ref_index();
    let struct_type = refNull(type_);
    let local_index: u8 = 0;
    let expected_output_0: i32 = 0x1234;
    let expected_output_1: i32 = -1;
    let kF0 = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[struct_type] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                ((expected_output_0 & ((1 << 7) - 1)) | 0x80) as u8,
                (((expected_output_0 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((expected_output_0 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((expected_output_0 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((expected_output_0 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                ((expected_output_1 & ((1 << 7) - 1)) | 0x80) as u8,
                (((expected_output_1 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((expected_output_1 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((expected_output_1 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((expected_output_1 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (120 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0x12345678i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0x12345678i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0x12345678i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0x12345678i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprStructNew as u8,
                ToByte_ModuleTypeIndex(type_index),
                kExprLocalSet as u8,
                local_index,
                kExprLocalGet as u8,
                local_index,
                kGCPrefix as u8,
                kExprStructGetU as u8,
                ToByte_ModuleTypeIndex(type_index),
                0u8,
                kExprEnd as u8,
            ] as *const [u8; 30] as *const u8,
            __size_: 30,
        },
    );
    let kF1 = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[struct_type] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                ((expected_output_0 & ((1 << 7) - 1)) | 0x80) as u8,
                (((expected_output_0 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((expected_output_0 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((expected_output_0 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((expected_output_0 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                ((expected_output_1 & ((1 << 7) - 1)) | 0x80) as u8,
                (((expected_output_1 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((expected_output_1 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((expected_output_1 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((expected_output_1 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (120 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0x12345678i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0x12345678i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0x12345678i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0x12345678i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprStructNew as u8,
                ToByte_ModuleTypeIndex(type_index),
                kExprLocalSet as u8,
                local_index,
                kExprLocalGet as u8,
                local_index,
                kGCPrefix as u8,
                kExprStructGetU as u8,
                ToByte_ModuleTypeIndex(type_index),
                1u8,
                kExprEnd as u8,
            ] as *const [u8; 30] as *const u8,
            __size_: 30,
        },
    );
    WasmGCTester::CompileModule(tester);
    WasmGCTester::CheckResult(tester, kF0 as u32, expected_output_0 as u8 as i32);
    WasmGCTester::CheckResult(tester, kF1 as u32, expected_output_1 as u16 as i32);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_WasmPackedStructU_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_WasmPackedStructU_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmPackedStructU_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmPackedStructU_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmPackedStructU_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmPackedStructU_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmPackedStructU_Test),
    pub Setup:
        unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmPackedStructU_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmLiftoff_WasmPackedStructU_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmLiftoff_WasmPackedStructU_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmLiftoff_WasmPackedStructU_Test_vtable {
        destroy: WasmGCTest_RunWasmLiftoff_WasmPackedStructU_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmLiftoff_WasmPackedStructU_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmLiftoff_WasmPackedStructU_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmLiftoff_WasmPackedStructU_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_WasmPackedStructU(test_execution_tier::kLiftoff); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmLiftoff_WasmPackedStructU_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmLiftoff_WasmPackedStructU_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmLiftoff_WasmPackedStructU_Test_test_info_() {
    *WasmGCTest_RunWasmLiftoff_WasmPackedStructU_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7c33);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_WasmPackedStructU".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    817,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                817,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                817,
            ),
            unique_ptr_7c33::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmLiftoff_WasmPackedStructU_Test>>(
                    TestFactoryImpl::<WasmGCTest_RunWasmLiftoff_WasmPackedStructU_Test>::internal_new_9b1f1(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTest_RunWasmLiftoff_WasmPackedStructU_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_WasmPackedStructU_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_WasmPackedStructU_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmPackedStructU_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmPackedStructU_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmPackedStructU_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmPackedStructU_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmPackedStructU_Test),
    pub Setup:
        unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmPackedStructU_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmTurbofan_WasmPackedStructU_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmTurbofan_WasmPackedStructU_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmTurbofan_WasmPackedStructU_Test_vtable {
        destroy: WasmGCTest_RunWasmTurbofan_WasmPackedStructU_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmTurbofan_WasmPackedStructU_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmTurbofan_WasmPackedStructU_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmTurbofan_WasmPackedStructU_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_WasmPackedStructU(test_execution_tier::kTurbofan); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmTurbofan_WasmPackedStructU_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmTurbofan_WasmPackedStructU_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmTurbofan_WasmPackedStructU_Test_test_info_() {
    *WasmGCTest_RunWasmTurbofan_WasmPackedStructU_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fa16);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_WasmPackedStructU".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    817,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                817,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                817,
            ),
            unique_ptr_fa16::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmTurbofan_WasmPackedStructU_Test>>(
                    TestFactoryImpl::<WasmGCTest_RunWasmTurbofan_WasmPackedStructU_Test>::internal_new_4a975(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTest_RunWasmTurbofan_WasmPackedStructU_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_WasmPackedStructS(execution_tier: TestExecutionTier) {
    rt::local!(tester, WasmGCTester);
    WasmGCTester::ctor(tester, execution_tier);
    let _tester = rt::guard(tester);
    let type_ = WasmGCTester::DefineStruct(
        tester,
        initializer_list_pair_ValueType_bool {
            __begin_: &[
                pair::<ValueType, bool>::new_IndependentValueType_ref_bool_0(kWasmI8, true),
                pair::<ValueType, bool>::new_IndependentValueType_ref_bool_0(kWasmI16, true),
                pair::<ValueType, bool>::new_IndependentValueType_ref_bool_0(kWasmI32, true),
            ] as *const [pair<ValueType, bool>; 3] as *const pair<ValueType, bool>,
            __size_: 3,
        },
        kNoSuperType,
        false,
    );
    let type_index = type_.ref_index();
    let struct_type = refNull(type_);
    let local_index: u8 = 0;
    let expected_output_0: i32 = 0x80;
    let expected_output_1: i32 = 42;
    let kF0 = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[struct_type] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                ((expected_output_0 & ((1 << 7) - 1)) | 0x80) as u8,
                (((expected_output_0 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((expected_output_0 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((expected_output_0 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((expected_output_0 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                ((expected_output_1 & ((1 << 7) - 1)) | 0x80) as u8,
                (((expected_output_1 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((expected_output_1 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((expected_output_1 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((expected_output_1 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprStructNew as u8,
                ToByte_ModuleTypeIndex(type_index),
                kExprLocalSet as u8,
                local_index,
                kExprLocalGet as u8,
                local_index,
                kGCPrefix as u8,
                kExprStructGetS as u8,
                ToByte_ModuleTypeIndex(type_index),
                0u8,
                kExprEnd as u8,
            ] as *const [u8; 30] as *const u8,
            __size_: 30,
        },
    );
    let kF1 = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[struct_type] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (0x80 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0x80i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0x80i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0x80i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0x80i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                ((expected_output_1 & ((1 << 7) - 1)) | 0x80) as u8,
                (((expected_output_1 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((expected_output_1 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((expected_output_1 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((expected_output_1 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprStructNew as u8,
                ToByte_ModuleTypeIndex(type_index),
                kExprLocalSet as u8,
                local_index,
                kExprLocalGet as u8,
                local_index,
                kGCPrefix as u8,
                kExprStructGetS as u8,
                ToByte_ModuleTypeIndex(type_index),
                1u8,
                kExprEnd as u8,
            ] as *const [u8; 30] as *const u8,
            __size_: 30,
        },
    );
    WasmGCTester::CompileModule(tester);
    WasmGCTester::CheckResult(tester, kF0 as u32, expected_output_0 as i8 as i32);
    WasmGCTester::CheckResult(tester, kF1 as u32, expected_output_1 as i16 as i32);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_WasmPackedStructS_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_WasmPackedStructS_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmPackedStructS_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmPackedStructS_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmPackedStructS_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmPackedStructS_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmPackedStructS_Test),
    pub Setup:
        unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmPackedStructS_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmLiftoff_WasmPackedStructS_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmLiftoff_WasmPackedStructS_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmLiftoff_WasmPackedStructS_Test_vtable {
        destroy: WasmGCTest_RunWasmLiftoff_WasmPackedStructS_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmLiftoff_WasmPackedStructS_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmLiftoff_WasmPackedStructS_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmLiftoff_WasmPackedStructS_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_WasmPackedStructS(test_execution_tier::kLiftoff); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmLiftoff_WasmPackedStructS_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmLiftoff_WasmPackedStructS_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmLiftoff_WasmPackedStructS_Test_test_info_() {
    *WasmGCTest_RunWasmLiftoff_WasmPackedStructS_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_123c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_WasmPackedStructS".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    853,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                853,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                853,
            ),
            unique_ptr_123c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmLiftoff_WasmPackedStructS_Test>>(
                    TestFactoryImpl::<WasmGCTest_RunWasmLiftoff_WasmPackedStructS_Test>::internal_new_99d3f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTest_RunWasmLiftoff_WasmPackedStructS_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_WasmPackedStructS_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_WasmPackedStructS_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmPackedStructS_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmPackedStructS_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmPackedStructS_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmPackedStructS_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmPackedStructS_Test),
    pub Setup:
        unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmPackedStructS_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmTurbofan_WasmPackedStructS_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmTurbofan_WasmPackedStructS_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmTurbofan_WasmPackedStructS_Test_vtable {
        destroy: WasmGCTest_RunWasmTurbofan_WasmPackedStructS_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmTurbofan_WasmPackedStructS_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmTurbofan_WasmPackedStructS_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmTurbofan_WasmPackedStructS_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_WasmPackedStructS(test_execution_tier::kTurbofan); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmTurbofan_WasmPackedStructS_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmTurbofan_WasmPackedStructS_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmTurbofan_WasmPackedStructS_Test_test_info_() {
    *WasmGCTest_RunWasmTurbofan_WasmPackedStructS_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5fb5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_WasmPackedStructS".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    853,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                853,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                853,
            ),
            unique_ptr_5fb5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmTurbofan_WasmPackedStructS_Test>>(
                    TestFactoryImpl::<WasmGCTest_RunWasmTurbofan_WasmPackedStructS_Test>::internal_new_22eff(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTest_RunWasmTurbofan_WasmPackedStructS_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_WasmBasicArray(execution_tier: TestExecutionTier) {
    rt::local!(tester, WasmGCTester);
    WasmGCTester::ctor(tester, execution_tier);
    let _tester = rt::guard(tester);
    if !WasmGCTester::HasSimdSupport(tester, execution_tier) {
        return;
    }
    let type_ = WasmGCTester::DefineArray(tester, kWasmI32.to_ValueType(), true, kNoSuperType, false);
    let type_index = type_.ref_index();
    let fp_type = WasmGCTester::DefineArray(tester, kWasmF64.to_ValueType(), true, kNoSuperType, false);
    let fp_type_index = fp_type.ref_index();
    let immut_type = WasmGCTester::DefineArray(tester, kWasmI32.to_ValueType(), false, kNoSuperType, false);
    let immut_type_index = immut_type.ref_index();
    let mut kRefTypes: [ValueType; 1] = [ref_(type_)];
    let mut sig_q_v = Signature::<ValueType>::new(1, 0, &raw mut kRefTypes as *const ValueType);
    let kRefNullType = refNull(type_);
    // f: a = [12, 12, 12]; a[1] = 42; return a[arg0]
    let local_index: u8 = 1;
    let kGetElem = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_i(),
        initializer_list::<ValueType> {
            __begin_: &[kRefNullType] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (12 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((12i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((12i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((12i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((12i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (3 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((3i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((3i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((3i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((3i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayNew as u8,
                ToByte_ModuleTypeIndex(type_index),
                kExprLocalSet as u8,
                local_index,
                kExprLocalGet as u8,
                local_index,
                kExprI32Const as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArraySet as u8,
                ToByte_ModuleTypeIndex(type_index),
                kExprLocalGet as u8,
                local_index,
                kExprLocalGet as u8,
                0u8,
                kGCPrefix as u8,
                kExprArrayGet as u8,
                ToByte_ModuleTypeIndex(type_index),
                kExprEnd as u8,
            ] as *const [u8; 42] as *const u8,
            __size_: 42,
        },
    );
    // Reads and returns an array's length.
    let kGetLength = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayNew as u8,
                ToByte_ModuleTypeIndex(type_index),
                kGCPrefix as u8,
                kExprArrayLen as u8,
                kExprEnd as u8,
            ] as *const [u8; 18] as *const u8,
            __size_: 18,
        },
    );
    // Create an array of length 2, initialized to [42, 42].
    let kAllocate = WasmGCTester::DefineFunction(
        tester,
        &raw mut sig_q_v,
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (2 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((2i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((2i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayNew as u8,
                ToByte_ModuleTypeIndex(type_index),
                kExprEnd as u8,
            ] as *const [u8; 16] as *const u8,
            __size_: 16,
        },
    );
    let kAllocateStatic = WasmGCTester::DefineFunction(
        tester,
        &raw mut sig_q_v,
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (2 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((2i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((2i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayNewDefault as u8,
                ToByte_ModuleTypeIndex(type_index),
                kExprDrop as u8,
                kExprI32Const as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (2 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((2i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((2i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayNew as u8,
                ToByte_ModuleTypeIndex(type_index),
                kExprEnd as u8,
            ] as *const [u8; 26] as *const u8,
            __size_: 26,
        },
    );
    let kInit = WasmGCTester::DefineFunction(
        tester,
        &raw mut sig_q_v,
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (20 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((20i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((20i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((20i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((20i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (30 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((30i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((30i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((30i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((30i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayNewFixed as u8,
                ToByte_ModuleTypeIndex(type_index),
                3u8,
                kExprEnd as u8,
            ] as *const [u8; 23] as *const u8,
            __size_: 23,
        },
    );
    let kImmutable = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (43 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((43i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((43i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((43i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((43i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayNewFixed as u8,
                ToByte_ModuleTypeIndex(immut_type_index),
                2u8,
                kExprI32Const as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayGet as u8,
                ToByte_ModuleTypeIndex(immut_type_index),
                kExprEnd as u8,
            ] as *const [u8; 26] as *const u8,
            __size_: 26,
        },
    );
    let kLongLength: u32 = 1 << 16;
    let kAllocateLarge = WasmGCTester::DefineFunction(
        tester,
        &raw mut sig_q_v,
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                ((kLongLength & (1u32 << 7).wrapping_sub(1)) | 0x80) as u8,
                (((kLongLength as i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((kLongLength as i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((kLongLength as i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((kLongLength as i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayNewDefault as u8,
                ToByte_ModuleTypeIndex(type_index),
                kExprEnd as u8,
            ] as *const [u8; 10] as *const u8,
            __size_: 10,
        },
    );
    let array_type =
        ArrayType::new(kWasmI32.to_ValueType(), true, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false));
    let kTooLong = WasmArray::MaxLength_ArrayType_ptr(&raw const array_type).wrapping_add(1) as u32;
    let kAllocateTooLarge = WasmGCTester::DefineFunction(
        tester,
        &raw mut sig_q_v,
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                ((kTooLong & (1u32 << 7).wrapping_sub(1)) | 0x80) as u8,
                (((kTooLong as i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((kTooLong as i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((kTooLong as i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((kTooLong as i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayNewDefault as u8,
                ToByte_ModuleTypeIndex(type_index),
                kExprEnd as u8,
            ] as *const [u8; 10] as *const u8,
            __size_: 10,
        },
    );
    // Tests that fp arrays work properly.
    // f: a = [10.0, 10.0, 10.0]; a[1] = 42.42; return static_cast<int64>(a[1]);
    let result_value: f64 = 42.42;
    let kTestFpArray = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[refNull(fp_type)] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprF64Const as u8,
                base_bit_cast_T_144_2b5b3::<f64, usize>(&10.0) as u8,
                (base_bit_cast_T_144_2b5b3::<f64, usize>(&10.0) >> 8) as u8,
                (base_bit_cast_T_144_2b5b3::<f64, usize>(&10.0) >> 16) as u8,
                (base_bit_cast_T_144_2b5b3::<f64, usize>(&10.0) >> 24) as u8,
                (base_bit_cast_T_144_2b5b3::<f64, usize>(&10.0) >> 32) as u8,
                (base_bit_cast_T_144_2b5b3::<f64, usize>(&10.0) >> 40) as u8,
                (base_bit_cast_T_144_2b5b3::<f64, usize>(&10.0) >> 48) as u8,
                (base_bit_cast_T_144_2b5b3::<f64, usize>(&10.0) >> 56) as u8,
                kExprI32Const as u8,
                (3 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((3i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((3i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((3i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((3i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayNew as u8,
                ToByte_ModuleTypeIndex(fp_type_index),
                kExprLocalSet as u8,
                0u8,
                kExprLocalGet as u8,
                0u8,
                kExprI32Const as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprF64Const as u8,
                base_bit_cast_T_144_2b5b3::<f64, usize>(&{ result_value }) as u8,
                (base_bit_cast_T_144_2b5b3::<f64, usize>(&{ result_value }) >> 8) as u8,
                (base_bit_cast_T_144_2b5b3::<f64, usize>(&{ result_value }) >> 16) as u8,
                (base_bit_cast_T_144_2b5b3::<f64, usize>(&{ result_value }) >> 24) as u8,
                (base_bit_cast_T_144_2b5b3::<f64, usize>(&{ result_value }) >> 32) as u8,
                (base_bit_cast_T_144_2b5b3::<f64, usize>(&{ result_value }) >> 40) as u8,
                (base_bit_cast_T_144_2b5b3::<f64, usize>(&{ result_value }) >> 48) as u8,
                (base_bit_cast_T_144_2b5b3::<f64, usize>(&{ result_value }) >> 56) as u8,
                kGCPrefix as u8,
                kExprArraySet as u8,
                ToByte_ModuleTypeIndex(fp_type_index),
                kExprLocalGet as u8,
                0u8,
                kExprI32Const as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayGet as u8,
                ToByte_ModuleTypeIndex(fp_type_index),
                kExprI32SConvertF64 as u8,
                kExprEnd as u8,
            ] as *const [u8; 53] as *const u8,
            __size_: 53,
        },
    );
    WasmGCTester::CompileModule(tester);
    WasmGCTester::CheckResult_i32(tester, kGetElem as u32, 12, 0);
    WasmGCTester::CheckResult_i32(tester, kGetElem as u32, 42, 1);
    WasmGCTester::CheckResult_i32(tester, kGetElem as u32, 12, 2);
    WasmGCTester::CheckHasThrown_i32(tester, kGetElem as u32, 3, rt::EMPTY.as_ptr());
    WasmGCTester::CheckHasThrown_i32(tester, kGetElem as u32, -1, rt::EMPTY.as_ptr());
    WasmGCTester::CheckResult(tester, kGetLength as u32, 42);
    WasmGCTester::CheckResult(tester, kImmutable as u32, 42);
    WasmGCTester::CheckResult(tester, kTestFpArray as u32, rt::f64_to_i32(result_value));
    let mut h_result = WasmGCTester::GetResultObject(tester, kAllocate as u32).ToHandleChecked();
    rt::check!(IsWasmArray(h_result.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsWasmArray(*h_result)");
    let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
        2,
        WasmArray::length(
            internal_Cast_T_SourceLocation_520_cef79::<Object, WasmArray>(h_result, SourceLocation::CurrentIfDebug())
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"2 == Cast<WasmArray>(h_result)->length()");
    h_result = WasmGCTester::GetResultObject(tester, kAllocateStatic as u32).ToHandleChecked();
    rt::check!(IsWasmArray(h_result.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsWasmArray(*h_result)");
    let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
        2,
        WasmArray::length(
            internal_Cast_T_SourceLocation_520_cef79::<Object, WasmArray>(h_result, SourceLocation::CurrentIfDebug())
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"2 == Cast<WasmArray>(h_result)->length()");
    let init_result = WasmGCTester::GetResultObject(tester, kInit as u32).ToHandleChecked();
    rt::check!(IsWasmArray(init_result.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsWasmArray(*init_result)");
    let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
        3,
        WasmArray::length(
            internal_Cast_T_SourceLocation_520_cef79::<Object, WasmArray>(
                init_result,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow()
            .internal_op_arrow_const_e867b()
            .op_arrow(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"3 == Cast<WasmArray>(init_result)->length()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        10,
        WasmValue::to_i32(&WasmArray::GetElement(
            internal_Cast_T_SourceLocation_520_cef79::<Object, WasmArray>(
                init_result,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow()
            .internal_op_arrow_const_e867b()
            .op_arrow(),
            0,
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"10 == Cast<WasmArray>(init_result)->GetElement(0).to_i32()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        20,
        WasmValue::to_i32(&WasmArray::GetElement(
            internal_Cast_T_SourceLocation_520_cef79::<Object, WasmArray>(
                init_result,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow()
            .internal_op_arrow_const_e867b()
            .op_arrow(),
            1,
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"20 == Cast<WasmArray>(init_result)->GetElement(1).to_i32()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        30,
        WasmValue::to_i32(&WasmArray::GetElement(
            internal_Cast_T_SourceLocation_520_cef79::<Object, WasmArray>(
                init_result,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow()
            .internal_op_arrow_const_e867b()
            .op_arrow(),
            2,
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"30 == Cast<WasmArray>(init_result)->GetElement(2).to_i32()");
    let maybe_large_result = WasmGCTester::GetResultObject(tester, kAllocateLarge as u32);
    let large_result = maybe_large_result.ToHandleChecked();
    rt::check!(IsWasmArray(large_result.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsWasmArray(*large_result)");
    rt::check!(
        HeapObject::Size(
            internal_Cast_T_SourceLocation_520_cef79::<Object, WasmArray>(
                large_result,
                SourceLocation::CurrentIfDebug()
            )
            .op_arrow()
            .internal_op_arrow_const_e867b()
            .op_arrow() as *const HeapObject
        ) > kMaxRegularHeapObjectSize,
        V8_Fatal,
        c"Cast<WasmArray>(large_result)->Size() > kMaxRegularHeapObjectSize"
    );
    WasmGCTester::CheckHasThrown(tester, kAllocateTooLarge as u32, c"requested new array is too large".as_ptr());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_WasmBasicArray_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_WasmBasicArray_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmBasicArray_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmBasicArray_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmBasicArray_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmBasicArray_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmBasicArray_Test),
    pub Setup: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmBasicArray_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmLiftoff_WasmBasicArray_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmLiftoff_WasmBasicArray_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmLiftoff_WasmBasicArray_Test_vtable {
        destroy: WasmGCTest_RunWasmLiftoff_WasmBasicArray_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmLiftoff_WasmBasicArray_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmLiftoff_WasmBasicArray_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmLiftoff_WasmBasicArray_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_WasmBasicArray(test_execution_tier::kLiftoff); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmLiftoff_WasmBasicArray_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmLiftoff_WasmBasicArray_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmLiftoff_WasmBasicArray_Test_test_info_() {
    *WasmGCTest_RunWasmLiftoff_WasmBasicArray_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ad80);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_WasmBasicArray".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    889,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                889,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                889,
            ),
            unique_ptr_ad80::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmLiftoff_WasmBasicArray_Test>>(
                    TestFactoryImpl::<WasmGCTest_RunWasmLiftoff_WasmBasicArray_Test>::internal_new_54ccb(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTest_RunWasmLiftoff_WasmBasicArray_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_WasmBasicArray_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_WasmBasicArray_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmBasicArray_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmBasicArray_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmBasicArray_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmBasicArray_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmBasicArray_Test),
    pub Setup:
        unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmBasicArray_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmTurbofan_WasmBasicArray_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmTurbofan_WasmBasicArray_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmTurbofan_WasmBasicArray_Test_vtable {
        destroy: WasmGCTest_RunWasmTurbofan_WasmBasicArray_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmTurbofan_WasmBasicArray_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmTurbofan_WasmBasicArray_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmTurbofan_WasmBasicArray_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_WasmBasicArray(test_execution_tier::kTurbofan); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmTurbofan_WasmBasicArray_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmTurbofan_WasmBasicArray_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmTurbofan_WasmBasicArray_Test_test_info_() {
    *WasmGCTest_RunWasmTurbofan_WasmBasicArray_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d8de);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_WasmBasicArray".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    889,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                889,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                889,
            ),
            unique_ptr_d8de::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmTurbofan_WasmBasicArray_Test>>(
                    TestFactoryImpl::<WasmGCTest_RunWasmTurbofan_WasmBasicArray_Test>::internal_new_f0a6e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTest_RunWasmTurbofan_WasmBasicArray_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_WasmPackedArrayU(execution_tier: TestExecutionTier) {
    rt::local!(tester, WasmGCTester);
    WasmGCTester::ctor(tester, execution_tier);
    let _tester = rt::guard(tester);
    let array = WasmGCTester::DefineArray(tester, kWasmI8.to_ValueType(), true, kNoSuperType, false);
    let array_index = array.ref_index();
    let array_type = refNull(array);
    let param_index: u8 = 0;
    let local_index: u8 = 1;
    let expected_output_3: i32 = 258;
    let kF = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_i(),
        initializer_list::<ValueType> {
            __begin_: &[array_type] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (4 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((4i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((4i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((4i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((4i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayNew as u8,
                ToByte_ModuleTypeIndex(array_index),
                kExprLocalSet as u8,
                local_index,
                kExprLocalGet as u8,
                local_index,
                kExprI32Const as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArraySet as u8,
                ToByte_ModuleTypeIndex(array_index),
                kExprLocalGet as u8,
                local_index,
                kExprI32Const as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArraySet as u8,
                ToByte_ModuleTypeIndex(array_index),
                kExprLocalGet as u8,
                local_index,
                kExprI32Const as u8,
                (2 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((2i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((2i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (200 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((200i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((200i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((200i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((200i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArraySet as u8,
                ToByte_ModuleTypeIndex(array_index),
                kExprLocalGet as u8,
                local_index,
                kExprI32Const as u8,
                (3 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((3i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((3i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((3i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((3i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                ((expected_output_3 & ((1 << 7) - 1)) | 0x80) as u8,
                (((expected_output_3 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((expected_output_3 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((expected_output_3 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((expected_output_3 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArraySet as u8,
                ToByte_ModuleTypeIndex(array_index),
                kExprLocalGet as u8,
                local_index,
                kExprLocalGet as u8,
                param_index,
                kGCPrefix as u8,
                kExprArrayGetU as u8,
                ToByte_ModuleTypeIndex(array_index),
                kExprEnd as u8,
            ] as *const [u8; 93] as *const u8,
            __size_: 93,
        },
    );
    WasmGCTester::CompileModule(tester);
    WasmGCTester::CheckResult_i32(tester, kF as u32, 1, 0);
    WasmGCTester::CheckResult_i32(tester, kF as u32, 10, 1);
    WasmGCTester::CheckResult_i32(tester, kF as u32, 200, 2);
    // Only the 2 lsb's of 258 should be stored in the array.
    WasmGCTester::CheckResult_i32(tester, kF as u32, expected_output_3 as u8 as i32, 3);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_WasmPackedArrayU_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_WasmPackedArrayU_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmPackedArrayU_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmPackedArrayU_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmPackedArrayU_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmPackedArrayU_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmPackedArrayU_Test),
    pub Setup:
        unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmPackedArrayU_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmLiftoff_WasmPackedArrayU_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmLiftoff_WasmPackedArrayU_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmLiftoff_WasmPackedArrayU_Test_vtable {
        destroy: WasmGCTest_RunWasmLiftoff_WasmPackedArrayU_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmLiftoff_WasmPackedArrayU_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmLiftoff_WasmPackedArrayU_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmLiftoff_WasmPackedArrayU_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_WasmPackedArrayU(test_execution_tier::kLiftoff); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmLiftoff_WasmPackedArrayU_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmLiftoff_WasmPackedArrayU_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmLiftoff_WasmPackedArrayU_Test_test_info_() {
    *WasmGCTest_RunWasmLiftoff_WasmPackedArrayU_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_12ff);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_WasmPackedArrayU".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1006,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1006,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1006,
            ),
            unique_ptr_12ff::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmLiftoff_WasmPackedArrayU_Test>>(
                    TestFactoryImpl::<WasmGCTest_RunWasmLiftoff_WasmPackedArrayU_Test>::internal_new_d3fc9(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTest_RunWasmLiftoff_WasmPackedArrayU_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_WasmPackedArrayU_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_WasmPackedArrayU_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmPackedArrayU_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmPackedArrayU_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmPackedArrayU_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmPackedArrayU_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmPackedArrayU_Test),
    pub Setup:
        unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmPackedArrayU_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmTurbofan_WasmPackedArrayU_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmTurbofan_WasmPackedArrayU_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmTurbofan_WasmPackedArrayU_Test_vtable {
        destroy: WasmGCTest_RunWasmTurbofan_WasmPackedArrayU_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmTurbofan_WasmPackedArrayU_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmTurbofan_WasmPackedArrayU_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmTurbofan_WasmPackedArrayU_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_WasmPackedArrayU(test_execution_tier::kTurbofan); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmTurbofan_WasmPackedArrayU_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmTurbofan_WasmPackedArrayU_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmTurbofan_WasmPackedArrayU_Test_test_info_() {
    *WasmGCTest_RunWasmTurbofan_WasmPackedArrayU_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ba89);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_WasmPackedArrayU".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1006,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1006,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1006,
            ),
            unique_ptr_ba89::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmTurbofan_WasmPackedArrayU_Test>>(
                    TestFactoryImpl::<WasmGCTest_RunWasmTurbofan_WasmPackedArrayU_Test>::internal_new_ffdcd(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTest_RunWasmTurbofan_WasmPackedArrayU_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_WasmPackedArrayS(execution_tier: TestExecutionTier) {
    rt::local!(tester, WasmGCTester);
    WasmGCTester::ctor(tester, execution_tier);
    let _tester = rt::guard(tester);
    let array = WasmGCTester::DefineArray(tester, kWasmI16.to_ValueType(), true, kNoSuperType, false);
    let array_index = array.ref_index();
    let array_type = refNull(array);
    let array_elements: [i32; 4] = [0x12345678, 10, 0xFEDC, 0xFF1234];
    let param_index: u8 = 0;
    let local_index: u8 = 1;
    let kF = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_i(),
        initializer_list::<ValueType> {
            __begin_: &[array_type] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                ((array_elements[0] & ((1 << 7) - 1)) | 0x80) as u8,
                (((array_elements[0] >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((array_elements[0] >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((array_elements[0] >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((array_elements[0] >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (4 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((4i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((4i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((4i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((4i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayNew as u8,
                ToByte_ModuleTypeIndex(array_index),
                kExprLocalSet as u8,
                local_index,
                kExprLocalGet as u8,
                local_index,
                kExprI32Const as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                ((array_elements[1] & ((1 << 7) - 1)) | 0x80) as u8,
                (((array_elements[1] >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((array_elements[1] >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((array_elements[1] >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((array_elements[1] >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArraySet as u8,
                ToByte_ModuleTypeIndex(array_index),
                kExprLocalGet as u8,
                local_index,
                kExprI32Const as u8,
                (2 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((2i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((2i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                ((array_elements[2] & ((1 << 7) - 1)) | 0x80) as u8,
                (((array_elements[2] >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((array_elements[2] >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((array_elements[2] >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((array_elements[2] >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArraySet as u8,
                ToByte_ModuleTypeIndex(array_index),
                kExprLocalGet as u8,
                local_index,
                kExprI32Const as u8,
                (3 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((3i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((3i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((3i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((3i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                ((array_elements[3] & ((1 << 7) - 1)) | 0x80) as u8,
                (((array_elements[3] >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((array_elements[3] >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((array_elements[3] >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((array_elements[3] >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArraySet as u8,
                ToByte_ModuleTypeIndex(array_index),
                kExprLocalGet as u8,
                local_index,
                kExprLocalGet as u8,
                param_index,
                kGCPrefix as u8,
                kExprArrayGetS as u8,
                ToByte_ModuleTypeIndex(array_index),
                kExprEnd as u8,
            ] as *const [u8; 76] as *const u8,
            __size_: 76,
        },
    );
    WasmGCTester::CompileModule(tester);
    // Exactly the 2 lsb's should be stored by array.new.
    WasmGCTester::CheckResult_i32(tester, kF as u32, array_elements[0] as i16 as i32, 0);
    WasmGCTester::CheckResult_i32(tester, kF as u32, array_elements[1] as i16 as i32, 1);
    // Sign should be extended.
    WasmGCTester::CheckResult_i32(tester, kF as u32, array_elements[2] as i16 as i32, 2);
    // Exactly the 2 lsb's should be stored by array.set.
    WasmGCTester::CheckResult_i32(tester, kF as u32, array_elements[3] as i16 as i32, 3);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_WasmPackedArrayS_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_WasmPackedArrayS_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmPackedArrayS_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmPackedArrayS_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmPackedArrayS_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmPackedArrayS_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmPackedArrayS_Test),
    pub Setup:
        unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmPackedArrayS_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmLiftoff_WasmPackedArrayS_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmLiftoff_WasmPackedArrayS_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmLiftoff_WasmPackedArrayS_Test_vtable {
        destroy: WasmGCTest_RunWasmLiftoff_WasmPackedArrayS_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmLiftoff_WasmPackedArrayS_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmLiftoff_WasmPackedArrayS_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmLiftoff_WasmPackedArrayS_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_WasmPackedArrayS(test_execution_tier::kLiftoff); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmLiftoff_WasmPackedArrayS_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmLiftoff_WasmPackedArrayS_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmLiftoff_WasmPackedArrayS_Test_test_info_() {
    *WasmGCTest_RunWasmLiftoff_WasmPackedArrayS_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d2cf);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_WasmPackedArrayS".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1041,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1041,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1041,
            ),
            unique_ptr_d2cf::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmLiftoff_WasmPackedArrayS_Test>>(
                    TestFactoryImpl::<WasmGCTest_RunWasmLiftoff_WasmPackedArrayS_Test>::internal_new_10023(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTest_RunWasmLiftoff_WasmPackedArrayS_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_WasmPackedArrayS_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_WasmPackedArrayS_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmPackedArrayS_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmPackedArrayS_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmPackedArrayS_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmPackedArrayS_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmPackedArrayS_Test),
    pub Setup:
        unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmPackedArrayS_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmTurbofan_WasmPackedArrayS_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmTurbofan_WasmPackedArrayS_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmTurbofan_WasmPackedArrayS_Test_vtable {
        destroy: WasmGCTest_RunWasmTurbofan_WasmPackedArrayS_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmTurbofan_WasmPackedArrayS_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmTurbofan_WasmPackedArrayS_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmTurbofan_WasmPackedArrayS_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_WasmPackedArrayS(test_execution_tier::kTurbofan); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmTurbofan_WasmPackedArrayS_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmTurbofan_WasmPackedArrayS_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmTurbofan_WasmPackedArrayS_Test_test_info_() {
    *WasmGCTest_RunWasmTurbofan_WasmPackedArrayS_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4da8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_WasmPackedArrayS".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1041,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1041,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1041,
            ),
            unique_ptr_4da8::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmTurbofan_WasmPackedArrayS_Test>>(
                    TestFactoryImpl::<WasmGCTest_RunWasmTurbofan_WasmPackedArrayS_Test>::internal_new_1ae06(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTest_RunWasmTurbofan_WasmPackedArrayS_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_WasmArrayCopy(execution_tier: TestExecutionTier) {
    rt::local!(tester, WasmGCTester);
    WasmGCTester::ctor(tester, execution_tier);
    let _tester = rt::guard(tester);
    let array32 = WasmGCTester::DefineArray(tester, kWasmI32.to_ValueType(), true, kNoSuperType, false);
    let array32_index = array32.ref_index();
    let array16 = WasmGCTester::DefineArray(tester, kWasmI16.to_ValueType(), true, kNoSuperType, false);
    let array16_index = array16.ref_index();
    let arrayref = WasmGCTester::DefineArray(tester, refNull(array32), true, kNoSuperType, false);
    let arrayref_index = arrayref.ref_index();
    // Copies i32 ranges: local1[0..3] to local2[6..9].
    let kCopyI32 = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_i(),
        initializer_list::<ValueType> {
            __begin_: &[refNull(array32), refNull(array32)] as *const [ValueType; 2] as *const ValueType,
            __size_: 2,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayNewDefault as u8,
                ToByte_ModuleTypeIndex(array32_index),
                kExprLocalSet as u8,
                1u8,
                kExprLocalGet as u8,
                1u8,
                kExprI32Const as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArraySet as u8,
                ToByte_ModuleTypeIndex(array32_index),
                kExprLocalGet as u8,
                1u8,
                kExprI32Const as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArraySet as u8,
                ToByte_ModuleTypeIndex(array32_index),
                kExprLocalGet as u8,
                1u8,
                kExprI32Const as u8,
                (2 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((2i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((2i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (2 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((2i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((2i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArraySet as u8,
                ToByte_ModuleTypeIndex(array32_index),
                kExprLocalGet as u8,
                1u8,
                kExprI32Const as u8,
                (3 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((3i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((3i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((3i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((3i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (3 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((3i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((3i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((3i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((3i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArraySet as u8,
                ToByte_ModuleTypeIndex(array32_index),
                kExprI32Const as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayNewDefault as u8,
                ToByte_ModuleTypeIndex(array32_index),
                kExprLocalSet as u8,
                2u8,
                kExprLocalGet as u8,
                2u8,
                kExprI32Const as u8,
                (6 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((6i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((6i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((6i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((6i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                1u8,
                kExprI32Const as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (4 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((4i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((4i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((4i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((4i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayCopy as u8,
                ToByte_ModuleTypeIndex(array32_index),
                ToByte_ModuleTypeIndex(array32_index),
                kExprLocalGet as u8,
                2u8,
                kExprLocalGet as u8,
                0u8,
                kGCPrefix as u8,
                kExprArrayGet as u8,
                ToByte_ModuleTypeIndex(array32_index),
                kExprEnd as u8,
            ] as *const [u8; 124] as *const u8,
            __size_: 124,
        },
    );
    // Copies i16 ranges: local1[0..3] to local2[6..9].
    let kCopyI16 = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_i(),
        initializer_list::<ValueType> {
            __begin_: &[refNull(array16), refNull(array16)] as *const [ValueType; 2] as *const ValueType,
            __size_: 2,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayNewDefault as u8,
                ToByte_ModuleTypeIndex(array16_index),
                kExprLocalSet as u8,
                1u8,
                kExprLocalGet as u8,
                1u8,
                kExprI32Const as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArraySet as u8,
                ToByte_ModuleTypeIndex(array16_index),
                kExprLocalGet as u8,
                1u8,
                kExprI32Const as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArraySet as u8,
                ToByte_ModuleTypeIndex(array16_index),
                kExprLocalGet as u8,
                1u8,
                kExprI32Const as u8,
                (2 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((2i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((2i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (2 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((2i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((2i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArraySet as u8,
                ToByte_ModuleTypeIndex(array16_index),
                kExprLocalGet as u8,
                1u8,
                kExprI32Const as u8,
                (3 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((3i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((3i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((3i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((3i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (3 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((3i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((3i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((3i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((3i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArraySet as u8,
                ToByte_ModuleTypeIndex(array16_index),
                kExprI32Const as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayNewDefault as u8,
                ToByte_ModuleTypeIndex(array16_index),
                kExprLocalSet as u8,
                2u8,
                kExprLocalGet as u8,
                2u8,
                kExprI32Const as u8,
                (6 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((6i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((6i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((6i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((6i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                1u8,
                kExprI32Const as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (4 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((4i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((4i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((4i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((4i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayCopy as u8,
                ToByte_ModuleTypeIndex(array16_index),
                ToByte_ModuleTypeIndex(array16_index),
                kExprLocalGet as u8,
                2u8,
                kExprLocalGet as u8,
                0u8,
                kGCPrefix as u8,
                kExprArrayGetS as u8,
                ToByte_ModuleTypeIndex(array16_index),
                kExprEnd as u8,
            ] as *const [u8; 124] as *const u8,
            __size_: 124,
        },
    );
    // Copies reference ranges: local1[0..3] to local2[6..9].
    let kCopyRef = WasmGCTester::DefineFunction(
        tester,
        Signature::<ValueType>::Build_Zone(
            WasmGCTester::zone(tester),
            initializer_list::<ValueType> {
                __begin_: &[refNull(array32)] as *const [ValueType; 1] as *const ValueType,
                __size_: 1,
            },
            initializer_list::<ValueType> {
                __begin_: &[kWasmI32.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
                __size_: 1,
            },
        ),
        initializer_list::<ValueType> {
            __begin_: &[refNull(arrayref), refNull(arrayref)] as *const [ValueType; 2] as *const ValueType,
            __size_: 2,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayNewDefault as u8,
                ToByte_ModuleTypeIndex(arrayref_index),
                kExprLocalSet as u8,
                1u8,
                kExprLocalGet as u8,
                1u8,
                kExprI32Const as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (6 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((6i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((6i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((6i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((6i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayNewDefault as u8,
                ToByte_ModuleTypeIndex(array32_index),
                kGCPrefix as u8,
                kExprArraySet as u8,
                ToByte_ModuleTypeIndex(arrayref_index),
                kExprLocalGet as u8,
                1u8,
                kExprI32Const as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (7 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((7i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((7i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((7i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((7i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayNewDefault as u8,
                ToByte_ModuleTypeIndex(array32_index),
                kGCPrefix as u8,
                kExprArraySet as u8,
                ToByte_ModuleTypeIndex(arrayref_index),
                kExprLocalGet as u8,
                1u8,
                kExprI32Const as u8,
                (2 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((2i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((2i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((8i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((8i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((8i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((8i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayNewDefault as u8,
                ToByte_ModuleTypeIndex(array32_index),
                kGCPrefix as u8,
                kExprArraySet as u8,
                ToByte_ModuleTypeIndex(arrayref_index),
                kExprLocalGet as u8,
                1u8,
                kExprI32Const as u8,
                (3 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((3i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((3i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((3i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((3i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (9 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((9i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((9i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((9i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((9i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayNewDefault as u8,
                ToByte_ModuleTypeIndex(array32_index),
                kGCPrefix as u8,
                kExprArraySet as u8,
                ToByte_ModuleTypeIndex(arrayref_index),
                kExprI32Const as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayNewDefault as u8,
                ToByte_ModuleTypeIndex(arrayref_index),
                kExprLocalSet as u8,
                2u8,
                kExprLocalGet as u8,
                2u8,
                kExprI32Const as u8,
                (6 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((6i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((6i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((6i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((6i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                1u8,
                kExprI32Const as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (4 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((4i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((4i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((4i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((4i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayCopy as u8,
                ToByte_ModuleTypeIndex(arrayref_index),
                ToByte_ModuleTypeIndex(arrayref_index),
                kExprLocalGet as u8,
                2u8,
                kExprLocalGet as u8,
                0u8,
                kGCPrefix as u8,
                kExprArrayGet as u8,
                ToByte_ModuleTypeIndex(arrayref_index),
                kExprEnd as u8,
            ] as *const [u8; 136] as *const u8,
            __size_: 136,
        },
    );
    // Copies overlapping reference ranges: local1[0..3] to local1[2..5].
    let kCopyRefOverlapping = WasmGCTester::DefineFunction(
        tester,
        Signature::<ValueType>::Build_Zone(
            WasmGCTester::zone(tester),
            initializer_list::<ValueType> {
                __begin_: &[refNull(array32)] as *const [ValueType; 1] as *const ValueType,
                __size_: 1,
            },
            initializer_list::<ValueType> {
                __begin_: &[kWasmI32.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
                __size_: 1,
            },
        ),
        initializer_list::<ValueType> {
            __begin_: &[refNull(arrayref)] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayNewDefault as u8,
                ToByte_ModuleTypeIndex(arrayref_index),
                kExprLocalSet as u8,
                1u8,
                kExprLocalGet as u8,
                1u8,
                kExprI32Const as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (2 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((2i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((2i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayNewDefault as u8,
                ToByte_ModuleTypeIndex(array32_index),
                kGCPrefix as u8,
                kExprArraySet as u8,
                ToByte_ModuleTypeIndex(arrayref_index),
                kExprLocalGet as u8,
                1u8,
                kExprI32Const as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (3 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((3i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((3i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((3i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((3i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayNewDefault as u8,
                ToByte_ModuleTypeIndex(array32_index),
                kGCPrefix as u8,
                kExprArraySet as u8,
                ToByte_ModuleTypeIndex(arrayref_index),
                kExprLocalGet as u8,
                1u8,
                kExprI32Const as u8,
                (2 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((2i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((2i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (4 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((4i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((4i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((4i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((4i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayNewDefault as u8,
                ToByte_ModuleTypeIndex(array32_index),
                kGCPrefix as u8,
                kExprArraySet as u8,
                ToByte_ModuleTypeIndex(arrayref_index),
                kExprLocalGet as u8,
                1u8,
                kExprI32Const as u8,
                (3 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((3i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((3i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((3i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((3i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (5 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((5i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((5i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((5i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((5i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayNewDefault as u8,
                ToByte_ModuleTypeIndex(array32_index),
                kGCPrefix as u8,
                kExprArraySet as u8,
                ToByte_ModuleTypeIndex(arrayref_index),
                kExprLocalGet as u8,
                1u8,
                kExprI32Const as u8,
                (2 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((2i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((2i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                1u8,
                kExprI32Const as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (4 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((4i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((4i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((4i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((4i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayCopy as u8,
                ToByte_ModuleTypeIndex(arrayref_index),
                ToByte_ModuleTypeIndex(arrayref_index),
                kExprLocalGet as u8,
                1u8,
                kExprLocalGet as u8,
                0u8,
                kGCPrefix as u8,
                kExprArrayGet as u8,
                ToByte_ModuleTypeIndex(arrayref_index),
                kExprEnd as u8,
            ] as *const [u8; 125] as *const u8,
            __size_: 125,
        },
    );
    let kOobSource = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::v_v(),
        initializer_list::<ValueType> {
            __begin_: &[refNull(array32), refNull(array32)] as *const [ValueType; 2] as *const ValueType,
            __size_: 2,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayNewDefault as u8,
                ToByte_ModuleTypeIndex(array32_index),
                kExprLocalSet as u8,
                0u8,
                kExprI32Const as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayNewDefault as u8,
                ToByte_ModuleTypeIndex(array32_index),
                kExprLocalSet as u8,
                1u8,
                kExprLocalGet as u8,
                1u8,
                kExprI32Const as u8,
                (6 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((6i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((6i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((6i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((6i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                0u8,
                kExprI32Const as u8,
                (8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((8i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((8i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((8i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((8i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (4 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((4i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((4i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((4i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((4i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayCopy as u8,
                ToByte_ModuleTypeIndex(array32_index),
                ToByte_ModuleTypeIndex(array32_index),
                kExprEnd as u8,
            ] as *const [u8; 49] as *const u8,
            __size_: 49,
        },
    );
    let kOobDestination = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::v_v(),
        initializer_list::<ValueType> {
            __begin_: &[refNull(array32), refNull(array32)] as *const [ValueType; 2] as *const ValueType,
            __size_: 2,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayNewDefault as u8,
                ToByte_ModuleTypeIndex(array32_index),
                kExprLocalSet as u8,
                0u8,
                kExprI32Const as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayNewDefault as u8,
                ToByte_ModuleTypeIndex(array32_index),
                kExprLocalSet as u8,
                1u8,
                kExprLocalGet as u8,
                1u8,
                kExprI32Const as u8,
                (6 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((6i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((6i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((6i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((6i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                0u8,
                kExprI32Const as u8,
                (3 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((3i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((3i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((3i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((3i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (5 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((5i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((5i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((5i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((5i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayCopy as u8,
                ToByte_ModuleTypeIndex(array32_index),
                ToByte_ModuleTypeIndex(array32_index),
                kExprEnd as u8,
            ] as *const [u8; 49] as *const u8,
            __size_: 49,
        },
    );
    let kZeroLength = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[refNull(arrayref), refNull(arrayref)] as *const [ValueType; 2] as *const ValueType,
            __size_: 2,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayNewDefault as u8,
                ToByte_ModuleTypeIndex(arrayref_index),
                kExprLocalSet as u8,
                0u8,
                kExprI32Const as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayNewDefault as u8,
                ToByte_ModuleTypeIndex(arrayref_index),
                kExprLocalSet as u8,
                1u8,
                kExprLocalGet as u8,
                1u8,
                kExprI32Const as u8,
                (6 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((6i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((6i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((6i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((6i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                0u8,
                kExprI32Const as u8,
                (3 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((3i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((3i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((3i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((3i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayCopy as u8,
                ToByte_ModuleTypeIndex(arrayref_index),
                ToByte_ModuleTypeIndex(arrayref_index),
                kExprI32Const as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprEnd as u8,
            ] as *const [u8; 55] as *const u8,
            __size_: 55,
        },
    );
    WasmGCTester::CompileModule(tester);
    WasmGCTester::CheckResult_i32(tester, kCopyI32 as u32, 0, 5);
    WasmGCTester::CheckResult_i32(tester, kCopyI32 as u32, 0, 6);
    WasmGCTester::CheckResult_i32(tester, kCopyI32 as u32, 1, 7);
    WasmGCTester::CheckResult_i32(tester, kCopyI32 as u32, 2, 8);
    WasmGCTester::CheckResult_i32(tester, kCopyI32 as u32, 3, 9);
    WasmGCTester::CheckResult_i32(tester, kCopyI16 as u32, 0, 5);
    WasmGCTester::CheckResult_i32(tester, kCopyI16 as u32, 0, 6);
    WasmGCTester::CheckResult_i32(tester, kCopyI16 as u32, 1, 7);
    WasmGCTester::CheckResult_i32(tester, kCopyI16 as u32, 2, 8);
    WasmGCTester::CheckResult_i32(tester, kCopyI16 as u32, 3, 9);
    let result5 = WasmGCTester::GetResultObject_i32(tester, kCopyRef as u32, 5).ToHandleChecked();
    rt::check!(IsWasmNull(result5.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsWasmNull(*result5)");
    let mut i: i32 = 6;
    while i <= 9 {
        let res = WasmGCTester::GetResultObject_i32(tester, kCopyRef as u32, i).ToHandleChecked();
        rt::check!(IsWasmArray(res.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsWasmArray(*res)");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            WasmArray::length(
                internal_Cast_T_SourceLocation_520_cef79::<Object, WasmArray>(res, SourceLocation::CurrentIfDebug())
                    .op_arrow()
                    .internal_op_arrow_const_e867b()
                    .op_arrow(),
            ),
            i as u32,
        );
        rt::check!(_cmp, V8_Fatal, c"Cast<WasmArray>(res)->length() == static_cast<uint32_t>(i)");
        i += 1;
    }
    rt::check!(
        IsWasmNull(
            WasmGCTester::GetResultObject_i32(tester, kCopyRefOverlapping as u32, 6)
                .ToHandleChecked()
                .internal_op_deref_const_1a7e3()
        ),
        V8_Fatal,
        c"IsWasmNull( *tester.GetResultObject(kCopyRefOverlapping, 6).ToHandleChecked())"
    );
    let res0 = WasmGCTester::GetResultObject_i32(tester, kCopyRefOverlapping as u32, 0).ToHandleChecked();
    rt::check!(IsWasmArray(res0.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsWasmArray(*res0)");
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        WasmArray::length(
            internal_Cast_T_SourceLocation_520_cef79::<Object, WasmArray>(res0, SourceLocation::CurrentIfDebug())
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow(),
        ),
        2,
    );
    rt::check!(_cmp, V8_Fatal, c"Cast<WasmArray>(res0)->length() == static_cast<uint32_t>(2)");
    let mut i: i32 = 2;
    while i <= 5 {
        let res = WasmGCTester::GetResultObject_i32(tester, kCopyRefOverlapping as u32, i).ToHandleChecked();
        rt::check!(IsWasmArray(res.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsWasmArray(*res)");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            WasmArray::length(
                internal_Cast_T_SourceLocation_520_cef79::<Object, WasmArray>(res, SourceLocation::CurrentIfDebug())
                    .op_arrow()
                    .internal_op_arrow_const_e867b()
                    .op_arrow(),
            ),
            i as u32,
        );
        rt::check!(_cmp, V8_Fatal, c"Cast<WasmArray>(res)->length() == static_cast<uint32_t>(i)");
        i += 1;
    }
    WasmGCTester::CheckHasThrown(tester, kOobSource as u32, rt::EMPTY.as_ptr());
    WasmGCTester::CheckHasThrown(tester, kOobDestination as u32, rt::EMPTY.as_ptr());
    WasmGCTester::CheckResult(tester, kZeroLength as u32, 0); // Does not throw.
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_WasmArrayCopy_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_WasmArrayCopy_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmArrayCopy_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmArrayCopy_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmArrayCopy_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmArrayCopy_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmArrayCopy_Test),
    pub Setup: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmArrayCopy_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmLiftoff_WasmArrayCopy_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmLiftoff_WasmArrayCopy_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmLiftoff_WasmArrayCopy_Test_vtable {
        destroy: WasmGCTest_RunWasmLiftoff_WasmArrayCopy_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmLiftoff_WasmArrayCopy_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmLiftoff_WasmArrayCopy_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmLiftoff_WasmArrayCopy_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_WasmArrayCopy(test_execution_tier::kLiftoff); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmLiftoff_WasmArrayCopy_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmLiftoff_WasmArrayCopy_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmLiftoff_WasmArrayCopy_Test_test_info_() {
    *WasmGCTest_RunWasmLiftoff_WasmArrayCopy_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4563);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_WasmArrayCopy".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1076,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1076,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1076,
            ),
            unique_ptr_4563::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmLiftoff_WasmArrayCopy_Test>>(
                    TestFactoryImpl::<WasmGCTest_RunWasmLiftoff_WasmArrayCopy_Test>::internal_new_a4977(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTest_RunWasmLiftoff_WasmArrayCopy_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_WasmArrayCopy_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_WasmArrayCopy_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmArrayCopy_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmArrayCopy_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmArrayCopy_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmArrayCopy_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmArrayCopy_Test),
    pub Setup: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmArrayCopy_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmTurbofan_WasmArrayCopy_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmTurbofan_WasmArrayCopy_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmTurbofan_WasmArrayCopy_Test_vtable {
        destroy: WasmGCTest_RunWasmTurbofan_WasmArrayCopy_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmTurbofan_WasmArrayCopy_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmTurbofan_WasmArrayCopy_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmTurbofan_WasmArrayCopy_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_WasmArrayCopy(test_execution_tier::kTurbofan); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmTurbofan_WasmArrayCopy_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmTurbofan_WasmArrayCopy_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmTurbofan_WasmArrayCopy_Test_test_info_() {
    *WasmGCTest_RunWasmTurbofan_WasmArrayCopy_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_5a10_c5a10);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_WasmArrayCopy".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1076,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1076,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1076,
            ),
            __Cr_unique_ptr_5a10_c5a10::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmTurbofan_WasmArrayCopy_Test>>(
                    TestFactoryImpl::<WasmGCTest_RunWasmTurbofan_WasmArrayCopy_Test>::internal_new_9f125(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTest_RunWasmTurbofan_WasmArrayCopy_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_NewDefault(execution_tier: TestExecutionTier) {
    rt::local!(tester, WasmGCTester);
    WasmGCTester::ctor(tester, execution_tier);
    let _tester = rt::guard(tester);
    if !WasmGCTester::HasSimdSupport(tester, execution_tier) {
        return;
    }
    WasmModuleBuilder::StartRecursiveTypeGroup(WasmGCTester::builder(tester));
    let struct_heaptype = WasmGCTester::DefineStruct(
        tester,
        initializer_list_pair_ValueType_bool {
            __begin_: &[
                pair::<ValueType, bool>::new_IndependentValueType_ref_bool_0(kWasmI32, true),
                pair::<ValueType, bool>::new_IndependentValueType_ref_bool_0(kWasmF64, true),
                pair::<ValueType, bool>::__Cr_new_T_T_155_a811d(
                    ValueType::RefNull_ModuleTypeIndex(
                        ModuleTypeIndex { base: TypeIndex { index: 0 } },
                        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                        ref_type_kind::kStruct,
                    ),
                    true,
                ),
            ] as *const [pair<ValueType, bool>; 3] as *const pair<ValueType, bool>,
            __size_: 3,
        },
        kNoSuperType,
        false,
    );
    WasmModuleBuilder::EndRecursiveTypeGroup(WasmGCTester::builder(tester));
    let struct_type = struct_heaptype.ref_index();
    let array_heaptype = WasmGCTester::DefineArray(tester, kWasmI32.to_ValueType(), true, kNoSuperType, false);
    let array_type = array_heaptype.ref_index();
    // Returns: struct[0] + f64_to_i32(struct[1]) + (struct[2].is_null ^ 1) == 0.
    let allocate_struct = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[refNull(struct_heaptype)] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kGCPrefix as u8,
                kExprStructNewDefault as u8,
                ToByte_ModuleTypeIndex(struct_type),
                kExprLocalSet as u8,
                0u8,
                kExprLocalGet as u8,
                0u8,
                kGCPrefix as u8,
                kExprStructGet as u8,
                ToByte_ModuleTypeIndex(struct_type),
                0u8,
                kExprLocalGet as u8,
                0u8,
                kGCPrefix as u8,
                kExprStructGet as u8,
                ToByte_ModuleTypeIndex(struct_type),
                1u8,
                kExprI32SConvertF64 as u8,
                kExprI32Add as u8,
                kExprLocalGet as u8,
                0u8,
                kGCPrefix as u8,
                kExprStructGet as u8,
                ToByte_ModuleTypeIndex(struct_type),
                2u8,
                kExprRefIsNull as u8,
                kExprI32Const as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Xor as u8,
                kExprI32Add as u8,
                kExprEnd as u8,
            ] as *const [u8; 35] as *const u8,
            __size_: 35,
        },
    );
    let allocate_array = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[refNull(array_heaptype)] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (2 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((2i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((2i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayNewDefault as u8,
                ToByte_ModuleTypeIndex(array_type),
                kExprLocalSet as u8,
                0u8,
                kExprLocalGet as u8,
                0u8,
                kExprI32Const as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayGet as u8,
                ToByte_ModuleTypeIndex(array_type),
                kExprLocalGet as u8,
                0u8,
                kExprI32Const as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayGet as u8,
                ToByte_ModuleTypeIndex(array_type),
                kExprI32Add as u8,
                kExprEnd as u8,
            ] as *const [u8; 35] as *const u8,
            __size_: 35,
        },
    );
    WasmGCTester::CompileModule(tester);
    WasmGCTester::CheckResult(tester, allocate_struct as u32, 0);
    WasmGCTester::CheckResult(tester, allocate_array as u32, 0);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_NewDefault_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_NewDefault_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_NewDefault_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_NewDefault_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_NewDefault_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_NewDefault_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_NewDefault_Test),
    pub Setup: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_NewDefault_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmLiftoff_NewDefault_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmLiftoff_NewDefault_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmLiftoff_NewDefault_Test_vtable {
        destroy: WasmGCTest_RunWasmLiftoff_NewDefault_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmLiftoff_NewDefault_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmLiftoff_NewDefault_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmLiftoff_NewDefault_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_NewDefault(test_execution_tier::kLiftoff); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmLiftoff_NewDefault_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmLiftoff_NewDefault_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmLiftoff_NewDefault_Test_test_info_() {
    *WasmGCTest_RunWasmLiftoff_NewDefault_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_8138);
            <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmLiftoff_NewDefault".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        1232,
                    );
                    t_2.live()
                },
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                    1232,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                    1232,
                ),
                unique_ptr_8138::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmLiftoff_NewDefault_Test>>(
                        TestFactoryImpl::<WasmGCTest_RunWasmLiftoff_NewDefault_Test>::internal_new_2828e(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl WasmGCTest_RunWasmLiftoff_NewDefault_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_NewDefault_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_NewDefault_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_NewDefault_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_NewDefault_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_NewDefault_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_NewDefault_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_NewDefault_Test),
    pub Setup: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_NewDefault_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmTurbofan_NewDefault_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmTurbofan_NewDefault_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmTurbofan_NewDefault_Test_vtable {
        destroy: WasmGCTest_RunWasmTurbofan_NewDefault_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmTurbofan_NewDefault_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmTurbofan_NewDefault_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmTurbofan_NewDefault_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_NewDefault(test_execution_tier::kTurbofan); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmTurbofan_NewDefault_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmTurbofan_NewDefault_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmTurbofan_NewDefault_Test_test_info_() {
    *WasmGCTest_RunWasmTurbofan_NewDefault_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3e08);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_NewDefault".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1232,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1232,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1232,
            ),
            unique_ptr_3e08::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmTurbofan_NewDefault_Test>>(
                    TestFactoryImpl::<WasmGCTest_RunWasmTurbofan_NewDefault_Test>::internal_new_f6da1(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTest_RunWasmTurbofan_NewDefault_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_RefTrivialCastsStatic(execution_tier: TestExecutionTier) {
    rt::local!(tester, WasmGCTester);
    WasmGCTester::ctor(tester, execution_tier);
    let _tester = rt::guard(tester);
    let type_ = WasmGCTester::DefineStruct(
        tester,
        initializer_list_pair_ValueType_bool {
            __begin_: &[pair::<ValueType, bool>::new_IndependentValueType_ref_bool_0(kWasmI32, true)]
                as *const [pair<ValueType, bool>; 1] as *const pair<ValueType, bool>,
            __size_: 1,
        },
        kNoSuperType,
        false,
    );
    let type_index = type_.ref_index();
    let subtype = WasmGCTester::DefineStruct(
        tester,
        initializer_list_pair_ValueType_bool {
            __begin_: &[
                pair::<ValueType, bool>::new_IndependentValueType_ref_bool_0(kWasmI32, true),
                pair::<ValueType, bool>::new_IndependentValueType_ref_bool_0(kWasmS128, true),
            ] as *const [pair<ValueType, bool>; 2] as *const pair<ValueType, bool>,
            __size_: 2,
        },
        type_index,
        false,
    );
    let subtype_index = subtype.ref_index();
    let subtype2 = WasmGCTester::DefineStruct(
        tester,
        initializer_list_pair_ValueType_bool {
            __begin_: &[
                pair::<ValueType, bool>::new_IndependentValueType_ref_bool_0(kWasmI32, true),
                pair::<ValueType, bool>::new_IndependentValueType_ref_bool_0(kWasmF64, true),
            ] as *const [pair<ValueType, bool>; 2] as *const pair<ValueType, bool>,
            __size_: 2,
        },
        type_index,
        false,
    );
    let subtype2_index = subtype2.ref_index();
    let kRefTestNull = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprRefNull as u8,
                ToByte_ModuleTypeIndex(type_index),
                kGCPrefix as u8,
                kExprRefTest as u8,
                ToByte_ModuleTypeIndex(subtype_index),
                kExprEnd as u8,
            ] as *const [u8; 6] as *const u8,
            __size_: 6,
        },
    );
    // Upcasts should be optimized away for nominal types.
    let kRefTestUpcast = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kGCPrefix as u8,
                kExprStructNewDefault as u8,
                ToByte_ModuleTypeIndex(subtype_index),
                kGCPrefix as u8,
                kExprRefTest as u8,
                ToByte_ModuleTypeIndex(type_index),
                kExprEnd as u8,
            ] as *const [u8; 7] as *const u8,
            __size_: 7,
        },
    );
    let kRefTestUpcastNull = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprRefNull as u8,
                ToByte_ModuleTypeIndex(subtype_index),
                kGCPrefix as u8,
                kExprRefTest as u8,
                ToByte_ModuleTypeIndex(type_index),
                kExprEnd as u8,
            ] as *const [u8; 6] as *const u8,
            __size_: 6,
        },
    );
    let kRefTestUnrelatedNullable = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[refNull(subtype)] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kGCPrefix as u8,
                kExprStructNewDefault as u8,
                ToByte_ModuleTypeIndex(subtype_index),
                kExprLocalSet as u8,
                0,
                kExprLocalGet as u8,
                0,
                kGCPrefix as u8,
                kExprRefTest as u8,
                ToByte_ModuleTypeIndex(subtype2_index),
                kExprEnd as u8,
            ] as *const [u8; 11] as *const u8,
            __size_: 11,
        },
    );
    let kRefTestUnrelatedNull = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprRefNull as u8,
                ToByte_ModuleTypeIndex(subtype_index),
                kGCPrefix as u8,
                kExprRefTest as u8,
                ToByte_ModuleTypeIndex(subtype2_index),
                kExprEnd as u8,
            ] as *const [u8; 6] as *const u8,
            __size_: 6,
        },
    );
    let kRefTestUnrelatedNonNullable = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kGCPrefix as u8,
                kExprStructNewDefault as u8,
                ToByte_ModuleTypeIndex(type_index),
                kGCPrefix as u8,
                kExprRefTest as u8,
                ToByte_ModuleTypeIndex(subtype2_index),
                kExprEnd as u8,
            ] as *const [u8; 7] as *const u8,
            __size_: 7,
        },
    );
    let kRefCastNull = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprRefNull as u8,
                ToByte_ModuleTypeIndex(type_index),
                kGCPrefix as u8,
                kExprRefCast as u8,
                ToByte_ModuleTypeIndex(subtype_index),
                kExprRefIsNull as u8,
                kExprEnd as u8,
            ] as *const [u8; 7] as *const u8,
            __size_: 7,
        },
    );
    let kRefCastUpcast = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kGCPrefix as u8,
                kExprStructNewDefault as u8,
                ToByte_ModuleTypeIndex(subtype_index),
                kGCPrefix as u8,
                kExprRefCast as u8,
                ToByte_ModuleTypeIndex(type_index),
                kExprRefIsNull as u8,
                kExprEnd as u8,
            ] as *const [u8; 8] as *const u8,
            __size_: 8,
        },
    );
    let kRefCastUpcastNull = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprRefNull as u8,
                ToByte_ModuleTypeIndex(subtype_index),
                kGCPrefix as u8,
                kExprRefCast as u8,
                ToByte_ModuleTypeIndex(type_index),
                kExprRefIsNull as u8,
                kExprEnd as u8,
            ] as *const [u8; 7] as *const u8,
            __size_: 7,
        },
    );
    let kBrOnCastNull = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprBlock as u8,
                if refNull(subtype).base.kind() == kRef { kRefCode } else { kRefNullCode },
                (HeapType::code(&refNull(subtype).heap_type()) & 0x7f) as u8,
                kExprRefNull as u8,
                ToByte_ModuleTypeIndex(type_index),
                kGCPrefix as u8,
                kExprBrOnCast as u8,
                1u8,
                0u8,
                ToByte_ModuleTypeIndex(type_index),
                ToByte_ModuleTypeIndex(subtype_index),
                kExprDrop as u8,
                kExprI32Const as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprReturn as u8,
                kExprEnd as u8,
                kExprDrop as u8,
                kExprI32Const as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprEnd as u8,
            ] as *const [u8; 28] as *const u8,
            __size_: 28,
        },
    );
    // Real upcasts are invalid for br_on_cast. Casting to the same type is
    // however similar to an upcast.
    let kBrOnCastUpcast = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprBlock as u8,
                if refNull(type_).base.kind() == kRef { kRefCode } else { kRefNullCode },
                (HeapType::code(&refNull(type_).heap_type()) & 0x7f) as u8,
                kGCPrefix as u8,
                kExprStructNewDefault as u8,
                ToByte_ModuleTypeIndex(type_index),
                kGCPrefix as u8,
                kExprBrOnCast as u8,
                1u8,
                0u8,
                ToByte_ModuleTypeIndex(type_index),
                ToByte_ModuleTypeIndex(type_index),
                kExprDrop as u8,
                kExprI32Const as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprReturn as u8,
                kExprEnd as u8,
                kExprDrop as u8,
                kExprI32Const as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprEnd as u8,
            ] as *const [u8; 29] as *const u8,
            __size_: 29,
        },
    );
    let kBrOnCastUpcastNull = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprBlock as u8,
                if refNull(type_).base.kind() == kRef { kRefCode } else { kRefNullCode },
                (HeapType::code(&refNull(type_).heap_type()) & 0x7f) as u8,
                kExprRefNull as u8,
                ToByte_ModuleTypeIndex(type_index),
                kGCPrefix as u8,
                kExprBrOnCast as u8,
                1u8,
                0u8,
                ToByte_ModuleTypeIndex(type_index),
                ToByte_ModuleTypeIndex(type_index),
                kExprDrop as u8,
                kExprI32Const as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprReturn as u8,
                kExprEnd as u8,
                kExprDrop as u8,
                kExprI32Const as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprEnd as u8,
            ] as *const [u8; 28] as *const u8,
            __size_: 28,
        },
    );
    let kBrOnCastFailNull = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprBlock as u8,
                if refNull(type_).base.kind() == kRef { kRefCode } else { kRefNullCode },
                (HeapType::code(&refNull(type_).heap_type()) & 0x7f) as u8,
                kExprRefNull as u8,
                ToByte_ModuleTypeIndex(type_index),
                kGCPrefix as u8,
                kExprBrOnCastFail as u8,
                1u8,
                0u8,
                ToByte_ModuleTypeIndex(type_index),
                ToByte_ModuleTypeIndex(subtype_index),
                kExprDrop as u8,
                kExprI32Const as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprReturn as u8,
                kExprEnd as u8,
                kExprDrop as u8,
                kExprI32Const as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprEnd as u8,
            ] as *const [u8; 28] as *const u8,
            __size_: 28,
        },
    );
    // Real upcasts are invalid for br_on_cast. Casting to the same type is
    // however similar to an upcast.
    let kBrOnCastFailUpcast = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprBlock as u8,
                if refNull(subtype).base.kind() == kRef { kRefCode } else { kRefNullCode },
                (HeapType::code(&refNull(subtype).heap_type()) & 0x7f) as u8,
                kGCPrefix as u8,
                kExprStructNewDefault as u8,
                ToByte_ModuleTypeIndex(subtype_index),
                kGCPrefix as u8,
                kExprBrOnCastFail as u8,
                1u8,
                0u8,
                ToByte_ModuleTypeIndex(subtype_index),
                ToByte_ModuleTypeIndex(subtype_index),
                kExprDrop as u8,
                kExprI32Const as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprReturn as u8,
                kExprEnd as u8,
                kExprDrop as u8,
                kExprI32Const as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprEnd as u8,
            ] as *const [u8; 29] as *const u8,
            __size_: 29,
        },
    );
    let kBrOnCastFailUpcastNull = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprBlock as u8,
                if refNull(subtype).base.kind() == kRef { kRefCode } else { kRefNullCode },
                (HeapType::code(&refNull(subtype).heap_type()) & 0x7f) as u8,
                kExprRefNull as u8,
                ToByte_ModuleTypeIndex(subtype_index),
                kGCPrefix as u8,
                kExprBrOnCastFail as u8,
                1u8,
                0u8,
                ToByte_ModuleTypeIndex(subtype_index),
                ToByte_ModuleTypeIndex(subtype_index),
                kExprDrop as u8,
                kExprI32Const as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprReturn as u8,
                kExprEnd as u8,
                kExprDrop as u8,
                kExprI32Const as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprEnd as u8,
            ] as *const [u8; 28] as *const u8,
            __size_: 28,
        },
    );
    WasmGCTester::CompileModule(tester);
    WasmGCTester::CheckResult(tester, kRefTestNull as u32, 0);
    WasmGCTester::CheckResult(tester, kRefTestUpcast as u32, 1);
    WasmGCTester::CheckResult(tester, kRefTestUpcastNull as u32, 0);
    WasmGCTester::CheckResult(tester, kRefTestUnrelatedNullable as u32, 0);
    WasmGCTester::CheckResult(tester, kRefTestUnrelatedNull as u32, 0);
    WasmGCTester::CheckResult(tester, kRefTestUnrelatedNonNullable as u32, 0);
    WasmGCTester::CheckHasThrown(tester, kRefCastNull as u32, rt::EMPTY.as_ptr());
    WasmGCTester::CheckResult(tester, kRefCastUpcast as u32, 0);
    WasmGCTester::CheckHasThrown(tester, kRefCastUpcastNull as u32, rt::EMPTY.as_ptr());
    WasmGCTester::CheckResult(tester, kBrOnCastNull as u32, 0);
    WasmGCTester::CheckResult(tester, kBrOnCastUpcast as u32, 1);
    WasmGCTester::CheckResult(tester, kBrOnCastUpcastNull as u32, 0);
    WasmGCTester::CheckResult(tester, kBrOnCastFailNull as u32, 1);
    WasmGCTester::CheckResult(tester, kBrOnCastFailUpcast as u32, 0);
    WasmGCTester::CheckResult(tester, kBrOnCastFailUpcastNull as u32, 1);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_RefTrivialCastsStatic_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_RefTrivialCastsStatic_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_RefTrivialCastsStatic_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_RefTrivialCastsStatic_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_RefTrivialCastsStatic_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_RefTrivialCastsStatic_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_RefTrivialCastsStatic_Test),
    pub Setup:
        unsafe fn(*mut WasmGCTest_RunWasmLiftoff_RefTrivialCastsStatic_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmLiftoff_RefTrivialCastsStatic_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmLiftoff_RefTrivialCastsStatic_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmLiftoff_RefTrivialCastsStatic_Test_vtable {
        destroy: WasmGCTest_RunWasmLiftoff_RefTrivialCastsStatic_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmLiftoff_RefTrivialCastsStatic_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmLiftoff_RefTrivialCastsStatic_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmLiftoff_RefTrivialCastsStatic_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_RefTrivialCastsStatic(test_execution_tier::kLiftoff); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmLiftoff_RefTrivialCastsStatic_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmLiftoff_RefTrivialCastsStatic_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmLiftoff_RefTrivialCastsStatic_Test_test_info_() {
    *WasmGCTest_RunWasmLiftoff_RefTrivialCastsStatic_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_774f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_RefTrivialCastsStatic".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1273,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1273,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1273,
            ),
            unique_ptr_774f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmLiftoff_RefTrivialCastsStatic_Test>>(
                    TestFactoryImpl::<WasmGCTest_RunWasmLiftoff_RefTrivialCastsStatic_Test>::internal_new_8de0d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTest_RunWasmLiftoff_RefTrivialCastsStatic_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_RefTrivialCastsStatic_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_RefTrivialCastsStatic_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_RefTrivialCastsStatic_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_RefTrivialCastsStatic_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_RefTrivialCastsStatic_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_RefTrivialCastsStatic_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_RefTrivialCastsStatic_Test),
    pub Setup: unsafe fn(
        *mut WasmGCTest_RunWasmTurbofan_RefTrivialCastsStatic_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmTurbofan_RefTrivialCastsStatic_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmTurbofan_RefTrivialCastsStatic_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmTurbofan_RefTrivialCastsStatic_Test_vtable {
        destroy: WasmGCTest_RunWasmTurbofan_RefTrivialCastsStatic_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmTurbofan_RefTrivialCastsStatic_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmTurbofan_RefTrivialCastsStatic_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmTurbofan_RefTrivialCastsStatic_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_RefTrivialCastsStatic(test_execution_tier::kTurbofan); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmTurbofan_RefTrivialCastsStatic_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmTurbofan_RefTrivialCastsStatic_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmTurbofan_RefTrivialCastsStatic_Test_test_info_() {
    *WasmGCTest_RunWasmTurbofan_RefTrivialCastsStatic_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_192a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_RefTrivialCastsStatic".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1273,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1273,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1273,
            ),
            unique_ptr_192a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmTurbofan_RefTrivialCastsStatic_Test>>(TestFactoryImpl::<WasmGCTest_RunWasmTurbofan_RefTrivialCastsStatic_Test>::internal_new_911249090142b73a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTest_RunWasmTurbofan_RefTrivialCastsStatic_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_TrivialAbstractCasts(execution_tier: TestExecutionTier) {
    rt::local!(tester, WasmGCTester);
    WasmGCTester::ctor(tester, execution_tier);
    let _tester = rt::guard(tester);
    let type_ = WasmGCTester::DefineArray(tester, kWasmI32.to_ValueType(), true, kNoSuperType, false);
    let type_index = type_.ref_index();
    let struct_type = WasmGCTester::DefineStruct(
        tester,
        initializer_list_pair_ValueType_bool {
            __begin_: &[pair::<ValueType, bool>::new_IndependentValueType_ref_bool_0(kWasmI32, true)]
                as *const [pair<ValueType, bool>; 1] as *const pair<ValueType, bool>,
            __size_: 1,
        },
        kNoSuperType,
        false,
    );
    let struct_type_index = struct_type.ref_index();
    let kIsArrayNull = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprRefNull as u8,
                ToByte_ValueTypeCode(kAnyRefCode),
                kGCPrefix as u8,
                kExprRefTest as u8,
                ToByte_ValueTypeCode(kArrayRefCode),
                kExprEnd as u8,
            ] as *const [u8; 6] as *const u8,
            __size_: 6,
        },
    );
    let kIsArrayUpcast = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayNewDefault as u8,
                ToByte_ModuleTypeIndex(type_index),
                kGCPrefix as u8,
                kExprRefTest as u8,
                ToByte_ValueTypeCode(kArrayRefCode),
                kExprEnd as u8,
            ] as *const [u8; 13] as *const u8,
            __size_: 13,
        },
    );
    let kIsArrayUpcastNullable = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[ValueType::RefNull(type_)] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayNewDefault as u8,
                ToByte_ModuleTypeIndex(type_index),
                kExprLocalSet as u8,
                0u8,
                kExprLocalGet as u8,
                0u8,
                kGCPrefix as u8,
                kExprRefTest as u8,
                ToByte_ValueTypeCode(kArrayRefCode),
                kExprEnd as u8,
            ] as *const [u8; 17] as *const u8,
            __size_: 17,
        },
    );
    let kIsArrayUpcastNull = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprRefNull as u8,
                ToByte_ModuleTypeIndex(type_index),
                kGCPrefix as u8,
                kExprRefTest as u8,
                ToByte_ValueTypeCode(kArrayRefCode),
                kExprEnd as u8,
            ] as *const [u8; 6] as *const u8,
            __size_: 6,
        },
    );
    let kIsArrayUnrelated = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[ValueType::RefNull(struct_type)] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kGCPrefix as u8,
                kExprStructNewDefault as u8,
                ToByte_ModuleTypeIndex(struct_type_index),
                kExprLocalSet as u8,
                0,
                kExprLocalGet as u8,
                0,
                kGCPrefix as u8,
                kExprRefTest as u8,
                ToByte_ValueTypeCode(kArrayRefCode),
                kExprEnd as u8,
            ] as *const [u8; 11] as *const u8,
            __size_: 11,
        },
    );
    let kIsArrayUnrelatedNull = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprRefNull as u8,
                ToByte_ValueTypeCode(kI31RefCode),
                kGCPrefix as u8,
                kExprRefTest as u8,
                ToByte_ValueTypeCode(kArrayRefCode),
                kExprEnd as u8,
            ] as *const [u8; 6] as *const u8,
            __size_: 6,
        },
    );
    let kIsArrayUnrelatedNonNullable = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprRefI31 as u8,
                kGCPrefix as u8,
                kExprRefTest as u8,
                ToByte_ValueTypeCode(kArrayRefCode),
                kExprEnd as u8,
            ] as *const [u8; 12] as *const u8,
            __size_: 12,
        },
    );
    let kAsArrayNull = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprRefNull as u8,
                ToByte_ValueTypeCode(kAnyRefCode),
                kGCPrefix as u8,
                kExprRefCast as u8,
                ToByte_ValueTypeCode(kArrayRefCode),
                kExprRefIsNull as u8,
                kExprEnd as u8,
            ] as *const [u8; 7] as *const u8,
            __size_: 7,
        },
    );
    let kAsArrayUpcast = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayNewDefault as u8,
                ToByte_ModuleTypeIndex(type_index),
                kGCPrefix as u8,
                kExprRefCast as u8,
                ToByte_ValueTypeCode(kArrayRefCode),
                kExprRefIsNull as u8,
                kExprEnd as u8,
            ] as *const [u8; 14] as *const u8,
            __size_: 14,
        },
    );
    let kAsArrayUpcastNullable = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[ValueType::RefNull(type_)] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayNewDefault as u8,
                ToByte_ModuleTypeIndex(type_index),
                kExprLocalSet as u8,
                0u8,
                kExprLocalGet as u8,
                0u8,
                kGCPrefix as u8,
                kExprRefCast as u8,
                ToByte_ValueTypeCode(kArrayRefCode),
                kExprRefIsNull as u8,
                kExprEnd as u8,
            ] as *const [u8; 18] as *const u8,
            __size_: 18,
        },
    );
    let kAsArrayUpcastNull = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprRefNull as u8,
                ToByte_ModuleTypeIndex(type_index),
                kGCPrefix as u8,
                kExprRefCast as u8,
                ToByte_ValueTypeCode(kArrayRefCode),
                kExprRefIsNull as u8,
                kExprEnd as u8,
            ] as *const [u8; 7] as *const u8,
            __size_: 7,
        },
    );
    let kAsArrayUnrelated = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[ValueType::RefNull(struct_type)] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kGCPrefix as u8,
                kExprStructNewDefault as u8,
                ToByte_ModuleTypeIndex(struct_type_index),
                kExprLocalSet as u8,
                0,
                kExprLocalGet as u8,
                0,
                kGCPrefix as u8,
                kExprRefCast as u8,
                ToByte_ValueTypeCode(kArrayRefCode),
                kExprRefIsNull as u8,
                kExprEnd as u8,
            ] as *const [u8; 12] as *const u8,
            __size_: 12,
        },
    );
    let kAsArrayUnrelatedNull = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprRefNull as u8,
                ToByte_ValueTypeCode(kI31RefCode),
                kGCPrefix as u8,
                kExprRefCast as u8,
                ToByte_ValueTypeCode(kArrayRefCode),
                kExprRefIsNull as u8,
                kExprEnd as u8,
            ] as *const [u8; 7] as *const u8,
            __size_: 7,
        },
    );
    let kAsArrayUnrelatedNonNullable = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprRefI31 as u8,
                kGCPrefix as u8,
                kExprRefCast as u8,
                ToByte_ValueTypeCode(kArrayRefCode),
                kExprRefIsNull as u8,
                kExprEnd as u8,
            ] as *const [u8; 13] as *const u8,
            __size_: 13,
        },
    );
    WasmGCTester::CompileModule(tester);
    WasmGCTester::CheckResult(tester, kIsArrayNull as u32, 0);
    WasmGCTester::CheckResult(tester, kIsArrayUpcast as u32, 1);
    WasmGCTester::CheckResult(tester, kIsArrayUpcastNullable as u32, 1);
    WasmGCTester::CheckResult(tester, kIsArrayUpcastNull as u32, 0);
    WasmGCTester::CheckResult(tester, kIsArrayUnrelated as u32, 0);
    WasmGCTester::CheckResult(tester, kIsArrayUnrelatedNull as u32, 0);
    WasmGCTester::CheckResult(tester, kIsArrayUnrelatedNonNullable as u32, 0);
    WasmGCTester::CheckHasThrown(tester, kAsArrayNull as u32, rt::EMPTY.as_ptr());
    WasmGCTester::CheckResult(tester, kAsArrayUpcast as u32, 0);
    WasmGCTester::CheckResult(tester, kAsArrayUpcastNullable as u32, 0);
    WasmGCTester::CheckHasThrown(tester, kAsArrayUpcastNull as u32, rt::EMPTY.as_ptr());
    WasmGCTester::CheckHasThrown(tester, kAsArrayUnrelated as u32, rt::EMPTY.as_ptr());
    WasmGCTester::CheckHasThrown(tester, kAsArrayUnrelatedNull as u32, rt::EMPTY.as_ptr());
    WasmGCTester::CheckHasThrown(tester, kAsArrayUnrelatedNonNullable as u32, rt::EMPTY.as_ptr());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_TrivialAbstractCasts_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_TrivialAbstractCasts_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_TrivialAbstractCasts_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_TrivialAbstractCasts_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_TrivialAbstractCasts_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_TrivialAbstractCasts_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_TrivialAbstractCasts_Test),
    pub Setup:
        unsafe fn(*mut WasmGCTest_RunWasmLiftoff_TrivialAbstractCasts_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmLiftoff_TrivialAbstractCasts_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmLiftoff_TrivialAbstractCasts_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmLiftoff_TrivialAbstractCasts_Test_vtable {
        destroy: WasmGCTest_RunWasmLiftoff_TrivialAbstractCasts_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmLiftoff_TrivialAbstractCasts_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmLiftoff_TrivialAbstractCasts_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmLiftoff_TrivialAbstractCasts_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TrivialAbstractCasts(test_execution_tier::kLiftoff); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmLiftoff_TrivialAbstractCasts_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmLiftoff_TrivialAbstractCasts_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmLiftoff_TrivialAbstractCasts_Test_test_info_() {
    *WasmGCTest_RunWasmLiftoff_TrivialAbstractCasts_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_514b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TrivialAbstractCasts".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1391,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1391,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1391,
            ),
            unique_ptr_514b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmLiftoff_TrivialAbstractCasts_Test>>(
                    TestFactoryImpl::<WasmGCTest_RunWasmLiftoff_TrivialAbstractCasts_Test>::internal_new_e6437(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTest_RunWasmLiftoff_TrivialAbstractCasts_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_TrivialAbstractCasts_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_TrivialAbstractCasts_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_TrivialAbstractCasts_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_TrivialAbstractCasts_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_TrivialAbstractCasts_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_TrivialAbstractCasts_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_TrivialAbstractCasts_Test),
    pub Setup:
        unsafe fn(*mut WasmGCTest_RunWasmTurbofan_TrivialAbstractCasts_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmTurbofan_TrivialAbstractCasts_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmTurbofan_TrivialAbstractCasts_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmTurbofan_TrivialAbstractCasts_Test_vtable {
        destroy: WasmGCTest_RunWasmTurbofan_TrivialAbstractCasts_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmTurbofan_TrivialAbstractCasts_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmTurbofan_TrivialAbstractCasts_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmTurbofan_TrivialAbstractCasts_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TrivialAbstractCasts(test_execution_tier::kTurbofan); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmTurbofan_TrivialAbstractCasts_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmTurbofan_TrivialAbstractCasts_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmTurbofan_TrivialAbstractCasts_Test_test_info_() {
    *WasmGCTest_RunWasmTurbofan_TrivialAbstractCasts_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e5a9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TrivialAbstractCasts".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1391,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1391,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1391,
            ),
            unique_ptr_e5a9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmTurbofan_TrivialAbstractCasts_Test>>(
                    TestFactoryImpl::<WasmGCTest_RunWasmTurbofan_TrivialAbstractCasts_Test>::internal_new_5ae49(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTest_RunWasmTurbofan_TrivialAbstractCasts_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_ArrayNewMap(execution_tier: TestExecutionTier) {
    rt::local!(tester, WasmGCTester);
    WasmGCTester::ctor(tester, execution_tier);
    let _tester = rt::guard(tester);
    let type_ = WasmGCTester::DefineArray(tester, kWasmI32.to_ValueType(), true, kNoSuperType, false);
    let type_index = type_.ref_index();
    let array_type = ValueType::Ref(type_);
    let mut sig = Signature::<ValueType>::new(1, 0, &raw const array_type);
    let array_new = WasmGCTester::DefineFunction(
        tester,
        &raw mut sig,
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayNew as u8,
                ToByte_ModuleTypeIndex(type_index),
                kExprEnd as u8,
            ] as *const [u8; 16] as *const u8,
            __size_: 16,
        },
    );
    WasmGCTester::CompileModule(tester);
    let result = WasmGCTester::GetResultObject(tester, array_new as u32).ToHandleChecked();
    rt::check!(IsWasmArray(result.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsWasmArray(*result)");
    let _cmp = base_CmpEQImpl_T_Tagged_Object_ref_424_b0a97::<Map>(
        HeapObject::map(
            internal_Cast_T_SourceLocation_520_cef79::<Object, WasmArray>(result, SourceLocation::CurrentIfDebug())
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow() as *const HeapObject,
        ),
        <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            WasmTrustedInstanceData::managed_object_maps(
                WasmGCTester::trusted_instance_data(tester).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            )
            .op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
            type_index.base.index,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"Cast<WasmArray>(result)->map() == tester.trusted_instance_data()->managed_object_maps()->get( type_index.index)");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_ArrayNewMap_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_ArrayNewMap_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_ArrayNewMap_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_ArrayNewMap_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_ArrayNewMap_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_ArrayNewMap_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_ArrayNewMap_Test),
    pub Setup: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_ArrayNewMap_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmLiftoff_ArrayNewMap_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmLiftoff_ArrayNewMap_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmLiftoff_ArrayNewMap_Test_vtable {
        destroy: WasmGCTest_RunWasmLiftoff_ArrayNewMap_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmLiftoff_ArrayNewMap_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmLiftoff_ArrayNewMap_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmLiftoff_ArrayNewMap_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_ArrayNewMap(test_execution_tier::kLiftoff); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmLiftoff_ArrayNewMap_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmLiftoff_ArrayNewMap_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmLiftoff_ArrayNewMap_Test_test_info_() {
    *WasmGCTest_RunWasmLiftoff_ArrayNewMap_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5096);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_ArrayNewMap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1481,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1481,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1481,
            ),
            unique_ptr_5096::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmLiftoff_ArrayNewMap_Test>>(
                    TestFactoryImpl::<WasmGCTest_RunWasmLiftoff_ArrayNewMap_Test>::internal_new_ed1e9(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTest_RunWasmLiftoff_ArrayNewMap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_ArrayNewMap_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_ArrayNewMap_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_ArrayNewMap_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_ArrayNewMap_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_ArrayNewMap_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_ArrayNewMap_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_ArrayNewMap_Test),
    pub Setup: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_ArrayNewMap_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmTurbofan_ArrayNewMap_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmTurbofan_ArrayNewMap_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmTurbofan_ArrayNewMap_Test_vtable {
        destroy: WasmGCTest_RunWasmTurbofan_ArrayNewMap_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmTurbofan_ArrayNewMap_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmTurbofan_ArrayNewMap_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmTurbofan_ArrayNewMap_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_ArrayNewMap(test_execution_tier::kTurbofan); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmTurbofan_ArrayNewMap_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmTurbofan_ArrayNewMap_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmTurbofan_ArrayNewMap_Test_test_info_() {
    *WasmGCTest_RunWasmTurbofan_ArrayNewMap_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4b69);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_ArrayNewMap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1481,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1481,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1481,
            ),
            unique_ptr_4b69::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmTurbofan_ArrayNewMap_Test>>(
                    TestFactoryImpl::<WasmGCTest_RunWasmTurbofan_ArrayNewMap_Test>::internal_new_2420c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTest_RunWasmTurbofan_ArrayNewMap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_FunctionRefs(execution_tier: TestExecutionTier) {
    rt::local!(tester, WasmGCTester);
    WasmGCTester::ctor(tester, execution_tier);
    let _tester = rt::guard(tester);
    let func_index = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprEnd as u8,
            ] as *const [u8; 7] as *const u8,
            __size_: 7,
        },
    );
    let sig_index = ModuleTypeIndex { base: TypeIndex { index: 0 } };
    let sig = HeapType::Index(
        sig_index,
        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        ref_type_kind::kFunction,
        kAnySubtype,
    );
    let other_sig = WasmGCTester::DefineSignature(tester, TestSignatures::d_d(), kNoSuperType, false);
    let other_sig_index = other_sig.ref_index();
    // This is just so func_index counts as "declared".
    WasmGCTester::AddGlobal(tester, ValueType::RefNull(sig), false, WasmInitExpr::RefFuncConst(func_index as u32));
    let func_type = ValueType::RefNull(sig);
    let mut sig_func = Signature::<ValueType>::new(1, 0, &raw const func_type);
    let cast = WasmGCTester::DefineFunction(
        tester,
        &raw mut sig_func,
        initializer_list::<ValueType> {
            __begin_: &[kWasmFuncRef.base.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprRefFunc as u8,
                func_index,
                kExprLocalSet as u8,
                0,
                kExprLocalGet as u8,
                0,
                kGCPrefix as u8,
                kExprRefCast as u8,
                ToByte_ModuleTypeIndex(sig_index),
                kExprEnd as u8,
            ] as *const [u8; 10] as *const u8,
            __size_: 10,
        },
    );
    let cast_reference = WasmGCTester::DefineFunction(
        tester,
        &raw mut sig_func,
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[kExprRefFunc as u8, func_index, kExprEnd as u8] as *const [u8; 3] as *const u8,
            __size_: 3,
        },
    );
    let test = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[kWasmFuncRef.base.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprRefFunc as u8,
                func_index,
                kExprLocalSet as u8,
                0,
                kExprLocalGet as u8,
                0,
                kGCPrefix as u8,
                kExprRefTest as u8,
                ToByte_ModuleTypeIndex(sig_index),
                kExprEnd as u8,
            ] as *const [u8; 10] as *const u8,
            __size_: 10,
        },
    );
    let test_fail = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[kWasmFuncRef.base.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprRefFunc as u8,
                func_index,
                kExprLocalSet as u8,
                0,
                kExprLocalGet as u8,
                0,
                kGCPrefix as u8,
                kExprRefTest as u8,
                ToByte_ModuleTypeIndex(other_sig_index),
                kExprEnd as u8,
            ] as *const [u8; 10] as *const u8,
            __size_: 10,
        },
    );
    WasmGCTester::CompileModule(tester);
    let i_isolate = WasmExecutionTestBase::current_i_isolate();
    let result_cast = WasmGCTester::GetResultObject(tester, cast as u32).ToHandleChecked();
    rt::check!(IsWasmFuncRef(result_cast.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsWasmFuncRef(*result_cast)");
    let result_cast_internal = DirectHandle::<WasmInternalFunction>::internal_new_T_Isolate_ptr_439a9(
        WasmFuncRef::internal(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmFuncRef>(
                result_cast.internal_op_deref_const_1a7e3(),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            IsolateForSandbox::new_Isolate(i_isolate),
        ),
        i_isolate,
    );
    let cast_function = WasmInternalFunction::GetOrCreateExternal(result_cast_internal);
    let result_cast_reference = WasmGCTester::GetResultObject(tester, cast_reference as u32).ToHandleChecked();
    rt::check!(
        IsWasmFuncRef(result_cast_reference.internal_op_deref_const_1a7e3()),
        V8_Fatal,
        c"IsWasmFuncRef(*result_cast_reference)"
    );
    let result_cast_reference_internal = DirectHandle::<WasmInternalFunction>::internal_new_T_Isolate_ptr_439a9(
        WasmFuncRef::internal(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmFuncRef>(
                result_cast_reference.internal_op_deref_const_1a7e3(),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            IsolateForSandbox::new_Isolate(i_isolate),
        ),
        i_isolate,
    );
    let cast_function_reference = WasmInternalFunction::GetOrCreateExternal(result_cast_reference_internal);
    let _cmp = CmpEQImpl_usize_usize(
        Code::instruction_start(
            JSFunction::code(
                cast_function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                IsolateForSandbox::new_Isolate(i_isolate),
            )
            .op_arrow(),
        ),
        Code::instruction_start(
            JSFunction::code(
                cast_function_reference.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                IsolateForSandbox::new_Isolate(i_isolate),
            )
            .op_arrow(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"cast_function->code(i_isolate)->instruction_start() == cast_function_reference->code(i_isolate)->instruction_start()");
    WasmGCTester::CheckResult(tester, test as u32, 1);
    WasmGCTester::CheckResult(tester, test_fail as u32, 0);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_FunctionRefs_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_FunctionRefs_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_FunctionRefs_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_FunctionRefs_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_FunctionRefs_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_FunctionRefs_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_FunctionRefs_Test),
    pub Setup: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_FunctionRefs_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmLiftoff_FunctionRefs_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmLiftoff_FunctionRefs_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmLiftoff_FunctionRefs_Test_vtable {
        destroy: WasmGCTest_RunWasmLiftoff_FunctionRefs_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmLiftoff_FunctionRefs_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmLiftoff_FunctionRefs_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmLiftoff_FunctionRefs_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_FunctionRefs(test_execution_tier::kLiftoff); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmLiftoff_FunctionRefs_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmLiftoff_FunctionRefs_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmLiftoff_FunctionRefs_Test_test_info_() {
    *WasmGCTest_RunWasmLiftoff_FunctionRefs_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_99ce);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_FunctionRefs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1502,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1502,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1502,
            ),
            unique_ptr_99ce::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmLiftoff_FunctionRefs_Test>>(
                    TestFactoryImpl::<WasmGCTest_RunWasmLiftoff_FunctionRefs_Test>::internal_new_e3ff8(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTest_RunWasmLiftoff_FunctionRefs_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_FunctionRefs_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_FunctionRefs_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_FunctionRefs_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_FunctionRefs_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_FunctionRefs_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_FunctionRefs_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_FunctionRefs_Test),
    pub Setup: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_FunctionRefs_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmTurbofan_FunctionRefs_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmTurbofan_FunctionRefs_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmTurbofan_FunctionRefs_Test_vtable {
        destroy: WasmGCTest_RunWasmTurbofan_FunctionRefs_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmTurbofan_FunctionRefs_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmTurbofan_FunctionRefs_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmTurbofan_FunctionRefs_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_FunctionRefs(test_execution_tier::kTurbofan); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmTurbofan_FunctionRefs_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmTurbofan_FunctionRefs_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmTurbofan_FunctionRefs_Test_test_info_() {
    *WasmGCTest_RunWasmTurbofan_FunctionRefs_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6ae4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_FunctionRefs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1502,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1502,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1502,
            ),
            unique_ptr_6ae4::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmTurbofan_FunctionRefs_Test>>(
                    TestFactoryImpl::<WasmGCTest_RunWasmTurbofan_FunctionRefs_Test>::internal_new_7d269(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTest_RunWasmTurbofan_FunctionRefs_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_CallRef(execution_tier: TestExecutionTier) {
    rt::local!(tester, WasmGCTester);
    WasmGCTester::ctor(tester, execution_tier);
    let _tester = rt::guard(tester);
    let sig = WasmGCTester::DefineSignature(tester, TestSignatures::i_ii(), kNoSuperType, false);
    let sig_index = sig.ref_index();
    let callee = WasmGCTester::DefineFunction_ModuleTypeIndex(
        tester,
        sig_index,
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, kExprI32Add as u8, kExprEnd as u8]
                as *const [u8; 6] as *const u8,
            __size_: 6,
        },
    );
    let caller = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_i(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprLocalGet as u8,
                0,
                kExprRefFunc as u8,
                callee,
                kExprCallRef as u8,
                ToByte_ModuleTypeIndex(sig_index),
                kExprEnd as u8,
            ] as *const [u8; 13] as *const u8,
            __size_: 13,
        },
    );
    // This is just so func_index counts as "declared".
    WasmGCTester::AddGlobal(tester, ValueType::RefNull(sig), false, WasmInitExpr::RefFuncConst(callee as u32));
    WasmGCTester::CompileModule(tester);
    WasmGCTester::CheckResult_i32(tester, caller as u32, 47, 5);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_CallRef_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_CallRef_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_CallRef_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_CallRef_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_CallRef_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_CallRef_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_CallRef_Test),
    pub Setup: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_CallRef_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmLiftoff_CallRef_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmLiftoff_CallRef_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmLiftoff_CallRef_Test_vtable {
        destroy: WasmGCTest_RunWasmLiftoff_CallRef_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmLiftoff_CallRef_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmLiftoff_CallRef_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmLiftoff_CallRef_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_CallRef(test_execution_tier::kLiftoff); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmLiftoff_CallRef_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmLiftoff_CallRef_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmLiftoff_CallRef_Test_test_info_() {
    *WasmGCTest_RunWasmLiftoff_CallRef_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_db38);
            <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmLiftoff_CallRef".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        1565,
                    );
                    t_2.live()
                },
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                    1565,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                    1565,
                ),
                unique_ptr_db38::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmLiftoff_CallRef_Test>>(
                        TestFactoryImpl::<WasmGCTest_RunWasmLiftoff_CallRef_Test>::internal_new_705a3(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl WasmGCTest_RunWasmLiftoff_CallRef_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_CallRef_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_CallRef_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_CallRef_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_CallRef_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_CallRef_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_CallRef_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_CallRef_Test),
    pub Setup: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_CallRef_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmTurbofan_CallRef_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmTurbofan_CallRef_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmTurbofan_CallRef_Test_vtable {
        destroy: WasmGCTest_RunWasmTurbofan_CallRef_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmTurbofan_CallRef_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmTurbofan_CallRef_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmTurbofan_CallRef_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_CallRef(test_execution_tier::kTurbofan); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmTurbofan_CallRef_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmTurbofan_CallRef_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmTurbofan_CallRef_Test_test_info_() {
    *WasmGCTest_RunWasmTurbofan_CallRef_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_fbbd);
            <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmTurbofan_CallRef".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        1565,
                    );
                    t_2.live()
                },
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                    1565,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                    1565,
                ),
                unique_ptr_fbbd::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmTurbofan_CallRef_Test>>(
                        TestFactoryImpl::<WasmGCTest_RunWasmTurbofan_CallRef_Test>::internal_new_cac78(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl WasmGCTest_RunWasmTurbofan_CallRef_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

/// Test that calling a function expecting any ref accepts the abstract null
/// type argument (nullref, nullfuncref, nullexternref).
pub unsafe fn RunWasm_CallAbstractNullTypeImplicitConversion(execution_tier: TestExecutionTier) {
    let struct0 = HeapType::Index(
        ModuleTypeIndex { base: TypeIndex { index: 0 } },
        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        ref_type_kind::kStruct,
        kAnySubtype,
    );
    let array1 = HeapType::Index(
        ModuleTypeIndex { base: TypeIndex { index: 1 } },
        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        ref_type_kind::kArray,
        kAnySubtype,
    );
    let func2 = HeapType::Index(
        ModuleTypeIndex { base: TypeIndex { index: 2 } },
        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        ref_type_kind::kFunction,
        kAnySubtype,
    );
    let null_ref_types: [RunWasm_CallAbstractNullTypeImplicitConversion_Struct; 11] = [
        /* -- */
        RunWasm_CallAbstractNullTypeImplicitConversion_Struct {
            super_type: kWasmFuncRef.base.to_ValueType(),
            sub_type_code: kNoFuncCode,
        },
        /* -- */
        RunWasm_CallAbstractNullTypeImplicitConversion_Struct {
            super_type: kWasmEqRef.base.to_ValueType(),
            sub_type_code: kNoneCode,
        },
        /* -- */
        RunWasm_CallAbstractNullTypeImplicitConversion_Struct {
            super_type: kWasmI31Ref.base.to_ValueType(),
            sub_type_code: kNoneCode,
        },
        /* -- */
        RunWasm_CallAbstractNullTypeImplicitConversion_Struct {
            super_type: kWasmStructRef.base.to_ValueType(),
            sub_type_code: kNoneCode,
        },
        /* -- */
        RunWasm_CallAbstractNullTypeImplicitConversion_Struct {
            super_type: kWasmArrayRef.base.to_ValueType(),
            sub_type_code: kNoneCode,
        },
        /* -- */
        RunWasm_CallAbstractNullTypeImplicitConversion_Struct {
            super_type: kWasmAnyRef.base.to_ValueType(),
            sub_type_code: kNoneCode,
        },
        /* -- */
        RunWasm_CallAbstractNullTypeImplicitConversion_Struct {
            super_type: kWasmExternRef.base.to_ValueType(),
            sub_type_code: kNoExternCode,
        },
        /* -- */
        RunWasm_CallAbstractNullTypeImplicitConversion_Struct {
            super_type: kWasmExnRef.base.to_ValueType(),
            sub_type_code: kNoExnCode,
        },
        /* -- */
        RunWasm_CallAbstractNullTypeImplicitConversion_Struct {
            super_type: refNull(struct0),
            sub_type_code: kNoneCode,
        },
        /* -- */
        RunWasm_CallAbstractNullTypeImplicitConversion_Struct { super_type: refNull(array1), sub_type_code: kNoneCode },
        /* -- */
        RunWasm_CallAbstractNullTypeImplicitConversion_Struct {
            super_type: refNull(func2),
            sub_type_code: kNoFuncCode,
        },
    ];
    for at_1 in rt::each_in(&raw const null_ref_types) {
        let RunWasm_CallAbstractNullTypeImplicitConversion_Struct { super_type, sub_type_code } = *at_1;
        rt::check!(super_type.base.is_nullable(), V8_Fatal, c"super_type.is_nullable()");
        rt::local!(tester, WasmGCTester);
        WasmGCTester::ctor(tester, execution_tier);
        let _tester = rt::guard(tester);
        let struct_type = WasmGCTester::DefineStruct(
            tester,
            initializer_list_pair_ValueType_bool {
                __begin_: &[pair::<ValueType, bool>::new_IndependentValueType_ref_bool_0(kWasmI32, true)]
                    as *const [pair<ValueType, bool>; 1] as *const pair<ValueType, bool>,
                __size_: 1,
            },
            kNoSuperType,
            false,
        );
        let _cmp = CmpEQImpl_HeapType_ref_HeapType_ref(struct_type, struct0);
        rt::check!(_cmp, V8_Fatal, c"struct_type == struct0");
        let array_type = WasmGCTester::DefineArray(tester, kWasmI32.to_ValueType(), true, kNoSuperType, false);
        let _cmp = CmpEQImpl_HeapType_ref_HeapType_ref(array_type, array1);
        rt::check!(_cmp, V8_Fatal, c"array_type == array1");
        let i32_ = kWasmI32.to_ValueType();
        let mut dummySig = Signature::<ValueType>::new(1, 0, &raw const i32_);
        let sig_type = WasmGCTester::DefineSignature(tester, &raw mut dummySig, kNoSuperType, false);
        let _cmp = CmpEQImpl_HeapType_ref_HeapType_ref(sig_type, func2);
        rt::check!(_cmp, V8_Fatal, c"sig_type == func2");
        let mut ref_sig_types: [ValueType; 2] = [kWasmI32.to_ValueType(), super_type];
        let mut sig_ref = Signature::<ValueType>::new(1, 1, &raw mut ref_sig_types as *const ValueType);
        let callee = WasmGCTester::DefineFunction(
            tester,
            &raw mut sig_ref,
            initializer_list::<ValueType>::new(),
            initializer_list::<u8> {
                __begin_: &[kExprLocalGet as u8, 0, kExprRefIsNull as u8, kExprEnd as u8] as *const [u8; 4]
                    as *const u8,
                __size_: 4,
            },
        );
        let caller = WasmGCTester::DefineFunction(
            tester,
            TestSignatures::i_v(),
            initializer_list::<ValueType>::new(),
            initializer_list::<u8> {
                __begin_: &[
                    kExprRefNull as u8,
                    ToByte_ValueTypeCode(sub_type_code),
                    kExprCallFunction as u8,
                    callee,
                    kExprEnd as u8,
                ] as *const [u8; 5] as *const u8,
                __size_: 5,
            },
        );
        WasmGCTester::CompileModule(tester);
        WasmGCTester::CheckResult(tester, caller as u32, 1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_CallAbstractNullTypeImplicitConversion_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_CallAbstractNullTypeImplicitConversion_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_CallAbstractNullTypeImplicitConversion_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_CallAbstractNullTypeImplicitConversion_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_CallAbstractNullTypeImplicitConversion_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_CallAbstractNullTypeImplicitConversion_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_CallAbstractNullTypeImplicitConversion_Test),
    pub Setup: unsafe fn(
        *mut WasmGCTest_RunWasmLiftoff_CallAbstractNullTypeImplicitConversion_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmLiftoff_CallAbstractNullTypeImplicitConversion_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmLiftoff_CallAbstractNullTypeImplicitConversion_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmLiftoff_CallAbstractNullTypeImplicitConversion_Test_vtable {
        destroy: WasmGCTest_RunWasmLiftoff_CallAbstractNullTypeImplicitConversion_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmLiftoff_CallAbstractNullTypeImplicitConversion_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmLiftoff_CallAbstractNullTypeImplicitConversion_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmLiftoff_CallAbstractNullTypeImplicitConversion_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Test that calling a function expecting any ref accepts the abstract null
        // type argument (nullref, nullfuncref, nullexternref).
        RunWasm_CallAbstractNullTypeImplicitConversion(test_execution_tier::kLiftoff);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmLiftoff_CallAbstractNullTypeImplicitConversion_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Test that calling a function expecting any ref accepts the abstract null
        // type argument (nullref, nullfuncref, nullexternref).
    }
}

pub static WasmGCTest_RunWasmLiftoff_CallAbstractNullTypeImplicitConversion_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmLiftoff_CallAbstractNullTypeImplicitConversion_Test_test_info_() {
    *WasmGCTest_RunWasmLiftoff_CallAbstractNullTypeImplicitConversion_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5fd0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_CallAbstractNullTypeImplicitConversion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1589,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1589,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1589,
            ),
            unique_ptr_5fd0::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<WasmGCTest_RunWasmLiftoff_CallAbstractNullTypeImplicitConversion_Test>,
                >(TestFactoryImpl::<
                    WasmGCTest_RunWasmLiftoff_CallAbstractNullTypeImplicitConversion_Test,
                >::internal_new_fbbb0());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTest_RunWasmLiftoff_CallAbstractNullTypeImplicitConversion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_CallAbstractNullTypeImplicitConversion_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_CallAbstractNullTypeImplicitConversion_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_CallAbstractNullTypeImplicitConversion_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_CallAbstractNullTypeImplicitConversion_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_CallAbstractNullTypeImplicitConversion_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_CallAbstractNullTypeImplicitConversion_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_CallAbstractNullTypeImplicitConversion_Test),
    pub Setup: unsafe fn(
        *mut WasmGCTest_RunWasmTurbofan_CallAbstractNullTypeImplicitConversion_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmTurbofan_CallAbstractNullTypeImplicitConversion_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmTurbofan_CallAbstractNullTypeImplicitConversion_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmTurbofan_CallAbstractNullTypeImplicitConversion_Test_vtable {
        destroy: WasmGCTest_RunWasmTurbofan_CallAbstractNullTypeImplicitConversion_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmTurbofan_CallAbstractNullTypeImplicitConversion_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmTurbofan_CallAbstractNullTypeImplicitConversion_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmTurbofan_CallAbstractNullTypeImplicitConversion_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Test that calling a function expecting any ref accepts the abstract null
        // type argument (nullref, nullfuncref, nullexternref).
        RunWasm_CallAbstractNullTypeImplicitConversion(test_execution_tier::kTurbofan);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmTurbofan_CallAbstractNullTypeImplicitConversion_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Test that calling a function expecting any ref accepts the abstract null
        // type argument (nullref, nullfuncref, nullexternref).
    }
}

pub static WasmGCTest_RunWasmTurbofan_CallAbstractNullTypeImplicitConversion_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmTurbofan_CallAbstractNullTypeImplicitConversion_Test_test_info_() {
    *WasmGCTest_RunWasmTurbofan_CallAbstractNullTypeImplicitConversion_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_de9f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_CallAbstractNullTypeImplicitConversion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1589,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1589,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1589,
            ),
            unique_ptr_de9f::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<WasmGCTest_RunWasmTurbofan_CallAbstractNullTypeImplicitConversion_Test>,
                >(TestFactoryImpl::<
                    WasmGCTest_RunWasmTurbofan_CallAbstractNullTypeImplicitConversion_Test,
                >::internal_new_78826());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTest_RunWasmTurbofan_CallAbstractNullTypeImplicitConversion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm_CallAbstractNullTypeImplicitConversion_Struct {
    pub super_type: ValueType,
    pub sub_type_code: ValueTypeCode,
}

pub unsafe fn RunWasm_CastNullRef(execution_tier: TestExecutionTier) {
    rt::local!(tester, WasmGCTester);
    WasmGCTester::ctor(tester, execution_tier);
    let _tester = rt::guard(tester);
    let to_non_null = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprRefNull as u8,
                ToByte_ValueTypeCode(kNoneCode),
                kExprRefAsNonNull as u8,
                kExprRefIsNull as u8,
                kExprEnd as u8,
            ] as *const [u8; 5] as *const u8,
            __size_: 5,
        },
    );
    let to_array = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprRefNull as u8,
                ToByte_ValueTypeCode(kNoneCode),
                kGCPrefix as u8,
                kExprRefCast as u8,
                ToByte_ValueTypeCode(kArrayRefCode),
                kExprRefIsNull as u8,
                kExprEnd as u8,
            ] as *const [u8; 7] as *const u8,
            __size_: 7,
        },
    );
    let to_struct = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprRefNull as u8,
                ToByte_ValueTypeCode(kNoneCode),
                kGCPrefix as u8,
                kExprRefCast as u8,
                ToByte_ValueTypeCode(kStructRefCode),
                kExprRefIsNull as u8,
                kExprEnd as u8,
            ] as *const [u8; 7] as *const u8,
            __size_: 7,
        },
    );
    let to_i31 = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprRefNull as u8,
                ToByte_ValueTypeCode(kNoneCode),
                kGCPrefix as u8,
                kExprRefCast as u8,
                ToByte_ValueTypeCode(kI31RefCode),
                kExprRefIsNull as u8,
                kExprEnd as u8,
            ] as *const [u8; 7] as *const u8,
            __size_: 7,
        },
    );
    let struct_idx = WasmGCTester::DefineStruct(
        tester,
        initializer_list_pair_ValueType_bool {
            __begin_: &[pair::<ValueType, bool>::new_IndependentValueType_ref_bool_0(kWasmI32, true)]
                as *const [pair<ValueType, bool>; 1] as *const pair<ValueType, bool>,
            __size_: 1,
        },
        kNoSuperType,
        false,
    )
    .ref_index();
    let to_struct_idx = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprRefNull as u8,
                ToByte_ValueTypeCode(kNoneCode),
                kGCPrefix as u8,
                kExprRefCast as u8,
                ToByte_ModuleTypeIndex(struct_idx),
                kExprRefIsNull as u8,
                kExprEnd as u8,
            ] as *const [u8; 7] as *const u8,
            __size_: 7,
        },
    );
    WasmGCTester::CompileModule(tester);
    // ref.cast traps on null.
    WasmGCTester::CheckHasThrown(tester, to_non_null as u32, rt::EMPTY.as_ptr());
    WasmGCTester::CheckHasThrown(tester, to_array as u32, rt::EMPTY.as_ptr());
    WasmGCTester::CheckHasThrown(tester, to_struct as u32, rt::EMPTY.as_ptr());
    WasmGCTester::CheckHasThrown(tester, to_i31 as u32, rt::EMPTY.as_ptr());
    WasmGCTester::CheckHasThrown(tester, to_struct_idx as u32, rt::EMPTY.as_ptr());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_CastNullRef_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_CastNullRef_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_CastNullRef_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_CastNullRef_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_CastNullRef_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_CastNullRef_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_CastNullRef_Test),
    pub Setup: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_CastNullRef_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmLiftoff_CastNullRef_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmLiftoff_CastNullRef_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmLiftoff_CastNullRef_Test_vtable {
        destroy: WasmGCTest_RunWasmLiftoff_CastNullRef_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmLiftoff_CastNullRef_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmLiftoff_CastNullRef_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmLiftoff_CastNullRef_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_CastNullRef(test_execution_tier::kLiftoff); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmLiftoff_CastNullRef_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmLiftoff_CastNullRef_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmLiftoff_CastNullRef_Test_test_info_() {
    *WasmGCTest_RunWasmLiftoff_CastNullRef_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_291a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_CastNullRef".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1638,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1638,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1638,
            ),
            unique_ptr_291a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmLiftoff_CastNullRef_Test>>(
                    TestFactoryImpl::<WasmGCTest_RunWasmLiftoff_CastNullRef_Test>::internal_new_33a92(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTest_RunWasmLiftoff_CastNullRef_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_CastNullRef_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_CastNullRef_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_CastNullRef_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_CastNullRef_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_CastNullRef_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_CastNullRef_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_CastNullRef_Test),
    pub Setup: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_CastNullRef_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmTurbofan_CastNullRef_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmTurbofan_CastNullRef_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmTurbofan_CastNullRef_Test_vtable {
        destroy: WasmGCTest_RunWasmTurbofan_CastNullRef_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmTurbofan_CastNullRef_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmTurbofan_CastNullRef_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmTurbofan_CastNullRef_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_CastNullRef(test_execution_tier::kTurbofan); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmTurbofan_CastNullRef_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmTurbofan_CastNullRef_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmTurbofan_CastNullRef_Test_test_info_() {
    *WasmGCTest_RunWasmTurbofan_CastNullRef_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_905f_d905f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_CastNullRef".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1638,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1638,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1638,
            ),
            __Cr_unique_ptr_905f_d905f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmTurbofan_CastNullRef_Test>>(
                    TestFactoryImpl::<WasmGCTest_RunWasmTurbofan_CastNullRef_Test>::internal_new_4640c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTest_RunWasmTurbofan_CastNullRef_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_CallReftypeParameters(execution_tier: TestExecutionTier) {
    rt::local!(tester, WasmGCTester);
    WasmGCTester::ctor(tester, execution_tier);
    let _tester = rt::guard(tester);
    let type_ = WasmGCTester::DefineStruct(
        tester,
        initializer_list_pair_ValueType_bool {
            __begin_: &[pair::<ValueType, bool>::new_IndependentValueType_ref_bool_0(kWasmI32, true)]
                as *const [pair<ValueType, bool>; 1] as *const pair<ValueType, bool>,
            __size_: 1,
        },
        kNoSuperType,
        false,
    );
    let type_index = type_.ref_index();
    let kRefType = refNull(type_);
    let mut sig_types: [ValueType; 9] = [
        kWasmI32.to_ValueType(),
        kRefType,
        kRefType,
        kRefType,
        kRefType,
        kWasmI32.to_ValueType(),
        kWasmI32.to_ValueType(),
        kWasmI32.to_ValueType(),
        kWasmI32.to_ValueType(),
    ];
    let mut sig = Signature::<ValueType>::new(1, 8, &raw mut sig_types as *const ValueType);
    let adder = WasmGCTester::DefineFunction(
        tester,
        &raw mut sig,
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprLocalGet as u8,
                0u8,
                kGCPrefix as u8,
                kExprStructGet as u8,
                ToByte_ModuleTypeIndex(type_index),
                0u8,
                kExprLocalGet as u8,
                1u8,
                kGCPrefix as u8,
                kExprStructGet as u8,
                ToByte_ModuleTypeIndex(type_index),
                0u8,
                kExprLocalGet as u8,
                2u8,
                kGCPrefix as u8,
                kExprStructGet as u8,
                ToByte_ModuleTypeIndex(type_index),
                0u8,
                kExprLocalGet as u8,
                3u8,
                kGCPrefix as u8,
                kExprStructGet as u8,
                ToByte_ModuleTypeIndex(type_index),
                0u8,
                kExprLocalGet as u8,
                4u8,
                kExprLocalGet as u8,
                5u8,
                kExprLocalGet as u8,
                6u8,
                kExprLocalGet as u8,
                7u8,
                kExprI32Add as u8,
                kExprI32Add as u8,
                kExprI32Add as u8,
                kExprI32Add as u8,
                kExprI32Add as u8,
                kExprI32Add as u8,
                kExprI32Add as u8,
                kExprEnd as u8,
            ] as *const [u8; 40] as *const u8,
            __size_: 40,
        },
    );
    let caller = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (2 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((2i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((2i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprStructNew as u8,
                ToByte_ModuleTypeIndex(type_index),
                kExprI32Const as u8,
                (4 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((4i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((4i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((4i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((4i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprStructNew as u8,
                ToByte_ModuleTypeIndex(type_index),
                kExprI32Const as u8,
                (8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((8i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((8i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((8i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((8i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprStructNew as u8,
                ToByte_ModuleTypeIndex(type_index),
                kExprI32Const as u8,
                (16 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((16i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((16i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprStructNew as u8,
                ToByte_ModuleTypeIndex(type_index),
                kExprI32Const as u8,
                (32 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((32i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((32i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (64 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((64i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((64i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (128 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((128i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((128i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((128i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((128i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((256i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((256i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((256i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((256i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprCallFunction as u8,
                adder,
                kExprEnd as u8,
            ] as *const [u8; 63] as *const u8,
            __size_: 63,
        },
    );
    WasmGCTester::CompileModule(tester);
    WasmGCTester::CheckResult(tester, caller as u32, 510);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_CallReftypeParameters_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_CallReftypeParameters_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_CallReftypeParameters_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_CallReftypeParameters_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_CallReftypeParameters_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_CallReftypeParameters_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_CallReftypeParameters_Test),
    pub Setup:
        unsafe fn(*mut WasmGCTest_RunWasmLiftoff_CallReftypeParameters_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmLiftoff_CallReftypeParameters_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmLiftoff_CallReftypeParameters_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmLiftoff_CallReftypeParameters_Test_vtable {
        destroy: WasmGCTest_RunWasmLiftoff_CallReftypeParameters_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmLiftoff_CallReftypeParameters_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmLiftoff_CallReftypeParameters_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmLiftoff_CallReftypeParameters_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_CallReftypeParameters(test_execution_tier::kLiftoff); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmLiftoff_CallReftypeParameters_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmLiftoff_CallReftypeParameters_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmLiftoff_CallReftypeParameters_Test_test_info_() {
    *WasmGCTest_RunWasmLiftoff_CallReftypeParameters_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_51d4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_CallReftypeParameters".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1672,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1672,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1672,
            ),
            unique_ptr_51d4::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmLiftoff_CallReftypeParameters_Test>>(
                    TestFactoryImpl::<WasmGCTest_RunWasmLiftoff_CallReftypeParameters_Test>::internal_new_36168(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTest_RunWasmLiftoff_CallReftypeParameters_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_CallReftypeParameters_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_CallReftypeParameters_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_CallReftypeParameters_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_CallReftypeParameters_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_CallReftypeParameters_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_CallReftypeParameters_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_CallReftypeParameters_Test),
    pub Setup: unsafe fn(
        *mut WasmGCTest_RunWasmTurbofan_CallReftypeParameters_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmTurbofan_CallReftypeParameters_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmTurbofan_CallReftypeParameters_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmTurbofan_CallReftypeParameters_Test_vtable {
        destroy: WasmGCTest_RunWasmTurbofan_CallReftypeParameters_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmTurbofan_CallReftypeParameters_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmTurbofan_CallReftypeParameters_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmTurbofan_CallReftypeParameters_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_CallReftypeParameters(test_execution_tier::kTurbofan); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmTurbofan_CallReftypeParameters_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmTurbofan_CallReftypeParameters_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmTurbofan_CallReftypeParameters_Test_test_info_() {
    *WasmGCTest_RunWasmTurbofan_CallReftypeParameters_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5838);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_CallReftypeParameters".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1672,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1672,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1672,
            ),
            unique_ptr_5838::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmTurbofan_CallReftypeParameters_Test>>(
                    TestFactoryImpl::<WasmGCTest_RunWasmTurbofan_CallReftypeParameters_Test>::internal_new_53264(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTest_RunWasmTurbofan_CallReftypeParameters_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_AbstractTypeChecks(execution_tier: TestExecutionTier) {
    rt::local!(tester, WasmGCTester);
    WasmGCTester::ctor(tester, execution_tier);
    let _tester = rt::guard(tester);
    let array = WasmGCTester::DefineArray(tester, kWasmI32.to_ValueType(), true, kNoSuperType, false);
    let array_index = array.ref_index();
    let struct_type = WasmGCTester::DefineStruct(
        tester,
        initializer_list_pair_ValueType_bool {
            __begin_: &[pair::<ValueType, bool>::new_IndependentValueType_ref_bool_0(kWasmI32, true)]
                as *const [pair<ValueType, bool>; 1] as *const pair<ValueType, bool>,
            __size_: 1,
        },
        kNoSuperType,
        false,
    );
    let struct_index = struct_type.ref_index();
    let function_index = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::v_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> { __begin_: &[kExprEnd as u8] as *const [u8; 1] as *const u8, __size_: 1 },
    );
    let sig_index = ModuleTypeIndex { base: TypeIndex { index: 2 } };
    let sig = HeapType::Index(
        sig_index,
        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        ref_type_kind::kFunction,
        kAnySubtype,
    );
    // This is just so func_index counts as "declared".
    WasmGCTester::AddGlobal(tester, ValueType::RefNull(sig), false, WasmInitExpr::RefFuncConst(function_index as u32));
    let kStructCheckNull = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprRefNull as u8,
                ToByte_ValueTypeCode(kAnyRefCode),
                kGCPrefix as u8,
                kExprRefTest as u8,
                ToByte_ValueTypeCode(kStructRefCode),
                kExprEnd as u8,
            ] as *const [u8; 6] as *const u8,
            __size_: 6,
        },
    );
    let kArrayCheckNull = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprRefNull as u8,
                ToByte_ValueTypeCode(kAnyRefCode),
                kGCPrefix as u8,
                kExprRefTest as u8,
                ToByte_ValueTypeCode(kArrayRefCode),
                kExprEnd as u8,
            ] as *const [u8; 6] as *const u8,
            __size_: 6,
        },
    );
    let kI31CheckNull = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprRefNull as u8,
                ToByte_ValueTypeCode(kAnyRefCode),
                kGCPrefix as u8,
                kExprRefTest as u8,
                ToByte_ValueTypeCode(kI31RefCode),
                kExprEnd as u8,
            ] as *const [u8; 6] as *const u8,
            __size_: 6,
        },
    );
    let kStructCastNull = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprRefNull as u8,
                ToByte_ValueTypeCode(kAnyRefCode),
                kGCPrefix as u8,
                kExprRefCast as u8,
                ToByte_ValueTypeCode(kStructRefCode),
                kExprDrop as u8,
                kExprI32Const as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprEnd as u8,
            ] as *const [u8; 13] as *const u8,
            __size_: 13,
        },
    );
    let kArrayCastNull = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprRefNull as u8,
                ToByte_ValueTypeCode(kAnyRefCode),
                kGCPrefix as u8,
                kExprRefCast as u8,
                ToByte_ValueTypeCode(kArrayRefCode),
                kExprDrop as u8,
                kExprI32Const as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprEnd as u8,
            ] as *const [u8; 13] as *const u8,
            __size_: 13,
        },
    );
    let kI31CastNull = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprRefNull as u8,
                ToByte_ValueTypeCode(kAnyRefCode),
                kGCPrefix as u8,
                kExprRefCast as u8,
                ToByte_ValueTypeCode(kI31RefCode),
                kExprDrop as u8,
                kExprI32Const as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprEnd as u8,
            ] as *const [u8; 13] as *const u8,
            __size_: 13,
        },
    );
    let kStructCheckSuccess = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[kWasmAnyRef.base.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kGCPrefix as u8,
                kExprStructNewDefault as u8,
                ToByte_ModuleTypeIndex(struct_index),
                kExprLocalSet as u8,
                0,
                kExprLocalGet as u8,
                0,
                kGCPrefix as u8,
                kExprRefTest as u8,
                ToByte_ValueTypeCode(kStructRefCode),
                kExprEnd as u8,
            ] as *const [u8; 11] as *const u8,
            __size_: 11,
        },
    );
    let kStructCheckFailure = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[kWasmAnyRef.base.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprRefI31 as u8,
                kExprLocalSet as u8,
                0,
                kExprLocalGet as u8,
                0,
                kGCPrefix as u8,
                kExprRefTest as u8,
                ToByte_ValueTypeCode(kStructRefCode),
                kExprEnd as u8,
            ] as *const [u8; 16] as *const u8,
            __size_: 16,
        },
    );
    let kArrayCheckSuccess = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[kWasmAnyRef.base.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayNewDefault as u8,
                ToByte_ModuleTypeIndex(array_index),
                kExprLocalSet as u8,
                0u8,
                kExprLocalGet as u8,
                0u8,
                kGCPrefix as u8,
                kExprRefTest as u8,
                ToByte_ValueTypeCode(kArrayRefCode),
                kExprEnd as u8,
            ] as *const [u8; 17] as *const u8,
            __size_: 17,
        },
    );
    let kArrayCheckFailure = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[kWasmAnyRef.base.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kGCPrefix as u8,
                kExprStructNewDefault as u8,
                ToByte_ModuleTypeIndex(struct_index),
                kExprLocalSet as u8,
                0,
                kExprLocalGet as u8,
                0,
                kGCPrefix as u8,
                kExprRefTest as u8,
                ToByte_ValueTypeCode(kArrayRefCode),
                kExprEnd as u8,
            ] as *const [u8; 11] as *const u8,
            __size_: 11,
        },
    );
    let kI31CheckSuccess = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[kWasmAnyRef.base.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprRefI31 as u8,
                kExprLocalSet as u8,
                0,
                kExprLocalGet as u8,
                0,
                kGCPrefix as u8,
                kExprRefTest as u8,
                ToByte_ValueTypeCode(kI31RefCode),
                kExprEnd as u8,
            ] as *const [u8; 16] as *const u8,
            __size_: 16,
        },
    );
    let kI31CheckFailure = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[kWasmAnyRef.base.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayNewDefault as u8,
                ToByte_ModuleTypeIndex(array_index),
                kExprLocalSet as u8,
                0u8,
                kExprLocalGet as u8,
                0u8,
                kGCPrefix as u8,
                kExprRefTest as u8,
                ToByte_ValueTypeCode(kI31RefCode),
                kExprEnd as u8,
            ] as *const [u8; 17] as *const u8,
            __size_: 17,
        },
    );
    let kStructCastSuccess = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[kWasmAnyRef.base.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kGCPrefix as u8,
                kExprStructNewDefault as u8,
                ToByte_ModuleTypeIndex(struct_index),
                kExprLocalSet as u8,
                0u8,
                kExprLocalGet as u8,
                0u8,
                kGCPrefix as u8,
                kExprRefCast as u8,
                ToByte_ValueTypeCode(kStructRefCode),
                kExprDrop as u8,
                kExprI32Const as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprEnd as u8,
            ] as *const [u8; 18] as *const u8,
            __size_: 18,
        },
    );
    let kStructCastFailure = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[kWasmAnyRef.base.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprRefI31 as u8,
                kExprLocalSet as u8,
                0u8,
                kExprLocalGet as u8,
                0u8,
                kGCPrefix as u8,
                kExprRefCast as u8,
                ToByte_ValueTypeCode(kStructRefCode),
                kExprDrop as u8,
                kExprI32Const as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprEnd as u8,
            ] as *const [u8; 23] as *const u8,
            __size_: 23,
        },
    );
    let kArrayCastSuccess = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[kWasmAnyRef.base.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayNewDefault as u8,
                ToByte_ModuleTypeIndex(array_index),
                kExprLocalSet as u8,
                0u8,
                kExprLocalGet as u8,
                0u8,
                kGCPrefix as u8,
                kExprRefCast as u8,
                ToByte_ValueTypeCode(kArrayRefCode),
                kExprDrop as u8,
                kExprI32Const as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprEnd as u8,
            ] as *const [u8; 24] as *const u8,
            __size_: 24,
        },
    );
    let kArrayCastFailure = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[kWasmAnyRef.base.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprRefI31 as u8,
                kExprLocalSet as u8,
                0u8,
                kExprLocalGet as u8,
                0u8,
                kGCPrefix as u8,
                kExprRefCast as u8,
                ToByte_ValueTypeCode(kArrayRefCode),
                kExprDrop as u8,
                kExprI32Const as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprEnd as u8,
            ] as *const [u8; 23] as *const u8,
            __size_: 23,
        },
    );
    let kI31CastSuccess = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[kWasmAnyRef.base.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprRefI31 as u8,
                kExprLocalSet as u8,
                0u8,
                kExprLocalGet as u8,
                0u8,
                kGCPrefix as u8,
                kExprRefCast as u8,
                ToByte_ValueTypeCode(kI31RefCode),
                kExprDrop as u8,
                kExprI32Const as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprEnd as u8,
            ] as *const [u8; 23] as *const u8,
            __size_: 23,
        },
    );
    let kI31CastFailure = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[kWasmAnyRef.base.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayNewDefault as u8,
                ToByte_ModuleTypeIndex(array_index),
                kExprLocalSet as u8,
                0u8,
                kExprLocalGet as u8,
                0u8,
                kGCPrefix as u8,
                kExprRefCast as u8,
                ToByte_ValueTypeCode(kI31RefCode),
                kExprDrop as u8,
                kExprI32Const as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprEnd as u8,
            ] as *const [u8; 24] as *const u8,
            __size_: 24,
        },
    );
    let kBrOnStructTaken = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[kWasmAnyRef.base.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kGCPrefix as u8,
                kExprStructNewDefault as u8,
                ToByte_ModuleTypeIndex(struct_index),
                kExprLocalSet as u8,
                0u8,
                kExprBlock as u8,
                if kWasmStructRef.base.base.kind() == kRef { kRefCode } else { kRefNullCode },
                (HeapType::code(&kWasmStructRef.heap_type()) & 0x7f) as u8,
                kExprLocalGet as u8,
                0u8,
                kGCPrefix as u8,
                kExprBrOnCast as u8,
                1u8,
                0u8,
                ToByte_ValueTypeCode(kAnyRefCode),
                ToByte_ValueTypeCode(kStructRefCode),
                kExprI32Const as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprReturn as u8,
                kExprEnd as u8,
                kGCPrefix as u8,
                kExprRefTest as u8,
                ToByte_ValueTypeCode(kStructRefCode),
                kExprEnd as u8,
            ] as *const [u8; 28] as *const u8,
            __size_: 28,
        },
    );
    let kBrOnStructNotTaken = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[kWasmAnyRef.base.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprRefNull as u8,
                ToByte_ValueTypeCode(kNoneCode),
                kExprLocalSet as u8,
                0u8,
                kExprBlock as u8,
                if kWasmStructRef.base.base.kind() == kRef { kRefCode } else { kRefNullCode },
                (HeapType::code(&kWasmStructRef.heap_type()) & 0x7f) as u8,
                kExprLocalGet as u8,
                0u8,
                kGCPrefix as u8,
                kExprBrOnCast as u8,
                1u8,
                0u8,
                ToByte_ValueTypeCode(kAnyRefCode),
                ToByte_ValueTypeCode(kStructRefCode),
                kExprI32Const as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprReturn as u8,
                kExprEnd as u8,
                kGCPrefix as u8,
                kExprRefTest as u8,
                ToByte_ValueTypeCode(kStructRefCode),
                kExprEnd as u8,
            ] as *const [u8; 27] as *const u8,
            __size_: 27,
        },
    );
    let kBrOnArrayTaken = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[kWasmAnyRef.base.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayNewDefault as u8,
                ToByte_ModuleTypeIndex(array_index),
                kExprLocalSet as u8,
                0u8,
                kExprBlock as u8,
                if kWasmArrayRef.base.base.kind() == kRef { kRefCode } else { kRefNullCode },
                (HeapType::code(&kWasmArrayRef.heap_type()) & 0x7f) as u8,
                kExprLocalGet as u8,
                0u8,
                kGCPrefix as u8,
                kExprBrOnCast as u8,
                1u8,
                0u8,
                ToByte_ValueTypeCode(kAnyRefCode),
                ToByte_ValueTypeCode(kArrayRefCode),
                kExprI32Const as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprReturn as u8,
                kExprEnd as u8,
                kGCPrefix as u8,
                kExprRefTest as u8,
                ToByte_ValueTypeCode(kArrayRefCode),
                kExprEnd as u8,
            ] as *const [u8; 34] as *const u8,
            __size_: 34,
        },
    );
    let kBrOnArrayNotTaken = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[kWasmAnyRef.base.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprRefI31 as u8,
                kExprLocalSet as u8,
                0u8,
                kExprBlock as u8,
                if kWasmArrayRef.base.base.kind() == kRef { kRefCode } else { kRefNullCode },
                (HeapType::code(&kWasmArrayRef.heap_type()) & 0x7f) as u8,
                kExprLocalGet as u8,
                0u8,
                kGCPrefix as u8,
                kExprBrOnCast as u8,
                1u8,
                0u8,
                ToByte_ValueTypeCode(kAnyRefCode),
                ToByte_ValueTypeCode(kArrayRefCode),
                kExprI32Const as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprReturn as u8,
                kExprEnd as u8,
                kGCPrefix as u8,
                kExprRefTest as u8,
                ToByte_ValueTypeCode(kArrayRefCode),
                kExprEnd as u8,
            ] as *const [u8; 33] as *const u8,
            __size_: 33,
        },
    );
    let kBrOnI31Taken = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[kWasmAnyRef.base.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprRefI31 as u8,
                kExprLocalSet as u8,
                0u8,
                kExprBlock as u8,
                if kWasmI31Ref.base.base.kind() == kRef { kRefCode } else { kRefNullCode },
                (HeapType::code(&kWasmI31Ref.heap_type()) & 0x7f) as u8,
                kExprLocalGet as u8,
                0u8,
                kGCPrefix as u8,
                kExprBrOnCast as u8,
                1u8,
                0u8,
                ToByte_ValueTypeCode(kAnyRefCode),
                ToByte_ValueTypeCode(kI31RefCode),
                kExprI32Const as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprReturn as u8,
                kExprEnd as u8,
                kGCPrefix as u8,
                kExprRefTest as u8,
                ToByte_ValueTypeCode(kI31RefCode),
                kExprEnd as u8,
            ] as *const [u8; 33] as *const u8,
            __size_: 33,
        },
    );
    let kBrOnI31NotTaken = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[kWasmAnyRef.base.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayNewDefault as u8,
                ToByte_ModuleTypeIndex(array_index),
                kExprLocalSet as u8,
                0u8,
                kExprBlock as u8,
                if kWasmI31Ref.base.base.kind() == kRef { kRefCode } else { kRefNullCode },
                (HeapType::code(&kWasmI31Ref.heap_type()) & 0x7f) as u8,
                kExprLocalGet as u8,
                0u8,
                kGCPrefix as u8,
                kExprBrOnCast as u8,
                1u8,
                0u8,
                ToByte_ValueTypeCode(kAnyRefCode),
                ToByte_ValueTypeCode(kI31RefCode),
                kExprI32Const as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprReturn as u8,
                kExprEnd as u8,
                kGCPrefix as u8,
                kExprRefTest as u8,
                ToByte_ValueTypeCode(kI31RefCode),
                kExprEnd as u8,
            ] as *const [u8; 34] as *const u8,
            __size_: 34,
        },
    );
    let kBrOnNonStructNotTaken = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[kWasmAnyRef.base.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kGCPrefix as u8,
                kExprStructNewDefault as u8,
                ToByte_ModuleTypeIndex(struct_index),
                kExprLocalSet as u8,
                0u8,
                kExprBlock as u8,
                if kWasmAnyRef.base.base.kind() == kRef { kRefCode } else { kRefNullCode },
                (HeapType::code(&kWasmAnyRef.heap_type()) & 0x7f) as u8,
                kExprLocalGet as u8,
                0u8,
                kGCPrefix as u8,
                kExprBrOnCastFail as u8,
                1u8,
                0u8,
                ToByte_ValueTypeCode(kAnyRefCode),
                ToByte_ValueTypeCode(kStructRefCode),
                kExprI32Const as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprReturn as u8,
                kExprEnd as u8,
                kGCPrefix as u8,
                kExprRefTest as u8,
                ToByte_ValueTypeCode(kStructRefCode),
                kExprEnd as u8,
            ] as *const [u8; 28] as *const u8,
            __size_: 28,
        },
    );
    let kBrOnNonStructTaken = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[kWasmAnyRef.base.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprRefNull as u8,
                ToByte_ValueTypeCode(kNoneCode),
                kExprLocalSet as u8,
                0u8,
                kExprBlock as u8,
                if kWasmAnyRef.base.base.kind() == kRef { kRefCode } else { kRefNullCode },
                (HeapType::code(&kWasmAnyRef.heap_type()) & 0x7f) as u8,
                kExprLocalGet as u8,
                0u8,
                kGCPrefix as u8,
                kExprBrOnCastFail as u8,
                1u8,
                0u8,
                ToByte_ValueTypeCode(kAnyRefCode),
                ToByte_ValueTypeCode(kStructRefCode),
                kExprI32Const as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprReturn as u8,
                kExprEnd as u8,
                kGCPrefix as u8,
                kExprRefTest as u8,
                ToByte_ValueTypeCode(kStructRefCode),
                kExprEnd as u8,
            ] as *const [u8; 27] as *const u8,
            __size_: 27,
        },
    );
    let kBrOnNonArrayNotTaken = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[kWasmAnyRef.base.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayNewDefault as u8,
                ToByte_ModuleTypeIndex(array_index),
                kExprLocalSet as u8,
                0u8,
                kExprBlock as u8,
                if kWasmAnyRef.base.base.kind() == kRef { kRefCode } else { kRefNullCode },
                (HeapType::code(&kWasmAnyRef.heap_type()) & 0x7f) as u8,
                kExprLocalGet as u8,
                0u8,
                kGCPrefix as u8,
                kExprBrOnCastFail as u8,
                1u8,
                0u8,
                ToByte_ValueTypeCode(kAnyRefCode),
                ToByte_ValueTypeCode(kArrayRefCode),
                kExprI32Const as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprReturn as u8,
                kExprEnd as u8,
                kGCPrefix as u8,
                kExprRefTest as u8,
                ToByte_ValueTypeCode(kArrayRefCode),
                kExprEnd as u8,
            ] as *const [u8; 34] as *const u8,
            __size_: 34,
        },
    );
    let kBrOnNonArrayTaken = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[kWasmAnyRef.base.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprRefI31 as u8,
                kExprLocalSet as u8,
                0u8,
                kExprBlock as u8,
                if kWasmAnyRef.base.base.kind() == kRef { kRefCode } else { kRefNullCode },
                (HeapType::code(&kWasmAnyRef.heap_type()) & 0x7f) as u8,
                kExprLocalGet as u8,
                0u8,
                kGCPrefix as u8,
                kExprBrOnCastFail as u8,
                1u8,
                0u8,
                ToByte_ValueTypeCode(kAnyRefCode),
                ToByte_ValueTypeCode(kArrayRefCode),
                kExprI32Const as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprReturn as u8,
                kExprEnd as u8,
                kGCPrefix as u8,
                kExprRefTest as u8,
                ToByte_ValueTypeCode(kArrayRefCode),
                kExprEnd as u8,
            ] as *const [u8; 33] as *const u8,
            __size_: 33,
        },
    );
    let kBrOnNonI31NotTaken = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[kWasmAnyRef.base.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprRefI31 as u8,
                kExprLocalSet as u8,
                0u8,
                kExprBlock as u8,
                if kWasmAnyRef.base.base.kind() == kRef { kRefCode } else { kRefNullCode },
                (HeapType::code(&kWasmAnyRef.heap_type()) & 0x7f) as u8,
                kExprLocalGet as u8,
                0u8,
                kGCPrefix as u8,
                kExprBrOnCastFail as u8,
                1u8,
                0u8,
                ToByte_ValueTypeCode(kAnyRefCode),
                ToByte_ValueTypeCode(kI31RefCode),
                kExprI32Const as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprReturn as u8,
                kExprEnd as u8,
                kGCPrefix as u8,
                kExprRefTest as u8,
                ToByte_ValueTypeCode(kI31RefCode),
                kExprEnd as u8,
            ] as *const [u8; 33] as *const u8,
            __size_: 33,
        },
    );
    let kBrOnNonI31Taken = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[kWasmAnyRef.base.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayNewDefault as u8,
                ToByte_ModuleTypeIndex(array_index),
                kExprLocalSet as u8,
                0u8,
                kExprBlock as u8,
                if kWasmAnyRef.base.base.kind() == kRef { kRefCode } else { kRefNullCode },
                (HeapType::code(&kWasmAnyRef.heap_type()) & 0x7f) as u8,
                kExprLocalGet as u8,
                0u8,
                kGCPrefix as u8,
                kExprBrOnCastFail as u8,
                1u8,
                0u8,
                ToByte_ValueTypeCode(kAnyRefCode),
                ToByte_ValueTypeCode(kI31RefCode),
                kExprI32Const as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprReturn as u8,
                kExprEnd as u8,
                kGCPrefix as u8,
                kExprRefTest as u8,
                ToByte_ValueTypeCode(kI31RefCode),
                kExprEnd as u8,
            ] as *const [u8; 34] as *const u8,
            __size_: 34,
        },
    );
    WasmGCTester::CompileModule(tester);
    WasmGCTester::CheckResult(tester, kStructCheckNull as u32, 0);
    WasmGCTester::CheckResult(tester, kArrayCheckNull as u32, 0);
    WasmGCTester::CheckResult(tester, kI31CheckNull as u32, 0);
    WasmGCTester::CheckHasThrown(tester, kStructCastNull as u32, rt::EMPTY.as_ptr());
    WasmGCTester::CheckHasThrown(tester, kArrayCastNull as u32, rt::EMPTY.as_ptr());
    WasmGCTester::CheckHasThrown(tester, kI31CastNull as u32, rt::EMPTY.as_ptr());
    WasmGCTester::CheckResult(tester, kStructCheckSuccess as u32, 1);
    WasmGCTester::CheckResult(tester, kArrayCheckSuccess as u32, 1);
    WasmGCTester::CheckResult(tester, kI31CheckSuccess as u32, 1);
    WasmGCTester::CheckResult(tester, kStructCheckFailure as u32, 0);
    WasmGCTester::CheckResult(tester, kArrayCheckFailure as u32, 0);
    WasmGCTester::CheckResult(tester, kI31CheckFailure as u32, 0);
    WasmGCTester::CheckResult(tester, kStructCastSuccess as u32, 1);
    WasmGCTester::CheckResult(tester, kArrayCastSuccess as u32, 1);
    WasmGCTester::CheckResult(tester, kI31CastSuccess as u32, 1);
    WasmGCTester::CheckHasThrown(tester, kStructCastFailure as u32, rt::EMPTY.as_ptr());
    WasmGCTester::CheckHasThrown(tester, kArrayCastFailure as u32, rt::EMPTY.as_ptr());
    WasmGCTester::CheckHasThrown(tester, kI31CastFailure as u32, rt::EMPTY.as_ptr());
    WasmGCTester::CheckResult(tester, kBrOnStructTaken as u32, 1);
    WasmGCTester::CheckResult(tester, kBrOnStructNotTaken as u32, 0);
    WasmGCTester::CheckResult(tester, kBrOnArrayTaken as u32, 1);
    WasmGCTester::CheckResult(tester, kBrOnArrayNotTaken as u32, 0);
    WasmGCTester::CheckResult(tester, kBrOnI31Taken as u32, 1);
    WasmGCTester::CheckResult(tester, kBrOnI31NotTaken as u32, 0);
    WasmGCTester::CheckResult(tester, kBrOnNonStructTaken as u32, 0);
    WasmGCTester::CheckResult(tester, kBrOnNonStructNotTaken as u32, 1);
    WasmGCTester::CheckResult(tester, kBrOnNonArrayTaken as u32, 0);
    WasmGCTester::CheckResult(tester, kBrOnNonArrayNotTaken as u32, 1);
    WasmGCTester::CheckResult(tester, kBrOnNonI31Taken as u32, 0);
    WasmGCTester::CheckResult(tester, kBrOnNonI31NotTaken as u32, 1);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_AbstractTypeChecks_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_AbstractTypeChecks_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_AbstractTypeChecks_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_AbstractTypeChecks_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_AbstractTypeChecks_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_AbstractTypeChecks_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_AbstractTypeChecks_Test),
    pub Setup:
        unsafe fn(*mut WasmGCTest_RunWasmLiftoff_AbstractTypeChecks_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmLiftoff_AbstractTypeChecks_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmLiftoff_AbstractTypeChecks_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmLiftoff_AbstractTypeChecks_Test_vtable {
        destroy: WasmGCTest_RunWasmLiftoff_AbstractTypeChecks_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmLiftoff_AbstractTypeChecks_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmLiftoff_AbstractTypeChecks_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmLiftoff_AbstractTypeChecks_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_AbstractTypeChecks(test_execution_tier::kLiftoff); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmLiftoff_AbstractTypeChecks_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmLiftoff_AbstractTypeChecks_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmLiftoff_AbstractTypeChecks_Test_test_info_() {
    *WasmGCTest_RunWasmLiftoff_AbstractTypeChecks_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f34c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_AbstractTypeChecks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1710,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1710,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1710,
            ),
            unique_ptr_f34c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmLiftoff_AbstractTypeChecks_Test>>(
                    TestFactoryImpl::<WasmGCTest_RunWasmLiftoff_AbstractTypeChecks_Test>::internal_new_4bdea(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTest_RunWasmLiftoff_AbstractTypeChecks_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_AbstractTypeChecks_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_AbstractTypeChecks_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_AbstractTypeChecks_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_AbstractTypeChecks_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_AbstractTypeChecks_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_AbstractTypeChecks_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_AbstractTypeChecks_Test),
    pub Setup:
        unsafe fn(*mut WasmGCTest_RunWasmTurbofan_AbstractTypeChecks_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmTurbofan_AbstractTypeChecks_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmTurbofan_AbstractTypeChecks_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmTurbofan_AbstractTypeChecks_Test_vtable {
        destroy: WasmGCTest_RunWasmTurbofan_AbstractTypeChecks_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmTurbofan_AbstractTypeChecks_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmTurbofan_AbstractTypeChecks_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmTurbofan_AbstractTypeChecks_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_AbstractTypeChecks(test_execution_tier::kTurbofan); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmTurbofan_AbstractTypeChecks_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmTurbofan_AbstractTypeChecks_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmTurbofan_AbstractTypeChecks_Test_test_info_() {
    *WasmGCTest_RunWasmTurbofan_AbstractTypeChecks_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0fbc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_AbstractTypeChecks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1710,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1710,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1710,
            ),
            unique_ptr_0fbc::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmTurbofan_AbstractTypeChecks_Test>>(
                    TestFactoryImpl::<WasmGCTest_RunWasmTurbofan_AbstractTypeChecks_Test>::internal_new_0ad89(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTest_RunWasmTurbofan_AbstractTypeChecks_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

/// This flushed out a few bugs, so it serves as a regression test. It can also
/// be modified (made to run longer) to measure performance of casts.
pub unsafe fn RunWasm_CastsBenchmark(execution_tier: TestExecutionTier) {
    rt::local!(tester, WasmGCTester);
    WasmGCTester::ctor(tester, execution_tier);
    let _tester = rt::guard(tester);
    let super_type = WasmGCTester::DefineStruct(
        tester,
        initializer_list_pair_ValueType_bool {
            __begin_: &[pair::<ValueType, bool>::new_IndependentValueType_ref_bool_0(kWasmI32, true)]
                as *const [pair<ValueType, bool>; 1] as *const pair<ValueType, bool>,
            __size_: 1,
        },
        kNoSuperType,
        false,
    );
    let SuperType = super_type.ref_index();
    let sub_type = WasmGCTester::DefineStruct(
        tester,
        initializer_list_pair_ValueType_bool {
            __begin_: &[
                pair::<ValueType, bool>::new_IndependentValueType_ref_bool_0(kWasmI32, true),
                pair::<ValueType, bool>::new_IndependentValueType_ref_bool_0(kWasmI32, true),
            ] as *const [pair<ValueType, bool>; 2] as *const pair<ValueType, bool>,
            __size_: 2,
        },
        SuperType,
        false,
    );
    let SubType = sub_type.ref_index();
    let list_type = WasmGCTester::DefineArray(tester, kWasmStructRef.base.to_ValueType(), true, kNoSuperType, false);
    let ListType = list_type.ref_index();
    let List =
        WasmGCTester::AddGlobal(tester, ValueType::RefNull(list_type), true, WasmInitExpr::RefNullConst(list_type));
    let kListLength: u32 = 1024;
    let i: u32 = 0;
    // List = new eqref[kListLength];
    // for (int i = 0; i < kListLength; ) {
    //   List[i] = new Super(i);
    //   i++;
    //   List[i] = new Sub(i, 0);
    //   i++;
    // }
    // return 42;  // Dummy value, due to test framework.
    let Prepare = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[kWasmI32.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                ((kListLength & (1u32 << 7).wrapping_sub(1)) | 0x80) as u8,
                (((kListLength as i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((kListLength as i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((kListLength as i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((kListLength as i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprArrayNewDefault as u8,
                ToByte_ModuleTypeIndex(ListType),
                kExprGlobalSet as u8,
                List,
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprLocalSet as u8,
                i as u8,
                kExprLoop as u8,
                kVoidCode,
                kExprGlobalGet as u8,
                List,
                kExprLocalGet as u8,
                i as u8,
                kExprLocalGet as u8,
                i as u8,
                kGCPrefix as u8,
                kExprStructNew as u8,
                ToByte_ModuleTypeIndex(SuperType),
                kGCPrefix as u8,
                kExprArraySet as u8,
                ToByte_ModuleTypeIndex(ListType),
                kExprLocalGet as u8,
                i as u8,
                kExprI32Const as u8,
                1 & (1u8 << 7).wrapping_sub(1),
                kExprI32Add as u8,
                kExprLocalSet as u8,
                i as u8,
                kExprGlobalGet as u8,
                List,
                kExprLocalGet as u8,
                i as u8,
                kExprLocalGet as u8,
                i as u8,
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kGCPrefix as u8,
                kExprStructNew as u8,
                ToByte_ModuleTypeIndex(SubType),
                kGCPrefix as u8,
                kExprArraySet as u8,
                ToByte_ModuleTypeIndex(ListType),
                kExprLocalGet as u8,
                i as u8,
                kExprI32Const as u8,
                1 & (1u8 << 7).wrapping_sub(1),
                kExprI32Add as u8,
                kExprLocalSet as u8,
                i as u8,
                kExprLocalGet as u8,
                i as u8,
                kExprI32Const as u8,
                ((kListLength & (1u32 << 7).wrapping_sub(1)) | 0x80) as u8,
                (((kListLength as i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((kListLength as i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((kListLength as i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((kListLength as i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Ne as u8,
                kExprBrIf as u8,
                0u8,
                kExprEnd as u8,
                kExprI32Const as u8,
                42 & (1u8 << 7).wrapping_sub(1),
                kExprEnd as u8,
            ] as *const [u8; 72] as *const u8,
            __size_: 72,
        },
    );
    let sum: u32 = 1; // Index of the local.
    let list: u32 = 2;
    let kLoops: u32 = 2;
    let kIterations = kLoops * kListLength;
    // sum = 0;
    // for (int i = 0; i < kIterations; i++) {
    //   sum += ref.cast<super>(List[i & kListLength]).x
    // }
    // return sum;
    let Main = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin_: &[kWasmI32.to_ValueType(), kWasmI32.to_ValueType(), ValueType::RefNull(list_type)]
                as *const [ValueType; 3] as *const ValueType,
            __size_: 3,
        },
        initializer_list::<u8> {
            __begin_: &[
                kExprGlobalGet as u8,
                List,
                kExprLocalSet as u8,
                list as u8,
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprLocalSet as u8,
                sum as u8,
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprLocalSet as u8,
                i as u8,
                kExprLoop as u8,
                kVoidCode,
                kExprLocalGet as u8,
                sum as u8,
                kExprLocalGet as u8,
                list as u8,
                kExprLocalGet as u8,
                i as u8,
                kExprI32Const as u8,
                (((kListLength - 1) & (1u32 << 7).wrapping_sub(1)) | 0x80) as u8,
                ((((kListLength - 1) as i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                ((((kListLength - 1) as i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                ((((kListLength - 1) as i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                (((kListLength - 1) as i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32And as u8,
                kGCPrefix as u8,
                kExprArrayGet as u8,
                ToByte_ModuleTypeIndex(ListType),
                kGCPrefix as u8,
                kExprRefCast as u8,
                ToByte_ModuleTypeIndex(SuperType),
                kGCPrefix as u8,
                kExprStructGet as u8,
                ToByte_ModuleTypeIndex(SuperType),
                0u8,
                kExprI32Add as u8,
                kExprLocalSet as u8,
                sum as u8,
                kExprLocalGet as u8,
                i as u8,
                kExprI32Const as u8,
                1 & (1u8 << 7).wrapping_sub(1),
                kExprI32Add as u8,
                kExprLocalSet as u8,
                i as u8,
                kExprLocalGet as u8,
                i as u8,
                kExprI32Const as u8,
                ((kIterations & (1u32 << 7).wrapping_sub(1)) | 0x80) as u8,
                (((kIterations as i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((kIterations as i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((kIterations as i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((kIterations as i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32LtS as u8,
                kExprBrIf as u8,
                0u8,
                kExprEnd as u8,
                kExprLocalGet as u8,
                sum as u8,
                kExprEnd as u8,
            ] as *const [u8; 62] as *const u8,
            __size_: 62,
        },
    );
    WasmGCTester::CompileModule(tester);
    WasmGCTester::CheckResult(tester, Prepare as u32, 42);
    // Time this section to get a benchmark for subtyping checks.
    // Note: if you bump kIterations or kListLength, you may have to take i32
    // overflow into account.
    WasmGCTester::CheckResult(tester, Main as u32, (kListLength * (kListLength - 1) / 2 * kLoops) as i32);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_CastsBenchmark_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_CastsBenchmark_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_CastsBenchmark_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_CastsBenchmark_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_CastsBenchmark_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_CastsBenchmark_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_CastsBenchmark_Test),
    pub Setup: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_CastsBenchmark_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmLiftoff_CastsBenchmark_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmLiftoff_CastsBenchmark_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmLiftoff_CastsBenchmark_Test_vtable {
        destroy: WasmGCTest_RunWasmLiftoff_CastsBenchmark_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmLiftoff_CastsBenchmark_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmLiftoff_CastsBenchmark_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmLiftoff_CastsBenchmark_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // This flushed out a few bugs, so it serves as a regression test. It can also
        // be modified (made to run longer) to measure performance of casts.
        RunWasm_CastsBenchmark(test_execution_tier::kLiftoff);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmLiftoff_CastsBenchmark_Test_VTABLE.0.0.slots as *const rt::Table;
        // This flushed out a few bugs, so it serves as a regression test. It can also
        // be modified (made to run longer) to measure performance of casts.
    }
}

pub static WasmGCTest_RunWasmLiftoff_CastsBenchmark_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmLiftoff_CastsBenchmark_Test_test_info_() {
    *WasmGCTest_RunWasmLiftoff_CastsBenchmark_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ffe8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_CastsBenchmark".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1876,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1876,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1876,
            ),
            unique_ptr_ffe8::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmLiftoff_CastsBenchmark_Test>>(
                    TestFactoryImpl::<WasmGCTest_RunWasmLiftoff_CastsBenchmark_Test>::internal_new_a4a86(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTest_RunWasmLiftoff_CastsBenchmark_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_CastsBenchmark_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_CastsBenchmark_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_CastsBenchmark_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_CastsBenchmark_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_CastsBenchmark_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_CastsBenchmark_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_CastsBenchmark_Test),
    pub Setup:
        unsafe fn(*mut WasmGCTest_RunWasmTurbofan_CastsBenchmark_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmTurbofan_CastsBenchmark_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmTurbofan_CastsBenchmark_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmTurbofan_CastsBenchmark_Test_vtable {
        destroy: WasmGCTest_RunWasmTurbofan_CastsBenchmark_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmTurbofan_CastsBenchmark_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmTurbofan_CastsBenchmark_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmTurbofan_CastsBenchmark_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // This flushed out a few bugs, so it serves as a regression test. It can also
        // be modified (made to run longer) to measure performance of casts.
        RunWasm_CastsBenchmark(test_execution_tier::kTurbofan);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmTurbofan_CastsBenchmark_Test_VTABLE.0.0.slots as *const rt::Table;
        // This flushed out a few bugs, so it serves as a regression test. It can also
        // be modified (made to run longer) to measure performance of casts.
    }
}

pub static WasmGCTest_RunWasmTurbofan_CastsBenchmark_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmTurbofan_CastsBenchmark_Test_test_info_() {
    *WasmGCTest_RunWasmTurbofan_CastsBenchmark_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ab45);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_CastsBenchmark".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1876,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1876,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1876,
            ),
            unique_ptr_ab45::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmTurbofan_CastsBenchmark_Test>>(
                    TestFactoryImpl::<WasmGCTest_RunWasmTurbofan_CastsBenchmark_Test>::internal_new_b0783(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTest_RunWasmTurbofan_CastsBenchmark_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_GlobalInitReferencingGlobal(execution_tier: TestExecutionTier) {
    rt::local!(tester, WasmGCTester);
    WasmGCTester::ctor(tester, execution_tier);
    let _tester = rt::guard(tester);
    let from = WasmGCTester::AddGlobal(tester, kWasmI32.to_ValueType(), false, WasmInitExpr::new_i32(42));
    let to = WasmGCTester::AddGlobal(tester, kWasmI32.to_ValueType(), false, WasmInitExpr::GlobalGet(from as u32));
    let func = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[kExprGlobalGet as u8, to, kExprEnd as u8] as *const [u8; 3] as *const u8,
            __size_: 3,
        },
    );
    WasmGCTester::CompileModule(tester);
    WasmGCTester::CheckResult(tester, func as u32, 42);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_GlobalInitReferencingGlobal_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_GlobalInitReferencingGlobal_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_GlobalInitReferencingGlobal_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_GlobalInitReferencingGlobal_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_GlobalInitReferencingGlobal_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_GlobalInitReferencingGlobal_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_GlobalInitReferencingGlobal_Test),
    pub Setup: unsafe fn(
        *mut WasmGCTest_RunWasmLiftoff_GlobalInitReferencingGlobal_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmLiftoff_GlobalInitReferencingGlobal_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmLiftoff_GlobalInitReferencingGlobal_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmLiftoff_GlobalInitReferencingGlobal_Test_vtable {
        destroy: WasmGCTest_RunWasmLiftoff_GlobalInitReferencingGlobal_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmLiftoff_GlobalInitReferencingGlobal_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmLiftoff_GlobalInitReferencingGlobal_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmLiftoff_GlobalInitReferencingGlobal_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_GlobalInitReferencingGlobal(test_execution_tier::kLiftoff); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmLiftoff_GlobalInitReferencingGlobal_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmLiftoff_GlobalInitReferencingGlobal_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmLiftoff_GlobalInitReferencingGlobal_Test_test_info_() {
    *WasmGCTest_RunWasmLiftoff_GlobalInitReferencingGlobal_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dd14);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_GlobalInitReferencingGlobal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1962,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1962,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1962,
            ),
            unique_ptr_dd14::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<WasmGCTest_RunWasmLiftoff_GlobalInitReferencingGlobal_Test>,
                >(TestFactoryImpl::<
                    WasmGCTest_RunWasmLiftoff_GlobalInitReferencingGlobal_Test,
                >::internal_new_35fa7());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTest_RunWasmLiftoff_GlobalInitReferencingGlobal_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_GlobalInitReferencingGlobal_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_GlobalInitReferencingGlobal_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_GlobalInitReferencingGlobal_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_GlobalInitReferencingGlobal_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_GlobalInitReferencingGlobal_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_GlobalInitReferencingGlobal_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_GlobalInitReferencingGlobal_Test),
    pub Setup: unsafe fn(
        *mut WasmGCTest_RunWasmTurbofan_GlobalInitReferencingGlobal_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmTurbofan_GlobalInitReferencingGlobal_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmTurbofan_GlobalInitReferencingGlobal_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmTurbofan_GlobalInitReferencingGlobal_Test_vtable {
        destroy: WasmGCTest_RunWasmTurbofan_GlobalInitReferencingGlobal_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmTurbofan_GlobalInitReferencingGlobal_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmTurbofan_GlobalInitReferencingGlobal_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmTurbofan_GlobalInitReferencingGlobal_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_GlobalInitReferencingGlobal(test_execution_tier::kTurbofan); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmTurbofan_GlobalInitReferencingGlobal_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmTurbofan_GlobalInitReferencingGlobal_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmTurbofan_GlobalInitReferencingGlobal_Test_test_info_() {
    *WasmGCTest_RunWasmTurbofan_GlobalInitReferencingGlobal_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cc95);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_GlobalInitReferencingGlobal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1962,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1962,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1962,
            ),
            unique_ptr_cc95::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<WasmGCTest_RunWasmTurbofan_GlobalInitReferencingGlobal_Test>,
                >(TestFactoryImpl::<
                    WasmGCTest_RunWasmTurbofan_GlobalInitReferencingGlobal_Test,
                >::internal_new_d3e58());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTest_RunWasmTurbofan_GlobalInitReferencingGlobal_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_GCTables(execution_tier: TestExecutionTier) {
    rt::local!(tester, WasmGCTester);
    WasmGCTester::ctor(tester, execution_tier);
    let _tester = rt::guard(tester);
    WasmModuleBuilder::StartRecursiveTypeGroup(WasmGCTester::builder(tester));
    let super_struct_type = WasmGCTester::DefineStruct(
        tester,
        initializer_list_pair_ValueType_bool {
            __begin_: &[pair::<ValueType, bool>::new_IndependentValueType_ref_bool_0(kWasmI32, false)]
                as *const [pair<ValueType, bool>; 1] as *const pair<ValueType, bool>,
            __size_: 1,
        },
        kNoSuperType,
        false,
    );
    let super_struct = super_struct_type.ref_index();
    let sub_struct_type = WasmGCTester::DefineStruct(
        tester,
        initializer_list_pair_ValueType_bool {
            __begin_: &[
                pair::<ValueType, bool>::new_IndependentValueType_ref_bool_0(kWasmI32, false),
                pair::<ValueType, bool>::new_IndependentValueType_ref_bool_0(kWasmI32, true),
            ] as *const [pair<ValueType, bool>; 2] as *const pair<ValueType, bool>,
            __size_: 2,
        },
        super_struct,
        false,
    );
    let sub_struct = sub_struct_type.ref_index();
    let super_sig = Signature::<ValueType>::Build_Zone(
        WasmGCTester::zone(tester),
        initializer_list::<ValueType> {
            __begin_: &[kWasmI32.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<ValueType> {
            __begin_: &[refNull(sub_struct_type)] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
    );
    let super_sig_type = WasmGCTester::DefineSignature(tester, super_sig, kNoSuperType, false);
    let super_sig_index = super_sig_type.ref_index();
    let sub_sig = Signature::<ValueType>::Build_Zone(
        WasmGCTester::zone(tester),
        initializer_list::<ValueType> {
            __begin_: &[kWasmI32.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
        initializer_list::<ValueType> {
            __begin_: &[refNull(super_struct_type)] as *const [ValueType; 1] as *const ValueType,
            __size_: 1,
        },
    );
    let sub_sig_type = WasmGCTester::DefineSignature(tester, sub_sig, super_sig_index, false);
    let sub_sig_index = sub_sig_type.ref_index();
    let unrelated_sig = WasmGCTester::DefineSignature(tester, sub_sig, super_sig_index, false);
    let unrelated_sig_index = unrelated_sig.ref_index();
    WasmModuleBuilder::EndRecursiveTypeGroup(WasmGCTester::builder(tester));
    WasmGCTester::DefineTable(tester, refNull(super_sig_type), 10, 10);
    let super_func = WasmGCTester::DefineFunction_ModuleTypeIndex(
        tester,
        super_sig_index,
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprLocalGet as u8,
                0,
                kGCPrefix as u8,
                kExprStructGet as u8,
                ToByte_ModuleTypeIndex(sub_struct),
                0,
                kExprLocalGet as u8,
                0,
                kGCPrefix as u8,
                kExprStructGet as u8,
                ToByte_ModuleTypeIndex(sub_struct),
                1,
                kExprI32Add as u8,
                kExprEnd as u8,
            ] as *const [u8; 14] as *const u8,
            __size_: 14,
        },
    );
    let sub_func = WasmGCTester::DefineFunction_ModuleTypeIndex(
        tester,
        sub_sig_index,
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprLocalGet as u8,
                0,
                kGCPrefix as u8,
                kExprStructGet as u8,
                ToByte_ModuleTypeIndex(super_struct),
                0,
                kExprEnd as u8,
            ] as *const [u8; 7] as *const u8,
            __size_: 7,
        },
    );
    let setup_func = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprRefNull as u8,
                ToByte_ModuleTypeIndex(super_sig_index),
                kExprTableSet as u8,
                0u8,
                kExprI32Const as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprRefFunc as u8,
                super_func,
                kExprTableSet as u8,
                0u8,
                kExprI32Const as u8,
                (2 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((2i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((2i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprRefFunc as u8,
                sub_func,
                /* -- */ kExprTableSet as u8,
                0u8,
                kExprI32Const as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprEnd as u8,
            ] as *const [u8; 37] as *const u8,
            __size_: 37,
        },
    );
    let super_struct_producer = WasmGCTester::DefineFunction(
        tester,
        Signature::<ValueType>::Build_Zone(
            WasmGCTester::zone(tester),
            initializer_list::<ValueType> {
                __begin_: &[ref_(super_struct_type)] as *const [ValueType; 1] as *const ValueType,
                __size_: 1,
            },
            initializer_list::<ValueType>::new(),
        ),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (251 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((-5i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((-5i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((-5i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((-5i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprStructNew as u8,
                ToByte_ModuleTypeIndex(super_struct),
                kExprEnd as u8,
            ] as *const [u8; 10] as *const u8,
            __size_: 10,
        },
    );
    let sub_struct_producer = WasmGCTester::DefineFunction(
        tester,
        Signature::<ValueType>::Build_Zone(
            WasmGCTester::zone(tester),
            initializer_list::<ValueType> {
                __begin_: &[ref_(sub_struct_type)] as *const [ValueType; 1] as *const ValueType,
                __size_: 1,
            },
            initializer_list::<ValueType>::new(),
        ),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (7 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((7i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((7i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((7i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((7i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (11 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((11i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((11i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((11i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((11i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprStructNew as u8,
                ToByte_ModuleTypeIndex(sub_struct),
                kExprEnd as u8,
            ] as *const [u8; 16] as *const u8,
            __size_: 16,
        },
    );
    // Calling a null entry should trap.
    let call_null = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprCallFunction as u8,
                sub_struct_producer,
                kExprI32Const as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprCallIndirect as u8,
                ToByte_ModuleTypeIndex(super_sig_index),
                0,
                kExprEnd as u8,
            ] as *const [u8; 12] as *const u8,
            __size_: 12,
        },
    );
    // Calling with a signature identical to the type of the table should work,
    // provided the entry has the same signature.
    let call_same_type = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprCallFunction as u8,
                sub_struct_producer,
                kExprI32Const as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprCallIndirect as u8,
                ToByte_ModuleTypeIndex(super_sig_index),
                0,
                kExprEnd as u8,
            ] as *const [u8; 12] as *const u8,
            __size_: 12,
        },
    );
    // Calling with a signature that is a subtype of the type of the table should
    // work, provided the entry has the same signature.
    let call_subtype = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprCallFunction as u8,
                super_struct_producer,
                kExprI32Const as u8,
                (2 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((2i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((2i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprCallIndirect as u8,
                ToByte_ModuleTypeIndex(sub_sig_index),
                0,
                kExprEnd as u8,
            ] as *const [u8; 12] as *const u8,
            __size_: 12,
        },
    );
    // Calling with a signature that is a subtype of the type of the table should
    // work, provided the entry has a subtype of the declared signature.
    let call_table_subtype_entry_subtype = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprCallFunction as u8,
                sub_struct_producer,
                kExprI32Const as u8,
                (2 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((2i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((2i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprCallIndirect as u8,
                ToByte_ModuleTypeIndex(super_sig_index),
                0,
                kExprEnd as u8,
            ] as *const [u8; 12] as *const u8,
            __size_: 12,
        },
    );
    // Calling with a signature that is mismatched to that of the entry should
    // trap.
    let call_type_mismatch = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprCallFunction as u8,
                super_struct_producer,
                kExprI32Const as u8,
                (2 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((2i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((2i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprCallIndirect as u8,
                ToByte_ModuleTypeIndex(unrelated_sig_index),
                0,
                kExprEnd as u8,
            ] as *const [u8; 12] as *const u8,
            __size_: 12,
        },
    );
    // Getting a table element and then calling it with call_ref should work.
    let table_get_and_call_ref = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprCallFunction as u8,
                sub_struct_producer,
                kExprI32Const as u8,
                (2 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((2i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((2i32 >> 28) & ((1 << 7) - 1)) as u8,
                kExprTableGet as u8,
                0,
                kExprCallRef as u8,
                ToByte_ModuleTypeIndex(super_sig_index),
                kExprEnd as u8,
            ] as *const [u8; 13] as *const u8,
            __size_: 13,
        },
    );
    // Only here so these functions count as "declared".
    WasmGCTester::AddGlobal(tester, refNull(super_sig_type), false, WasmInitExpr::RefFuncConst(super_func as u32));
    WasmGCTester::AddGlobal(tester, refNull(sub_sig_type), false, WasmInitExpr::RefFuncConst(sub_func as u32));
    WasmGCTester::CompileModule(tester);
    WasmGCTester::CheckResult(tester, setup_func as u32, 0);
    WasmGCTester::CheckHasThrown(tester, call_null as u32, rt::EMPTY.as_ptr());
    WasmGCTester::CheckResult(tester, call_same_type as u32, 18);
    WasmGCTester::CheckResult(tester, call_subtype as u32, -5);
    WasmGCTester::CheckResult(tester, call_table_subtype_entry_subtype as u32, 7);
    WasmGCTester::CheckHasThrown(tester, call_type_mismatch as u32, rt::EMPTY.as_ptr());
    WasmGCTester::CheckResult(tester, table_get_and_call_ref as u32, 7);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_GCTables_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_GCTables_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_GCTables_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_GCTables_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_GCTables_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_GCTables_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_GCTables_Test),
    pub Setup: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_GCTables_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmLiftoff_GCTables_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmLiftoff_GCTables_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmLiftoff_GCTables_Test_vtable {
        destroy: WasmGCTest_RunWasmLiftoff_GCTables_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmLiftoff_GCTables_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmLiftoff_GCTables_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmLiftoff_GCTables_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_GCTables(test_execution_tier::kLiftoff); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmLiftoff_GCTables_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmLiftoff_GCTables_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmLiftoff_GCTables_Test_test_info_() {
    *WasmGCTest_RunWasmLiftoff_GCTables_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_1505);
            <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmLiftoff_GCTables".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        1976,
                    );
                    t_2.live()
                },
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                    1976,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                    1976,
                ),
                unique_ptr_1505::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmLiftoff_GCTables_Test>>(
                        TestFactoryImpl::<WasmGCTest_RunWasmLiftoff_GCTables_Test>::internal_new_f1a18(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl WasmGCTest_RunWasmLiftoff_GCTables_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_GCTables_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_GCTables_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_GCTables_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_GCTables_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_GCTables_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_GCTables_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_GCTables_Test),
    pub Setup: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_GCTables_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmTurbofan_GCTables_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmTurbofan_GCTables_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmTurbofan_GCTables_Test_vtable {
        destroy: WasmGCTest_RunWasmTurbofan_GCTables_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmTurbofan_GCTables_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmTurbofan_GCTables_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmTurbofan_GCTables_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_GCTables(test_execution_tier::kTurbofan); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmTurbofan_GCTables_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmTurbofan_GCTables_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmTurbofan_GCTables_Test_test_info_() {
    *WasmGCTest_RunWasmTurbofan_GCTables_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_e14c);
            <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmTurbofan_GCTables".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        1976,
                    );
                    t_2.live()
                },
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                    1976,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                    1976,
                ),
                unique_ptr_e14c::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmTurbofan_GCTables_Test>>(
                        TestFactoryImpl::<WasmGCTest_RunWasmTurbofan_GCTables_Test>::internal_new_bd810(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl WasmGCTest_RunWasmTurbofan_GCTables_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_JsAccess(execution_tier: TestExecutionTier) {
    rt::local!(tester, WasmGCTester);
    WasmGCTester::ctor(tester, execution_tier);
    let _tester = rt::guard(tester);
    let type_ = WasmGCTester::DefineStruct(
        tester,
        initializer_list_pair_ValueType_bool {
            __begin_: &[pair::<ValueType, bool>::new_IndependentValueType_ref_bool_0(kWasmI32, true)]
                as *const [pair<ValueType, bool>; 1] as *const pair<ValueType, bool>,
            __size_: 1,
        },
        kNoSuperType,
        false,
    );
    let type_index = type_.ref_index();
    let kRefType = ref_(type_);
    let mut kSupertypeToI: [ValueType; 2] = [kWasmI32.to_ValueType(), kWasmStructRef.base.to_ValueType()];
    let structref = kWasmStructRef.base.to_ValueType();
    let mut sig_t_v = Signature::<ValueType>::new(1, 0, &raw const kRefType);
    let mut sig_super_v = Signature::<ValueType>::new(1, 0, &raw const structref);
    let mut sig_i_super = Signature::<ValueType>::new(1, 1, &raw mut kSupertypeToI as *const ValueType);
    WasmGCTester::DefineExportedFunction(
        tester,
        c"typed_producer".as_ptr(),
        &raw mut sig_t_v,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprStructNew as u8,
                ToByte_ModuleTypeIndex(type_index),
                kExprEnd as u8,
            ] as *const [u8; 10] as *const u8,
            __size_: 10,
        },
    );
    // Same code, different signature.
    WasmGCTester::DefineExportedFunction(
        tester,
        c"untyped_producer".as_ptr(),
        &raw mut sig_super_v,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                kGCPrefix as u8,
                kExprStructNew as u8,
                ToByte_ModuleTypeIndex(type_index),
                kExprEnd as u8,
            ] as *const [u8; 10] as *const u8,
            __size_: 10,
        },
    );
    WasmGCTester::DefineExportedFunction(
        tester,
        c"consumer".as_ptr(),
        &raw mut sig_i_super,
        initializer_list::<u8> {
            __begin_: &[
                kExprLocalGet as u8,
                0,
                kGCPrefix as u8,
                kExprRefCast as u8,
                ToByte_ModuleTypeIndex(type_index),
                kGCPrefix as u8,
                kExprStructGet as u8,
                ToByte_ModuleTypeIndex(type_index),
                0,
                kExprEnd as u8,
            ] as *const [u8; 10] as *const u8,
            __size_: 10,
        },
    );
    WasmGCTester::CompileModule(tester);
    let isolate = WasmGCTester::isolate(tester);
    rt::local!(try_catch, TryCatch);
    TryCatch::ctor(try_catch, isolate as *mut crate::include::v8_isolate::Isolate);
    let _try_catch = rt::guard(try_catch);
    {
        let mut t_1 = rt::room!([*const i8; 2]);
        *(&raw mut t_1 as *mut *const i8) = c"typed_producer".as_ptr();
        *(&raw mut t_1 as *mut *const i8).add(1) = c"untyped_producer".as_ptr();
        let range_1 = initializer_list::<*const i8> { __begin_: &raw mut t_1 as *const *const i8, __size_: 2 };
        for producer in rt::values(range_1.begin(), range_1.end()) {
            let mut maybe_result =
                WasmGCTester::CallExportedFunction(tester, producer, base_Vector_d161b::<DirectHandle<Object>>::new());
            if maybe_result.is_null() {
                {
                    let mut t_3 = rt::room!(Local<Message>);
                    rt::temp!(t_2, String__Utf8Value);
                    V8_Fatal(
                        c"Calling %s failed: %s".as_ptr(),
                        rt::va!(
                            producer,
                            String__Utf8Value::op_deref({
                                String__Utf8Value::ctor(
                                    t_2.p(),
                                    isolate as *mut crate::include::v8_isolate::Isolate,
                                    Local::<Value>::new_T_373::<crate::include::v8_primitive::String_>(Message::Get(
                                        Local::<Message>::op_arrow({
                                            t_3 = TryCatch::Message(try_catch);
                                            &raw const t_3
                                        }),
                                    )),
                                );
                                t_2.live()
                            })
                        ),
                    )
                }
            }
            {
                let mut args: [DirectHandle<Object>; 1] = [maybe_result.ToHandleChecked()];
                maybe_result = WasmGCTester::CallExportedFunction(
                    tester,
                    c"consumer".as_ptr(),
                    base_VectorOf_T_256_260ef::<DirectHandle<Object>, 1>(&raw mut args)
                        .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
                );
            }
            if maybe_result.is_null() {
                {
                    let mut t_5 = rt::room!(Local<Message>);
                    rt::temp!(t_4, String__Utf8Value);
                    V8_Fatal(
                        c"Calling 'consumer' failed: %s".as_ptr(),
                        rt::va!(String__Utf8Value::op_deref({
                            String__Utf8Value::ctor(
                                t_4.p(),
                                isolate as *mut crate::include::v8_isolate::Isolate,
                                Local::<Value>::new_T_373::<crate::include::v8_primitive::String_>(Message::Get(
                                    Local::<Message>::op_arrow({
                                        t_5 = TryCatch::Message(try_catch);
                                        &raw const t_5
                                    }),
                                )),
                            );
                            t_4.live()
                        })),
                    )
                }
            }
            let result = maybe_result.ToHandleChecked();
            rt::check!(IsSmi_Tagged_Object(result.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsSmi(*result)");
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                42,
                Cast_Smi_Object_Tagged(result.internal_op_deref_const_1a7e3(), SourceLocation::CurrentIfDebug())
                    .value(),
            );
            rt::check!(_cmp, V8_Fatal, c"42 == Cast<Smi>(*result).value()");
            // Calling {consumer} with any other object (e.g. the Smi we just got as
            // {result}) should trap.
            {
                let mut args: [DirectHandle<Object>; 1] = [result];
                maybe_result = WasmGCTester::CallExportedFunction(
                    tester,
                    c"consumer".as_ptr(),
                    base_VectorOf_T_256_260ef::<DirectHandle<Object>, 1>(&raw mut args)
                        .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
                );
            }
            rt::check!(maybe_result.is_null(), V8_Fatal, c"maybe_result.is_null()");
            rt::check!(TryCatch::HasCaught(try_catch), V8_Fatal, c"try_catch.HasCaught()");
            TryCatch::Reset(try_catch);
            Isolate::clear_exception(isolate);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_JsAccess_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_JsAccess_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_JsAccess_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_JsAccess_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_JsAccess_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_JsAccess_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_JsAccess_Test),
    pub Setup: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_JsAccess_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmLiftoff_JsAccess_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmLiftoff_JsAccess_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmLiftoff_JsAccess_Test_vtable {
        destroy: WasmGCTest_RunWasmLiftoff_JsAccess_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmLiftoff_JsAccess_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmLiftoff_JsAccess_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmLiftoff_JsAccess_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_JsAccess(test_execution_tier::kLiftoff); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmLiftoff_JsAccess_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmLiftoff_JsAccess_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmLiftoff_JsAccess_Test_test_info_() {
    *WasmGCTest_RunWasmLiftoff_JsAccess_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_2465);
            <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmLiftoff_JsAccess".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        2086,
                    );
                    t_2.live()
                },
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                    2086,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                    2086,
                ),
                unique_ptr_2465::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmLiftoff_JsAccess_Test>>(
                        TestFactoryImpl::<WasmGCTest_RunWasmLiftoff_JsAccess_Test>::internal_new_fde7d(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl WasmGCTest_RunWasmLiftoff_JsAccess_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_JsAccess_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_JsAccess_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_JsAccess_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_JsAccess_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_JsAccess_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_JsAccess_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_JsAccess_Test),
    pub Setup: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_JsAccess_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmTurbofan_JsAccess_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmTurbofan_JsAccess_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmTurbofan_JsAccess_Test_vtable {
        destroy: WasmGCTest_RunWasmTurbofan_JsAccess_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmTurbofan_JsAccess_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmTurbofan_JsAccess_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmTurbofan_JsAccess_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_JsAccess(test_execution_tier::kTurbofan); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmTurbofan_JsAccess_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmTurbofan_JsAccess_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmTurbofan_JsAccess_Test_test_info_() {
    *WasmGCTest_RunWasmTurbofan_JsAccess_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_fb69);
            <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunWasmTurbofan_JsAccess".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        2086,
                    );
                    t_2.live()
                },
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                    2086,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                    2086,
                ),
                unique_ptr_fb69::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmTurbofan_JsAccess_Test>>(
                        TestFactoryImpl::<WasmGCTest_RunWasmTurbofan_JsAccess_Test>::internal_new_35a06(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl WasmGCTest_RunWasmTurbofan_JsAccess_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_WasmAnyConvertExtern(execution_tier: TestExecutionTier) {
    rt::local!(tester, WasmGCTester);
    WasmGCTester::ctor(tester, execution_tier);
    let _tester = rt::guard(tester);
    let kNull = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprRefNull as u8,
                ToByte_ValueTypeCode(kNoExternCode),
                kGCPrefix as u8,
                kExprAnyConvertExtern as u8,
                kExprRefIsNull as u8,
                kExprEnd as u8,
            ] as *const [u8; 6] as *const u8,
            __size_: 6,
        },
    );
    WasmGCTester::CompileModule(tester);
    WasmGCTester::CheckResult(tester, kNull as u32, 1);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_WasmAnyConvertExtern_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_WasmAnyConvertExtern_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmAnyConvertExtern_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmAnyConvertExtern_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmAnyConvertExtern_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmAnyConvertExtern_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmAnyConvertExtern_Test),
    pub Setup:
        unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmAnyConvertExtern_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmLiftoff_WasmAnyConvertExtern_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmLiftoff_WasmAnyConvertExtern_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmLiftoff_WasmAnyConvertExtern_Test_vtable {
        destroy: WasmGCTest_RunWasmLiftoff_WasmAnyConvertExtern_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmLiftoff_WasmAnyConvertExtern_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmLiftoff_WasmAnyConvertExtern_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmLiftoff_WasmAnyConvertExtern_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_WasmAnyConvertExtern(test_execution_tier::kLiftoff); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmLiftoff_WasmAnyConvertExtern_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmLiftoff_WasmAnyConvertExtern_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmLiftoff_WasmAnyConvertExtern_Test_test_info_() {
    *WasmGCTest_RunWasmLiftoff_WasmAnyConvertExtern_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_eb3c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_WasmAnyConvertExtern".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2148,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                2148,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                2148,
            ),
            unique_ptr_eb3c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmLiftoff_WasmAnyConvertExtern_Test>>(
                    TestFactoryImpl::<WasmGCTest_RunWasmLiftoff_WasmAnyConvertExtern_Test>::internal_new_b44d6(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTest_RunWasmLiftoff_WasmAnyConvertExtern_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_WasmAnyConvertExtern_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_WasmAnyConvertExtern_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmAnyConvertExtern_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmAnyConvertExtern_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmAnyConvertExtern_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmAnyConvertExtern_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmAnyConvertExtern_Test),
    pub Setup:
        unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmAnyConvertExtern_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmTurbofan_WasmAnyConvertExtern_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmTurbofan_WasmAnyConvertExtern_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmTurbofan_WasmAnyConvertExtern_Test_vtable {
        destroy: WasmGCTest_RunWasmTurbofan_WasmAnyConvertExtern_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmTurbofan_WasmAnyConvertExtern_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmTurbofan_WasmAnyConvertExtern_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmTurbofan_WasmAnyConvertExtern_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_WasmAnyConvertExtern(test_execution_tier::kTurbofan); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmTurbofan_WasmAnyConvertExtern_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmTurbofan_WasmAnyConvertExtern_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmTurbofan_WasmAnyConvertExtern_Test_test_info_() {
    *WasmGCTest_RunWasmTurbofan_WasmAnyConvertExtern_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_69fa);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_WasmAnyConvertExtern".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2148,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                2148,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                2148,
            ),
            unique_ptr_69fa::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmTurbofan_WasmAnyConvertExtern_Test>>(
                    TestFactoryImpl::<WasmGCTest_RunWasmTurbofan_WasmAnyConvertExtern_Test>::internal_new_fc9a7(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTest_RunWasmTurbofan_WasmAnyConvertExtern_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_WasmExternConvertAny(execution_tier: TestExecutionTier) {
    rt::local!(tester, WasmGCTester);
    WasmGCTester::ctor(tester, execution_tier);
    let _tester = rt::guard(tester);
    let kNull = WasmGCTester::DefineFunction(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin_: &[
                kExprRefNull as u8,
                ToByte_ValueTypeCode(kNoneCode),
                kGCPrefix as u8,
                kExprExternConvertAny as u8,
                kExprRefIsNull as u8,
                kExprEnd as u8,
            ] as *const [u8; 6] as *const u8,
            __size_: 6,
        },
    );
    WasmGCTester::CompileModule(tester);
    WasmGCTester::CheckResult(tester, kNull as u32, 1);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_WasmExternConvertAny_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmLiftoff_WasmExternConvertAny_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmExternConvertAny_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmExternConvertAny_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmExternConvertAny_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmExternConvertAny_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmExternConvertAny_Test),
    pub Setup:
        unsafe fn(*mut WasmGCTest_RunWasmLiftoff_WasmExternConvertAny_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmLiftoff_WasmExternConvertAny_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmLiftoff_WasmExternConvertAny_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmLiftoff_WasmExternConvertAny_Test_vtable {
        destroy: WasmGCTest_RunWasmLiftoff_WasmExternConvertAny_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmLiftoff_WasmExternConvertAny_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmLiftoff_WasmExternConvertAny_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmLiftoff_WasmExternConvertAny_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_WasmExternConvertAny(test_execution_tier::kLiftoff); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmLiftoff_WasmExternConvertAny_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmLiftoff_WasmExternConvertAny_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmLiftoff_WasmExternConvertAny_Test_test_info_() {
    *WasmGCTest_RunWasmLiftoff_WasmExternConvertAny_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_fc3c_6fc3c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_WasmExternConvertAny".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2161,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                2161,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                2161,
            ),
            __Cr_unique_ptr_fc3c_6fc3c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmLiftoff_WasmExternConvertAny_Test>>(
                    TestFactoryImpl::<WasmGCTest_RunWasmLiftoff_WasmExternConvertAny_Test>::internal_new_73feb(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTest_RunWasmLiftoff_WasmExternConvertAny_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_WasmExternConvertAny_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTest_RunWasmTurbofan_WasmExternConvertAny_Test_vtable {
    pub destroy: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmExternConvertAny_Test),
    pub delete: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmExternConvertAny_Test),
    pub SetUp: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmExternConvertAny_Test),
    pub TearDown: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmExternConvertAny_Test),
    pub TestBody: unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmExternConvertAny_Test),
    pub Setup:
        unsafe fn(*mut WasmGCTest_RunWasmTurbofan_WasmExternConvertAny_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmGCTest_RunWasmTurbofan_WasmExternConvertAny_Test_VTABLE: rt::Const<(
    rt::VTable<WasmGCTest_RunWasmTurbofan_WasmExternConvertAny_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTest_RunWasmTurbofan_WasmExternConvertAny_Test_vtable {
        destroy: WasmGCTest_RunWasmTurbofan_WasmExternConvertAny_Test::dtor,
        delete: |p0| unsafe {
            WasmGCTest_RunWasmTurbofan_WasmExternConvertAny_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmGCTest_RunWasmTurbofan_WasmExternConvertAny_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmGCTest_RunWasmTurbofan_WasmExternConvertAny_Test {
    pub unsafe fn TestBody(this: *mut Self) { RunWasm_WasmExternConvertAny(test_execution_tier::kTurbofan); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmGCTest_RunWasmTurbofan_WasmExternConvertAny_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmGCTest_RunWasmTurbofan_WasmExternConvertAny_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmGCTest_RunWasmTurbofan_WasmExternConvertAny_Test_test_info_() {
    *WasmGCTest_RunWasmTurbofan_WasmExternConvertAny_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_71e5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_WasmExternConvertAny".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2161,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                2161,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                2161,
            ),
            unique_ptr_71e5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmGCTest_RunWasmTurbofan_WasmExternConvertAny_Test>>(
                    TestFactoryImpl::<WasmGCTest_RunWasmTurbofan_WasmExternConvertAny_Test>::internal_new_acb73(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTest_RunWasmTurbofan_WasmExternConvertAny_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}
