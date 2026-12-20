// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/gc-unittest.cc

use crate::include::v8_isolate;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_local_handle::Local;
use crate::include::v8_message::Message;
use crate::include::v8_primitive::Utf8Value;
use crate::include::v8_value::Value;
use crate::lib::initializer_list::{InitializerListValueType, initializer_list};
use crate::lib::memory::{
    UniquePtrWasmGCTestRunWasmLiftoffAbstractTypeChecksTest, UniquePtrWasmGCTestRunWasmLiftoffArrayNewMapTest,
    UniquePtrWasmGCTestRunWasmLiftoffBrOnCastFailTest, UniquePtrWasmGCTestRunWasmLiftoffBrOnCastTest,
    UniquePtrWasmGCTestRunWasmLiftoffCallAbstractNullTypeImplicitConversionTest,
    UniquePtrWasmGCTestRunWasmLiftoffCallRefTest, UniquePtrWasmGCTestRunWasmLiftoffCallReftypeParametersTest,
    UniquePtrWasmGCTestRunWasmLiftoffCastNullRefTest, UniquePtrWasmGCTestRunWasmLiftoffCastsBenchmarkTest,
    UniquePtrWasmGCTestRunWasmLiftoffFunctionRefsTest, UniquePtrWasmGCTestRunWasmLiftoffGCTablesTest,
    UniquePtrWasmGCTestRunWasmLiftoffGlobalInitReferencingGlobalTest, UniquePtrWasmGCTestRunWasmLiftoffJsAccessTest,
    UniquePtrWasmGCTestRunWasmLiftoffNewDefaultTest, UniquePtrWasmGCTestRunWasmLiftoffRefCastAbstractNoChecksTest,
    UniquePtrWasmGCTestRunWasmLiftoffRefCastNoChecksTest, UniquePtrWasmGCTestRunWasmLiftoffRefCastTest,
    UniquePtrWasmGCTestRunWasmLiftoffRefTrivialCastsStaticTest,
    UniquePtrWasmGCTestRunWasmLiftoffTrivialAbstractCastsTest,
    UniquePtrWasmGCTestRunWasmLiftoffWasmAnyConvertExternTest, UniquePtrWasmGCTestRunWasmLiftoffWasmArrayCopyTest,
    UniquePtrWasmGCTestRunWasmLiftoffWasmBasicArrayTest, UniquePtrWasmGCTestRunWasmLiftoffWasmBasicStructTest,
    UniquePtrWasmGCTestRunWasmLiftoffWasmBrOnNonNullTest, UniquePtrWasmGCTestRunWasmLiftoffWasmBrOnNullTest,
    UniquePtrWasmGCTestRunWasmLiftoffWasmExternConvertAnyTest, UniquePtrWasmGCTestRunWasmLiftoffWasmPackedArraySTest,
    UniquePtrWasmGCTestRunWasmLiftoffWasmPackedArrayUTest, UniquePtrWasmGCTestRunWasmLiftoffWasmPackedStructSTest,
    UniquePtrWasmGCTestRunWasmLiftoffWasmPackedStructUTest,
    UniquePtrWasmGCTestRunWasmLiftoffWasmRefAsNonNullSkipCheckTest,
    UniquePtrWasmGCTestRunWasmLiftoffWasmRefAsNonNullTest, UniquePtrWasmGCTestRunWasmLiftoffWasmRefEqTest,
    UniquePtrWasmGCTestRunWasmTurbofanAbstractTypeChecksTest, UniquePtrWasmGCTestRunWasmTurbofanArrayNewMapTest,
    UniquePtrWasmGCTestRunWasmTurbofanBrOnCastFailTest, UniquePtrWasmGCTestRunWasmTurbofanBrOnCastTest,
    UniquePtrWasmGCTestRunWasmTurbofanCallAbstractNullTypeImplicitConversionTest,
    UniquePtrWasmGCTestRunWasmTurbofanCallRefTest, UniquePtrWasmGCTestRunWasmTurbofanCallReftypeParametersTest,
    UniquePtrWasmGCTestRunWasmTurbofanCastNullRefTest, UniquePtrWasmGCTestRunWasmTurbofanCastsBenchmarkTest,
    UniquePtrWasmGCTestRunWasmTurbofanFunctionRefsTest, UniquePtrWasmGCTestRunWasmTurbofanGCTablesTest,
    UniquePtrWasmGCTestRunWasmTurbofanGlobalInitReferencingGlobalTest, UniquePtrWasmGCTestRunWasmTurbofanJsAccessTest,
    UniquePtrWasmGCTestRunWasmTurbofanNewDefaultTest, UniquePtrWasmGCTestRunWasmTurbofanRefCastAbstractNoChecksTest,
    UniquePtrWasmGCTestRunWasmTurbofanRefCastNoChecksTest, UniquePtrWasmGCTestRunWasmTurbofanRefCastTest,
    UniquePtrWasmGCTestRunWasmTurbofanRefTrivialCastsStaticTest,
    UniquePtrWasmGCTestRunWasmTurbofanTrivialAbstractCastsTest,
    UniquePtrWasmGCTestRunWasmTurbofanWasmAnyConvertExternTest, UniquePtrWasmGCTestRunWasmTurbofanWasmArrayCopyTest,
    UniquePtrWasmGCTestRunWasmTurbofanWasmBasicArrayTest, UniquePtrWasmGCTestRunWasmTurbofanWasmBasicStructTest,
    UniquePtrWasmGCTestRunWasmTurbofanWasmBrOnNonNullTest, UniquePtrWasmGCTestRunWasmTurbofanWasmBrOnNullTest,
    UniquePtrWasmGCTestRunWasmTurbofanWasmExternConvertAnyTest, UniquePtrWasmGCTestRunWasmTurbofanWasmPackedArraySTest,
    UniquePtrWasmGCTestRunWasmTurbofanWasmPackedArrayUTest, UniquePtrWasmGCTestRunWasmTurbofanWasmPackedStructSTest,
    UniquePtrWasmGCTestRunWasmTurbofanWasmPackedStructUTest,
    UniquePtrWasmGCTestRunWasmTurbofanWasmRefAsNonNullSkipCheckTest,
    UniquePtrWasmGCTestRunWasmTurbofanWasmRefAsNonNullTest, UniquePtrWasmGCTestRunWasmTurbofanWasmRefEqTest, allocator,
    make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::utility::pair;
use crate::lib::vector::VectorWasmFunction;
use crate::opaque::SharedFlagTag;
use crate::src::base::logging::{
    check, check_eq, check_eq_2, check_eq_3, check_ne_2, cmp_eq_impl_i32_2, cmp_eq_impl_tagged_object_2, fatal,
    v8_fatal,
};
use crate::src::base::macros::bit_cast;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{ConstVector, Vector, vector_of_array_ref, vector_of_ref};
use crate::src::codegen::cpu_features::{CpuFeature, CpuFeatures};
use crate::src::codegen::signature::{
    FixedSizeSignature0, FixedSizeSignature1ValueType0, FixedSizeSignature1ValueType1, Signature,
};
use crate::src::common::globals::MAX_REGULAR_HEAP_OBJECT_SIZE;
use crate::src::compiler::wasm_compiler::compile_c_wasm_entry;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::{ErrorUtils, ToStringMessageSource};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, HandleScope, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting;
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::heap_object::{HeapObject, is_wasm_array, is_wasm_func_ref, is_wasm_struct};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::map::Map;
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball_predicates::is_wasm_null;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::wasm::canonical_types::{TypeCanonicalizer, get_type_canonicalizer};
use crate::src::wasm::struct_types::{ArrayType, ComputeOffsets, StructTypeBaseBuilderImplStructTypeZone};
use crate::src::wasm::value_type::{
    CanonicalSig, Exactness, HeapType, ModuleTypeIndex, NO_SUPER_TYPE, RefTypeKind, TypeIndex, ValueKind, ValueType,
    WASM_ANY_REF, WASM_ARRAY_REF, WASM_EQ_REF, WASM_EXN_REF, WASM_EXTERN_REF, WASM_F32, WASM_F64, WASM_FUNC_REF,
    WASM_I16, WASM_I31_REF, WASM_I32, WASM_I64, WASM_I8, WASM_S128, WASM_STRUCT_REF,
};
use crate::src::wasm::wasm_arguments::CWasmArgumentsPacker;
use crate::src::wasm::wasm_code_manager::WasmCodeRefScope;
use crate::src::wasm::wasm_constants::{
    ANY_REF_CODE, ARRAY_REF_CODE, I31_REF_CODE, I32_CODE, NONE_CODE, NO_EXN_CODE, NO_EXTERN_CODE, NO_FUNC_CODE,
    REF_CODE, REF_NULL_CODE, STRUCT_REF_CODE, VOID_CODE, ValueTypeCode,
};
use crate::src::wasm::wasm_init_expr::WasmInitExpr;
use crate::src::wasm::wasm_module::{AddressType, WasmModule};
use crate::src::wasm::wasm_module_builder::{WasmFunctionBuilder, WasmModuleBuilder, ZoneBuffer};
use crate::src::wasm::wasm_objects::{
    WasmArray, WasmFuncRef, WasmInstanceObject, WasmInternalFunction, WasmTrustedInstanceData,
};
use crate::src::wasm::wasm_opcodes::{
    EXPR_ANY_CONVERT_EXTERN, EXPR_ARRAY_COPY, EXPR_ARRAY_GET, EXPR_ARRAY_GET_S, EXPR_ARRAY_GET_U, EXPR_ARRAY_LEN,
    EXPR_ARRAY_NEW, EXPR_ARRAY_NEW_DEFAULT, EXPR_ARRAY_NEW_FIXED, EXPR_ARRAY_SET, EXPR_BLOCK, EXPR_BR, EXPR_BR_IF,
    EXPR_BR_ON_CAST, EXPR_BR_ON_CAST_FAIL, EXPR_BR_ON_NON_NULL, EXPR_BR_ON_NULL, EXPR_CALL_FUNCTION,
    EXPR_CALL_INDIRECT, EXPR_CALL_REF, EXPR_DROP, EXPR_END, EXPR_EXTERN_CONVERT_ANY, EXPR_F32_CONST, EXPR_F64_CONST,
    EXPR_GLOBAL_GET, EXPR_GLOBAL_SET, EXPR_I32_ADD, EXPR_I32_AND, EXPR_I32_CONST, EXPR_I32_LT_S, EXPR_I32_NE,
    EXPR_I32_SHL, EXPR_I32_S_CONVERT_F64, EXPR_I32_XOR, EXPR_I64_CONST, EXPR_LOCAL_GET, EXPR_LOCAL_SET, EXPR_LOOP,
    EXPR_REF_AS_NON_NULL, EXPR_REF_CAST, EXPR_REF_EQ, EXPR_REF_FUNC, EXPR_REF_I31, EXPR_REF_IS_NULL, EXPR_REF_NULL,
    EXPR_REF_TEST, EXPR_RETURN, EXPR_STRUCT_GET, EXPR_STRUCT_GET_S, EXPR_STRUCT_GET_U, EXPR_STRUCT_NEW,
    EXPR_STRUCT_NEW_DEFAULT, EXPR_STRUCT_SET, EXPR_TABLE_GET, EXPR_TABLE_SET, GC_PREFIX,
};
use crate::src::wasm::wasm_result::ErrorThrower;
use crate::src::wasm::wasm_value::WasmValue;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::common::wasm::wasm_macro_gen::{to_byte_module_type_index, to_byte_value_type_code};
use crate::test_::common::wasm::wasm_module_runner::{compile_and_instantiate_for_testing, get_exported_function};
use crate::test_::common::wasm::wasm_run_utils::{TestExecutionTier, test_execution_tier};
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_heap_type;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_execution_test_base;
use crate::test_::unittests::wasm::wasm_runner::WasmExecutionTestBase;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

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
    pub zone: Zone,
    pub builder: WasmModuleBuilder,
    pub isolate: *mut Isolate,
    pub scope: HandleScope,
    pub instance_object: DirectHandle<WasmInstanceObject>,
    pub trusted_instance_data: DirectHandle<WasmTrustedInstanceData>,
    pub thrower: ErrorThrower,
}

impl WasmGCTester {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ErrorThrower::destroy(&raw mut (*this).thrower);
        HandleScope::destroy(&raw mut (*this).scope);
        WasmModuleBuilder::destroy(&raw mut (*this).builder);
        Zone::destroy(&raw mut (*this).zone);
        AccountingAllocator::destroy(&raw mut (*this).allocator);
        FlagScope::<bool>::destroy(&raw mut (*this).flag_wasm_deopt);
        FlagScope::<bool>::destroy(&raw mut (*this).flag_tierup);
        FlagScope::<bool>::destroy(&raw mut (*this).flag_wasm_dynamic_tiering);
        FlagScope::<bool>::destroy(&raw mut (*this).flag_liftoff_only);
        FlagScope::<bool>::destroy(&raw mut (*this).flag_liftoff);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, execution_tier: TestExecutionTier) {
        FlagScope::<bool>::construct(
            &raw mut (*this).flag_liftoff,
            &raw mut (*V8_FLAGS.p()).liftoff,
            execution_tier == test_execution_tier::LIFTOFF,
        );
        FlagScope::<bool>::construct(
            &raw mut (*this).flag_liftoff_only,
            &raw mut (*V8_FLAGS.p()).liftoff_only,
            execution_tier == test_execution_tier::LIFTOFF,
        );
        FlagScope::<bool>::construct(
            &raw mut (*this).flag_wasm_dynamic_tiering,
            &raw mut (*V8_FLAGS.p()).wasm_dynamic_tiering,
            (*V8_FLAGS.p()).liftoff_only.to_bool() != true,
        );
        FlagScope::<bool>::construct(&raw mut (*this).flag_tierup, &raw mut (*V8_FLAGS.p()).wasm_tier_up, false);
        FlagScope::<bool>::construct(
            &raw mut (*this).flag_wasm_deopt,
            &raw mut (*V8_FLAGS.p()).wasm_deopt,
            (*V8_FLAGS.p()).wasm_deopt.to_bool() && (*V8_FLAGS.p()).liftoff.to_bool(),
        );
        AccountingAllocator::construct(&raw mut (*this).allocator);
        Zone::construct(&raw mut (*this).zone, &raw mut (*this).allocator, c"WasmGCTester".as_ptr());
        WasmModuleBuilder::construct(&raw mut (*this).builder, &raw mut (*this).zone);
        (*this).isolate = WasmExecutionTestBase::init_isolate_once();
        (*this).scope = HandleScope::new((*this).isolate);
        (*this).instance_object = DirectHandle::<WasmInstanceObject>::new();
        (*this).trusted_instance_data = DirectHandle::<WasmTrustedInstanceData>::new();
        ErrorThrower::construct(&raw mut (*this).thrower, (*this).isolate, c"Test wasm GC".as_ptr());
    }

    #[inline]
    pub unsafe fn add_global(this: *mut Self, type_: ValueType, mutability: bool, init: WasmInitExpr) -> u8 {
        WasmModuleBuilder::add_global(&raw mut (*this).builder, type_, mutability, init) as u8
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
    pub unsafe fn define_exported_function(
        this: *mut Self,
        name: *const i8,
        sig: *mut Signature<ValueType>,
        code: initializer_list<u8>,
    ) {
        let fun = WasmModuleBuilder::add_function(&raw mut (*this).builder, sig);
        WasmFunctionBuilder::emit_code(fun, code);
        WasmModuleBuilder::add_export(
            &raw mut (*this).builder,
            basic_string_view::<i8, CharTraitsI8>::from_s(name),
            fun,
        );
    }

    #[inline]
    pub unsafe fn call_exported_function(
        this: *mut Self,
        name: *const i8,
        args: ConstVector<DirectHandle<Object>>,
    ) -> MaybeDirectHandle<Object> {
        let func = get_exported_function((*this).isolate, (*this).instance_object, name).to_handle_checked();
        MaybeDirectHandle::from_maybe_handle(Execution::call(
            (*this).isolate,
            DirectHandle::<Object>::from_direct_handle_wasm_exported_function(func),
            DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(Isolate::factory(
                (*this).isolate,
            )
                as *mut FactoryBase<Factory>)),
            args,
        ))
    }

    #[inline]
    pub unsafe fn define_struct(
        this: *mut Self,
        fields: InitializerListValueType,
        supertype: ModuleTypeIndex,
        is_final: bool,
    ) -> HeapType {
        let mut type_builder = StructTypeBaseBuilderImplStructTypeZone::new(
            &raw mut (*this).zone,
            fields.size() as u32,
            false,
            StrongAlias::<SharedFlagTag, bool>::from_move(false),
        );
        for field in rt::values(fields.begin(), fields.end()) {
            StructTypeBaseBuilderImplStructTypeZone::add_field(&raw mut type_builder, field.first, field.second, 0);
        }
        HeapType::index(
            WasmModuleBuilder::add_struct_type(
                &raw mut (*this).builder,
                StructTypeBaseBuilderImplStructTypeZone::build(&raw mut type_builder, ComputeOffsets::ComputeOffsets),
                is_final,
                supertype,
            ),
            StrongAlias::<SharedFlagTag, bool>::from_move(false),
            RefTypeKind::Struct,
            Exactness::AnySubtype,
        )
    }

    #[inline]
    pub unsafe fn define_array(
        this: *mut Self,
        element_type: ValueType,
        mutability: bool,
        supertype: ModuleTypeIndex,
        is_final: bool,
    ) -> HeapType {
        HeapType::index(
            WasmModuleBuilder::add_array_type(
                &raw mut (*this).builder,
                Zone::make::<ArrayType>(
                    &raw mut (*this).zone,
                    ArrayType::new(element_type, mutability, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                ),
                is_final,
                supertype,
            ),
            StrongAlias::<SharedFlagTag, bool>::from_move(false),
            RefTypeKind::Array,
            Exactness::AnySubtype,
        )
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
    pub unsafe fn define_table(this: *mut Self, type_: ValueType, min_size: u32, max_size: u32) -> u8 {
        WasmModuleBuilder::add_table_with_max_size(
            &raw mut (*this).builder,
            type_,
            min_size,
            max_size,
            AddressType::I32,
        ) as u8
    }

    #[inline]
    pub unsafe fn compile_module(this: *mut Self) {
        let mut buffer = ZoneBuffer::new(&raw mut (*this).zone, ZoneBuffer::INITIAL_SIZE);
        WasmModuleBuilder::write_to(&raw const (*this).builder, &raw mut buffer);
        let maybe_instance = compile_and_instantiate_for_testing(
            (*this).isolate,
            &raw mut (*this).thrower,
            vector_of_ref::<ZoneBuffer, Vector<u8>, *mut u8>(&raw mut buffer).to_u8_vector(),
        );
        if ErrorThrower::error(&raw const (*this).thrower) {
            fatal!(c"%s".as_ptr(), ErrorThrower::error_msg(&raw mut (*this).thrower));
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
    pub unsafe fn check_result(this: *mut Self, function_index: u32, expected: i32) {
        let sig = Self::lookup_canonical_sig_for(this, function_index);
        rt::object!(packer = CWasmArgumentsPacker::construct(CWasmArgumentsPacker::total_size(sig) as usize));
        Self::check_result_impl(this, function_index, sig, packer, expected);
    }

    #[inline]
    pub unsafe fn check_result_with_arg(this: *mut Self, function_index: u32, expected: i32, arg: i32) {
        let sig = Self::lookup_canonical_sig_for(this, function_index);
        rt::object!(packer = CWasmArgumentsPacker::construct(CWasmArgumentsPacker::total_size(sig) as usize));
        CWasmArgumentsPacker::push::<i32>(packer, arg);
        Self::check_result_impl(this, function_index, sig, packer, expected);
    }

    #[inline]
    pub unsafe fn get_result_object(this: *mut Self, function_index: u32) -> MaybeDirectHandle<Object> {
        let sig = Self::lookup_canonical_sig_for(this, function_index);
        rt::object!(packer = CWasmArgumentsPacker::construct(CWasmArgumentsPacker::total_size(sig) as usize));
        Self::call_function_impl(this, function_index, sig, packer);
        check!(!Isolate::has_exception((*this).isolate), c"!isolate_->has_exception()");
        CWasmArgumentsPacker::reset(packer);
        MaybeDirectHandle::from_direct_handle(direct_handle_tagged::<TaggedObject, Object>(
            TaggedObject::with_o(CWasmArgumentsPacker::pop::<usize>(packer)),
            (*this).isolate,
        ))
    }

    #[inline]
    pub unsafe fn get_result_object_with_arg(
        this: *mut Self,
        function_index: u32,
        arg: i32,
    ) -> MaybeDirectHandle<Object> {
        let sig = Self::lookup_canonical_sig_for(this, function_index);
        rt::object!(packer = CWasmArgumentsPacker::construct(CWasmArgumentsPacker::total_size(sig) as usize));
        CWasmArgumentsPacker::push::<i32>(packer, arg);
        Self::call_function_impl(this, function_index, sig, packer);
        check!(!Isolate::has_exception((*this).isolate), c"!isolate_->has_exception()");
        CWasmArgumentsPacker::reset(packer);
        MaybeDirectHandle::from_direct_handle(direct_handle_tagged::<TaggedObject, Object>(
            TaggedObject::with_o(CWasmArgumentsPacker::pop::<usize>(packer)),
            (*this).isolate,
        ))
    }

    #[inline]
    pub unsafe fn check_has_thrown(this: *mut Self, function_index: u32, expected: *const i8) {
        let sig = Self::lookup_canonical_sig_for(this, function_index);
        rt::object!(packer = CWasmArgumentsPacker::construct(CWasmArgumentsPacker::total_size(sig) as usize));
        Self::check_has_thrown_impl(this, function_index, sig, packer, expected);
    }

    #[inline]
    pub unsafe fn check_has_thrown_i32(this: *mut Self, function_index: u32, arg: i32, expected: *const i8) {
        let sig = Self::lookup_canonical_sig_for(this, function_index);
        rt::object!(packer = CWasmArgumentsPacker::construct(CWasmArgumentsPacker::total_size(sig) as usize));
        CWasmArgumentsPacker::push::<i32>(packer, arg);
        Self::check_has_thrown_impl(this, function_index, sig, packer, expected);
    }

    #[inline]
    pub unsafe fn has_simd_support(this: *const Self, tier: TestExecutionTier) -> bool {
        // Liftoff does not have a fallback for executing SIMD instructions if
        // SSE4_1 is not available.
        if tier == test_execution_tier::LIFTOFF && !CpuFeatures::is_supported(CpuFeature::SSE4_1) {
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn trusted_instance_data(this: *const Self) -> DirectHandle<WasmTrustedInstanceData> {
        (*this).trusted_instance_data
    }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate }

    #[inline]
    pub unsafe fn builder(this: *mut Self) -> *mut WasmModuleBuilder { &raw mut (*this).builder }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { &raw mut (*this).zone }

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
    pub unsafe fn check_result_impl(
        this: *mut Self,
        function_index: u32,
        sig: *const CanonicalSig,
        packer: *mut CWasmArgumentsPacker,
        expected: i32,
    ) {
        Self::call_function_impl(this, function_index, sig, packer);
        if Isolate::has_exception((*this).isolate) {
            let message = DirectHandle::<String>::from_handle(
                ErrorUtils::to_string(
                    (*this).isolate,
                    direct_handle_tagged::<TaggedObject, Object>(Isolate::exception((*this).isolate), (*this).isolate),
                    ToStringMessageSource::CurrentMessageProperty,
                )
                .to_handle_checked(),
            );
            fatal!(
                c"%s".as_ptr(),
                rt::scoped(String::to_c_string(message.arrow().arrow().arrow(), std::ptr::null_mut::<usize>())).0.get()
            );
        }
        CWasmArgumentsPacker::reset(packer);
        check_eq!(expected, CWasmArgumentsPacker::pop::<i32>(packer), c"expected == packer->Pop<int32_t>()");
    }

    #[inline]
    pub unsafe fn check_has_thrown_impl(
        this: *mut Self,
        function_index: u32,
        sig: *const CanonicalSig,
        packer: *mut CWasmArgumentsPacker,
        expected: *const i8,
    ) {
        Self::call_function_impl(this, function_index, sig, packer);
        check!(Isolate::has_exception((*this).isolate), c"isolate_->has_exception()");
        let message = DirectHandle::<String>::from_handle(
            ErrorUtils::to_string(
                (*this).isolate,
                direct_handle_tagged::<TaggedObject, Object>(Isolate::exception((*this).isolate), (*this).isolate),
                ToStringMessageSource::CurrentMessageProperty,
            )
            .to_handle_checked(),
        );
        rt::object!(
            basic_string<i8>,
            message_str = <basic_string<i8>>::construct_with_s(
                rt::scoped(String::to_c_string(message.arrow().arrow().arrow(), std::ptr::null_mut::<usize>())).0.get(),
                rt::zeroed!(allocator<i8>)
            )
        );
        check_ne_2!(
            <basic_string<i8>>::find_str(message_str, expected, 0),
            c"message_str.find(expected) != std::string::npos"
        );
        Isolate::clear_exception((*this).isolate);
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
}

impl rt::Destroy for WasmGCTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmGCTester) { WasmGCTester::destroy(this) }
}

pub unsafe fn ref_(type_index: HeapType) -> ValueType { ValueType::ref_(type_index) }

pub unsafe fn ref_null(type_index: HeapType) -> ValueType { ValueType::ref_null(type_index) }

pub unsafe fn run_wasm_wasm_basic_struct(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let type_ = WasmGCTester::define_struct(
        tester,
        InitializerListValueType {
            __begin: &[
                pair::<ValueType, bool>::with_u1_independent_value_type(WASM_I32, true),
                pair::<ValueType, bool>::with_u1_independent_value_type(WASM_I32, true),
            ] as *const [pair<ValueType, bool>; 2] as *const pair<ValueType, bool>,
            __size: 2,
        },
        NO_SUPER_TYPE,
        false,
    );
    let type_index = type_.ref_index();
    let empty_struct = WasmGCTester::define_struct(tester, InitializerListValueType::new(), NO_SUPER_TYPE, false);
    let empty_struct_index = empty_struct.ref_index();
    let ref_type = ref_(type_);
    let empty_struct_type = ref_(empty_struct);
    let ref_null_type = ref_null(type_);
    let mut sig_q_v = Signature::<ValueType>::new(1, 0, &raw const ref_type);
    let mut sig_qe_v = Signature::<ValueType>::new(1, 0, &raw const empty_struct_type);
    // Test struct.new and struct.get.
    let get1 = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (64 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((64i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((64i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW as u8,
                to_byte_module_type_index(type_index),
                GC_PREFIX as u8,
                EXPR_STRUCT_GET as u8,
                to_byte_module_type_index(type_index),
                0u8,
                EXPR_END as u8,
            ] as *const [u8; 20] as *const u8,
            __size: 20,
        },
    );
    // Test struct.new and struct.get.
    let get2 = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (64 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((64i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((64i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW as u8,
                to_byte_module_type_index(type_index),
                GC_PREFIX as u8,
                EXPR_STRUCT_GET as u8,
                to_byte_module_type_index(type_index),
                1u8,
                EXPR_END as u8,
            ] as *const [u8; 20] as *const u8,
            __size: 20,
        },
    );
    // Test struct.new, returning struct reference.
    let get_struct = WasmGCTester::define_function(
        tester,
        &raw mut sig_q_v,
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (64 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((64i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((64i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW as u8,
                to_byte_module_type_index(type_index),
                EXPR_END as u8,
            ] as *const [u8; 16] as *const u8,
            __size: 16,
        },
    );
    let get_struct_nominal = WasmGCTester::define_function(
        tester,
        &raw mut sig_q_v,
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW_DEFAULT as u8,
                to_byte_module_type_index(type_index),
                EXPR_DROP as u8,
                EXPR_I32_CONST as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (64 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((64i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((64i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW as u8,
                to_byte_module_type_index(type_index),
                EXPR_END as u8,
            ] as *const [u8; 20] as *const u8,
            __size: 20,
        },
    );
    // Test struct.new, returning reference to an empty struct.
    let get_empty_struct = WasmGCTester::define_function(
        tester,
        &raw mut sig_qe_v,
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW as u8,
                to_byte_module_type_index(empty_struct_index),
                EXPR_END as u8,
            ] as *const [u8; 4] as *const u8,
            __size: 4,
        },
    );
    // Test struct.set, struct refs types in locals.
    let j_local_index: u8 = 0;
    let j_field_index: u8 = 0;
    let set = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[ref_null_type] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (64 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((64i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((64i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW as u8,
                to_byte_module_type_index(type_index),
                EXPR_LOCAL_SET as u8,
                j_local_index,
                EXPR_LOCAL_GET as u8,
                j_local_index,
                EXPR_I32_CONST as u8,
                (157 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((-99i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((-99i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((-99i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((-99i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_STRUCT_SET as u8,
                to_byte_module_type_index(type_index),
                j_field_index,
                EXPR_LOCAL_GET as u8,
                j_local_index,
                GC_PREFIX as u8,
                EXPR_STRUCT_GET as u8,
                to_byte_module_type_index(type_index),
                j_field_index,
                EXPR_END as u8,
            ] as *const [u8; 36] as *const u8,
            __size: 36,
        },
    );
    let null_dereference = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_REF_NULL as u8,
                to_byte_module_type_index(type_index),
                GC_PREFIX as u8,
                EXPR_STRUCT_GET as u8,
                to_byte_module_type_index(type_index),
                0,
                EXPR_END as u8,
            ] as *const [u8; 7] as *const u8,
            __size: 7,
        },
    );
    WasmGCTester::compile_module(tester);
    WasmGCTester::check_result(tester, get1 as u32, 42);
    WasmGCTester::check_result(tester, get2 as u32, 64);
    check!(
        is_wasm_struct(WasmGCTester::get_result_object(tester, get_struct as u32).to_handle_checked().deref_object()),
        c"IsWasmStruct(*tester.GetResultObject(kGetStruct).ToHandleChecked())"
    );
    check!(
        is_wasm_struct(
            WasmGCTester::get_result_object(tester, get_struct_nominal as u32).to_handle_checked().deref_object()
        ),
        c"IsWasmStruct( *tester.GetResultObject(kGetStructNominal).ToHandleChecked())"
    );
    check!(
        is_wasm_struct(
            WasmGCTester::get_result_object(tester, get_empty_struct as u32).to_handle_checked().deref_object()
        ),
        c"IsWasmStruct(*tester.GetResultObject(kGetEmptyStruct).ToHandleChecked())"
    );
    WasmGCTester::check_result(tester, set as u32, -99);
    WasmGCTester::check_has_thrown(tester, null_dereference as u32, rt::EMPTY.as_ptr());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffWasmBasicStructTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmLiftoffWasmBasicStructTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_basic_struct(test_execution_tier::LIFTOFF); }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmLiftoffWasmBasicStructTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_WasmBasicStruct".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                294,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                294,
            ),
            UniquePtrWasmGCTestRunWasmLiftoffWasmBasicStructTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmLiftoffWasmBasicStructTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmLiftoffWasmBasicStructTest>::new_wasm_gc_test_run_wasm_liftoff_wasm_basic_struct_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanWasmBasicStructTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmTurbofanWasmBasicStructTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_basic_struct(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_BASIC_STRUCT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_wasm_basic_struct_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_BASIC_STRUCT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmTurbofanWasmBasicStructTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_WasmBasicStruct".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                294,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                294,
            ),
            UniquePtrWasmGCTestRunWasmTurbofanWasmBasicStructTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmTurbofanWasmBasicStructTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmTurbofanWasmBasicStructTest>::new_wasm_gc_test_run_wasm_turbofan_wasm_basic_struct_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTestRunWasmLiftoffWasmBasicStructTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_BASIC_STRUCT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl WasmGCTestRunWasmTurbofanWasmBasicStructTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_BASIC_STRUCT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffWasmBasicStructTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmBasicStructTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmBasicStructTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmBasicStructTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmBasicStructTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmBasicStructTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmBasicStructTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_BASIC_STRUCT_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmLiftoffWasmBasicStructTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmLiftoffWasmBasicStructTestVtable {
        destroy: WasmGCTestRunWasmLiftoffWasmBasicStructTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmLiftoffWasmBasicStructTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmLiftoffWasmBasicStructTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanWasmBasicStructTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmBasicStructTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmBasicStructTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmBasicStructTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmBasicStructTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmBasicStructTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmBasicStructTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_BASIC_STRUCT_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmTurbofanWasmBasicStructTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmTurbofanWasmBasicStructTestVtable {
        destroy: WasmGCTestRunWasmTurbofanWasmBasicStructTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmTurbofanWasmBasicStructTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmTurbofanWasmBasicStructTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Test struct.get, ref.as_non_null and ref-typed globals.
pub unsafe fn run_wasm_wasm_ref_as_non_null(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let type_ = WasmGCTester::define_struct(
        tester,
        InitializerListValueType {
            __begin: &[
                pair::<ValueType, bool>::with_u1_independent_value_type(WASM_I32, true),
                pair::<ValueType, bool>::with_u1_independent_value_type(WASM_I32, true),
            ] as *const [pair<ValueType, bool>; 2] as *const pair<ValueType, bool>,
            __size: 2,
        },
        NO_SUPER_TYPE,
        false,
    );
    let type_index = type_.ref_index();
    let ref_types: [ValueType; 1] = [ref_(type_)];
    let ref_null_type = ref_null(type_);
    let global_index = WasmGCTester::add_global(tester, ref_null_type, true, WasmInitExpr::ref_null_const(type_));
    let field_index: u8 = 0;
    let non_null = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (55 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((55i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((55i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((55i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((55i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (66 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((66i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((66i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((66i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((66i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW as u8,
                to_byte_module_type_index(type_index),
                EXPR_GLOBAL_SET as u8,
                global_index,
                EXPR_GLOBAL_GET as u8,
                global_index,
                EXPR_REF_AS_NON_NULL as u8,
                GC_PREFIX as u8,
                EXPR_STRUCT_GET as u8,
                to_byte_module_type_index(type_index),
                field_index,
                EXPR_END as u8,
            ] as *const [u8; 25] as *const u8,
            __size: 25,
        },
    );
    let null = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_REF_NULL as u8,
                to_byte_module_type_index(type_index),
                EXPR_GLOBAL_SET as u8,
                global_index,
                EXPR_GLOBAL_GET as u8,
                global_index,
                EXPR_REF_AS_NON_NULL as u8,
                GC_PREFIX as u8,
                EXPR_STRUCT_GET as u8,
                to_byte_module_type_index(type_index),
                field_index,
                EXPR_END as u8,
            ] as *const [u8; 12] as *const u8,
            __size: 12,
        },
    );
    WasmGCTester::compile_module(tester);
    WasmGCTester::check_result(tester, non_null as u32, 55);
    WasmGCTester::check_has_thrown(tester, null as u32, rt::EMPTY.as_ptr());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffWasmRefAsNonNullTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmLiftoffWasmRefAsNonNullTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test struct.get, ref.as_non_null and ref-typed globals.
        run_wasm_wasm_ref_as_non_null(test_execution_tier::LIFTOFF);
    }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_REF_AS_NON_NULL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_wasm_ref_as_non_null_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_REF_AS_NON_NULL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmLiftoffWasmRefAsNonNullTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_WasmRefAsNonNull".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                369,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                369,
            ),
            UniquePtrWasmGCTestRunWasmLiftoffWasmRefAsNonNullTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmLiftoffWasmRefAsNonNullTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmLiftoffWasmRefAsNonNullTest>::new_wasm_gc_test_run_wasm_liftoff_wasm_ref_as_non_null_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanWasmRefAsNonNullTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmTurbofanWasmRefAsNonNullTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test struct.get, ref.as_non_null and ref-typed globals.
        run_wasm_wasm_ref_as_non_null(test_execution_tier::TURBOFAN);
    }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_REF_AS_NON_NULL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_wasm_ref_as_non_null_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_REF_AS_NON_NULL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmTurbofanWasmRefAsNonNullTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_WasmRefAsNonNull".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                369,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                369,
            ),
            UniquePtrWasmGCTestRunWasmTurbofanWasmRefAsNonNullTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmTurbofanWasmRefAsNonNullTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmTurbofanWasmRefAsNonNullTest>::new_wasm_gc_test_run_wasm_turbofan_wasm_ref_as_non_null_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTestRunWasmLiftoffWasmRefAsNonNullTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_REF_AS_NON_NULL_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Test struct.get, ref.as_non_null and ref-typed globals.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl WasmGCTestRunWasmTurbofanWasmRefAsNonNullTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_REF_AS_NON_NULL_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Test struct.get, ref.as_non_null and ref-typed globals.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffWasmRefAsNonNullTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmRefAsNonNullTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmRefAsNonNullTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmRefAsNonNullTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmRefAsNonNullTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmRefAsNonNullTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmRefAsNonNullTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_REF_AS_NON_NULL_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmLiftoffWasmRefAsNonNullTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmLiftoffWasmRefAsNonNullTestVtable {
        destroy: WasmGCTestRunWasmLiftoffWasmRefAsNonNullTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmLiftoffWasmRefAsNonNullTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmLiftoffWasmRefAsNonNullTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanWasmRefAsNonNullTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmRefAsNonNullTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmRefAsNonNullTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmRefAsNonNullTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmRefAsNonNullTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmRefAsNonNullTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmRefAsNonNullTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_REF_AS_NON_NULL_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmTurbofanWasmRefAsNonNullTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmTurbofanWasmRefAsNonNullTestVtable {
        destroy: WasmGCTestRunWasmTurbofanWasmRefAsNonNullTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmTurbofanWasmRefAsNonNullTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmTurbofanWasmRefAsNonNullTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_wasm_wasm_ref_as_non_null_skip_check(execution_tier: TestExecutionTier) {
    rt::object!(no_check = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_skip_null_checks, true));
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let type_ = WasmGCTester::define_struct(
        tester,
        InitializerListValueType {
            __begin: &[
                pair::<ValueType, bool>::with_u1_independent_value_type(WASM_I32, true),
                pair::<ValueType, bool>::with_u1_independent_value_type(WASM_I32, true),
            ] as *const [pair<ValueType, bool>; 2] as *const pair<ValueType, bool>,
            __size: 2,
        },
        NO_SUPER_TYPE,
        false,
    );
    let type_index = type_.ref_index();
    let ref_type = ref_(type_);
    let mut sig_q_v = Signature::<ValueType>::new(1, 0, &raw const ref_type);
    let global_index = WasmGCTester::add_global(tester, ref_null(type_), true, WasmInitExpr::ref_null_const(type_));
    let func = WasmGCTester::define_function(
        tester,
        &raw mut sig_q_v,
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_REF_NULL as u8,
                to_byte_module_type_index(type_index),
                EXPR_GLOBAL_SET as u8,
                global_index,
                EXPR_GLOBAL_GET as u8,
                global_index,
                EXPR_REF_AS_NON_NULL as u8,
                EXPR_END as u8,
            ] as *const [u8; 8] as *const u8,
            __size: 8,
        },
    );
    WasmGCTester::compile_module(tester);
    let result = WasmGCTester::get_result_object(tester, func as u32).to_handle_checked();
    // Without null checks, ref.as_non_null can actually return null.
    check!(is_wasm_null(result.deref_object()), c"IsWasmNull(*result)");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffWasmRefAsNonNullSkipCheckTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmLiftoffWasmRefAsNonNullSkipCheckTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_ref_as_non_null_skip_check(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_REF_AS_NON_NULL_SKIP_CHECK_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_wasm_ref_as_non_null_skip_check_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_REF_AS_NON_NULL_SKIP_CHECK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmLiftoffWasmRefAsNonNullSkipCheckTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_WasmRefAsNonNullSkipCheck".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                399,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                399,
            ),
            UniquePtrWasmGCTestRunWasmLiftoffWasmRefAsNonNullSkipCheckTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmLiftoffWasmRefAsNonNullSkipCheckTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmLiftoffWasmRefAsNonNullSkipCheckTest>::new_wasm_gc_test_run_wasm_liftoff_wasm_ref_as_non_null_skip_check_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanWasmRefAsNonNullSkipCheckTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmTurbofanWasmRefAsNonNullSkipCheckTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_wasm_ref_as_non_null_skip_check(test_execution_tier::TURBOFAN);
    }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_REF_AS_NON_NULL_SKIP_CHECK_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_wasm_ref_as_non_null_skip_check_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_REF_AS_NON_NULL_SKIP_CHECK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmTurbofanWasmRefAsNonNullSkipCheckTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_WasmRefAsNonNullSkipCheck".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                399,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                399,
            ),
            UniquePtrWasmGCTestRunWasmTurbofanWasmRefAsNonNullSkipCheckTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmTurbofanWasmRefAsNonNullSkipCheckTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmTurbofanWasmRefAsNonNullSkipCheckTest>::new_wasm_gc_test_run_wasm_turbofan_wasm_ref_as_non_null_skip_check_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTestRunWasmLiftoffWasmRefAsNonNullSkipCheckTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_REF_AS_NON_NULL_SKIP_CHECK_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl WasmGCTestRunWasmTurbofanWasmRefAsNonNullSkipCheckTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_REF_AS_NON_NULL_SKIP_CHECK_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffWasmRefAsNonNullSkipCheckTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmRefAsNonNullSkipCheckTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmRefAsNonNullSkipCheckTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmRefAsNonNullSkipCheckTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmRefAsNonNullSkipCheckTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmRefAsNonNullSkipCheckTest),
    pub setup:
        unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmRefAsNonNullSkipCheckTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_REF_AS_NON_NULL_SKIP_CHECK_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmLiftoffWasmRefAsNonNullSkipCheckTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmLiftoffWasmRefAsNonNullSkipCheckTestVtable {
        destroy: WasmGCTestRunWasmLiftoffWasmRefAsNonNullSkipCheckTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmLiftoffWasmRefAsNonNullSkipCheckTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmLiftoffWasmRefAsNonNullSkipCheckTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanWasmRefAsNonNullSkipCheckTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmRefAsNonNullSkipCheckTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmRefAsNonNullSkipCheckTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmRefAsNonNullSkipCheckTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmRefAsNonNullSkipCheckTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmRefAsNonNullSkipCheckTest),
    pub setup:
        unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmRefAsNonNullSkipCheckTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_REF_AS_NON_NULL_SKIP_CHECK_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmTurbofanWasmRefAsNonNullSkipCheckTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmTurbofanWasmRefAsNonNullSkipCheckTestVtable {
        destroy: WasmGCTestRunWasmTurbofanWasmRefAsNonNullSkipCheckTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmTurbofanWasmRefAsNonNullSkipCheckTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmTurbofanWasmRefAsNonNullSkipCheckTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_wasm_wasm_br_on_null(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let type_ = WasmGCTester::define_struct(
        tester,
        InitializerListValueType {
            __begin: &[
                pair::<ValueType, bool>::with_u1_independent_value_type(WASM_I32, true),
                pair::<ValueType, bool>::with_u1_independent_value_type(WASM_I32, true),
            ] as *const [pair<ValueType, bool>; 2] as *const pair<ValueType, bool>,
            __size: 2,
        },
        NO_SUPER_TYPE,
        false,
    );
    let type_index = type_.ref_index();
    let ref_types: [ValueType; 1] = [ref_(type_)];
    let ref_null_type = ref_null(type_);
    let local_index: u8 = 0;
    // Branch will be taken.
    // 42 left on stack outside the block (not 52).
    let taken = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[ref_null_type] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_BLOCK as u8,
                I32_CODE,
                EXPR_I32_CONST as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                local_index,
                EXPR_BR_ON_NULL as u8,
                0u8,
                EXPR_I32_CONST as u8,
                (52 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((52i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((52i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((52i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((52i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_BR as u8,
                0u8,
                EXPR_END as u8,
                EXPR_END as u8,
            ] as *const [u8; 22] as *const u8,
            __size: 22,
        },
    );
    let field_index: u8 = 0;
    // Branch will not be taken.
    // 52 left on stack outside the block (not 42).
    let not_taken = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_BLOCK as u8,
                I32_CODE,
                EXPR_I32_CONST as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (52 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((52i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((52i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((52i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((52i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (62 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((62i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((62i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((62i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((62i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW as u8,
                to_byte_module_type_index(type_index),
                EXPR_BR_ON_NULL as u8,
                0u8,
                GC_PREFIX as u8,
                EXPR_STRUCT_GET as u8,
                to_byte_module_type_index(type_index),
                field_index,
                EXPR_BR as u8,
                0u8,
                EXPR_END as u8,
                EXPR_END as u8,
            ] as *const [u8; 33] as *const u8,
            __size: 33,
        },
    );
    WasmGCTester::compile_module(tester);
    WasmGCTester::check_result(tester, taken as u32, 42);
    WasmGCTester::check_result(tester, not_taken as u32, 52);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffWasmBrOnNullTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmLiftoffWasmBrOnNullTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_br_on_null(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_BR_ON_NULL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_wasm_br_on_null_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_BR_ON_NULL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmLiftoffWasmBrOnNullTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_WasmBrOnNull".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                420,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                420,
            ),
            UniquePtrWasmGCTestRunWasmLiftoffWasmBrOnNullTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmLiftoffWasmBrOnNullTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmLiftoffWasmBrOnNullTest>::new_wasm_gc_test_run_wasm_liftoff_wasm_br_on_null_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanWasmBrOnNullTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmTurbofanWasmBrOnNullTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_br_on_null(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_BR_ON_NULL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_wasm_br_on_null_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_BR_ON_NULL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmTurbofanWasmBrOnNullTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_WasmBrOnNull".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                420,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                420,
            ),
            UniquePtrWasmGCTestRunWasmTurbofanWasmBrOnNullTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmTurbofanWasmBrOnNullTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmTurbofanWasmBrOnNullTest>::new_wasm_gc_test_run_wasm_turbofan_wasm_br_on_null_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTestRunWasmLiftoffWasmBrOnNullTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_BR_ON_NULL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl WasmGCTestRunWasmTurbofanWasmBrOnNullTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_BR_ON_NULL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffWasmBrOnNullTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmBrOnNullTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmBrOnNullTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmBrOnNullTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmBrOnNullTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmBrOnNullTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmBrOnNullTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_BR_ON_NULL_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmLiftoffWasmBrOnNullTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmLiftoffWasmBrOnNullTestVtable {
        destroy: WasmGCTestRunWasmLiftoffWasmBrOnNullTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmLiftoffWasmBrOnNullTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmLiftoffWasmBrOnNullTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanWasmBrOnNullTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmBrOnNullTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmBrOnNullTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmBrOnNullTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmBrOnNullTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmBrOnNullTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmBrOnNullTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_BR_ON_NULL_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmTurbofanWasmBrOnNullTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmTurbofanWasmBrOnNullTestVtable {
        destroy: WasmGCTestRunWasmTurbofanWasmBrOnNullTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmTurbofanWasmBrOnNullTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmTurbofanWasmBrOnNullTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_wasm_wasm_br_on_non_null(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let type_ = WasmGCTester::define_struct(
        tester,
        InitializerListValueType {
            __begin: &[
                pair::<ValueType, bool>::with_u1_independent_value_type(WASM_I32, true),
                pair::<ValueType, bool>::with_u1_independent_value_type(WASM_I32, true),
            ] as *const [pair<ValueType, bool>; 2] as *const pair<ValueType, bool>,
            __size: 2,
        },
        NO_SUPER_TYPE,
        false,
    );
    let type_index = type_.ref_index();
    ref_(type_);
    let ref_null_type = ref_null(type_);
    let field_index: u8 = 0;
    // Branch will be taken, and the block will
    // return struct(52, 62).
    let taken = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[ref_null_type, ref_null_type] as *const [ValueType; 2] as *const ValueType,
            __size: 2,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (52 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((52i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((52i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((52i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((52i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (62 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((62i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((62i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((62i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((62i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW as u8,
                to_byte_module_type_index(type_index),
                EXPR_LOCAL_SET as u8,
                0u8,
                EXPR_I32_CONST as u8,
                (11 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((11i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((11i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((11i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((11i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (22 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((22i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((22i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((22i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((22i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW as u8,
                to_byte_module_type_index(type_index),
                EXPR_LOCAL_SET as u8,
                1u8,
                EXPR_BLOCK as u8,
                if matches!(ref_(type_).base.kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
                (HeapType::code(&ref_(type_).heap_type()) & 0x7f) as u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                EXPR_BR_ON_NON_NULL as u8,
                0u8,
                EXPR_LOCAL_GET as u8,
                1u8,
                EXPR_REF_AS_NON_NULL as u8,
                EXPR_END as u8,
                GC_PREFIX as u8,
                EXPR_STRUCT_GET as u8,
                to_byte_module_type_index(type_index),
                field_index,
                EXPR_END as u8,
            ] as *const [u8; 50] as *const u8,
            __size: 50,
        },
    );
    // Branch will not be taken, and the block
    // will return struct(11, 22).
    let not_taken = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[ref_null_type, ref_null_type] as *const [ValueType; 2] as *const ValueType,
            __size: 2,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_REF_NULL as u8,
                to_byte_module_type_index(type_index),
                EXPR_LOCAL_SET as u8,
                0u8,
                EXPR_I32_CONST as u8,
                (11 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((11i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((11i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((11i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((11i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (22 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((22i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((22i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((22i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((22i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW as u8,
                to_byte_module_type_index(type_index),
                EXPR_LOCAL_SET as u8,
                1u8,
                EXPR_BLOCK as u8,
                if matches!(ref_(type_).base.kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
                (HeapType::code(&ref_(type_).heap_type()) & 0x7f) as u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                EXPR_BR_ON_NON_NULL as u8,
                0u8,
                EXPR_LOCAL_GET as u8,
                1u8,
                EXPR_REF_AS_NON_NULL as u8,
                EXPR_END as u8,
                GC_PREFIX as u8,
                EXPR_STRUCT_GET as u8,
                to_byte_module_type_index(type_index),
                field_index,
                EXPR_END as u8,
            ] as *const [u8; 37] as *const u8,
            __size: 37,
        },
    );
    WasmGCTester::compile_module(tester);
    WasmGCTester::check_result(tester, taken as u32, 52);
    WasmGCTester::check_result(tester, not_taken as u32, 11);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffWasmBrOnNonNullTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmLiftoffWasmBrOnNonNullTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_br_on_non_null(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_BR_ON_NON_NULL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_wasm_br_on_non_null_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_BR_ON_NON_NULL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmLiftoffWasmBrOnNonNullTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_WasmBrOnNonNull".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                456,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                456,
            ),
            UniquePtrWasmGCTestRunWasmLiftoffWasmBrOnNonNullTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmLiftoffWasmBrOnNonNullTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmLiftoffWasmBrOnNonNullTest>::new_wasm_gc_test_run_wasm_liftoff_wasm_br_on_non_null_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanWasmBrOnNonNullTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmTurbofanWasmBrOnNonNullTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_br_on_non_null(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_BR_ON_NON_NULL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_wasm_br_on_non_null_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_BR_ON_NON_NULL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmTurbofanWasmBrOnNonNullTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_WasmBrOnNonNull".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                456,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                456,
            ),
            UniquePtrWasmGCTestRunWasmTurbofanWasmBrOnNonNullTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmTurbofanWasmBrOnNonNullTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmTurbofanWasmBrOnNonNullTest>::new_wasm_gc_test_run_wasm_turbofan_wasm_br_on_non_null_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTestRunWasmLiftoffWasmBrOnNonNullTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_BR_ON_NON_NULL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl WasmGCTestRunWasmTurbofanWasmBrOnNonNullTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_BR_ON_NON_NULL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffWasmBrOnNonNullTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmBrOnNonNullTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmBrOnNonNullTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmBrOnNonNullTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmBrOnNonNullTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmBrOnNonNullTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmBrOnNonNullTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_BR_ON_NON_NULL_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmLiftoffWasmBrOnNonNullTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmLiftoffWasmBrOnNonNullTestVtable {
        destroy: WasmGCTestRunWasmLiftoffWasmBrOnNonNullTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmLiftoffWasmBrOnNonNullTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmLiftoffWasmBrOnNonNullTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanWasmBrOnNonNullTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmBrOnNonNullTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmBrOnNonNullTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmBrOnNonNullTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmBrOnNonNullTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmBrOnNonNullTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmBrOnNonNullTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_BR_ON_NON_NULL_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmTurbofanWasmBrOnNonNullTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmTurbofanWasmBrOnNonNullTestVtable {
        destroy: WasmGCTestRunWasmTurbofanWasmBrOnNonNullTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmTurbofanWasmBrOnNonNullTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmTurbofanWasmBrOnNonNullTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_wasm_ref_cast(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let supertype = WasmGCTester::define_struct(
        tester,
        InitializerListValueType {
            __begin: &[pair::<ValueType, bool>::with_u1_independent_value_type(WASM_I32, true)]
                as *const [pair<ValueType, bool>; 1] as *const pair<ValueType, bool>,
            __size: 1,
        },
        NO_SUPER_TYPE,
        false,
    );
    let supertype_index = supertype.ref_index();
    let subtype1 = WasmGCTester::define_struct(
        tester,
        InitializerListValueType {
            __begin: &[
                pair::<ValueType, bool>::with_u1_independent_value_type(WASM_I32, true),
                pair::<ValueType, bool>::with_u1_independent_value_type(WASM_F32, false),
            ] as *const [pair<ValueType, bool>; 2] as *const pair<ValueType, bool>,
            __size: 2,
        },
        supertype_index,
        false,
    );
    let subtype1_index = subtype1.ref_index();
    let subtype2 = WasmGCTester::define_struct(
        tester,
        InitializerListValueType {
            __begin: &[
                pair::<ValueType, bool>::with_u1_independent_value_type(WASM_I32, true),
                pair::<ValueType, bool>::with_u1_independent_value_type(WASM_I64, false),
            ] as *const [pair<ValueType, bool>; 2] as *const pair<ValueType, bool>,
            __size: 2,
        },
        supertype_index,
        false,
    );
    let subtype2_index = subtype2.ref_index();
    let mut super_sig = rt::room!(FixedSizeSignature1ValueType1);
    {
        let mut t = rt::room!(FixedSizeSignature1ValueType0);
        FixedSizeSignature0::<ValueType>::params(&raw mut t, ValueType::ref_null(subtype1));
        FixedSizeSignature1ValueType0::returns::<2>(&raw mut super_sig, &raw mut t, ValueType::ref_null(supertype));
    }
    let mut sub_sig1 = rt::room!(FixedSizeSignature1ValueType1);
    {
        let mut t = rt::room!(FixedSizeSignature1ValueType0);
        FixedSizeSignature0::<ValueType>::params(&raw mut t, ValueType::ref_null(supertype));
        FixedSizeSignature1ValueType0::returns::<2>(&raw mut sub_sig1, &raw mut t, ValueType::ref_null(subtype1));
    }
    let mut sub_sig2 = rt::room!(FixedSizeSignature1ValueType1);
    {
        let mut t = rt::room!(FixedSizeSignature1ValueType0);
        FixedSizeSignature0::<ValueType>::params(&raw mut t, ValueType::ref_null(supertype));
        FixedSizeSignature1ValueType0::returns::<2>(&raw mut sub_sig2, &raw mut t, ValueType::ref_null(subtype2));
    }
    let function_type =
        WasmGCTester::define_signature(tester, &raw mut super_sig as *mut Signature<ValueType>, NO_SUPER_TYPE, false);
    let function_type_index = function_type.ref_index();
    let function_subtype1 = WasmGCTester::define_signature(
        tester,
        &raw mut sub_sig1 as *mut Signature<ValueType>,
        function_type_index,
        false,
    );
    let function_subtype1_index = function_subtype1.ref_index();
    let function_subtype2 = WasmGCTester::define_signature(
        tester,
        &raw mut sub_sig2 as *mut Signature<ValueType>,
        function_type_index,
        false,
    );
    let function_subtype2_index = function_subtype2.ref_index();
    let function_index = WasmGCTester::define_function_module_type_index(
        tester,
        function_subtype1_index,
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_F32_CONST as u8,
                bit_cast::<f32, i32>(&2e01) as u8,
                (bit_cast::<f32, u32>(&2e01) >> 8) as u8,
                (bit_cast::<f32, u32>(&2e01) >> 16) as u8,
                (bit_cast::<f32, u32>(&2e01) >> 24) as u8,
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW as u8,
                to_byte_module_type_index(subtype1_index),
                EXPR_END as u8,
            ] as *const [u8; 15] as *const u8,
            __size: 15,
        },
    );
    // Just so this function counts as "declared".
    WasmGCTester::add_global(
        tester,
        ValueType::ref_null(function_type),
        false,
        WasmInitExpr::ref_func_const(function_index as u32),
    );
    let test_successful = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[ValueType::ref_null(supertype)] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_F32_CONST as u8,
                bit_cast::<f32, i32>(&2e01) as u8,
                (bit_cast::<f32, u32>(&2e01) >> 8) as u8,
                (bit_cast::<f32, u32>(&2e01) >> 16) as u8,
                (bit_cast::<f32, u32>(&2e01) >> 24) as u8,
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW as u8,
                to_byte_module_type_index(subtype1_index),
                EXPR_LOCAL_SET as u8,
                0u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                GC_PREFIX as u8,
                EXPR_REF_CAST as u8,
                to_byte_module_type_index(subtype1_index),
                GC_PREFIX as u8,
                EXPR_STRUCT_GET as u8,
                to_byte_module_type_index(subtype1_index),
                0u8,
                EXPR_END as u8,
            ] as *const [u8; 26] as *const u8,
            __size: 26,
        },
    );
    let test_failed = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[ValueType::ref_null(supertype)] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_F32_CONST as u8,
                bit_cast::<f32, i32>(&2e01) as u8,
                (bit_cast::<f32, u32>(&2e01) >> 8) as u8,
                (bit_cast::<f32, u32>(&2e01) >> 16) as u8,
                (bit_cast::<f32, u32>(&2e01) >> 24) as u8,
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW as u8,
                to_byte_module_type_index(subtype1_index),
                EXPR_LOCAL_SET as u8,
                0u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                GC_PREFIX as u8,
                EXPR_REF_CAST as u8,
                to_byte_module_type_index(subtype2_index),
                GC_PREFIX as u8,
                EXPR_STRUCT_GET as u8,
                to_byte_module_type_index(subtype2_index),
                0u8,
                EXPR_END as u8,
            ] as *const [u8; 26] as *const u8,
            __size: 26,
        },
    );
    let func_test_successful_super = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[ValueType::ref_null(function_type)] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_REF_FUNC as u8,
                function_index,
                EXPR_LOCAL_SET as u8,
                0u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                GC_PREFIX as u8,
                EXPR_REF_CAST as u8,
                to_byte_module_type_index(function_type_index),
                EXPR_DROP as u8,
                EXPR_I32_CONST as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_END as u8,
            ] as *const [u8; 17] as *const u8,
            __size: 17,
        },
    );
    let func_test_successful_sub = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[ValueType::ref_null(function_type)] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_REF_FUNC as u8,
                function_index,
                EXPR_LOCAL_SET as u8,
                0u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                GC_PREFIX as u8,
                EXPR_REF_CAST as u8,
                to_byte_module_type_index(function_subtype1_index),
                EXPR_DROP as u8,
                EXPR_I32_CONST as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_END as u8,
            ] as *const [u8; 17] as *const u8,
            __size: 17,
        },
    );
    let func_test_failed = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[ValueType::ref_null(function_type)] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_REF_FUNC as u8,
                function_index,
                EXPR_LOCAL_SET as u8,
                0u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                GC_PREFIX as u8,
                EXPR_REF_CAST as u8,
                to_byte_module_type_index(function_subtype2_index),
                EXPR_DROP as u8,
                EXPR_I32_CONST as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_END as u8,
            ] as *const [u8; 17] as *const u8,
            __size: 17,
        },
    );
    WasmGCTester::compile_module(tester);
    WasmGCTester::check_result(tester, test_successful as u32, 10);
    WasmGCTester::check_has_thrown(tester, test_failed as u32, rt::EMPTY.as_ptr());
    WasmGCTester::check_result(tester, func_test_successful_super as u32, 0);
    WasmGCTester::check_result(tester, func_test_successful_sub as u32, 0);
    WasmGCTester::check_has_thrown(tester, func_test_failed as u32, rt::EMPTY.as_ptr());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffRefCastTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmLiftoffRefCastTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_ref_cast(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_REF_CAST_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_ref_cast_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_REF_CAST_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmLiftoffRefCastTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_RefCast".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                496,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                496,
            ),
            UniquePtrWasmGCTestRunWasmLiftoffRefCastTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmLiftoffRefCastTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmLiftoffRefCastTest>::new_wasm_gc_test_run_wasm_liftoff_ref_cast_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanRefCastTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmTurbofanRefCastTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_ref_cast(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_REF_CAST_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_ref_cast_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_REF_CAST_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmTurbofanRefCastTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_RefCast".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                496,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                496,
            ),
            UniquePtrWasmGCTestRunWasmTurbofanRefCastTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmTurbofanRefCastTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmTurbofanRefCastTest>::new_wasm_gc_test_run_wasm_turbofan_ref_cast_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTestRunWasmLiftoffRefCastTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_LIFTOFF_REF_CAST_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl WasmGCTestRunWasmTurbofanRefCastTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_TURBOFAN_REF_CAST_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffRefCastTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmLiftoffRefCastTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmLiftoffRefCastTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmLiftoffRefCastTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmLiftoffRefCastTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmLiftoffRefCastTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmLiftoffRefCastTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_REF_CAST_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmLiftoffRefCastTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmLiftoffRefCastTestVtable {
        destroy: WasmGCTestRunWasmLiftoffRefCastTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmLiftoffRefCastTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmLiftoffRefCastTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanRefCastTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmTurbofanRefCastTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmTurbofanRefCastTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmTurbofanRefCastTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmTurbofanRefCastTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmTurbofanRefCastTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmTurbofanRefCastTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_REF_CAST_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmTurbofanRefCastTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmTurbofanRefCastTestVtable {
        destroy: WasmGCTestRunWasmTurbofanRefCastTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmTurbofanRefCastTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmTurbofanRefCastTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_wasm_ref_cast_no_checks(execution_tier: TestExecutionTier) {
    rt::object!(scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_assume_ref_cast_succeeds, true));
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let supertype = WasmGCTester::define_struct(
        tester,
        InitializerListValueType {
            __begin: &[pair::<ValueType, bool>::with_u1_independent_value_type(WASM_I32, true)]
                as *const [pair<ValueType, bool>; 1] as *const pair<ValueType, bool>,
            __size: 1,
        },
        NO_SUPER_TYPE,
        false,
    );
    let supertype_index = supertype.ref_index();
    let subtype1 = WasmGCTester::define_struct(
        tester,
        InitializerListValueType {
            __begin: &[
                pair::<ValueType, bool>::with_u1_independent_value_type(WASM_I32, true),
                pair::<ValueType, bool>::with_u1_independent_value_type(WASM_F32, true),
            ] as *const [pair<ValueType, bool>; 2] as *const pair<ValueType, bool>,
            __size: 2,
        },
        supertype_index,
        false,
    );
    let subtype1_index = subtype1.ref_index();
    let test_successful = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[ValueType::ref_null(supertype)] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW_DEFAULT as u8,
                to_byte_module_type_index(subtype1_index),
                EXPR_LOCAL_SET as u8,
                0,
                EXPR_LOCAL_GET as u8,
                0,
                GC_PREFIX as u8,
                EXPR_REF_CAST as u8,
                to_byte_module_type_index(subtype1_index),
                GC_PREFIX as u8,
                EXPR_STRUCT_GET as u8,
                to_byte_module_type_index(subtype1_index),
                0,
                EXPR_END as u8,
            ] as *const [u8; 15] as *const u8,
            __size: 15,
        },
    );
    WasmGCTester::compile_module(tester);
    WasmGCTester::check_result(tester, test_successful as u32, 0);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffRefCastNoChecksTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmLiftoffRefCastNoChecksTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_ref_cast_no_checks(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_REF_CAST_NO_CHECKS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_ref_cast_no_checks_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_REF_CAST_NO_CHECKS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmLiftoffRefCastNoChecksTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_RefCastNoChecks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                573,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                573,
            ),
            UniquePtrWasmGCTestRunWasmLiftoffRefCastNoChecksTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmLiftoffRefCastNoChecksTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmLiftoffRefCastNoChecksTest>::new_wasm_gc_test_run_wasm_liftoff_ref_cast_no_checks_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanRefCastNoChecksTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmTurbofanRefCastNoChecksTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_ref_cast_no_checks(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_REF_CAST_NO_CHECKS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_ref_cast_no_checks_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_REF_CAST_NO_CHECKS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmTurbofanRefCastNoChecksTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_RefCastNoChecks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                573,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                573,
            ),
            UniquePtrWasmGCTestRunWasmTurbofanRefCastNoChecksTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmTurbofanRefCastNoChecksTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmTurbofanRefCastNoChecksTest>::new_wasm_gc_test_run_wasm_turbofan_ref_cast_no_checks_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTestRunWasmLiftoffRefCastNoChecksTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_LIFTOFF_REF_CAST_NO_CHECKS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl WasmGCTestRunWasmTurbofanRefCastNoChecksTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_TURBOFAN_REF_CAST_NO_CHECKS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffRefCastNoChecksTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmLiftoffRefCastNoChecksTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmLiftoffRefCastNoChecksTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmLiftoffRefCastNoChecksTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmLiftoffRefCastNoChecksTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmLiftoffRefCastNoChecksTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmLiftoffRefCastNoChecksTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_REF_CAST_NO_CHECKS_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmLiftoffRefCastNoChecksTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmLiftoffRefCastNoChecksTestVtable {
        destroy: WasmGCTestRunWasmLiftoffRefCastNoChecksTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmLiftoffRefCastNoChecksTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmLiftoffRefCastNoChecksTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanRefCastNoChecksTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmTurbofanRefCastNoChecksTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmTurbofanRefCastNoChecksTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmTurbofanRefCastNoChecksTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmTurbofanRefCastNoChecksTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmTurbofanRefCastNoChecksTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmTurbofanRefCastNoChecksTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_REF_CAST_NO_CHECKS_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmTurbofanRefCastNoChecksTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmTurbofanRefCastNoChecksTestVtable {
        destroy: WasmGCTestRunWasmTurbofanRefCastNoChecksTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmTurbofanRefCastNoChecksTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmTurbofanRefCastNoChecksTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_wasm_ref_cast_abstract_no_checks(execution_tier: TestExecutionTier) {
    rt::object!(scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_assume_ref_cast_succeeds, true));
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let struct_type = WasmGCTester::define_struct(
        tester,
        InitializerListValueType {
            __begin: &[pair::<ValueType, bool>::with_u1_independent_value_type(WASM_I32, true)]
                as *const [pair<ValueType, bool>; 1] as *const pair<ValueType, bool>,
            __size: 1,
        },
        NO_SUPER_TYPE,
        false,
    );
    let struct_index = struct_type.ref_index();
    let test_successful = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[WASM_ANY_REF.base.to_value_type()] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW_DEFAULT as u8,
                to_byte_module_type_index(struct_index),
                EXPR_LOCAL_SET as u8,
                0u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                GC_PREFIX as u8,
                EXPR_REF_CAST as u8,
                to_byte_value_type_code(STRUCT_REF_CODE),
                GC_PREFIX as u8,
                EXPR_REF_CAST as u8,
                to_byte_module_type_index(struct_index),
                GC_PREFIX as u8,
                EXPR_STRUCT_GET as u8,
                to_byte_module_type_index(struct_index),
                0u8,
                EXPR_END as u8,
            ] as *const [u8; 18] as *const u8,
            __size: 18,
        },
    );
    WasmGCTester::compile_module(tester);
    WasmGCTester::check_result(tester, test_successful as u32, 0);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffRefCastAbstractNoChecksTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmLiftoffRefCastAbstractNoChecksTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_ref_cast_abstract_no_checks(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_REF_CAST_ABSTRACT_NO_CHECKS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_ref_cast_abstract_no_checks_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_REF_CAST_ABSTRACT_NO_CHECKS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmLiftoffRefCastAbstractNoChecksTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_RefCastAbstractNoChecks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                594,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                594,
            ),
            UniquePtrWasmGCTestRunWasmLiftoffRefCastAbstractNoChecksTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmLiftoffRefCastAbstractNoChecksTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmLiftoffRefCastAbstractNoChecksTest>::new_wasm_gc_test_run_wasm_liftoff_ref_cast_abstract_no_checks_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanRefCastAbstractNoChecksTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmTurbofanRefCastAbstractNoChecksTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_ref_cast_abstract_no_checks(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_REF_CAST_ABSTRACT_NO_CHECKS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_ref_cast_abstract_no_checks_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_REF_CAST_ABSTRACT_NO_CHECKS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmTurbofanRefCastAbstractNoChecksTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_RefCastAbstractNoChecks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                594,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                594,
            ),
            UniquePtrWasmGCTestRunWasmTurbofanRefCastAbstractNoChecksTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmTurbofanRefCastAbstractNoChecksTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmTurbofanRefCastAbstractNoChecksTest>::new_wasm_gc_test_run_wasm_turbofan_ref_cast_abstract_no_checks_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTestRunWasmLiftoffRefCastAbstractNoChecksTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_LIFTOFF_REF_CAST_ABSTRACT_NO_CHECKS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl WasmGCTestRunWasmTurbofanRefCastAbstractNoChecksTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_TURBOFAN_REF_CAST_ABSTRACT_NO_CHECKS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffRefCastAbstractNoChecksTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmLiftoffRefCastAbstractNoChecksTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmLiftoffRefCastAbstractNoChecksTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmLiftoffRefCastAbstractNoChecksTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmLiftoffRefCastAbstractNoChecksTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmLiftoffRefCastAbstractNoChecksTest),
    pub setup:
        unsafe fn(*mut WasmGCTestRunWasmLiftoffRefCastAbstractNoChecksTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_REF_CAST_ABSTRACT_NO_CHECKS_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmLiftoffRefCastAbstractNoChecksTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmLiftoffRefCastAbstractNoChecksTestVtable {
        destroy: WasmGCTestRunWasmLiftoffRefCastAbstractNoChecksTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmLiftoffRefCastAbstractNoChecksTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmLiftoffRefCastAbstractNoChecksTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanRefCastAbstractNoChecksTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmTurbofanRefCastAbstractNoChecksTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmTurbofanRefCastAbstractNoChecksTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmTurbofanRefCastAbstractNoChecksTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmTurbofanRefCastAbstractNoChecksTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmTurbofanRefCastAbstractNoChecksTest),
    pub setup:
        unsafe fn(*mut WasmGCTestRunWasmTurbofanRefCastAbstractNoChecksTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_REF_CAST_ABSTRACT_NO_CHECKS_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmTurbofanRefCastAbstractNoChecksTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmTurbofanRefCastAbstractNoChecksTestVtable {
        destroy: WasmGCTestRunWasmTurbofanRefCastAbstractNoChecksTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmTurbofanRefCastAbstractNoChecksTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmTurbofanRefCastAbstractNoChecksTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_wasm_br_on_cast(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let type_ = WasmGCTester::define_struct(
        tester,
        InitializerListValueType {
            __begin: &[pair::<ValueType, bool>::with_u1_independent_value_type(WASM_I32, true)]
                as *const [pair<ValueType, bool>; 1] as *const pair<ValueType, bool>,
            __size: 1,
        },
        NO_SUPER_TYPE,
        false,
    );
    let type_index = type_.ref_index();
    let other_type = WasmGCTester::define_struct(
        tester,
        InitializerListValueType {
            __begin: &[pair::<ValueType, bool>::with_u1_independent_value_type(WASM_F32, true)]
                as *const [pair<ValueType, bool>; 1] as *const pair<ValueType, bool>,
            __size: 1,
        },
        NO_SUPER_TYPE,
        false,
    );
    let other_type_index = other_type.ref_index();
    // Pipe a struct through a local so it's statically typed
    // as structref.
    // The type check fails, so this branch isn't taken.
    // This branch is taken.
    // Not executed due to the branch.
    let test_struct_static = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[WASM_I32.to_value_type(), WASM_STRUCT_REF.base.to_value_type()] as *const [ValueType; 2]
                as *const ValueType,
            __size: 2,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_BLOCK as u8,
                if matches!(ValueType::ref_null(type_).base.kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
                (HeapType::code(&ValueType::ref_null(type_).heap_type()) & 0x7f) as u8,
                EXPR_I32_CONST as u8,
                (111 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((111i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((111i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((111i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((111i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                0u8,
                EXPR_F32_CONST as u8,
                bit_cast::<f32, i32>(&(1.0f64 as f32)) as u8,
                (bit_cast::<f32, u32>(&(1.0f64 as f32)) >> 8) as u8,
                (bit_cast::<f32, u32>(&(1.0f64 as f32)) >> 16) as u8,
                (bit_cast::<f32, u32>(&(1.0f64 as f32)) >> 24) as u8,
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW as u8,
                to_byte_module_type_index(other_type_index),
                EXPR_LOCAL_SET as u8,
                1u8,
                EXPR_LOCAL_GET as u8,
                1u8,
                GC_PREFIX as u8,
                EXPR_BR_ON_CAST as u8,
                1u8,
                0u8,
                to_byte_value_type_code(STRUCT_REF_CODE),
                to_byte_module_type_index(type_index),
                EXPR_DROP as u8,
                EXPR_I32_CONST as u8,
                (221 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((221i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((221i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((221i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((221i32 >> 28) & ((1 << 7) - 1)) as u8,
                /* (Final result) - 1 */ EXPR_LOCAL_SET as u8,
                0u8,
                EXPR_I32_CONST as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW as u8,
                to_byte_module_type_index(type_index),
                EXPR_LOCAL_SET as u8,
                1u8,
                EXPR_LOCAL_GET as u8,
                1u8,
                GC_PREFIX as u8,
                EXPR_BR_ON_CAST as u8,
                1u8,
                0u8,
                to_byte_value_type_code(STRUCT_REF_CODE),
                to_byte_module_type_index(type_index),
                GC_PREFIX as u8,
                EXPR_REF_CAST as u8,
                to_byte_module_type_index(type_index),
                EXPR_I32_CONST as u8,
                (77 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((333i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((333i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((333i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((333i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                0u8,
                EXPR_END as u8,
                GC_PREFIX as u8,
                EXPR_STRUCT_GET as u8,
                to_byte_module_type_index(type_index),
                0u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                EXPR_I32_ADD as u8,
                EXPR_END as u8,
            ] as *const [u8; 77] as *const u8,
            __size: 77,
        },
    );
    // Pipe a struct through a local so it's statically typed as
    // structref.
    // The type check fails, so this branch isn't taken.
    // This branch is taken.
    // Not executed due to the branch.
    let test_struct_static_null = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[WASM_I32.to_value_type(), WASM_STRUCT_REF.base.to_value_type()] as *const [ValueType; 2]
                as *const ValueType,
            __size: 2,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_BLOCK as u8,
                if matches!(ValueType::ref_null(type_).base.kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
                (HeapType::code(&ValueType::ref_null(type_).heap_type()) & 0x7f) as u8,
                EXPR_I32_CONST as u8,
                (111 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((111i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((111i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((111i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((111i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                0u8,
                EXPR_F32_CONST as u8,
                bit_cast::<f32, i32>(&(1.0f64 as f32)) as u8,
                (bit_cast::<f32, u32>(&(1.0f64 as f32)) >> 8) as u8,
                (bit_cast::<f32, u32>(&(1.0f64 as f32)) >> 16) as u8,
                (bit_cast::<f32, u32>(&(1.0f64 as f32)) >> 24) as u8,
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW as u8,
                to_byte_module_type_index(other_type_index),
                EXPR_LOCAL_SET as u8,
                1u8,
                EXPR_LOCAL_GET as u8,
                1u8,
                GC_PREFIX as u8,
                EXPR_BR_ON_CAST as u8,
                1u8,
                0u8,
                to_byte_value_type_code(STRUCT_REF_CODE),
                to_byte_module_type_index(type_index),
                EXPR_DROP as u8,
                EXPR_I32_CONST as u8,
                (221 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((221i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((221i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((221i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((221i32 >> 28) & ((1 << 7) - 1)) as u8,
                /* (Final result) - 1 */ EXPR_LOCAL_SET as u8,
                0u8,
                EXPR_I32_CONST as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW as u8,
                to_byte_module_type_index(type_index),
                EXPR_LOCAL_SET as u8,
                1u8,
                EXPR_LOCAL_GET as u8,
                1u8,
                GC_PREFIX as u8,
                EXPR_BR_ON_CAST as u8,
                3u8,
                0u8,
                to_byte_value_type_code(STRUCT_REF_CODE),
                to_byte_module_type_index(type_index),
                GC_PREFIX as u8,
                EXPR_REF_CAST as u8,
                to_byte_module_type_index(type_index),
                EXPR_I32_CONST as u8,
                (77 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((333i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((333i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((333i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((333i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                0u8,
                EXPR_END as u8,
                GC_PREFIX as u8,
                EXPR_STRUCT_GET as u8,
                to_byte_module_type_index(type_index),
                0u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                EXPR_I32_ADD as u8,
                EXPR_END as u8,
            ] as *const [u8; 77] as *const u8,
            __size: 77,
        },
    );
    // Not taken for nullref.
    let test_null = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[WASM_I32.to_value_type(), WASM_STRUCT_REF.base.to_value_type()] as *const [ValueType; 2]
                as *const ValueType,
            __size: 2,
        },
        initializer_list::<u8> {
            __begin: &[
                /* Traps */ EXPR_BLOCK as u8,
                if matches!(ValueType::ref_null(type_).base.kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
                (HeapType::code(&ValueType::ref_null(type_).heap_type()) & 0x7f) as u8,
                EXPR_I32_CONST as u8,
                (111 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((111i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((111i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((111i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((111i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                0u8,
                /* Put a nullref onto the value stack. */ EXPR_LOCAL_GET as u8,
                1u8,
                GC_PREFIX as u8,
                EXPR_BR_ON_CAST as u8,
                1u8,
                0u8,
                to_byte_value_type_code(STRUCT_REF_CODE),
                to_byte_module_type_index(type_index),
                GC_PREFIX as u8,
                EXPR_REF_CAST as u8,
                to_byte_module_type_index(type_index),
                EXPR_END as u8,
                EXPR_DROP as u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                EXPR_END as u8,
            ] as *const [u8; 27] as *const u8,
            __size: 27,
        },
    );
    // "br_on_cast null" also branches on null, treating it as a successful cast.
    // Taken for nullref with br_on_cast null.
    let test_null_null = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[WASM_I32.to_value_type(), WASM_STRUCT_REF.base.to_value_type()] as *const [ValueType; 2]
                as *const ValueType,
            __size: 2,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_BLOCK as u8,
                if matches!(ValueType::ref_null(type_).base.kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
                (HeapType::code(&ValueType::ref_null(type_).heap_type()) & 0x7f) as u8,
                EXPR_I32_CONST as u8,
                (111 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((111i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((111i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((111i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((111i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                0u8,
                /* Put a nullref onto the value stack. */ EXPR_LOCAL_GET as u8,
                1u8,
                GC_PREFIX as u8,
                EXPR_BR_ON_CAST as u8,
                3u8,
                0u8,
                to_byte_value_type_code(STRUCT_REF_CODE),
                to_byte_module_type_index(type_index),
                GC_PREFIX as u8,
                EXPR_REF_CAST as u8,
                to_byte_module_type_index(type_index),
                EXPR_END as u8,
                EXPR_DROP as u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                EXPR_END as u8,
            ] as *const [u8; 27] as *const u8,
            __size: 27,
        },
    );
    // The inner block should take the early branch with a struct
    // on the stack.
    // Returning 123 is the unreachable failure case.
    // The outer block catches the struct left behind by the inner block
    // and reads its field.
    let typed_after_branch = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[WASM_I32.to_value_type(), WASM_STRUCT_REF.base.to_value_type()] as *const [ValueType; 2]
                as *const ValueType,
            __size: 2,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW as u8,
                to_byte_module_type_index(type_index),
                EXPR_LOCAL_SET as u8,
                1u8,
                EXPR_BLOCK as u8,
                I32_CODE,
                EXPR_BLOCK as u8,
                if matches!(ValueType::ref_(type_).base.kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
                (HeapType::code(&ValueType::ref_(type_).heap_type()) & 0x7f) as u8,
                EXPR_LOCAL_GET as u8,
                1u8,
                GC_PREFIX as u8,
                EXPR_BR_ON_CAST as u8,
                1u8,
                0u8,
                to_byte_value_type_code(STRUCT_REF_CODE),
                to_byte_module_type_index(type_index),
                EXPR_I32_CONST as u8,
                (123 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((123i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((123i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((123i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((123i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_BR as u8,
                1u8,
                EXPR_END as u8,
                GC_PREFIX as u8,
                EXPR_STRUCT_GET as u8,
                to_byte_module_type_index(type_index),
                0u8,
                EXPR_END as u8,
                EXPR_END as u8,
            ] as *const [u8; 39] as *const u8,
            __size: 39,
        },
    );
    WasmGCTester::compile_module(tester);
    WasmGCTester::check_result(tester, test_struct_static as u32, 222);
    WasmGCTester::check_result(tester, test_struct_static_null as u32, 222);
    WasmGCTester::check_has_thrown(tester, test_null as u32, rt::EMPTY.as_ptr());
    WasmGCTester::check_result(tester, test_null_null as u32, 111);
    WasmGCTester::check_result(tester, typed_after_branch as u32, 42);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffBrOnCastTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmLiftoffBrOnCastTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_br_on_cast(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_BR_ON_CAST_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_br_on_cast_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_BR_ON_CAST_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmLiftoffBrOnCastTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_BrOnCast".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                614,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                614,
            ),
            UniquePtrWasmGCTestRunWasmLiftoffBrOnCastTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmLiftoffBrOnCastTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmLiftoffBrOnCastTest>::new_wasm_gc_test_run_wasm_liftoff_br_on_cast_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanBrOnCastTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmTurbofanBrOnCastTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_br_on_cast(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_BR_ON_CAST_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_br_on_cast_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_BR_ON_CAST_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmTurbofanBrOnCastTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_BrOnCast".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                614,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                614,
            ),
            UniquePtrWasmGCTestRunWasmTurbofanBrOnCastTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmTurbofanBrOnCastTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmTurbofanBrOnCastTest>::new_wasm_gc_test_run_wasm_turbofan_br_on_cast_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTestRunWasmLiftoffBrOnCastTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_LIFTOFF_BR_ON_CAST_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl WasmGCTestRunWasmTurbofanBrOnCastTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_TURBOFAN_BR_ON_CAST_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffBrOnCastTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmLiftoffBrOnCastTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmLiftoffBrOnCastTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmLiftoffBrOnCastTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmLiftoffBrOnCastTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmLiftoffBrOnCastTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmLiftoffBrOnCastTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_BR_ON_CAST_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmLiftoffBrOnCastTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmLiftoffBrOnCastTestVtable {
        destroy: WasmGCTestRunWasmLiftoffBrOnCastTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmLiftoffBrOnCastTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmLiftoffBrOnCastTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanBrOnCastTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmTurbofanBrOnCastTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmTurbofanBrOnCastTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmTurbofanBrOnCastTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmTurbofanBrOnCastTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmTurbofanBrOnCastTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmTurbofanBrOnCastTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_BR_ON_CAST_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmTurbofanBrOnCastTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmTurbofanBrOnCastTestVtable {
        destroy: WasmGCTestRunWasmTurbofanBrOnCastTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmTurbofanBrOnCastTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmTurbofanBrOnCastTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_wasm_br_on_cast_fail(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let heaptype0 = WasmGCTester::define_struct(
        tester,
        InitializerListValueType {
            __begin: &[pair::<ValueType, bool>::with_u1_independent_value_type(WASM_I32, true)]
                as *const [pair<ValueType, bool>; 1] as *const pair<ValueType, bool>,
            __size: 1,
        },
        NO_SUPER_TYPE,
        false,
    );
    let type0 = heaptype0.ref_index();
    let heaptype1 = WasmGCTester::define_struct(
        tester,
        InitializerListValueType {
            __begin: &[
                pair::<ValueType, bool>::with_u1_independent_value_type(WASM_I64, true),
                pair::<ValueType, bool>::with_u1_independent_value_type(WASM_I32, true),
            ] as *const [pair<ValueType, bool>; 2] as *const pair<ValueType, bool>,
            __size: 2,
        },
        NO_SUPER_TYPE,
        false,
    );
    let type1 = heaptype1.ref_index();
    let field0_value: i32 = 5;
    let field1_value: i32 = 25;
    let null_value: i32 = 45;
    let branch_taken = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[WASM_STRUCT_REF.base.to_value_type()] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_I64_CONST as u8,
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
                EXPR_I32_CONST as u8,
                ((field1_value & ((1 << 7) - 1)) | 0x80) as u8,
                (((field1_value >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((field1_value >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((field1_value >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((field1_value >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW as u8,
                to_byte_module_type_index(type1),
                EXPR_LOCAL_SET as u8,
                0u8,
                EXPR_BLOCK as u8,
                VOID_CODE,
                EXPR_BLOCK as u8,
                if matches!(WASM_STRUCT_REF.base.base.kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
                (HeapType::code(&WASM_STRUCT_REF.heap_type()) & 0x7f) as u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                GC_PREFIX as u8,
                EXPR_BR_ON_CAST_FAIL as u8,
                1u8,
                0u8,
                to_byte_value_type_code(STRUCT_REF_CODE),
                to_byte_module_type_index(type0),
                GC_PREFIX as u8,
                EXPR_STRUCT_GET as u8,
                to_byte_module_type_index(type0),
                0u8,
                EXPR_RETURN as u8,
                EXPR_END as u8,
                EXPR_BR_ON_NULL as u8,
                0u8,
                GC_PREFIX as u8,
                EXPR_REF_CAST as u8,
                to_byte_module_type_index(type1),
                GC_PREFIX as u8,
                EXPR_STRUCT_GET as u8,
                to_byte_module_type_index(type1),
                1u8,
                EXPR_RETURN as u8,
                EXPR_END as u8,
                EXPR_I32_CONST as u8,
                ((null_value & ((1 << 7) - 1)) | 0x80) as u8,
                (((null_value >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((null_value >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((null_value >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((null_value >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_END as u8,
            ] as *const [u8; 59] as *const u8,
            __size: 59,
        },
    );
    let branch_not_taken = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[WASM_STRUCT_REF.base.to_value_type()] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                ((field0_value & ((1 << 7) - 1)) | 0x80) as u8,
                (((field0_value >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((field0_value >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((field0_value >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((field0_value >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW as u8,
                to_byte_module_type_index(type0),
                EXPR_LOCAL_SET as u8,
                0u8,
                EXPR_BLOCK as u8,
                VOID_CODE,
                EXPR_BLOCK as u8,
                if matches!(WASM_STRUCT_REF.base.base.kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
                (HeapType::code(&WASM_STRUCT_REF.heap_type()) & 0x7f) as u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                GC_PREFIX as u8,
                EXPR_BR_ON_CAST_FAIL as u8,
                1u8,
                0u8,
                to_byte_value_type_code(STRUCT_REF_CODE),
                to_byte_module_type_index(type0),
                GC_PREFIX as u8,
                EXPR_STRUCT_GET as u8,
                to_byte_module_type_index(type0),
                0u8,
                EXPR_RETURN as u8,
                EXPR_END as u8,
                EXPR_BR_ON_NULL as u8,
                0u8,
                GC_PREFIX as u8,
                EXPR_REF_CAST as u8,
                to_byte_module_type_index(type1),
                GC_PREFIX as u8,
                EXPR_STRUCT_GET as u8,
                to_byte_module_type_index(type1),
                1u8,
                EXPR_RETURN as u8,
                EXPR_END as u8,
                EXPR_I32_CONST as u8,
                ((null_value & ((1 << 7) - 1)) | 0x80) as u8,
                (((null_value >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((null_value >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((null_value >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((null_value >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_END as u8,
            ] as *const [u8; 48] as *const u8,
            __size: 48,
        },
    );
    let null = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[WASM_STRUCT_REF.base.to_value_type()] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_REF_NULL as u8,
                to_byte_module_type_index(type0),
                EXPR_LOCAL_SET as u8,
                0u8,
                EXPR_BLOCK as u8,
                VOID_CODE,
                EXPR_BLOCK as u8,
                if matches!(WASM_STRUCT_REF.base.base.kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
                (HeapType::code(&WASM_STRUCT_REF.heap_type()) & 0x7f) as u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                GC_PREFIX as u8,
                EXPR_BR_ON_CAST_FAIL as u8,
                1u8,
                0u8,
                to_byte_value_type_code(STRUCT_REF_CODE),
                to_byte_module_type_index(type0),
                GC_PREFIX as u8,
                EXPR_STRUCT_GET as u8,
                to_byte_module_type_index(type0),
                0u8,
                EXPR_RETURN as u8,
                EXPR_END as u8,
                EXPR_BR_ON_NULL as u8,
                0u8,
                GC_PREFIX as u8,
                EXPR_REF_CAST as u8,
                to_byte_module_type_index(type1),
                GC_PREFIX as u8,
                EXPR_STRUCT_GET as u8,
                to_byte_module_type_index(type1),
                1u8,
                EXPR_RETURN as u8,
                EXPR_END as u8,
                EXPR_I32_CONST as u8,
                ((null_value & ((1 << 7) - 1)) | 0x80) as u8,
                (((null_value >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((null_value >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((null_value >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((null_value >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_END as u8,
            ] as *const [u8; 41] as *const u8,
            __size: 41,
        },
    );
    let unrelated_types = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[ValueType::ref_null(heaptype1)] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_I64_CONST as u8,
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
                EXPR_I32_CONST as u8,
                ((field1_value & ((1 << 7) - 1)) | 0x80) as u8,
                (((field1_value >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((field1_value >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((field1_value >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((field1_value >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW as u8,
                to_byte_module_type_index(type1),
                EXPR_LOCAL_SET as u8,
                0u8,
                EXPR_BLOCK as u8,
                VOID_CODE,
                EXPR_BLOCK as u8,
                if matches!(WASM_STRUCT_REF.base.base.kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
                (HeapType::code(&WASM_STRUCT_REF.heap_type()) & 0x7f) as u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                GC_PREFIX as u8,
                EXPR_BR_ON_CAST_FAIL as u8,
                1u8,
                0u8,
                to_byte_value_type_code(STRUCT_REF_CODE),
                to_byte_module_type_index(type0),
                GC_PREFIX as u8,
                EXPR_STRUCT_GET as u8,
                to_byte_module_type_index(type0),
                0u8,
                EXPR_RETURN as u8,
                EXPR_END as u8,
                EXPR_BR_ON_NULL as u8,
                0u8,
                GC_PREFIX as u8,
                EXPR_REF_CAST as u8,
                to_byte_module_type_index(type1),
                GC_PREFIX as u8,
                EXPR_STRUCT_GET as u8,
                to_byte_module_type_index(type1),
                1u8,
                EXPR_RETURN as u8,
                EXPR_END as u8,
                EXPR_I32_CONST as u8,
                ((null_value & ((1 << 7) - 1)) | 0x80) as u8,
                (((null_value >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((null_value >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((null_value >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((null_value >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_END as u8,
            ] as *const [u8; 59] as *const u8,
            __size: 59,
        },
    );
    let branch_taken_static = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[WASM_STRUCT_REF.base.to_value_type()] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_I64_CONST as u8,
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
                EXPR_I32_CONST as u8,
                ((field1_value & ((1 << 7) - 1)) | 0x80) as u8,
                (((field1_value >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((field1_value >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((field1_value >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((field1_value >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW as u8,
                to_byte_module_type_index(type1),
                EXPR_LOCAL_SET as u8,
                0u8,
                EXPR_BLOCK as u8,
                VOID_CODE,
                EXPR_BLOCK as u8,
                if matches!(WASM_STRUCT_REF.base.base.kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
                (HeapType::code(&WASM_STRUCT_REF.heap_type()) & 0x7f) as u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                GC_PREFIX as u8,
                EXPR_BR_ON_CAST_FAIL as u8,
                1u8,
                0u8,
                to_byte_value_type_code(STRUCT_REF_CODE),
                to_byte_module_type_index(type0),
                GC_PREFIX as u8,
                EXPR_STRUCT_GET as u8,
                to_byte_module_type_index(type0),
                0u8,
                EXPR_RETURN as u8,
                EXPR_END as u8,
                EXPR_BR_ON_NULL as u8,
                0u8,
                GC_PREFIX as u8,
                EXPR_REF_CAST as u8,
                to_byte_module_type_index(type1),
                GC_PREFIX as u8,
                EXPR_STRUCT_GET as u8,
                to_byte_module_type_index(type1),
                1u8,
                EXPR_RETURN as u8,
                EXPR_END as u8,
                EXPR_I32_CONST as u8,
                ((null_value & ((1 << 7) - 1)) | 0x80) as u8,
                (((null_value >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((null_value >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((null_value >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((null_value >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_END as u8,
            ] as *const [u8; 59] as *const u8,
            __size: 59,
        },
    );
    WasmGCTester::compile_module(tester);
    WasmGCTester::check_result(tester, branch_taken as u32, field1_value);
    WasmGCTester::check_result(tester, branch_taken_static as u32, field1_value);
    WasmGCTester::check_result(tester, branch_not_taken as u32, field0_value);
    WasmGCTester::check_result(tester, null as u32, null_value);
    WasmGCTester::check_result(tester, unrelated_types as u32, field1_value);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffBrOnCastFailTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmLiftoffBrOnCastFailTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_br_on_cast_fail(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_BR_ON_CAST_FAIL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_br_on_cast_fail_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_BR_ON_CAST_FAIL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmLiftoffBrOnCastFailTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_BrOnCastFail".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                710,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                710,
            ),
            UniquePtrWasmGCTestRunWasmLiftoffBrOnCastFailTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmLiftoffBrOnCastFailTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmLiftoffBrOnCastFailTest>::new_wasm_gc_test_run_wasm_liftoff_br_on_cast_fail_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanBrOnCastFailTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmTurbofanBrOnCastFailTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_br_on_cast_fail(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_BR_ON_CAST_FAIL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_br_on_cast_fail_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_BR_ON_CAST_FAIL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmTurbofanBrOnCastFailTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_BrOnCastFail".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                710,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                710,
            ),
            UniquePtrWasmGCTestRunWasmTurbofanBrOnCastFailTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmTurbofanBrOnCastFailTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmTurbofanBrOnCastFailTest>::new_wasm_gc_test_run_wasm_turbofan_br_on_cast_fail_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTestRunWasmLiftoffBrOnCastFailTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_LIFTOFF_BR_ON_CAST_FAIL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl WasmGCTestRunWasmTurbofanBrOnCastFailTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_TURBOFAN_BR_ON_CAST_FAIL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffBrOnCastFailTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmLiftoffBrOnCastFailTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmLiftoffBrOnCastFailTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmLiftoffBrOnCastFailTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmLiftoffBrOnCastFailTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmLiftoffBrOnCastFailTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmLiftoffBrOnCastFailTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_BR_ON_CAST_FAIL_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmLiftoffBrOnCastFailTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmLiftoffBrOnCastFailTestVtable {
        destroy: WasmGCTestRunWasmLiftoffBrOnCastFailTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmLiftoffBrOnCastFailTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmLiftoffBrOnCastFailTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanBrOnCastFailTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmTurbofanBrOnCastFailTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmTurbofanBrOnCastFailTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmTurbofanBrOnCastFailTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmTurbofanBrOnCastFailTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmTurbofanBrOnCastFailTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmTurbofanBrOnCastFailTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_BR_ON_CAST_FAIL_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmTurbofanBrOnCastFailTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmTurbofanBrOnCastFailTestVtable {
        destroy: WasmGCTestRunWasmTurbofanBrOnCastFailTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmTurbofanBrOnCastFailTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmTurbofanBrOnCastFailTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_wasm_wasm_ref_eq(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let type_ = WasmGCTester::define_struct(
        tester,
        InitializerListValueType {
            __begin: &[
                pair::<ValueType, bool>::with_u1_independent_value_type(WASM_I32, true),
                pair::<ValueType, bool>::with_u1_independent_value_type(WASM_I32, true),
            ] as *const [pair<ValueType, bool>; 2] as *const pair<ValueType, bool>,
            __size: 2,
        },
        NO_SUPER_TYPE,
        false,
    );
    let type_index = type_.ref_index();
    let ref_types: [ValueType; 1] = [ref_(type_)];
    let ref_null_type = ref_null(type_);
    let local_index: u8 = 0;
    // true
    // false
    // false
    // true
    let func = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[ref_null_type] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (55 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((55i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((55i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((55i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((55i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (66 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((66i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((66i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((66i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((66i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW as u8,
                to_byte_module_type_index(type_index),
                EXPR_LOCAL_SET as u8,
                local_index,
                EXPR_LOCAL_GET as u8,
                local_index,
                EXPR_LOCAL_GET as u8,
                local_index,
                EXPR_REF_EQ as u8,
                EXPR_I32_CONST as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_SHL as u8,
                EXPR_LOCAL_GET as u8,
                local_index,
                EXPR_I32_CONST as u8,
                (55 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((55i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((55i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((55i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((55i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (66 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((66i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((66i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((66i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((66i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW as u8,
                to_byte_module_type_index(type_index),
                EXPR_REF_EQ as u8,
                EXPR_I32_CONST as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_SHL as u8,
                EXPR_LOCAL_GET as u8,
                local_index,
                EXPR_REF_NULL as u8,
                to_byte_module_type_index(type_index),
                EXPR_REF_EQ as u8,
                EXPR_I32_CONST as u8,
                (2 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((2i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((2i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_SHL as u8,
                EXPR_REF_NULL as u8,
                to_byte_module_type_index(type_index),
                EXPR_REF_NULL as u8,
                to_byte_module_type_index(type_index),
                EXPR_REF_EQ as u8,
                EXPR_I32_CONST as u8,
                (3 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((3i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((3i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((3i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((3i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_SHL as u8,
                EXPR_I32_ADD as u8,
                EXPR_I32_ADD as u8,
                EXPR_I32_ADD as u8,
                EXPR_END as u8,
            ] as *const [u8; 82] as *const u8,
            __size: 82,
        },
    );
    WasmGCTester::compile_module(tester);
    WasmGCTester::check_result(tester, func as u32, 9);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffWasmRefEqTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmLiftoffWasmRefEqTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_ref_eq(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_REF_EQ_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_wasm_ref_eq_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_REF_EQ_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmLiftoffWasmRefEqTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_WasmRefEq".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                779,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                779,
            ),
            UniquePtrWasmGCTestRunWasmLiftoffWasmRefEqTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmLiftoffWasmRefEqTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmLiftoffWasmRefEqTest>::new_wasm_gc_test_run_wasm_liftoff_wasm_ref_eq_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanWasmRefEqTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmTurbofanWasmRefEqTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_ref_eq(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_REF_EQ_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_wasm_ref_eq_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_REF_EQ_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmTurbofanWasmRefEqTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_WasmRefEq".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                779,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                779,
            ),
            UniquePtrWasmGCTestRunWasmTurbofanWasmRefEqTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmTurbofanWasmRefEqTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmTurbofanWasmRefEqTest>::new_wasm_gc_test_run_wasm_turbofan_wasm_ref_eq_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTestRunWasmLiftoffWasmRefEqTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_REF_EQ_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl WasmGCTestRunWasmTurbofanWasmRefEqTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_REF_EQ_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffWasmRefEqTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmRefEqTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmRefEqTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmRefEqTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmRefEqTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmRefEqTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmRefEqTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_REF_EQ_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmLiftoffWasmRefEqTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmLiftoffWasmRefEqTestVtable {
        destroy: WasmGCTestRunWasmLiftoffWasmRefEqTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmLiftoffWasmRefEqTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmLiftoffWasmRefEqTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanWasmRefEqTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmRefEqTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmRefEqTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmRefEqTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmRefEqTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmRefEqTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmRefEqTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_REF_EQ_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmTurbofanWasmRefEqTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmTurbofanWasmRefEqTestVtable {
        destroy: WasmGCTestRunWasmTurbofanWasmRefEqTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmTurbofanWasmRefEqTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmTurbofanWasmRefEqTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_wasm_wasm_packed_struct_u(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let type_ = WasmGCTester::define_struct(
        tester,
        InitializerListValueType {
            __begin: &[
                pair::<ValueType, bool>::with_u1_independent_value_type(WASM_I8, true),
                pair::<ValueType, bool>::with_u1_independent_value_type(WASM_I16, true),
                pair::<ValueType, bool>::with_u1_independent_value_type(WASM_I32, true),
            ] as *const [pair<ValueType, bool>; 3] as *const pair<ValueType, bool>,
            __size: 3,
        },
        NO_SUPER_TYPE,
        false,
    );
    let type_index = type_.ref_index();
    let struct_type = ref_null(type_);
    let local_index: u8 = 0;
    let expected_output_0: i32 = 0x1234;
    let expected_output_1: i32 = -1;
    let f0 = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[struct_type] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                ((expected_output_0 & ((1 << 7) - 1)) | 0x80) as u8,
                (((expected_output_0 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((expected_output_0 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((expected_output_0 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((expected_output_0 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                ((expected_output_1 & ((1 << 7) - 1)) | 0x80) as u8,
                (((expected_output_1 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((expected_output_1 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((expected_output_1 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((expected_output_1 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (120 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0x12345678i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0x12345678i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0x12345678i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0x12345678i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW as u8,
                to_byte_module_type_index(type_index),
                EXPR_LOCAL_SET as u8,
                local_index,
                EXPR_LOCAL_GET as u8,
                local_index,
                GC_PREFIX as u8,
                EXPR_STRUCT_GET_U as u8,
                to_byte_module_type_index(type_index),
                0u8,
                EXPR_END as u8,
            ] as *const [u8; 30] as *const u8,
            __size: 30,
        },
    );
    let f1 = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[struct_type] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                ((expected_output_0 & ((1 << 7) - 1)) | 0x80) as u8,
                (((expected_output_0 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((expected_output_0 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((expected_output_0 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((expected_output_0 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                ((expected_output_1 & ((1 << 7) - 1)) | 0x80) as u8,
                (((expected_output_1 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((expected_output_1 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((expected_output_1 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((expected_output_1 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (120 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0x12345678i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0x12345678i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0x12345678i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0x12345678i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW as u8,
                to_byte_module_type_index(type_index),
                EXPR_LOCAL_SET as u8,
                local_index,
                EXPR_LOCAL_GET as u8,
                local_index,
                GC_PREFIX as u8,
                EXPR_STRUCT_GET_U as u8,
                to_byte_module_type_index(type_index),
                1u8,
                EXPR_END as u8,
            ] as *const [u8; 30] as *const u8,
            __size: 30,
        },
    );
    WasmGCTester::compile_module(tester);
    WasmGCTester::check_result(tester, f0 as u32, expected_output_0 as u8 as i32);
    WasmGCTester::check_result(tester, f1 as u32, expected_output_1 as u16 as i32);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffWasmPackedStructUTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmLiftoffWasmPackedStructUTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_packed_struct_u(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_PACKED_STRUCT_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_wasm_packed_struct_u_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_PACKED_STRUCT_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmLiftoffWasmPackedStructUTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_WasmPackedStructU".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                817,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                817,
            ),
            UniquePtrWasmGCTestRunWasmLiftoffWasmPackedStructUTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmLiftoffWasmPackedStructUTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmLiftoffWasmPackedStructUTest>::new_wasm_gc_test_run_wasm_liftoff_wasm_packed_struct_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanWasmPackedStructUTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmTurbofanWasmPackedStructUTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_packed_struct_u(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_PACKED_STRUCT_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_wasm_packed_struct_u_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_PACKED_STRUCT_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmTurbofanWasmPackedStructUTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_WasmPackedStructU".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                817,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                817,
            ),
            UniquePtrWasmGCTestRunWasmTurbofanWasmPackedStructUTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmTurbofanWasmPackedStructUTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmTurbofanWasmPackedStructUTest>::new_wasm_gc_test_run_wasm_turbofan_wasm_packed_struct_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTestRunWasmLiftoffWasmPackedStructUTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_PACKED_STRUCT_U_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl WasmGCTestRunWasmTurbofanWasmPackedStructUTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_PACKED_STRUCT_U_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffWasmPackedStructUTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmPackedStructUTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmPackedStructUTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmPackedStructUTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmPackedStructUTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmPackedStructUTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmPackedStructUTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_PACKED_STRUCT_U_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmLiftoffWasmPackedStructUTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmLiftoffWasmPackedStructUTestVtable {
        destroy: WasmGCTestRunWasmLiftoffWasmPackedStructUTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmLiftoffWasmPackedStructUTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmLiftoffWasmPackedStructUTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanWasmPackedStructUTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmPackedStructUTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmPackedStructUTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmPackedStructUTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmPackedStructUTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmPackedStructUTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmPackedStructUTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_PACKED_STRUCT_U_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmTurbofanWasmPackedStructUTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmTurbofanWasmPackedStructUTestVtable {
        destroy: WasmGCTestRunWasmTurbofanWasmPackedStructUTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmTurbofanWasmPackedStructUTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmTurbofanWasmPackedStructUTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_wasm_wasm_packed_struct_s(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let type_ = WasmGCTester::define_struct(
        tester,
        InitializerListValueType {
            __begin: &[
                pair::<ValueType, bool>::with_u1_independent_value_type(WASM_I8, true),
                pair::<ValueType, bool>::with_u1_independent_value_type(WASM_I16, true),
                pair::<ValueType, bool>::with_u1_independent_value_type(WASM_I32, true),
            ] as *const [pair<ValueType, bool>; 3] as *const pair<ValueType, bool>,
            __size: 3,
        },
        NO_SUPER_TYPE,
        false,
    );
    let type_index = type_.ref_index();
    let struct_type = ref_null(type_);
    let local_index: u8 = 0;
    let expected_output_0: i32 = 0x80;
    let expected_output_1: i32 = 42;
    let f0 = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[struct_type] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                ((expected_output_0 & ((1 << 7) - 1)) | 0x80) as u8,
                (((expected_output_0 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((expected_output_0 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((expected_output_0 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((expected_output_0 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                ((expected_output_1 & ((1 << 7) - 1)) | 0x80) as u8,
                (((expected_output_1 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((expected_output_1 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((expected_output_1 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((expected_output_1 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW as u8,
                to_byte_module_type_index(type_index),
                EXPR_LOCAL_SET as u8,
                local_index,
                EXPR_LOCAL_GET as u8,
                local_index,
                GC_PREFIX as u8,
                EXPR_STRUCT_GET_S as u8,
                to_byte_module_type_index(type_index),
                0u8,
                EXPR_END as u8,
            ] as *const [u8; 30] as *const u8,
            __size: 30,
        },
    );
    let f1 = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[struct_type] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (0x80 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0x80i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0x80i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0x80i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0x80i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                ((expected_output_1 & ((1 << 7) - 1)) | 0x80) as u8,
                (((expected_output_1 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((expected_output_1 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((expected_output_1 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((expected_output_1 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW as u8,
                to_byte_module_type_index(type_index),
                EXPR_LOCAL_SET as u8,
                local_index,
                EXPR_LOCAL_GET as u8,
                local_index,
                GC_PREFIX as u8,
                EXPR_STRUCT_GET_S as u8,
                to_byte_module_type_index(type_index),
                1u8,
                EXPR_END as u8,
            ] as *const [u8; 30] as *const u8,
            __size: 30,
        },
    );
    WasmGCTester::compile_module(tester);
    WasmGCTester::check_result(tester, f0 as u32, expected_output_0 as i8 as i32);
    WasmGCTester::check_result(tester, f1 as u32, expected_output_1 as i16 as i32);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffWasmPackedStructSTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmLiftoffWasmPackedStructSTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_packed_struct_s(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_PACKED_STRUCT_S_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_wasm_packed_struct_s_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_PACKED_STRUCT_S_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmLiftoffWasmPackedStructSTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_WasmPackedStructS".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                853,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                853,
            ),
            UniquePtrWasmGCTestRunWasmLiftoffWasmPackedStructSTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmLiftoffWasmPackedStructSTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmLiftoffWasmPackedStructSTest>::new_wasm_gc_test_run_wasm_liftoff_wasm_packed_struct_s_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanWasmPackedStructSTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmTurbofanWasmPackedStructSTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_packed_struct_s(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_PACKED_STRUCT_S_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_wasm_packed_struct_s_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_PACKED_STRUCT_S_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmTurbofanWasmPackedStructSTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_WasmPackedStructS".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                853,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                853,
            ),
            UniquePtrWasmGCTestRunWasmTurbofanWasmPackedStructSTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmTurbofanWasmPackedStructSTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmTurbofanWasmPackedStructSTest>::new_wasm_gc_test_run_wasm_turbofan_wasm_packed_struct_s_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTestRunWasmLiftoffWasmPackedStructSTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_PACKED_STRUCT_S_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl WasmGCTestRunWasmTurbofanWasmPackedStructSTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_PACKED_STRUCT_S_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffWasmPackedStructSTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmPackedStructSTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmPackedStructSTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmPackedStructSTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmPackedStructSTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmPackedStructSTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmPackedStructSTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_PACKED_STRUCT_S_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmLiftoffWasmPackedStructSTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmLiftoffWasmPackedStructSTestVtable {
        destroy: WasmGCTestRunWasmLiftoffWasmPackedStructSTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmLiftoffWasmPackedStructSTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmLiftoffWasmPackedStructSTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanWasmPackedStructSTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmPackedStructSTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmPackedStructSTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmPackedStructSTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmPackedStructSTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmPackedStructSTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmPackedStructSTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_PACKED_STRUCT_S_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmTurbofanWasmPackedStructSTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmTurbofanWasmPackedStructSTestVtable {
        destroy: WasmGCTestRunWasmTurbofanWasmPackedStructSTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmTurbofanWasmPackedStructSTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmTurbofanWasmPackedStructSTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_wasm_wasm_basic_array(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    if !WasmGCTester::has_simd_support(tester, execution_tier) {
        return;
    }
    let type_ = WasmGCTester::define_array(tester, WASM_I32.to_value_type(), true, NO_SUPER_TYPE, false);
    let type_index = type_.ref_index();
    let fp_type = WasmGCTester::define_array(tester, WASM_F64.to_value_type(), true, NO_SUPER_TYPE, false);
    let fp_type_index = fp_type.ref_index();
    let immut_type = WasmGCTester::define_array(tester, WASM_I32.to_value_type(), false, NO_SUPER_TYPE, false);
    let immut_type_index = immut_type.ref_index();
    let mut ref_types: [ValueType; 1] = [ref_(type_)];
    let mut sig_q_v = Signature::<ValueType>::new(1, 0, &raw mut ref_types as *const ValueType);
    let ref_null_type = ref_null(type_);
    // f: a = [12, 12, 12]; a[1] = 42; return a[arg0]
    let local_index: u8 = 1;
    let get_elem = WasmGCTester::define_function(
        tester,
        TestSignatures::i_i(),
        initializer_list::<ValueType> {
            __begin: &[ref_null_type] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (12 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((12i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((12i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((12i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((12i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (3 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((3i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((3i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((3i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((3i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_NEW as u8,
                to_byte_module_type_index(type_index),
                EXPR_LOCAL_SET as u8,
                local_index,
                EXPR_LOCAL_GET as u8,
                local_index,
                EXPR_I32_CONST as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_SET as u8,
                to_byte_module_type_index(type_index),
                EXPR_LOCAL_GET as u8,
                local_index,
                EXPR_LOCAL_GET as u8,
                0u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_GET as u8,
                to_byte_module_type_index(type_index),
                EXPR_END as u8,
            ] as *const [u8; 42] as *const u8,
            __size: 42,
        },
    );
    // Reads and returns an array's length.
    let get_length = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_NEW as u8,
                to_byte_module_type_index(type_index),
                GC_PREFIX as u8,
                EXPR_ARRAY_LEN as u8,
                EXPR_END as u8,
            ] as *const [u8; 18] as *const u8,
            __size: 18,
        },
    );
    // Create an array of length 2, initialized to [42, 42].
    let allocate = WasmGCTester::define_function(
        tester,
        &raw mut sig_q_v,
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (2 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((2i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((2i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_NEW as u8,
                to_byte_module_type_index(type_index),
                EXPR_END as u8,
            ] as *const [u8; 16] as *const u8,
            __size: 16,
        },
    );
    let allocate_static = WasmGCTester::define_function(
        tester,
        &raw mut sig_q_v,
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (2 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((2i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((2i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_NEW_DEFAULT as u8,
                to_byte_module_type_index(type_index),
                EXPR_DROP as u8,
                EXPR_I32_CONST as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (2 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((2i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((2i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_NEW as u8,
                to_byte_module_type_index(type_index),
                EXPR_END as u8,
            ] as *const [u8; 26] as *const u8,
            __size: 26,
        },
    );
    let init = WasmGCTester::define_function(
        tester,
        &raw mut sig_q_v,
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (20 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((20i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((20i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((20i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((20i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (30 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((30i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((30i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((30i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((30i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_NEW_FIXED as u8,
                to_byte_module_type_index(type_index),
                3u8,
                EXPR_END as u8,
            ] as *const [u8; 23] as *const u8,
            __size: 23,
        },
    );
    let immutable = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (43 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((43i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((43i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((43i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((43i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_NEW_FIXED as u8,
                to_byte_module_type_index(immut_type_index),
                2u8,
                EXPR_I32_CONST as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_GET as u8,
                to_byte_module_type_index(immut_type_index),
                EXPR_END as u8,
            ] as *const [u8; 26] as *const u8,
            __size: 26,
        },
    );
    let long_length: u32 = 1 << 16;
    let allocate_large = WasmGCTester::define_function(
        tester,
        &raw mut sig_q_v,
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                ((long_length & (1u32 << 7).wrapping_sub(1)) | 0x80) as u8,
                (((long_length as i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((long_length as i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((long_length as i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((long_length as i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_NEW_DEFAULT as u8,
                to_byte_module_type_index(type_index),
                EXPR_END as u8,
            ] as *const [u8; 10] as *const u8,
            __size: 10,
        },
    );
    let array_type =
        ArrayType::new(WASM_I32.to_value_type(), true, StrongAlias::<SharedFlagTag, bool>::from_move(false));
    let too_long = WasmArray::max_length(&raw const array_type).wrapping_add(1) as u32;
    let allocate_too_large = WasmGCTester::define_function(
        tester,
        &raw mut sig_q_v,
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                ((too_long & (1u32 << 7).wrapping_sub(1)) | 0x80) as u8,
                (((too_long as i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((too_long as i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((too_long as i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((too_long as i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_NEW_DEFAULT as u8,
                to_byte_module_type_index(type_index),
                EXPR_END as u8,
            ] as *const [u8; 10] as *const u8,
            __size: 10,
        },
    );
    // Tests that fp arrays work properly.
    // f: a = [10.0, 10.0, 10.0]; a[1] = 42.42; return static_cast<int64>(a[1]);
    let result_value: f64 = 42.42;
    let test_fp_array = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[ref_null(fp_type)] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_F64_CONST as u8,
                bit_cast::<f64, usize>(&10.0) as u8,
                (bit_cast::<f64, usize>(&10.0) >> 8) as u8,
                (bit_cast::<f64, usize>(&10.0) >> 16) as u8,
                (bit_cast::<f64, usize>(&10.0) >> 24) as u8,
                (bit_cast::<f64, usize>(&10.0) >> 32) as u8,
                (bit_cast::<f64, usize>(&10.0) >> 40) as u8,
                (bit_cast::<f64, usize>(&10.0) >> 48) as u8,
                (bit_cast::<f64, usize>(&10.0) >> 56) as u8,
                EXPR_I32_CONST as u8,
                (3 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((3i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((3i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((3i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((3i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_NEW as u8,
                to_byte_module_type_index(fp_type_index),
                EXPR_LOCAL_SET as u8,
                0u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                EXPR_I32_CONST as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_F64_CONST as u8,
                bit_cast::<f64, usize>(&{ result_value }) as u8,
                (bit_cast::<f64, usize>(&{ result_value }) >> 8) as u8,
                (bit_cast::<f64, usize>(&{ result_value }) >> 16) as u8,
                (bit_cast::<f64, usize>(&{ result_value }) >> 24) as u8,
                (bit_cast::<f64, usize>(&{ result_value }) >> 32) as u8,
                (bit_cast::<f64, usize>(&{ result_value }) >> 40) as u8,
                (bit_cast::<f64, usize>(&{ result_value }) >> 48) as u8,
                (bit_cast::<f64, usize>(&{ result_value }) >> 56) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_SET as u8,
                to_byte_module_type_index(fp_type_index),
                EXPR_LOCAL_GET as u8,
                0u8,
                EXPR_I32_CONST as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_GET as u8,
                to_byte_module_type_index(fp_type_index),
                EXPR_I32_S_CONVERT_F64 as u8,
                EXPR_END as u8,
            ] as *const [u8; 53] as *const u8,
            __size: 53,
        },
    );
    WasmGCTester::compile_module(tester);
    WasmGCTester::check_result_with_arg(tester, get_elem as u32, 12, 0);
    WasmGCTester::check_result_with_arg(tester, get_elem as u32, 42, 1);
    WasmGCTester::check_result_with_arg(tester, get_elem as u32, 12, 2);
    WasmGCTester::check_has_thrown_i32(tester, get_elem as u32, 3, rt::EMPTY.as_ptr());
    WasmGCTester::check_has_thrown_i32(tester, get_elem as u32, -1, rt::EMPTY.as_ptr());
    WasmGCTester::check_result(tester, get_length as u32, 42);
    WasmGCTester::check_result(tester, immutable as u32, 42);
    WasmGCTester::check_result(tester, test_fp_array as u32, rt::f64_to_i32(result_value));
    let mut h_result = WasmGCTester::get_result_object(tester, allocate as u32).to_handle_checked();
    check!(is_wasm_array(h_result.deref_object()), c"IsWasmArray(*h_result)");
    let _cmp = cmp_eq_impl_i32_2(
        2,
        WasmArray::length(
            cast::<DirectHandle<Object>, DirectHandle<WasmArray>, WasmArray, Object>(h_result).arrow().arrow().arrow(),
        ),
    );
    rt::check!(_cmp, v8_fatal, c"2 == Cast<WasmArray>(h_result)->length()");
    h_result = WasmGCTester::get_result_object(tester, allocate_static as u32).to_handle_checked();
    check!(is_wasm_array(h_result.deref_object()), c"IsWasmArray(*h_result)");
    let _cmp = cmp_eq_impl_i32_2(
        2,
        WasmArray::length(
            cast::<DirectHandle<Object>, DirectHandle<WasmArray>, WasmArray, Object>(h_result).arrow().arrow().arrow(),
        ),
    );
    rt::check!(_cmp, v8_fatal, c"2 == Cast<WasmArray>(h_result)->length()");
    let init_result = WasmGCTester::get_result_object(tester, init as u32).to_handle_checked();
    check!(is_wasm_array(init_result.deref_object()), c"IsWasmArray(*init_result)");
    let _cmp = cmp_eq_impl_i32_2(
        3,
        WasmArray::length(
            cast::<DirectHandle<Object>, DirectHandle<WasmArray>, WasmArray, Object>(init_result)
                .arrow()
                .arrow()
                .arrow(),
        ),
    );
    rt::check!(_cmp, v8_fatal, c"3 == Cast<WasmArray>(init_result)->length()");
    check_eq!(
        10,
        WasmValue::to_i32(&WasmArray::get_element(
            cast::<DirectHandle<Object>, DirectHandle<WasmArray>, WasmArray, Object>(init_result)
                .arrow()
                .arrow()
                .arrow(),
            0
        )),
        c"10 == Cast<WasmArray>(init_result)->GetElement(0).to_i32()"
    );
    check_eq!(
        20,
        WasmValue::to_i32(&WasmArray::get_element(
            cast::<DirectHandle<Object>, DirectHandle<WasmArray>, WasmArray, Object>(init_result)
                .arrow()
                .arrow()
                .arrow(),
            1
        )),
        c"20 == Cast<WasmArray>(init_result)->GetElement(1).to_i32()"
    );
    check_eq!(
        30,
        WasmValue::to_i32(&WasmArray::get_element(
            cast::<DirectHandle<Object>, DirectHandle<WasmArray>, WasmArray, Object>(init_result)
                .arrow()
                .arrow()
                .arrow(),
            2
        )),
        c"30 == Cast<WasmArray>(init_result)->GetElement(2).to_i32()"
    );
    let maybe_large_result = WasmGCTester::get_result_object(tester, allocate_large as u32);
    let large_result = maybe_large_result.to_handle_checked();
    check!(is_wasm_array(large_result.deref_object()), c"IsWasmArray(*large_result)");
    check!(
        HeapObject::size(
            cast::<DirectHandle<Object>, DirectHandle<WasmArray>, WasmArray, Object>(large_result)
                .arrow()
                .arrow()
                .arrow() as *const HeapObject
        ) > MAX_REGULAR_HEAP_OBJECT_SIZE,
        c"Cast<WasmArray>(large_result)->Size() > kMaxRegularHeapObjectSize"
    );
    WasmGCTester::check_has_thrown(tester, allocate_too_large as u32, c"requested new array is too large".as_ptr());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffWasmBasicArrayTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmLiftoffWasmBasicArrayTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_basic_array(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_BASIC_ARRAY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_wasm_basic_array_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_BASIC_ARRAY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmLiftoffWasmBasicArrayTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_WasmBasicArray".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                889,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                889,
            ),
            UniquePtrWasmGCTestRunWasmLiftoffWasmBasicArrayTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmLiftoffWasmBasicArrayTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmLiftoffWasmBasicArrayTest>::new_wasm_gc_test_run_wasm_liftoff_wasm_basic_array_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanWasmBasicArrayTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmTurbofanWasmBasicArrayTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_basic_array(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_BASIC_ARRAY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_wasm_basic_array_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_BASIC_ARRAY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmTurbofanWasmBasicArrayTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_WasmBasicArray".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                889,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                889,
            ),
            UniquePtrWasmGCTestRunWasmTurbofanWasmBasicArrayTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmTurbofanWasmBasicArrayTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmTurbofanWasmBasicArrayTest>::new_wasm_gc_test_run_wasm_turbofan_wasm_basic_array_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTestRunWasmLiftoffWasmBasicArrayTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_BASIC_ARRAY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl WasmGCTestRunWasmTurbofanWasmBasicArrayTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_BASIC_ARRAY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffWasmBasicArrayTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmBasicArrayTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmBasicArrayTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmBasicArrayTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmBasicArrayTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmBasicArrayTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmBasicArrayTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_BASIC_ARRAY_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmLiftoffWasmBasicArrayTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmLiftoffWasmBasicArrayTestVtable {
        destroy: WasmGCTestRunWasmLiftoffWasmBasicArrayTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmLiftoffWasmBasicArrayTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmLiftoffWasmBasicArrayTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanWasmBasicArrayTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmBasicArrayTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmBasicArrayTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmBasicArrayTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmBasicArrayTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmBasicArrayTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmBasicArrayTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_BASIC_ARRAY_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmTurbofanWasmBasicArrayTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmTurbofanWasmBasicArrayTestVtable {
        destroy: WasmGCTestRunWasmTurbofanWasmBasicArrayTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmTurbofanWasmBasicArrayTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmTurbofanWasmBasicArrayTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_wasm_wasm_packed_array_u(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let array = WasmGCTester::define_array(tester, WASM_I8.to_value_type(), true, NO_SUPER_TYPE, false);
    let array_index = array.ref_index();
    let array_type = ref_null(array);
    let param_index: u8 = 0;
    let local_index: u8 = 1;
    let expected_output_3: i32 = 258;
    let f = WasmGCTester::define_function(
        tester,
        TestSignatures::i_i(),
        initializer_list::<ValueType> {
            __begin: &[array_type] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (4 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((4i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((4i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((4i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((4i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_NEW as u8,
                to_byte_module_type_index(array_index),
                EXPR_LOCAL_SET as u8,
                local_index,
                EXPR_LOCAL_GET as u8,
                local_index,
                EXPR_I32_CONST as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_SET as u8,
                to_byte_module_type_index(array_index),
                EXPR_LOCAL_GET as u8,
                local_index,
                EXPR_I32_CONST as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_SET as u8,
                to_byte_module_type_index(array_index),
                EXPR_LOCAL_GET as u8,
                local_index,
                EXPR_I32_CONST as u8,
                (2 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((2i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((2i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (200 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((200i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((200i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((200i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((200i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_SET as u8,
                to_byte_module_type_index(array_index),
                EXPR_LOCAL_GET as u8,
                local_index,
                EXPR_I32_CONST as u8,
                (3 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((3i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((3i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((3i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((3i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                ((expected_output_3 & ((1 << 7) - 1)) | 0x80) as u8,
                (((expected_output_3 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((expected_output_3 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((expected_output_3 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((expected_output_3 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_SET as u8,
                to_byte_module_type_index(array_index),
                EXPR_LOCAL_GET as u8,
                local_index,
                EXPR_LOCAL_GET as u8,
                param_index,
                GC_PREFIX as u8,
                EXPR_ARRAY_GET_U as u8,
                to_byte_module_type_index(array_index),
                EXPR_END as u8,
            ] as *const [u8; 93] as *const u8,
            __size: 93,
        },
    );
    WasmGCTester::compile_module(tester);
    WasmGCTester::check_result_with_arg(tester, f as u32, 1, 0);
    WasmGCTester::check_result_with_arg(tester, f as u32, 10, 1);
    WasmGCTester::check_result_with_arg(tester, f as u32, 200, 2);
    // Only the 2 lsb's of 258 should be stored in the array.
    WasmGCTester::check_result_with_arg(tester, f as u32, expected_output_3 as u8 as i32, 3);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffWasmPackedArrayUTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmLiftoffWasmPackedArrayUTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_packed_array_u(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_PACKED_ARRAY_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_wasm_packed_array_u_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_PACKED_ARRAY_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmLiftoffWasmPackedArrayUTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_WasmPackedArrayU".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1006,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1006,
            ),
            UniquePtrWasmGCTestRunWasmLiftoffWasmPackedArrayUTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmLiftoffWasmPackedArrayUTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmLiftoffWasmPackedArrayUTest>::new_wasm_gc_test_run_wasm_liftoff_wasm_packed_array_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanWasmPackedArrayUTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmTurbofanWasmPackedArrayUTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_packed_array_u(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_PACKED_ARRAY_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_wasm_packed_array_u_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_PACKED_ARRAY_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmTurbofanWasmPackedArrayUTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_WasmPackedArrayU".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1006,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1006,
            ),
            UniquePtrWasmGCTestRunWasmTurbofanWasmPackedArrayUTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmTurbofanWasmPackedArrayUTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmTurbofanWasmPackedArrayUTest>::new_wasm_gc_test_run_wasm_turbofan_wasm_packed_array_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTestRunWasmLiftoffWasmPackedArrayUTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_PACKED_ARRAY_U_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl WasmGCTestRunWasmTurbofanWasmPackedArrayUTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_PACKED_ARRAY_U_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffWasmPackedArrayUTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmPackedArrayUTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmPackedArrayUTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmPackedArrayUTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmPackedArrayUTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmPackedArrayUTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmPackedArrayUTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_PACKED_ARRAY_U_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmLiftoffWasmPackedArrayUTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmLiftoffWasmPackedArrayUTestVtable {
        destroy: WasmGCTestRunWasmLiftoffWasmPackedArrayUTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmLiftoffWasmPackedArrayUTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmLiftoffWasmPackedArrayUTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanWasmPackedArrayUTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmPackedArrayUTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmPackedArrayUTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmPackedArrayUTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmPackedArrayUTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmPackedArrayUTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmPackedArrayUTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_PACKED_ARRAY_U_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmTurbofanWasmPackedArrayUTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmTurbofanWasmPackedArrayUTestVtable {
        destroy: WasmGCTestRunWasmTurbofanWasmPackedArrayUTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmTurbofanWasmPackedArrayUTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmTurbofanWasmPackedArrayUTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_wasm_wasm_packed_array_s(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let array = WasmGCTester::define_array(tester, WASM_I16.to_value_type(), true, NO_SUPER_TYPE, false);
    let array_index = array.ref_index();
    let array_type = ref_null(array);
    let array_elements: [i32; 4] = [0x12345678, 10, 0xFEDC, 0xFF1234];
    let param_index: u8 = 0;
    let local_index: u8 = 1;
    let f = WasmGCTester::define_function(
        tester,
        TestSignatures::i_i(),
        initializer_list::<ValueType> {
            __begin: &[array_type] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                ((array_elements[0] & ((1 << 7) - 1)) | 0x80) as u8,
                (((array_elements[0] >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((array_elements[0] >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((array_elements[0] >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((array_elements[0] >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (4 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((4i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((4i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((4i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((4i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_NEW as u8,
                to_byte_module_type_index(array_index),
                EXPR_LOCAL_SET as u8,
                local_index,
                EXPR_LOCAL_GET as u8,
                local_index,
                EXPR_I32_CONST as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                ((array_elements[1] & ((1 << 7) - 1)) | 0x80) as u8,
                (((array_elements[1] >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((array_elements[1] >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((array_elements[1] >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((array_elements[1] >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_SET as u8,
                to_byte_module_type_index(array_index),
                EXPR_LOCAL_GET as u8,
                local_index,
                EXPR_I32_CONST as u8,
                (2 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((2i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((2i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                ((array_elements[2] & ((1 << 7) - 1)) | 0x80) as u8,
                (((array_elements[2] >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((array_elements[2] >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((array_elements[2] >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((array_elements[2] >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_SET as u8,
                to_byte_module_type_index(array_index),
                EXPR_LOCAL_GET as u8,
                local_index,
                EXPR_I32_CONST as u8,
                (3 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((3i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((3i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((3i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((3i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                ((array_elements[3] & ((1 << 7) - 1)) | 0x80) as u8,
                (((array_elements[3] >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((array_elements[3] >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((array_elements[3] >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((array_elements[3] >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_SET as u8,
                to_byte_module_type_index(array_index),
                EXPR_LOCAL_GET as u8,
                local_index,
                EXPR_LOCAL_GET as u8,
                param_index,
                GC_PREFIX as u8,
                EXPR_ARRAY_GET_S as u8,
                to_byte_module_type_index(array_index),
                EXPR_END as u8,
            ] as *const [u8; 76] as *const u8,
            __size: 76,
        },
    );
    WasmGCTester::compile_module(tester);
    // Exactly the 2 lsb's should be stored by array.new.
    WasmGCTester::check_result_with_arg(tester, f as u32, array_elements[0] as i16 as i32, 0);
    WasmGCTester::check_result_with_arg(tester, f as u32, array_elements[1] as i16 as i32, 1);
    // Sign should be extended.
    WasmGCTester::check_result_with_arg(tester, f as u32, array_elements[2] as i16 as i32, 2);
    // Exactly the 2 lsb's should be stored by array.set.
    WasmGCTester::check_result_with_arg(tester, f as u32, array_elements[3] as i16 as i32, 3);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffWasmPackedArraySTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmLiftoffWasmPackedArraySTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_packed_array_s(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_PACKED_ARRAY_S_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_wasm_packed_array_s_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_PACKED_ARRAY_S_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmLiftoffWasmPackedArraySTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_WasmPackedArrayS".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1041,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1041,
            ),
            UniquePtrWasmGCTestRunWasmLiftoffWasmPackedArraySTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmLiftoffWasmPackedArraySTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmLiftoffWasmPackedArraySTest>::new_wasm_gc_test_run_wasm_liftoff_wasm_packed_array_s_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanWasmPackedArraySTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmTurbofanWasmPackedArraySTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_packed_array_s(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_PACKED_ARRAY_S_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_wasm_packed_array_s_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_PACKED_ARRAY_S_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmTurbofanWasmPackedArraySTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_WasmPackedArrayS".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1041,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1041,
            ),
            UniquePtrWasmGCTestRunWasmTurbofanWasmPackedArraySTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmTurbofanWasmPackedArraySTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmTurbofanWasmPackedArraySTest>::new_wasm_gc_test_run_wasm_turbofan_wasm_packed_array_s_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTestRunWasmLiftoffWasmPackedArraySTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_PACKED_ARRAY_S_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl WasmGCTestRunWasmTurbofanWasmPackedArraySTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_PACKED_ARRAY_S_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffWasmPackedArraySTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmPackedArraySTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmPackedArraySTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmPackedArraySTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmPackedArraySTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmPackedArraySTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmPackedArraySTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_PACKED_ARRAY_S_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmLiftoffWasmPackedArraySTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmLiftoffWasmPackedArraySTestVtable {
        destroy: WasmGCTestRunWasmLiftoffWasmPackedArraySTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmLiftoffWasmPackedArraySTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmLiftoffWasmPackedArraySTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanWasmPackedArraySTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmPackedArraySTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmPackedArraySTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmPackedArraySTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmPackedArraySTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmPackedArraySTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmPackedArraySTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_PACKED_ARRAY_S_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmTurbofanWasmPackedArraySTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmTurbofanWasmPackedArraySTestVtable {
        destroy: WasmGCTestRunWasmTurbofanWasmPackedArraySTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmTurbofanWasmPackedArraySTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmTurbofanWasmPackedArraySTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_wasm_wasm_array_copy(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let array32 = WasmGCTester::define_array(tester, WASM_I32.to_value_type(), true, NO_SUPER_TYPE, false);
    let array32_index = array32.ref_index();
    let array16 = WasmGCTester::define_array(tester, WASM_I16.to_value_type(), true, NO_SUPER_TYPE, false);
    let array16_index = array16.ref_index();
    let arrayref = WasmGCTester::define_array(tester, ref_null(array32), true, NO_SUPER_TYPE, false);
    let arrayref_index = arrayref.ref_index();
    // Copies i32 ranges: local1[0..3] to local2[6..9].
    let copy_i32 = WasmGCTester::define_function(
        tester,
        TestSignatures::i_i(),
        initializer_list::<ValueType> {
            __begin: &[ref_null(array32), ref_null(array32)] as *const [ValueType; 2] as *const ValueType,
            __size: 2,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_NEW_DEFAULT as u8,
                to_byte_module_type_index(array32_index),
                EXPR_LOCAL_SET as u8,
                1u8,
                EXPR_LOCAL_GET as u8,
                1u8,
                EXPR_I32_CONST as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_SET as u8,
                to_byte_module_type_index(array32_index),
                EXPR_LOCAL_GET as u8,
                1u8,
                EXPR_I32_CONST as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_SET as u8,
                to_byte_module_type_index(array32_index),
                EXPR_LOCAL_GET as u8,
                1u8,
                EXPR_I32_CONST as u8,
                (2 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((2i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((2i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (2 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((2i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((2i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_SET as u8,
                to_byte_module_type_index(array32_index),
                EXPR_LOCAL_GET as u8,
                1u8,
                EXPR_I32_CONST as u8,
                (3 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((3i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((3i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((3i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((3i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (3 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((3i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((3i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((3i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((3i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_SET as u8,
                to_byte_module_type_index(array32_index),
                EXPR_I32_CONST as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_NEW_DEFAULT as u8,
                to_byte_module_type_index(array32_index),
                EXPR_LOCAL_SET as u8,
                2u8,
                EXPR_LOCAL_GET as u8,
                2u8,
                EXPR_I32_CONST as u8,
                (6 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((6i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((6i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((6i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((6i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                1u8,
                EXPR_I32_CONST as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (4 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((4i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((4i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((4i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((4i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_COPY as u8,
                to_byte_module_type_index(array32_index),
                to_byte_module_type_index(array32_index),
                EXPR_LOCAL_GET as u8,
                2u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_GET as u8,
                to_byte_module_type_index(array32_index),
                EXPR_END as u8,
            ] as *const [u8; 124] as *const u8,
            __size: 124,
        },
    );
    // Copies i16 ranges: local1[0..3] to local2[6..9].
    let copy_i16 = WasmGCTester::define_function(
        tester,
        TestSignatures::i_i(),
        initializer_list::<ValueType> {
            __begin: &[ref_null(array16), ref_null(array16)] as *const [ValueType; 2] as *const ValueType,
            __size: 2,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_NEW_DEFAULT as u8,
                to_byte_module_type_index(array16_index),
                EXPR_LOCAL_SET as u8,
                1u8,
                EXPR_LOCAL_GET as u8,
                1u8,
                EXPR_I32_CONST as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_SET as u8,
                to_byte_module_type_index(array16_index),
                EXPR_LOCAL_GET as u8,
                1u8,
                EXPR_I32_CONST as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_SET as u8,
                to_byte_module_type_index(array16_index),
                EXPR_LOCAL_GET as u8,
                1u8,
                EXPR_I32_CONST as u8,
                (2 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((2i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((2i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (2 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((2i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((2i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_SET as u8,
                to_byte_module_type_index(array16_index),
                EXPR_LOCAL_GET as u8,
                1u8,
                EXPR_I32_CONST as u8,
                (3 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((3i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((3i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((3i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((3i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (3 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((3i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((3i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((3i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((3i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_SET as u8,
                to_byte_module_type_index(array16_index),
                EXPR_I32_CONST as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_NEW_DEFAULT as u8,
                to_byte_module_type_index(array16_index),
                EXPR_LOCAL_SET as u8,
                2u8,
                EXPR_LOCAL_GET as u8,
                2u8,
                EXPR_I32_CONST as u8,
                (6 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((6i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((6i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((6i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((6i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                1u8,
                EXPR_I32_CONST as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (4 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((4i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((4i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((4i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((4i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_COPY as u8,
                to_byte_module_type_index(array16_index),
                to_byte_module_type_index(array16_index),
                EXPR_LOCAL_GET as u8,
                2u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_GET_S as u8,
                to_byte_module_type_index(array16_index),
                EXPR_END as u8,
            ] as *const [u8; 124] as *const u8,
            __size: 124,
        },
    );
    // Copies reference ranges: local1[0..3] to local2[6..9].
    let copy_ref = WasmGCTester::define_function(
        tester,
        Signature::<ValueType>::build::<Zone>(
            WasmGCTester::zone(tester),
            initializer_list::<ValueType> {
                __begin: &[ref_null(array32)] as *const [ValueType; 1] as *const ValueType,
                __size: 1,
            },
            initializer_list::<ValueType> {
                __begin: &[WASM_I32.to_value_type()] as *const [ValueType; 1] as *const ValueType,
                __size: 1,
            },
        ),
        initializer_list::<ValueType> {
            __begin: &[ref_null(arrayref), ref_null(arrayref)] as *const [ValueType; 2] as *const ValueType,
            __size: 2,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_NEW_DEFAULT as u8,
                to_byte_module_type_index(arrayref_index),
                EXPR_LOCAL_SET as u8,
                1u8,
                EXPR_LOCAL_GET as u8,
                1u8,
                EXPR_I32_CONST as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (6 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((6i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((6i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((6i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((6i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_NEW_DEFAULT as u8,
                to_byte_module_type_index(array32_index),
                GC_PREFIX as u8,
                EXPR_ARRAY_SET as u8,
                to_byte_module_type_index(arrayref_index),
                EXPR_LOCAL_GET as u8,
                1u8,
                EXPR_I32_CONST as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (7 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((7i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((7i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((7i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((7i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_NEW_DEFAULT as u8,
                to_byte_module_type_index(array32_index),
                GC_PREFIX as u8,
                EXPR_ARRAY_SET as u8,
                to_byte_module_type_index(arrayref_index),
                EXPR_LOCAL_GET as u8,
                1u8,
                EXPR_I32_CONST as u8,
                (2 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((2i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((2i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((8i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((8i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((8i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((8i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_NEW_DEFAULT as u8,
                to_byte_module_type_index(array32_index),
                GC_PREFIX as u8,
                EXPR_ARRAY_SET as u8,
                to_byte_module_type_index(arrayref_index),
                EXPR_LOCAL_GET as u8,
                1u8,
                EXPR_I32_CONST as u8,
                (3 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((3i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((3i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((3i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((3i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (9 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((9i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((9i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((9i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((9i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_NEW_DEFAULT as u8,
                to_byte_module_type_index(array32_index),
                GC_PREFIX as u8,
                EXPR_ARRAY_SET as u8,
                to_byte_module_type_index(arrayref_index),
                EXPR_I32_CONST as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_NEW_DEFAULT as u8,
                to_byte_module_type_index(arrayref_index),
                EXPR_LOCAL_SET as u8,
                2u8,
                EXPR_LOCAL_GET as u8,
                2u8,
                EXPR_I32_CONST as u8,
                (6 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((6i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((6i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((6i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((6i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                1u8,
                EXPR_I32_CONST as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (4 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((4i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((4i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((4i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((4i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_COPY as u8,
                to_byte_module_type_index(arrayref_index),
                to_byte_module_type_index(arrayref_index),
                EXPR_LOCAL_GET as u8,
                2u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_GET as u8,
                to_byte_module_type_index(arrayref_index),
                EXPR_END as u8,
            ] as *const [u8; 136] as *const u8,
            __size: 136,
        },
    );
    // Copies overlapping reference ranges: local1[0..3] to local1[2..5].
    let copy_ref_overlapping = WasmGCTester::define_function(
        tester,
        Signature::<ValueType>::build::<Zone>(
            WasmGCTester::zone(tester),
            initializer_list::<ValueType> {
                __begin: &[ref_null(array32)] as *const [ValueType; 1] as *const ValueType,
                __size: 1,
            },
            initializer_list::<ValueType> {
                __begin: &[WASM_I32.to_value_type()] as *const [ValueType; 1] as *const ValueType,
                __size: 1,
            },
        ),
        initializer_list::<ValueType> {
            __begin: &[ref_null(arrayref)] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_NEW_DEFAULT as u8,
                to_byte_module_type_index(arrayref_index),
                EXPR_LOCAL_SET as u8,
                1u8,
                EXPR_LOCAL_GET as u8,
                1u8,
                EXPR_I32_CONST as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (2 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((2i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((2i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_NEW_DEFAULT as u8,
                to_byte_module_type_index(array32_index),
                GC_PREFIX as u8,
                EXPR_ARRAY_SET as u8,
                to_byte_module_type_index(arrayref_index),
                EXPR_LOCAL_GET as u8,
                1u8,
                EXPR_I32_CONST as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (3 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((3i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((3i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((3i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((3i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_NEW_DEFAULT as u8,
                to_byte_module_type_index(array32_index),
                GC_PREFIX as u8,
                EXPR_ARRAY_SET as u8,
                to_byte_module_type_index(arrayref_index),
                EXPR_LOCAL_GET as u8,
                1u8,
                EXPR_I32_CONST as u8,
                (2 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((2i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((2i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (4 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((4i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((4i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((4i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((4i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_NEW_DEFAULT as u8,
                to_byte_module_type_index(array32_index),
                GC_PREFIX as u8,
                EXPR_ARRAY_SET as u8,
                to_byte_module_type_index(arrayref_index),
                EXPR_LOCAL_GET as u8,
                1u8,
                EXPR_I32_CONST as u8,
                (3 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((3i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((3i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((3i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((3i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (5 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((5i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((5i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((5i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((5i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_NEW_DEFAULT as u8,
                to_byte_module_type_index(array32_index),
                GC_PREFIX as u8,
                EXPR_ARRAY_SET as u8,
                to_byte_module_type_index(arrayref_index),
                EXPR_LOCAL_GET as u8,
                1u8,
                EXPR_I32_CONST as u8,
                (2 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((2i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((2i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                1u8,
                EXPR_I32_CONST as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (4 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((4i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((4i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((4i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((4i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_COPY as u8,
                to_byte_module_type_index(arrayref_index),
                to_byte_module_type_index(arrayref_index),
                EXPR_LOCAL_GET as u8,
                1u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_GET as u8,
                to_byte_module_type_index(arrayref_index),
                EXPR_END as u8,
            ] as *const [u8; 125] as *const u8,
            __size: 125,
        },
    );
    let oob_source = WasmGCTester::define_function(
        tester,
        TestSignatures::v_v(),
        initializer_list::<ValueType> {
            __begin: &[ref_null(array32), ref_null(array32)] as *const [ValueType; 2] as *const ValueType,
            __size: 2,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_NEW_DEFAULT as u8,
                to_byte_module_type_index(array32_index),
                EXPR_LOCAL_SET as u8,
                0u8,
                EXPR_I32_CONST as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_NEW_DEFAULT as u8,
                to_byte_module_type_index(array32_index),
                EXPR_LOCAL_SET as u8,
                1u8,
                EXPR_LOCAL_GET as u8,
                1u8,
                EXPR_I32_CONST as u8,
                (6 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((6i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((6i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((6i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((6i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                EXPR_I32_CONST as u8,
                (8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((8i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((8i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((8i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((8i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (4 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((4i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((4i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((4i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((4i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_COPY as u8,
                to_byte_module_type_index(array32_index),
                to_byte_module_type_index(array32_index),
                EXPR_END as u8,
            ] as *const [u8; 49] as *const u8,
            __size: 49,
        },
    );
    let oob_destination = WasmGCTester::define_function(
        tester,
        TestSignatures::v_v(),
        initializer_list::<ValueType> {
            __begin: &[ref_null(array32), ref_null(array32)] as *const [ValueType; 2] as *const ValueType,
            __size: 2,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_NEW_DEFAULT as u8,
                to_byte_module_type_index(array32_index),
                EXPR_LOCAL_SET as u8,
                0u8,
                EXPR_I32_CONST as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_NEW_DEFAULT as u8,
                to_byte_module_type_index(array32_index),
                EXPR_LOCAL_SET as u8,
                1u8,
                EXPR_LOCAL_GET as u8,
                1u8,
                EXPR_I32_CONST as u8,
                (6 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((6i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((6i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((6i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((6i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                EXPR_I32_CONST as u8,
                (3 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((3i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((3i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((3i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((3i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (5 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((5i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((5i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((5i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((5i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_COPY as u8,
                to_byte_module_type_index(array32_index),
                to_byte_module_type_index(array32_index),
                EXPR_END as u8,
            ] as *const [u8; 49] as *const u8,
            __size: 49,
        },
    );
    let zero_length = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[ref_null(arrayref), ref_null(arrayref)] as *const [ValueType; 2] as *const ValueType,
            __size: 2,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_NEW_DEFAULT as u8,
                to_byte_module_type_index(arrayref_index),
                EXPR_LOCAL_SET as u8,
                0u8,
                EXPR_I32_CONST as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_NEW_DEFAULT as u8,
                to_byte_module_type_index(arrayref_index),
                EXPR_LOCAL_SET as u8,
                1u8,
                EXPR_LOCAL_GET as u8,
                1u8,
                EXPR_I32_CONST as u8,
                (6 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((6i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((6i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((6i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((6i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                EXPR_I32_CONST as u8,
                (3 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((3i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((3i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((3i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((3i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_COPY as u8,
                to_byte_module_type_index(arrayref_index),
                to_byte_module_type_index(arrayref_index),
                EXPR_I32_CONST as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_END as u8,
            ] as *const [u8; 55] as *const u8,
            __size: 55,
        },
    );
    WasmGCTester::compile_module(tester);
    WasmGCTester::check_result_with_arg(tester, copy_i32 as u32, 0, 5);
    WasmGCTester::check_result_with_arg(tester, copy_i32 as u32, 0, 6);
    WasmGCTester::check_result_with_arg(tester, copy_i32 as u32, 1, 7);
    WasmGCTester::check_result_with_arg(tester, copy_i32 as u32, 2, 8);
    WasmGCTester::check_result_with_arg(tester, copy_i32 as u32, 3, 9);
    WasmGCTester::check_result_with_arg(tester, copy_i16 as u32, 0, 5);
    WasmGCTester::check_result_with_arg(tester, copy_i16 as u32, 0, 6);
    WasmGCTester::check_result_with_arg(tester, copy_i16 as u32, 1, 7);
    WasmGCTester::check_result_with_arg(tester, copy_i16 as u32, 2, 8);
    WasmGCTester::check_result_with_arg(tester, copy_i16 as u32, 3, 9);
    let result5 = WasmGCTester::get_result_object_with_arg(tester, copy_ref as u32, 5).to_handle_checked();
    check!(is_wasm_null(result5.deref_object()), c"IsWasmNull(*result5)");
    let mut i: i32 = 6;
    while i <= 9 {
        let res = WasmGCTester::get_result_object_with_arg(tester, copy_ref as u32, i).to_handle_checked();
        check!(is_wasm_array(res.deref_object()), c"IsWasmArray(*res)");
        check_eq_2!(
            WasmArray::length(
                cast::<DirectHandle<Object>, DirectHandle<WasmArray>, WasmArray, Object>(res).arrow().arrow().arrow()
            ),
            i as u32,
            c"Cast<WasmArray>(res)->length() == static_cast<uint32_t>(i)"
        );
        i += 1;
    }
    check!(
        is_wasm_null(
            WasmGCTester::get_result_object_with_arg(tester, copy_ref_overlapping as u32, 6)
                .to_handle_checked()
                .deref_object()
        ),
        c"IsWasmNull( *tester.GetResultObject(kCopyRefOverlapping, 6).ToHandleChecked())"
    );
    let res0 = WasmGCTester::get_result_object_with_arg(tester, copy_ref_overlapping as u32, 0).to_handle_checked();
    check!(is_wasm_array(res0.deref_object()), c"IsWasmArray(*res0)");
    check_eq_2!(
        WasmArray::length(
            cast::<DirectHandle<Object>, DirectHandle<WasmArray>, WasmArray, Object>(res0).arrow().arrow().arrow()
        ),
        2,
        c"Cast<WasmArray>(res0)->length() == static_cast<uint32_t>(2)"
    );
    let mut i: i32 = 2;
    while i <= 5 {
        let res = WasmGCTester::get_result_object_with_arg(tester, copy_ref_overlapping as u32, i).to_handle_checked();
        check!(is_wasm_array(res.deref_object()), c"IsWasmArray(*res)");
        check_eq_2!(
            WasmArray::length(
                cast::<DirectHandle<Object>, DirectHandle<WasmArray>, WasmArray, Object>(res).arrow().arrow().arrow()
            ),
            i as u32,
            c"Cast<WasmArray>(res)->length() == static_cast<uint32_t>(i)"
        );
        i += 1;
    }
    WasmGCTester::check_has_thrown(tester, oob_source as u32, rt::EMPTY.as_ptr());
    WasmGCTester::check_has_thrown(tester, oob_destination as u32, rt::EMPTY.as_ptr());
    WasmGCTester::check_result(tester, zero_length as u32, 0); // Does not throw.
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffWasmArrayCopyTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmLiftoffWasmArrayCopyTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_array_copy(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_ARRAY_COPY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_wasm_array_copy_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_ARRAY_COPY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmLiftoffWasmArrayCopyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_WasmArrayCopy".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1076,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1076,
            ),
            UniquePtrWasmGCTestRunWasmLiftoffWasmArrayCopyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmLiftoffWasmArrayCopyTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmLiftoffWasmArrayCopyTest>::new_wasm_gc_test_run_wasm_liftoff_wasm_array_copy_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanWasmArrayCopyTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmTurbofanWasmArrayCopyTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_array_copy(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_ARRAY_COPY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_wasm_array_copy_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_ARRAY_COPY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmTurbofanWasmArrayCopyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_WasmArrayCopy".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1076,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1076,
            ),
            UniquePtrWasmGCTestRunWasmTurbofanWasmArrayCopyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmTurbofanWasmArrayCopyTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmTurbofanWasmArrayCopyTest>::new_wasm_gc_test_run_wasm_turbofan_wasm_array_copy_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTestRunWasmLiftoffWasmArrayCopyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_ARRAY_COPY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl WasmGCTestRunWasmTurbofanWasmArrayCopyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_ARRAY_COPY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffWasmArrayCopyTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmArrayCopyTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmArrayCopyTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmArrayCopyTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmArrayCopyTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmArrayCopyTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmArrayCopyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_ARRAY_COPY_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmLiftoffWasmArrayCopyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmLiftoffWasmArrayCopyTestVtable {
        destroy: WasmGCTestRunWasmLiftoffWasmArrayCopyTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmLiftoffWasmArrayCopyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmLiftoffWasmArrayCopyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanWasmArrayCopyTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmArrayCopyTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmArrayCopyTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmArrayCopyTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmArrayCopyTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmArrayCopyTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmArrayCopyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_ARRAY_COPY_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmTurbofanWasmArrayCopyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmTurbofanWasmArrayCopyTestVtable {
        destroy: WasmGCTestRunWasmTurbofanWasmArrayCopyTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmTurbofanWasmArrayCopyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmTurbofanWasmArrayCopyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_wasm_new_default(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    if !WasmGCTester::has_simd_support(tester, execution_tier) {
        return;
    }
    WasmModuleBuilder::start_recursive_type_group(WasmGCTester::builder(tester));
    let struct_heaptype = WasmGCTester::define_struct(
        tester,
        InitializerListValueType {
            __begin: &[
                pair::<ValueType, bool>::with_u1_independent_value_type(WASM_I32, true),
                pair::<ValueType, bool>::with_u1_independent_value_type(WASM_F64, true),
                pair::<ValueType, bool>::with_u1(
                    ValueType::ref_null_module_type_index(
                        ModuleTypeIndex { base: TypeIndex { index: 0 } },
                        StrongAlias::<SharedFlagTag, bool>::from_move(false),
                        RefTypeKind::Struct,
                    ),
                    true,
                ),
            ] as *const [pair<ValueType, bool>; 3] as *const pair<ValueType, bool>,
            __size: 3,
        },
        NO_SUPER_TYPE,
        false,
    );
    WasmModuleBuilder::end_recursive_type_group(WasmGCTester::builder(tester));
    let struct_type = struct_heaptype.ref_index();
    let array_heaptype = WasmGCTester::define_array(tester, WASM_I32.to_value_type(), true, NO_SUPER_TYPE, false);
    let array_type = array_heaptype.ref_index();
    // Returns: struct[0] + f64_to_i32(struct[1]) + (struct[2].is_null ^ 1) == 0.
    let allocate_struct = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[ref_null(struct_heaptype)] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW_DEFAULT as u8,
                to_byte_module_type_index(struct_type),
                EXPR_LOCAL_SET as u8,
                0u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                GC_PREFIX as u8,
                EXPR_STRUCT_GET as u8,
                to_byte_module_type_index(struct_type),
                0u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                GC_PREFIX as u8,
                EXPR_STRUCT_GET as u8,
                to_byte_module_type_index(struct_type),
                1u8,
                EXPR_I32_S_CONVERT_F64 as u8,
                EXPR_I32_ADD as u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                GC_PREFIX as u8,
                EXPR_STRUCT_GET as u8,
                to_byte_module_type_index(struct_type),
                2u8,
                EXPR_REF_IS_NULL as u8,
                EXPR_I32_CONST as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_XOR as u8,
                EXPR_I32_ADD as u8,
                EXPR_END as u8,
            ] as *const [u8; 35] as *const u8,
            __size: 35,
        },
    );
    let allocate_array = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[ref_null(array_heaptype)] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (2 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((2i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((2i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_NEW_DEFAULT as u8,
                to_byte_module_type_index(array_type),
                EXPR_LOCAL_SET as u8,
                0u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                EXPR_I32_CONST as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_GET as u8,
                to_byte_module_type_index(array_type),
                EXPR_LOCAL_GET as u8,
                0u8,
                EXPR_I32_CONST as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_GET as u8,
                to_byte_module_type_index(array_type),
                EXPR_I32_ADD as u8,
                EXPR_END as u8,
            ] as *const [u8; 35] as *const u8,
            __size: 35,
        },
    );
    WasmGCTester::compile_module(tester);
    WasmGCTester::check_result(tester, allocate_struct as u32, 0);
    WasmGCTester::check_result(tester, allocate_array as u32, 0);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffNewDefaultTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmLiftoffNewDefaultTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_new_default(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_NEW_DEFAULT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_new_default_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_NEW_DEFAULT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmLiftoffNewDefaultTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_NewDefault".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1232,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1232,
            ),
            UniquePtrWasmGCTestRunWasmLiftoffNewDefaultTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmLiftoffNewDefaultTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmLiftoffNewDefaultTest>::new_wasm_gc_test_run_wasm_liftoff_new_default_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanNewDefaultTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmTurbofanNewDefaultTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_new_default(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_NEW_DEFAULT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_new_default_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_NEW_DEFAULT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmTurbofanNewDefaultTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_NewDefault".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1232,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1232,
            ),
            UniquePtrWasmGCTestRunWasmTurbofanNewDefaultTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmTurbofanNewDefaultTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmTurbofanNewDefaultTest>::new_wasm_gc_test_run_wasm_turbofan_new_default_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTestRunWasmLiftoffNewDefaultTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_LIFTOFF_NEW_DEFAULT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl WasmGCTestRunWasmTurbofanNewDefaultTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_TURBOFAN_NEW_DEFAULT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffNewDefaultTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmLiftoffNewDefaultTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmLiftoffNewDefaultTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmLiftoffNewDefaultTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmLiftoffNewDefaultTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmLiftoffNewDefaultTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmLiftoffNewDefaultTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_NEW_DEFAULT_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmLiftoffNewDefaultTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmLiftoffNewDefaultTestVtable {
        destroy: WasmGCTestRunWasmLiftoffNewDefaultTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmLiftoffNewDefaultTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmLiftoffNewDefaultTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanNewDefaultTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmTurbofanNewDefaultTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmTurbofanNewDefaultTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmTurbofanNewDefaultTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmTurbofanNewDefaultTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmTurbofanNewDefaultTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmTurbofanNewDefaultTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_NEW_DEFAULT_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmTurbofanNewDefaultTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmTurbofanNewDefaultTestVtable {
        destroy: WasmGCTestRunWasmTurbofanNewDefaultTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmTurbofanNewDefaultTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmTurbofanNewDefaultTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_wasm_ref_trivial_casts_static(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let type_ = WasmGCTester::define_struct(
        tester,
        InitializerListValueType {
            __begin: &[pair::<ValueType, bool>::with_u1_independent_value_type(WASM_I32, true)]
                as *const [pair<ValueType, bool>; 1] as *const pair<ValueType, bool>,
            __size: 1,
        },
        NO_SUPER_TYPE,
        false,
    );
    let type_index = type_.ref_index();
    let subtype = WasmGCTester::define_struct(
        tester,
        InitializerListValueType {
            __begin: &[
                pair::<ValueType, bool>::with_u1_independent_value_type(WASM_I32, true),
                pair::<ValueType, bool>::with_u1_independent_value_type(WASM_S128, true),
            ] as *const [pair<ValueType, bool>; 2] as *const pair<ValueType, bool>,
            __size: 2,
        },
        type_index,
        false,
    );
    let subtype_index = subtype.ref_index();
    let subtype2 = WasmGCTester::define_struct(
        tester,
        InitializerListValueType {
            __begin: &[
                pair::<ValueType, bool>::with_u1_independent_value_type(WASM_I32, true),
                pair::<ValueType, bool>::with_u1_independent_value_type(WASM_F64, true),
            ] as *const [pair<ValueType, bool>; 2] as *const pair<ValueType, bool>,
            __size: 2,
        },
        type_index,
        false,
    );
    let subtype2_index = subtype2.ref_index();
    let ref_test_null = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_REF_NULL as u8,
                to_byte_module_type_index(type_index),
                GC_PREFIX as u8,
                EXPR_REF_TEST as u8,
                to_byte_module_type_index(subtype_index),
                EXPR_END as u8,
            ] as *const [u8; 6] as *const u8,
            __size: 6,
        },
    );
    // Upcasts should be optimized away for nominal types.
    let ref_test_upcast = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW_DEFAULT as u8,
                to_byte_module_type_index(subtype_index),
                GC_PREFIX as u8,
                EXPR_REF_TEST as u8,
                to_byte_module_type_index(type_index),
                EXPR_END as u8,
            ] as *const [u8; 7] as *const u8,
            __size: 7,
        },
    );
    let ref_test_upcast_null = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_REF_NULL as u8,
                to_byte_module_type_index(subtype_index),
                GC_PREFIX as u8,
                EXPR_REF_TEST as u8,
                to_byte_module_type_index(type_index),
                EXPR_END as u8,
            ] as *const [u8; 6] as *const u8,
            __size: 6,
        },
    );
    let ref_test_unrelated_nullable = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[ref_null(subtype)] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW_DEFAULT as u8,
                to_byte_module_type_index(subtype_index),
                EXPR_LOCAL_SET as u8,
                0,
                EXPR_LOCAL_GET as u8,
                0,
                GC_PREFIX as u8,
                EXPR_REF_TEST as u8,
                to_byte_module_type_index(subtype2_index),
                EXPR_END as u8,
            ] as *const [u8; 11] as *const u8,
            __size: 11,
        },
    );
    let ref_test_unrelated_null = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_REF_NULL as u8,
                to_byte_module_type_index(subtype_index),
                GC_PREFIX as u8,
                EXPR_REF_TEST as u8,
                to_byte_module_type_index(subtype2_index),
                EXPR_END as u8,
            ] as *const [u8; 6] as *const u8,
            __size: 6,
        },
    );
    let ref_test_unrelated_non_nullable = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW_DEFAULT as u8,
                to_byte_module_type_index(type_index),
                GC_PREFIX as u8,
                EXPR_REF_TEST as u8,
                to_byte_module_type_index(subtype2_index),
                EXPR_END as u8,
            ] as *const [u8; 7] as *const u8,
            __size: 7,
        },
    );
    let ref_cast_null = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_REF_NULL as u8,
                to_byte_module_type_index(type_index),
                GC_PREFIX as u8,
                EXPR_REF_CAST as u8,
                to_byte_module_type_index(subtype_index),
                EXPR_REF_IS_NULL as u8,
                EXPR_END as u8,
            ] as *const [u8; 7] as *const u8,
            __size: 7,
        },
    );
    let ref_cast_upcast = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW_DEFAULT as u8,
                to_byte_module_type_index(subtype_index),
                GC_PREFIX as u8,
                EXPR_REF_CAST as u8,
                to_byte_module_type_index(type_index),
                EXPR_REF_IS_NULL as u8,
                EXPR_END as u8,
            ] as *const [u8; 8] as *const u8,
            __size: 8,
        },
    );
    let ref_cast_upcast_null = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_REF_NULL as u8,
                to_byte_module_type_index(subtype_index),
                GC_PREFIX as u8,
                EXPR_REF_CAST as u8,
                to_byte_module_type_index(type_index),
                EXPR_REF_IS_NULL as u8,
                EXPR_END as u8,
            ] as *const [u8; 7] as *const u8,
            __size: 7,
        },
    );
    let br_on_cast_null = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_BLOCK as u8,
                if matches!(ref_null(subtype).base.kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
                (HeapType::code(&ref_null(subtype).heap_type()) & 0x7f) as u8,
                EXPR_REF_NULL as u8,
                to_byte_module_type_index(type_index),
                GC_PREFIX as u8,
                EXPR_BR_ON_CAST as u8,
                1u8,
                0u8,
                to_byte_module_type_index(type_index),
                to_byte_module_type_index(subtype_index),
                EXPR_DROP as u8,
                EXPR_I32_CONST as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_RETURN as u8,
                EXPR_END as u8,
                EXPR_DROP as u8,
                EXPR_I32_CONST as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_END as u8,
            ] as *const [u8; 28] as *const u8,
            __size: 28,
        },
    );
    // Real upcasts are invalid for br_on_cast. Casting to the same type is
    // however similar to an upcast.
    let br_on_cast_upcast = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_BLOCK as u8,
                if matches!(ref_null(type_).base.kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
                (HeapType::code(&ref_null(type_).heap_type()) & 0x7f) as u8,
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW_DEFAULT as u8,
                to_byte_module_type_index(type_index),
                GC_PREFIX as u8,
                EXPR_BR_ON_CAST as u8,
                1u8,
                0u8,
                to_byte_module_type_index(type_index),
                to_byte_module_type_index(type_index),
                EXPR_DROP as u8,
                EXPR_I32_CONST as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_RETURN as u8,
                EXPR_END as u8,
                EXPR_DROP as u8,
                EXPR_I32_CONST as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_END as u8,
            ] as *const [u8; 29] as *const u8,
            __size: 29,
        },
    );
    let br_on_cast_upcast_null = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_BLOCK as u8,
                if matches!(ref_null(type_).base.kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
                (HeapType::code(&ref_null(type_).heap_type()) & 0x7f) as u8,
                EXPR_REF_NULL as u8,
                to_byte_module_type_index(type_index),
                GC_PREFIX as u8,
                EXPR_BR_ON_CAST as u8,
                1u8,
                0u8,
                to_byte_module_type_index(type_index),
                to_byte_module_type_index(type_index),
                EXPR_DROP as u8,
                EXPR_I32_CONST as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_RETURN as u8,
                EXPR_END as u8,
                EXPR_DROP as u8,
                EXPR_I32_CONST as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_END as u8,
            ] as *const [u8; 28] as *const u8,
            __size: 28,
        },
    );
    let br_on_cast_fail_null = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_BLOCK as u8,
                if matches!(ref_null(type_).base.kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
                (HeapType::code(&ref_null(type_).heap_type()) & 0x7f) as u8,
                EXPR_REF_NULL as u8,
                to_byte_module_type_index(type_index),
                GC_PREFIX as u8,
                EXPR_BR_ON_CAST_FAIL as u8,
                1u8,
                0u8,
                to_byte_module_type_index(type_index),
                to_byte_module_type_index(subtype_index),
                EXPR_DROP as u8,
                EXPR_I32_CONST as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_RETURN as u8,
                EXPR_END as u8,
                EXPR_DROP as u8,
                EXPR_I32_CONST as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_END as u8,
            ] as *const [u8; 28] as *const u8,
            __size: 28,
        },
    );
    // Real upcasts are invalid for br_on_cast. Casting to the same type is
    // however similar to an upcast.
    let br_on_cast_fail_upcast = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_BLOCK as u8,
                if matches!(ref_null(subtype).base.kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
                (HeapType::code(&ref_null(subtype).heap_type()) & 0x7f) as u8,
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW_DEFAULT as u8,
                to_byte_module_type_index(subtype_index),
                GC_PREFIX as u8,
                EXPR_BR_ON_CAST_FAIL as u8,
                1u8,
                0u8,
                to_byte_module_type_index(subtype_index),
                to_byte_module_type_index(subtype_index),
                EXPR_DROP as u8,
                EXPR_I32_CONST as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_RETURN as u8,
                EXPR_END as u8,
                EXPR_DROP as u8,
                EXPR_I32_CONST as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_END as u8,
            ] as *const [u8; 29] as *const u8,
            __size: 29,
        },
    );
    let br_on_cast_fail_upcast_null = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_BLOCK as u8,
                if matches!(ref_null(subtype).base.kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
                (HeapType::code(&ref_null(subtype).heap_type()) & 0x7f) as u8,
                EXPR_REF_NULL as u8,
                to_byte_module_type_index(subtype_index),
                GC_PREFIX as u8,
                EXPR_BR_ON_CAST_FAIL as u8,
                1u8,
                0u8,
                to_byte_module_type_index(subtype_index),
                to_byte_module_type_index(subtype_index),
                EXPR_DROP as u8,
                EXPR_I32_CONST as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_RETURN as u8,
                EXPR_END as u8,
                EXPR_DROP as u8,
                EXPR_I32_CONST as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_END as u8,
            ] as *const [u8; 28] as *const u8,
            __size: 28,
        },
    );
    WasmGCTester::compile_module(tester);
    WasmGCTester::check_result(tester, ref_test_null as u32, 0);
    WasmGCTester::check_result(tester, ref_test_upcast as u32, 1);
    WasmGCTester::check_result(tester, ref_test_upcast_null as u32, 0);
    WasmGCTester::check_result(tester, ref_test_unrelated_nullable as u32, 0);
    WasmGCTester::check_result(tester, ref_test_unrelated_null as u32, 0);
    WasmGCTester::check_result(tester, ref_test_unrelated_non_nullable as u32, 0);
    WasmGCTester::check_has_thrown(tester, ref_cast_null as u32, rt::EMPTY.as_ptr());
    WasmGCTester::check_result(tester, ref_cast_upcast as u32, 0);
    WasmGCTester::check_has_thrown(tester, ref_cast_upcast_null as u32, rt::EMPTY.as_ptr());
    WasmGCTester::check_result(tester, br_on_cast_null as u32, 0);
    WasmGCTester::check_result(tester, br_on_cast_upcast as u32, 1);
    WasmGCTester::check_result(tester, br_on_cast_upcast_null as u32, 0);
    WasmGCTester::check_result(tester, br_on_cast_fail_null as u32, 1);
    WasmGCTester::check_result(tester, br_on_cast_fail_upcast as u32, 0);
    WasmGCTester::check_result(tester, br_on_cast_fail_upcast_null as u32, 1);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffRefTrivialCastsStaticTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmLiftoffRefTrivialCastsStaticTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_ref_trivial_casts_static(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_REF_TRIVIAL_CASTS_STATIC_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_ref_trivial_casts_static_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_REF_TRIVIAL_CASTS_STATIC_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmLiftoffRefTrivialCastsStaticTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_RefTrivialCastsStatic".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1273,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1273,
            ),
            UniquePtrWasmGCTestRunWasmLiftoffRefTrivialCastsStaticTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmLiftoffRefTrivialCastsStaticTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmLiftoffRefTrivialCastsStaticTest>::new_wasm_gc_test_run_wasm_liftoff_ref_trivial_casts_static_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanRefTrivialCastsStaticTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmTurbofanRefTrivialCastsStaticTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_ref_trivial_casts_static(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_REF_TRIVIAL_CASTS_STATIC_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_ref_trivial_casts_static_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_REF_TRIVIAL_CASTS_STATIC_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmTurbofanRefTrivialCastsStaticTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_RefTrivialCastsStatic".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1273,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1273,
            ),
            UniquePtrWasmGCTestRunWasmTurbofanRefTrivialCastsStaticTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmTurbofanRefTrivialCastsStaticTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmTurbofanRefTrivialCastsStaticTest>::new_wasm_gc_test_run_wasm_turbofan_ref_trivial_casts_static_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTestRunWasmLiftoffRefTrivialCastsStaticTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_LIFTOFF_REF_TRIVIAL_CASTS_STATIC_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl WasmGCTestRunWasmTurbofanRefTrivialCastsStaticTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_TURBOFAN_REF_TRIVIAL_CASTS_STATIC_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffRefTrivialCastsStaticTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmLiftoffRefTrivialCastsStaticTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmLiftoffRefTrivialCastsStaticTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmLiftoffRefTrivialCastsStaticTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmLiftoffRefTrivialCastsStaticTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmLiftoffRefTrivialCastsStaticTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmLiftoffRefTrivialCastsStaticTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_REF_TRIVIAL_CASTS_STATIC_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmLiftoffRefTrivialCastsStaticTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmLiftoffRefTrivialCastsStaticTestVtable {
        destroy: WasmGCTestRunWasmLiftoffRefTrivialCastsStaticTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmLiftoffRefTrivialCastsStaticTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmLiftoffRefTrivialCastsStaticTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanRefTrivialCastsStaticTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmTurbofanRefTrivialCastsStaticTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmTurbofanRefTrivialCastsStaticTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmTurbofanRefTrivialCastsStaticTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmTurbofanRefTrivialCastsStaticTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmTurbofanRefTrivialCastsStaticTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmTurbofanRefTrivialCastsStaticTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_REF_TRIVIAL_CASTS_STATIC_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmTurbofanRefTrivialCastsStaticTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmTurbofanRefTrivialCastsStaticTestVtable {
        destroy: WasmGCTestRunWasmTurbofanRefTrivialCastsStaticTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmTurbofanRefTrivialCastsStaticTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmTurbofanRefTrivialCastsStaticTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_wasm_trivial_abstract_casts(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let type_ = WasmGCTester::define_array(tester, WASM_I32.to_value_type(), true, NO_SUPER_TYPE, false);
    let type_index = type_.ref_index();
    let struct_type = WasmGCTester::define_struct(
        tester,
        InitializerListValueType {
            __begin: &[pair::<ValueType, bool>::with_u1_independent_value_type(WASM_I32, true)]
                as *const [pair<ValueType, bool>; 1] as *const pair<ValueType, bool>,
            __size: 1,
        },
        NO_SUPER_TYPE,
        false,
    );
    let struct_type_index = struct_type.ref_index();
    let is_array_null = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_REF_NULL as u8,
                to_byte_value_type_code(ANY_REF_CODE),
                GC_PREFIX as u8,
                EXPR_REF_TEST as u8,
                to_byte_value_type_code(ARRAY_REF_CODE),
                EXPR_END as u8,
            ] as *const [u8; 6] as *const u8,
            __size: 6,
        },
    );
    let is_array_upcast = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_NEW_DEFAULT as u8,
                to_byte_module_type_index(type_index),
                GC_PREFIX as u8,
                EXPR_REF_TEST as u8,
                to_byte_value_type_code(ARRAY_REF_CODE),
                EXPR_END as u8,
            ] as *const [u8; 13] as *const u8,
            __size: 13,
        },
    );
    let is_array_upcast_nullable = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[ValueType::ref_null(type_)] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_NEW_DEFAULT as u8,
                to_byte_module_type_index(type_index),
                EXPR_LOCAL_SET as u8,
                0u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                GC_PREFIX as u8,
                EXPR_REF_TEST as u8,
                to_byte_value_type_code(ARRAY_REF_CODE),
                EXPR_END as u8,
            ] as *const [u8; 17] as *const u8,
            __size: 17,
        },
    );
    let is_array_upcast_null = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_REF_NULL as u8,
                to_byte_module_type_index(type_index),
                GC_PREFIX as u8,
                EXPR_REF_TEST as u8,
                to_byte_value_type_code(ARRAY_REF_CODE),
                EXPR_END as u8,
            ] as *const [u8; 6] as *const u8,
            __size: 6,
        },
    );
    let is_array_unrelated = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[ValueType::ref_null(struct_type)] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW_DEFAULT as u8,
                to_byte_module_type_index(struct_type_index),
                EXPR_LOCAL_SET as u8,
                0,
                EXPR_LOCAL_GET as u8,
                0,
                GC_PREFIX as u8,
                EXPR_REF_TEST as u8,
                to_byte_value_type_code(ARRAY_REF_CODE),
                EXPR_END as u8,
            ] as *const [u8; 11] as *const u8,
            __size: 11,
        },
    );
    let is_array_unrelated_null = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_REF_NULL as u8,
                to_byte_value_type_code(I31_REF_CODE),
                GC_PREFIX as u8,
                EXPR_REF_TEST as u8,
                to_byte_value_type_code(ARRAY_REF_CODE),
                EXPR_END as u8,
            ] as *const [u8; 6] as *const u8,
            __size: 6,
        },
    );
    let is_array_unrelated_non_nullable = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_REF_I31 as u8,
                GC_PREFIX as u8,
                EXPR_REF_TEST as u8,
                to_byte_value_type_code(ARRAY_REF_CODE),
                EXPR_END as u8,
            ] as *const [u8; 12] as *const u8,
            __size: 12,
        },
    );
    let as_array_null = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_REF_NULL as u8,
                to_byte_value_type_code(ANY_REF_CODE),
                GC_PREFIX as u8,
                EXPR_REF_CAST as u8,
                to_byte_value_type_code(ARRAY_REF_CODE),
                EXPR_REF_IS_NULL as u8,
                EXPR_END as u8,
            ] as *const [u8; 7] as *const u8,
            __size: 7,
        },
    );
    let as_array_upcast = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_NEW_DEFAULT as u8,
                to_byte_module_type_index(type_index),
                GC_PREFIX as u8,
                EXPR_REF_CAST as u8,
                to_byte_value_type_code(ARRAY_REF_CODE),
                EXPR_REF_IS_NULL as u8,
                EXPR_END as u8,
            ] as *const [u8; 14] as *const u8,
            __size: 14,
        },
    );
    let as_array_upcast_nullable = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[ValueType::ref_null(type_)] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_NEW_DEFAULT as u8,
                to_byte_module_type_index(type_index),
                EXPR_LOCAL_SET as u8,
                0u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                GC_PREFIX as u8,
                EXPR_REF_CAST as u8,
                to_byte_value_type_code(ARRAY_REF_CODE),
                EXPR_REF_IS_NULL as u8,
                EXPR_END as u8,
            ] as *const [u8; 18] as *const u8,
            __size: 18,
        },
    );
    let as_array_upcast_null = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_REF_NULL as u8,
                to_byte_module_type_index(type_index),
                GC_PREFIX as u8,
                EXPR_REF_CAST as u8,
                to_byte_value_type_code(ARRAY_REF_CODE),
                EXPR_REF_IS_NULL as u8,
                EXPR_END as u8,
            ] as *const [u8; 7] as *const u8,
            __size: 7,
        },
    );
    let as_array_unrelated = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[ValueType::ref_null(struct_type)] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW_DEFAULT as u8,
                to_byte_module_type_index(struct_type_index),
                EXPR_LOCAL_SET as u8,
                0,
                EXPR_LOCAL_GET as u8,
                0,
                GC_PREFIX as u8,
                EXPR_REF_CAST as u8,
                to_byte_value_type_code(ARRAY_REF_CODE),
                EXPR_REF_IS_NULL as u8,
                EXPR_END as u8,
            ] as *const [u8; 12] as *const u8,
            __size: 12,
        },
    );
    let as_array_unrelated_null = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_REF_NULL as u8,
                to_byte_value_type_code(I31_REF_CODE),
                GC_PREFIX as u8,
                EXPR_REF_CAST as u8,
                to_byte_value_type_code(ARRAY_REF_CODE),
                EXPR_REF_IS_NULL as u8,
                EXPR_END as u8,
            ] as *const [u8; 7] as *const u8,
            __size: 7,
        },
    );
    let as_array_unrelated_non_nullable = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_REF_I31 as u8,
                GC_PREFIX as u8,
                EXPR_REF_CAST as u8,
                to_byte_value_type_code(ARRAY_REF_CODE),
                EXPR_REF_IS_NULL as u8,
                EXPR_END as u8,
            ] as *const [u8; 13] as *const u8,
            __size: 13,
        },
    );
    WasmGCTester::compile_module(tester);
    WasmGCTester::check_result(tester, is_array_null as u32, 0);
    WasmGCTester::check_result(tester, is_array_upcast as u32, 1);
    WasmGCTester::check_result(tester, is_array_upcast_nullable as u32, 1);
    WasmGCTester::check_result(tester, is_array_upcast_null as u32, 0);
    WasmGCTester::check_result(tester, is_array_unrelated as u32, 0);
    WasmGCTester::check_result(tester, is_array_unrelated_null as u32, 0);
    WasmGCTester::check_result(tester, is_array_unrelated_non_nullable as u32, 0);
    WasmGCTester::check_has_thrown(tester, as_array_null as u32, rt::EMPTY.as_ptr());
    WasmGCTester::check_result(tester, as_array_upcast as u32, 0);
    WasmGCTester::check_result(tester, as_array_upcast_nullable as u32, 0);
    WasmGCTester::check_has_thrown(tester, as_array_upcast_null as u32, rt::EMPTY.as_ptr());
    WasmGCTester::check_has_thrown(tester, as_array_unrelated as u32, rt::EMPTY.as_ptr());
    WasmGCTester::check_has_thrown(tester, as_array_unrelated_null as u32, rt::EMPTY.as_ptr());
    WasmGCTester::check_has_thrown(tester, as_array_unrelated_non_nullable as u32, rt::EMPTY.as_ptr());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffTrivialAbstractCastsTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmLiftoffTrivialAbstractCastsTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_trivial_abstract_casts(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_TRIVIAL_ABSTRACT_CASTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_trivial_abstract_casts_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_TRIVIAL_ABSTRACT_CASTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmLiftoffTrivialAbstractCastsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_TrivialAbstractCasts".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1391,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1391,
            ),
            UniquePtrWasmGCTestRunWasmLiftoffTrivialAbstractCastsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmLiftoffTrivialAbstractCastsTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmLiftoffTrivialAbstractCastsTest>::new_wasm_gc_test_run_wasm_liftoff_trivial_abstract_casts_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanTrivialAbstractCastsTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmTurbofanTrivialAbstractCastsTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_trivial_abstract_casts(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_TRIVIAL_ABSTRACT_CASTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_trivial_abstract_casts_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_TRIVIAL_ABSTRACT_CASTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmTurbofanTrivialAbstractCastsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_TrivialAbstractCasts".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1391,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1391,
            ),
            UniquePtrWasmGCTestRunWasmTurbofanTrivialAbstractCastsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmTurbofanTrivialAbstractCastsTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmTurbofanTrivialAbstractCastsTest>::new_wasm_gc_test_run_wasm_turbofan_trivial_abstract_casts_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTestRunWasmLiftoffTrivialAbstractCastsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_LIFTOFF_TRIVIAL_ABSTRACT_CASTS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl WasmGCTestRunWasmTurbofanTrivialAbstractCastsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_TURBOFAN_TRIVIAL_ABSTRACT_CASTS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffTrivialAbstractCastsTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmLiftoffTrivialAbstractCastsTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmLiftoffTrivialAbstractCastsTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmLiftoffTrivialAbstractCastsTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmLiftoffTrivialAbstractCastsTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmLiftoffTrivialAbstractCastsTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmLiftoffTrivialAbstractCastsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_TRIVIAL_ABSTRACT_CASTS_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmLiftoffTrivialAbstractCastsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmLiftoffTrivialAbstractCastsTestVtable {
        destroy: WasmGCTestRunWasmLiftoffTrivialAbstractCastsTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmLiftoffTrivialAbstractCastsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmLiftoffTrivialAbstractCastsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanTrivialAbstractCastsTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmTurbofanTrivialAbstractCastsTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmTurbofanTrivialAbstractCastsTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmTurbofanTrivialAbstractCastsTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmTurbofanTrivialAbstractCastsTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmTurbofanTrivialAbstractCastsTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmTurbofanTrivialAbstractCastsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_TRIVIAL_ABSTRACT_CASTS_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmTurbofanTrivialAbstractCastsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmTurbofanTrivialAbstractCastsTestVtable {
        destroy: WasmGCTestRunWasmTurbofanTrivialAbstractCastsTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmTurbofanTrivialAbstractCastsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmTurbofanTrivialAbstractCastsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_wasm_array_new_map(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let type_ = WasmGCTester::define_array(tester, WASM_I32.to_value_type(), true, NO_SUPER_TYPE, false);
    let type_index = type_.ref_index();
    let array_type = ValueType::ref_(type_);
    let mut sig = Signature::<ValueType>::new(1, 0, &raw const array_type);
    let array_new = WasmGCTester::define_function(
        tester,
        &raw mut sig,
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_NEW as u8,
                to_byte_module_type_index(type_index),
                EXPR_END as u8,
            ] as *const [u8; 16] as *const u8,
            __size: 16,
        },
    );
    WasmGCTester::compile_module(tester);
    let result = WasmGCTester::get_result_object(tester, array_new as u32).to_handle_checked();
    check!(is_wasm_array(result.deref_object()), c"IsWasmArray(*result)");
    let _cmp = cmp_eq_impl_tagged_object_2::<Map>(
        HeapObject::map(
            cast::<DirectHandle<Object>, DirectHandle<WasmArray>, WasmArray, Object>(result).arrow().arrow().arrow()
                as *const HeapObject,
        ),
        <TaggedArrayBase<FixedArray, Object>>::get(
            WasmTrustedInstanceData::managed_object_maps(
                WasmGCTester::trusted_instance_data(tester).arrow().arrow().arrow(),
            )
            .arrow() as *const TaggedArrayBase<FixedArray, Object>,
            type_index.base.index,
        ),
    );
    rt::check!(_cmp, v8_fatal, c"Cast<WasmArray>(result)->map() == tester.trusted_instance_data()->managed_object_maps()->get( type_index.index)");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffArrayNewMapTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmLiftoffArrayNewMapTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_array_new_map(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_ARRAY_NEW_MAP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_array_new_map_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_ARRAY_NEW_MAP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmLiftoffArrayNewMapTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_ArrayNewMap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1481,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1481,
            ),
            UniquePtrWasmGCTestRunWasmLiftoffArrayNewMapTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmLiftoffArrayNewMapTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmLiftoffArrayNewMapTest>::new_wasm_gc_test_run_wasm_liftoff_array_new_map_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanArrayNewMapTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmTurbofanArrayNewMapTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_array_new_map(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_ARRAY_NEW_MAP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_array_new_map_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_ARRAY_NEW_MAP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmTurbofanArrayNewMapTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_ArrayNewMap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1481,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1481,
            ),
            UniquePtrWasmGCTestRunWasmTurbofanArrayNewMapTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmTurbofanArrayNewMapTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmTurbofanArrayNewMapTest>::new_wasm_gc_test_run_wasm_turbofan_array_new_map_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTestRunWasmLiftoffArrayNewMapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_LIFTOFF_ARRAY_NEW_MAP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl WasmGCTestRunWasmTurbofanArrayNewMapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_TURBOFAN_ARRAY_NEW_MAP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffArrayNewMapTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmLiftoffArrayNewMapTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmLiftoffArrayNewMapTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmLiftoffArrayNewMapTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmLiftoffArrayNewMapTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmLiftoffArrayNewMapTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmLiftoffArrayNewMapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_ARRAY_NEW_MAP_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmLiftoffArrayNewMapTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmLiftoffArrayNewMapTestVtable {
        destroy: WasmGCTestRunWasmLiftoffArrayNewMapTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmLiftoffArrayNewMapTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmLiftoffArrayNewMapTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanArrayNewMapTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmTurbofanArrayNewMapTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmTurbofanArrayNewMapTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmTurbofanArrayNewMapTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmTurbofanArrayNewMapTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmTurbofanArrayNewMapTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmTurbofanArrayNewMapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_ARRAY_NEW_MAP_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmTurbofanArrayNewMapTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmTurbofanArrayNewMapTestVtable {
        destroy: WasmGCTestRunWasmTurbofanArrayNewMapTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmTurbofanArrayNewMapTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmTurbofanArrayNewMapTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_wasm_function_refs(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let func_index = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_END as u8,
            ] as *const [u8; 7] as *const u8,
            __size: 7,
        },
    );
    let sig_index = ModuleTypeIndex { base: TypeIndex { index: 0 } };
    let sig = HeapType::index(
        sig_index,
        StrongAlias::<SharedFlagTag, bool>::from_move(false),
        RefTypeKind::Function,
        Exactness::AnySubtype,
    );
    let other_sig = WasmGCTester::define_signature(tester, TestSignatures::d_d(), NO_SUPER_TYPE, false);
    let other_sig_index = other_sig.ref_index();
    // This is just so func_index counts as "declared".
    WasmGCTester::add_global(tester, ValueType::ref_null(sig), false, WasmInitExpr::ref_func_const(func_index as u32));
    let func_type = ValueType::ref_null(sig);
    let mut sig_func = Signature::<ValueType>::new(1, 0, &raw const func_type);
    let cast = WasmGCTester::define_function(
        tester,
        &raw mut sig_func,
        initializer_list::<ValueType> {
            __begin: &[WASM_FUNC_REF.base.to_value_type()] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_REF_FUNC as u8,
                func_index,
                EXPR_LOCAL_SET as u8,
                0,
                EXPR_LOCAL_GET as u8,
                0,
                GC_PREFIX as u8,
                EXPR_REF_CAST as u8,
                to_byte_module_type_index(sig_index),
                EXPR_END as u8,
            ] as *const [u8; 10] as *const u8,
            __size: 10,
        },
    );
    let cast_reference = WasmGCTester::define_function(
        tester,
        &raw mut sig_func,
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[EXPR_REF_FUNC as u8, func_index, EXPR_END as u8] as *const [u8; 3] as *const u8,
            __size: 3,
        },
    );
    let test = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[WASM_FUNC_REF.base.to_value_type()] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_REF_FUNC as u8,
                func_index,
                EXPR_LOCAL_SET as u8,
                0,
                EXPR_LOCAL_GET as u8,
                0,
                GC_PREFIX as u8,
                EXPR_REF_TEST as u8,
                to_byte_module_type_index(sig_index),
                EXPR_END as u8,
            ] as *const [u8; 10] as *const u8,
            __size: 10,
        },
    );
    let test_fail = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[WASM_FUNC_REF.base.to_value_type()] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_REF_FUNC as u8,
                func_index,
                EXPR_LOCAL_SET as u8,
                0,
                EXPR_LOCAL_GET as u8,
                0,
                GC_PREFIX as u8,
                EXPR_REF_TEST as u8,
                to_byte_module_type_index(other_sig_index),
                EXPR_END as u8,
            ] as *const [u8; 10] as *const u8,
            __size: 10,
        },
    );
    WasmGCTester::compile_module(tester);
    let i_isolate = WasmExecutionTestBase::current_i_isolate();
    let result_cast = WasmGCTester::get_result_object(tester, cast as u32).to_handle_checked();
    check!(is_wasm_func_ref(result_cast.deref_object()), c"IsWasmFuncRef(*result_cast)");
    let result_cast_internal = DirectHandle::<WasmInternalFunction>::with_object(
        WasmFuncRef::internal(
            casting::cast::<TaggedObject, Tagged<WasmFuncRef>, WasmFuncRef, Object>(result_cast.deref_object()).arrow(),
            IsolateForSandbox::new::<Isolate>(i_isolate),
        ),
        i_isolate,
    );
    let cast_function = WasmInternalFunction::get_or_create_external(result_cast_internal);
    let result_cast_reference = WasmGCTester::get_result_object(tester, cast_reference as u32).to_handle_checked();
    check!(is_wasm_func_ref(result_cast_reference.deref_object()), c"IsWasmFuncRef(*result_cast_reference)");
    let result_cast_reference_internal = DirectHandle::<WasmInternalFunction>::with_object(
        WasmFuncRef::internal(
            casting::cast::<TaggedObject, Tagged<WasmFuncRef>, WasmFuncRef, Object>(
                result_cast_reference.deref_object(),
            )
            .arrow(),
            IsolateForSandbox::new::<Isolate>(i_isolate),
        ),
        i_isolate,
    );
    let cast_function_reference = WasmInternalFunction::get_or_create_external(result_cast_reference_internal);
    check_eq_3!(Code::instruction_start(JSFunction::code(cast_function.arrow().arrow().arrow(), IsolateForSandbox::new::<Isolate>(i_isolate)).arrow()), Code::instruction_start(JSFunction::code(cast_function_reference.arrow().arrow().arrow(), IsolateForSandbox::new::<Isolate>(i_isolate)).arrow()), c"cast_function->code(i_isolate)->instruction_start() == cast_function_reference->code(i_isolate)->instruction_start()");
    WasmGCTester::check_result(tester, test as u32, 1);
    WasmGCTester::check_result(tester, test_fail as u32, 0);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffFunctionRefsTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmLiftoffFunctionRefsTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_function_refs(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_FUNCTION_REFS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_function_refs_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_FUNCTION_REFS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmLiftoffFunctionRefsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_FunctionRefs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1502,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1502,
            ),
            UniquePtrWasmGCTestRunWasmLiftoffFunctionRefsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmLiftoffFunctionRefsTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmLiftoffFunctionRefsTest>::new_wasm_gc_test_run_wasm_liftoff_function_refs_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanFunctionRefsTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmTurbofanFunctionRefsTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_function_refs(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_FUNCTION_REFS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_function_refs_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_FUNCTION_REFS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmTurbofanFunctionRefsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_FunctionRefs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1502,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1502,
            ),
            UniquePtrWasmGCTestRunWasmTurbofanFunctionRefsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmTurbofanFunctionRefsTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmTurbofanFunctionRefsTest>::new_wasm_gc_test_run_wasm_turbofan_function_refs_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTestRunWasmLiftoffFunctionRefsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_LIFTOFF_FUNCTION_REFS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl WasmGCTestRunWasmTurbofanFunctionRefsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_TURBOFAN_FUNCTION_REFS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffFunctionRefsTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmLiftoffFunctionRefsTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmLiftoffFunctionRefsTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmLiftoffFunctionRefsTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmLiftoffFunctionRefsTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmLiftoffFunctionRefsTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmLiftoffFunctionRefsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_FUNCTION_REFS_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmLiftoffFunctionRefsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmLiftoffFunctionRefsTestVtable {
        destroy: WasmGCTestRunWasmLiftoffFunctionRefsTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmLiftoffFunctionRefsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmLiftoffFunctionRefsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanFunctionRefsTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmTurbofanFunctionRefsTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmTurbofanFunctionRefsTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmTurbofanFunctionRefsTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmTurbofanFunctionRefsTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmTurbofanFunctionRefsTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmTurbofanFunctionRefsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_FUNCTION_REFS_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmTurbofanFunctionRefsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmTurbofanFunctionRefsTestVtable {
        destroy: WasmGCTestRunWasmTurbofanFunctionRefsTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmTurbofanFunctionRefsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmTurbofanFunctionRefsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_wasm_call_ref(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let sig = WasmGCTester::define_signature(tester, TestSignatures::i_ii(), NO_SUPER_TYPE, false);
    let sig_index = sig.ref_index();
    let callee = WasmGCTester::define_function_module_type_index(
        tester,
        sig_index,
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_I32_ADD as u8, EXPR_END as u8]
                as *const [u8; 6] as *const u8,
            __size: 6,
        },
    );
    let caller = WasmGCTester::define_function(
        tester,
        TestSignatures::i_i(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                0,
                EXPR_REF_FUNC as u8,
                callee,
                EXPR_CALL_REF as u8,
                to_byte_module_type_index(sig_index),
                EXPR_END as u8,
            ] as *const [u8; 13] as *const u8,
            __size: 13,
        },
    );
    // This is just so func_index counts as "declared".
    WasmGCTester::add_global(tester, ValueType::ref_null(sig), false, WasmInitExpr::ref_func_const(callee as u32));
    WasmGCTester::compile_module(tester);
    WasmGCTester::check_result_with_arg(tester, caller as u32, 47, 5);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffCallRefTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmLiftoffCallRefTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_call_ref(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_CALL_REF_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_call_ref_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_CALL_REF_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmLiftoffCallRefTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_CallRef".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1565,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1565,
            ),
            UniquePtrWasmGCTestRunWasmLiftoffCallRefTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmLiftoffCallRefTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmLiftoffCallRefTest>::new_wasm_gc_test_run_wasm_liftoff_call_ref_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanCallRefTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmTurbofanCallRefTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_call_ref(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_CALL_REF_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_call_ref_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_CALL_REF_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmTurbofanCallRefTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_CallRef".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1565,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1565,
            ),
            UniquePtrWasmGCTestRunWasmTurbofanCallRefTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmTurbofanCallRefTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmTurbofanCallRefTest>::new_wasm_gc_test_run_wasm_turbofan_call_ref_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTestRunWasmLiftoffCallRefTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_LIFTOFF_CALL_REF_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl WasmGCTestRunWasmTurbofanCallRefTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_TURBOFAN_CALL_REF_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffCallRefTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmLiftoffCallRefTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmLiftoffCallRefTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmLiftoffCallRefTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmLiftoffCallRefTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmLiftoffCallRefTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmLiftoffCallRefTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_CALL_REF_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmLiftoffCallRefTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmLiftoffCallRefTestVtable {
        destroy: WasmGCTestRunWasmLiftoffCallRefTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmLiftoffCallRefTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmLiftoffCallRefTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanCallRefTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmTurbofanCallRefTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmTurbofanCallRefTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmTurbofanCallRefTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmTurbofanCallRefTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmTurbofanCallRefTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmTurbofanCallRefTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_CALL_REF_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmTurbofanCallRefTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmTurbofanCallRefTestVtable {
        destroy: WasmGCTestRunWasmTurbofanCallRefTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmTurbofanCallRefTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmTurbofanCallRefTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Test that calling a function expecting any ref accepts the abstract null
/// type argument (nullref, nullfuncref, nullexternref).
pub unsafe fn run_wasm_call_abstract_null_type_implicit_conversion(execution_tier: TestExecutionTier) {
    let struct0 = HeapType::index(
        ModuleTypeIndex { base: TypeIndex { index: 0 } },
        StrongAlias::<SharedFlagTag, bool>::from_move(false),
        RefTypeKind::Struct,
        Exactness::AnySubtype,
    );
    let array1 = HeapType::index(
        ModuleTypeIndex { base: TypeIndex { index: 1 } },
        StrongAlias::<SharedFlagTag, bool>::from_move(false),
        RefTypeKind::Array,
        Exactness::AnySubtype,
    );
    let func2 = HeapType::index(
        ModuleTypeIndex { base: TypeIndex { index: 2 } },
        StrongAlias::<SharedFlagTag, bool>::from_move(false),
        RefTypeKind::Function,
        Exactness::AnySubtype,
    );
    let null_ref_types: [RunWasmCallAbstractNullTypeImplicitConversionStruct; 11] = [
        /* -- */
        RunWasmCallAbstractNullTypeImplicitConversionStruct {
            super_type: WASM_FUNC_REF.base.to_value_type(),
            sub_type_code: NO_FUNC_CODE,
        },
        /* -- */
        RunWasmCallAbstractNullTypeImplicitConversionStruct {
            super_type: WASM_EQ_REF.base.to_value_type(),
            sub_type_code: NONE_CODE,
        },
        /* -- */
        RunWasmCallAbstractNullTypeImplicitConversionStruct {
            super_type: WASM_I31_REF.base.to_value_type(),
            sub_type_code: NONE_CODE,
        },
        /* -- */
        RunWasmCallAbstractNullTypeImplicitConversionStruct {
            super_type: WASM_STRUCT_REF.base.to_value_type(),
            sub_type_code: NONE_CODE,
        },
        /* -- */
        RunWasmCallAbstractNullTypeImplicitConversionStruct {
            super_type: WASM_ARRAY_REF.base.to_value_type(),
            sub_type_code: NONE_CODE,
        },
        /* -- */
        RunWasmCallAbstractNullTypeImplicitConversionStruct {
            super_type: WASM_ANY_REF.base.to_value_type(),
            sub_type_code: NONE_CODE,
        },
        /* -- */
        RunWasmCallAbstractNullTypeImplicitConversionStruct {
            super_type: WASM_EXTERN_REF.base.to_value_type(),
            sub_type_code: NO_EXTERN_CODE,
        },
        /* -- */
        RunWasmCallAbstractNullTypeImplicitConversionStruct {
            super_type: WASM_EXN_REF.base.to_value_type(),
            sub_type_code: NO_EXN_CODE,
        },
        /* -- */
        RunWasmCallAbstractNullTypeImplicitConversionStruct { super_type: ref_null(struct0), sub_type_code: NONE_CODE },
        /* -- */
        RunWasmCallAbstractNullTypeImplicitConversionStruct { super_type: ref_null(array1), sub_type_code: NONE_CODE },
        /* -- */
        RunWasmCallAbstractNullTypeImplicitConversionStruct {
            super_type: ref_null(func2),
            sub_type_code: NO_FUNC_CODE,
        },
    ];
    for at_1 in rt::each_in(&raw const null_ref_types) {
        let RunWasmCallAbstractNullTypeImplicitConversionStruct { super_type, sub_type_code } = *at_1;
        check!(super_type.base.is_nullable(), c"super_type.is_nullable()");
        rt::object!(tester = WasmGCTester::construct(execution_tier));
        let struct_type = WasmGCTester::define_struct(
            tester,
            InitializerListValueType {
                __begin: &[pair::<ValueType, bool>::with_u1_independent_value_type(WASM_I32, true)]
                    as *const [pair<ValueType, bool>; 1] as *const pair<ValueType, bool>,
                __size: 1,
            },
            NO_SUPER_TYPE,
            false,
        );
        let _cmp = cmp_eq_impl_heap_type(struct_type, struct0);
        rt::check!(_cmp, v8_fatal, c"struct_type == struct0");
        let array_type = WasmGCTester::define_array(tester, WASM_I32.to_value_type(), true, NO_SUPER_TYPE, false);
        let _cmp = cmp_eq_impl_heap_type(array_type, array1);
        rt::check!(_cmp, v8_fatal, c"array_type == array1");
        let i32_ = WASM_I32.to_value_type();
        let mut dummy_sig = Signature::<ValueType>::new(1, 0, &raw const i32_);
        let sig_type = WasmGCTester::define_signature(tester, &raw mut dummy_sig, NO_SUPER_TYPE, false);
        let _cmp = cmp_eq_impl_heap_type(sig_type, func2);
        rt::check!(_cmp, v8_fatal, c"sig_type == func2");
        let mut ref_sig_types: [ValueType; 2] = [WASM_I32.to_value_type(), super_type];
        let mut sig_ref = Signature::<ValueType>::new(1, 1, &raw mut ref_sig_types as *const ValueType);
        let callee = WasmGCTester::define_function(
            tester,
            &raw mut sig_ref,
            initializer_list::<ValueType>::new(),
            initializer_list::<u8> {
                __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_REF_IS_NULL as u8, EXPR_END as u8] as *const [u8; 4]
                    as *const u8,
                __size: 4,
            },
        );
        let caller = WasmGCTester::define_function(
            tester,
            TestSignatures::i_v(),
            initializer_list::<ValueType>::new(),
            initializer_list::<u8> {
                __begin: &[
                    EXPR_REF_NULL as u8,
                    to_byte_value_type_code(sub_type_code),
                    EXPR_CALL_FUNCTION as u8,
                    callee,
                    EXPR_END as u8,
                ] as *const [u8; 5] as *const u8,
                __size: 5,
            },
        );
        WasmGCTester::compile_module(tester);
        WasmGCTester::check_result(tester, caller as u32, 1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffCallAbstractNullTypeImplicitConversionTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmLiftoffCallAbstractNullTypeImplicitConversionTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test that calling a function expecting any ref accepts the abstract null
        // type argument (nullref, nullfuncref, nullexternref).
        run_wasm_call_abstract_null_type_implicit_conversion(test_execution_tier::LIFTOFF);
    }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_CALL_ABSTRACT_NULL_TYPE_IMPLICIT_CONVERSION_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_call_abstract_null_type_implicit_conversion_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_CALL_ABSTRACT_NULL_TYPE_IMPLICIT_CONVERSION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmLiftoffCallAbstractNullTypeImplicitConversionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_CallAbstractNullTypeImplicitConversion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1589,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1589,
            ),
            UniquePtrWasmGCTestRunWasmLiftoffCallAbstractNullTypeImplicitConversionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmLiftoffCallAbstractNullTypeImplicitConversionTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmLiftoffCallAbstractNullTypeImplicitConversionTest>::new_wasm_gc_test_run_wasm_liftoff_call_abstract_null_type_implicit_conversion_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanCallAbstractNullTypeImplicitConversionTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmTurbofanCallAbstractNullTypeImplicitConversionTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test that calling a function expecting any ref accepts the abstract null
        // type argument (nullref, nullfuncref, nullexternref).
        run_wasm_call_abstract_null_type_implicit_conversion(test_execution_tier::TURBOFAN);
    }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_CALL_ABSTRACT_NULL_TYPE_IMPLICIT_CONVERSION_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_call_abstract_null_type_implicit_conversion_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_CALL_ABSTRACT_NULL_TYPE_IMPLICIT_CONVERSION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmTurbofanCallAbstractNullTypeImplicitConversionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_CallAbstractNullTypeImplicitConversion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1589,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1589,
            ),
            UniquePtrWasmGCTestRunWasmTurbofanCallAbstractNullTypeImplicitConversionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmTurbofanCallAbstractNullTypeImplicitConversionTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmTurbofanCallAbstractNullTypeImplicitConversionTest>::new_wasm_gc_test_run_wasm_turbofan_call_abstract_null_type_implicit_conversion_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmCallAbstractNullTypeImplicitConversionStruct {
    pub super_type: ValueType,
    pub sub_type_code: ValueTypeCode,
}

impl WasmGCTestRunWasmLiftoffCallAbstractNullTypeImplicitConversionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_LIFTOFF_CALL_ABSTRACT_NULL_TYPE_IMPLICIT_CONVERSION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Test that calling a function expecting any ref accepts the abstract null
        // type argument (nullref, nullfuncref, nullexternref).
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl WasmGCTestRunWasmTurbofanCallAbstractNullTypeImplicitConversionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_TURBOFAN_CALL_ABSTRACT_NULL_TYPE_IMPLICIT_CONVERSION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Test that calling a function expecting any ref accepts the abstract null
        // type argument (nullref, nullfuncref, nullexternref).
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffCallAbstractNullTypeImplicitConversionTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmLiftoffCallAbstractNullTypeImplicitConversionTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmLiftoffCallAbstractNullTypeImplicitConversionTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmLiftoffCallAbstractNullTypeImplicitConversionTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmLiftoffCallAbstractNullTypeImplicitConversionTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmLiftoffCallAbstractNullTypeImplicitConversionTest),
    pub setup: unsafe fn(
        *mut WasmGCTestRunWasmLiftoffCallAbstractNullTypeImplicitConversionTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_CALL_ABSTRACT_NULL_TYPE_IMPLICIT_CONVERSION_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmLiftoffCallAbstractNullTypeImplicitConversionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmLiftoffCallAbstractNullTypeImplicitConversionTestVtable {
        destroy: WasmGCTestRunWasmLiftoffCallAbstractNullTypeImplicitConversionTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmLiftoffCallAbstractNullTypeImplicitConversionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmLiftoffCallAbstractNullTypeImplicitConversionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanCallAbstractNullTypeImplicitConversionTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmTurbofanCallAbstractNullTypeImplicitConversionTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmTurbofanCallAbstractNullTypeImplicitConversionTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmTurbofanCallAbstractNullTypeImplicitConversionTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmTurbofanCallAbstractNullTypeImplicitConversionTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmTurbofanCallAbstractNullTypeImplicitConversionTest),
    pub setup: unsafe fn(
        *mut WasmGCTestRunWasmTurbofanCallAbstractNullTypeImplicitConversionTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_CALL_ABSTRACT_NULL_TYPE_IMPLICIT_CONVERSION_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmTurbofanCallAbstractNullTypeImplicitConversionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmTurbofanCallAbstractNullTypeImplicitConversionTestVtable {
        destroy: WasmGCTestRunWasmTurbofanCallAbstractNullTypeImplicitConversionTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmTurbofanCallAbstractNullTypeImplicitConversionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmTurbofanCallAbstractNullTypeImplicitConversionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_wasm_cast_null_ref(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let to_non_null = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_REF_NULL as u8,
                to_byte_value_type_code(NONE_CODE),
                EXPR_REF_AS_NON_NULL as u8,
                EXPR_REF_IS_NULL as u8,
                EXPR_END as u8,
            ] as *const [u8; 5] as *const u8,
            __size: 5,
        },
    );
    let to_array = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_REF_NULL as u8,
                to_byte_value_type_code(NONE_CODE),
                GC_PREFIX as u8,
                EXPR_REF_CAST as u8,
                to_byte_value_type_code(ARRAY_REF_CODE),
                EXPR_REF_IS_NULL as u8,
                EXPR_END as u8,
            ] as *const [u8; 7] as *const u8,
            __size: 7,
        },
    );
    let to_struct = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_REF_NULL as u8,
                to_byte_value_type_code(NONE_CODE),
                GC_PREFIX as u8,
                EXPR_REF_CAST as u8,
                to_byte_value_type_code(STRUCT_REF_CODE),
                EXPR_REF_IS_NULL as u8,
                EXPR_END as u8,
            ] as *const [u8; 7] as *const u8,
            __size: 7,
        },
    );
    let to_i31 = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_REF_NULL as u8,
                to_byte_value_type_code(NONE_CODE),
                GC_PREFIX as u8,
                EXPR_REF_CAST as u8,
                to_byte_value_type_code(I31_REF_CODE),
                EXPR_REF_IS_NULL as u8,
                EXPR_END as u8,
            ] as *const [u8; 7] as *const u8,
            __size: 7,
        },
    );
    let struct_idx = WasmGCTester::define_struct(
        tester,
        InitializerListValueType {
            __begin: &[pair::<ValueType, bool>::with_u1_independent_value_type(WASM_I32, true)]
                as *const [pair<ValueType, bool>; 1] as *const pair<ValueType, bool>,
            __size: 1,
        },
        NO_SUPER_TYPE,
        false,
    )
    .ref_index();
    let to_struct_idx = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_REF_NULL as u8,
                to_byte_value_type_code(NONE_CODE),
                GC_PREFIX as u8,
                EXPR_REF_CAST as u8,
                to_byte_module_type_index(struct_idx),
                EXPR_REF_IS_NULL as u8,
                EXPR_END as u8,
            ] as *const [u8; 7] as *const u8,
            __size: 7,
        },
    );
    WasmGCTester::compile_module(tester);
    // ref.cast traps on null.
    WasmGCTester::check_has_thrown(tester, to_non_null as u32, rt::EMPTY.as_ptr());
    WasmGCTester::check_has_thrown(tester, to_array as u32, rt::EMPTY.as_ptr());
    WasmGCTester::check_has_thrown(tester, to_struct as u32, rt::EMPTY.as_ptr());
    WasmGCTester::check_has_thrown(tester, to_i31 as u32, rt::EMPTY.as_ptr());
    WasmGCTester::check_has_thrown(tester, to_struct_idx as u32, rt::EMPTY.as_ptr());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffCastNullRefTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmLiftoffCastNullRefTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_cast_null_ref(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_CAST_NULL_REF_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_cast_null_ref_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_CAST_NULL_REF_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmLiftoffCastNullRefTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_CastNullRef".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1638,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1638,
            ),
            UniquePtrWasmGCTestRunWasmLiftoffCastNullRefTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmLiftoffCastNullRefTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmLiftoffCastNullRefTest>::new_wasm_gc_test_run_wasm_liftoff_cast_null_ref_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanCastNullRefTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmTurbofanCastNullRefTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_cast_null_ref(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_CAST_NULL_REF_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_cast_null_ref_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_CAST_NULL_REF_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmTurbofanCastNullRefTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_CastNullRef".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1638,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1638,
            ),
            UniquePtrWasmGCTestRunWasmTurbofanCastNullRefTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmTurbofanCastNullRefTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmTurbofanCastNullRefTest>::new_wasm_gc_test_run_wasm_turbofan_cast_null_ref_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTestRunWasmLiftoffCastNullRefTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_LIFTOFF_CAST_NULL_REF_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl WasmGCTestRunWasmTurbofanCastNullRefTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_TURBOFAN_CAST_NULL_REF_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffCastNullRefTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmLiftoffCastNullRefTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmLiftoffCastNullRefTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmLiftoffCastNullRefTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmLiftoffCastNullRefTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmLiftoffCastNullRefTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmLiftoffCastNullRefTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_CAST_NULL_REF_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmLiftoffCastNullRefTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmLiftoffCastNullRefTestVtable {
        destroy: WasmGCTestRunWasmLiftoffCastNullRefTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmLiftoffCastNullRefTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmLiftoffCastNullRefTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanCastNullRefTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmTurbofanCastNullRefTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmTurbofanCastNullRefTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmTurbofanCastNullRefTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmTurbofanCastNullRefTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmTurbofanCastNullRefTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmTurbofanCastNullRefTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_CAST_NULL_REF_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmTurbofanCastNullRefTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmTurbofanCastNullRefTestVtable {
        destroy: WasmGCTestRunWasmTurbofanCastNullRefTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmTurbofanCastNullRefTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmTurbofanCastNullRefTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_wasm_call_reftype_parameters(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let type_ = WasmGCTester::define_struct(
        tester,
        InitializerListValueType {
            __begin: &[pair::<ValueType, bool>::with_u1_independent_value_type(WASM_I32, true)]
                as *const [pair<ValueType, bool>; 1] as *const pair<ValueType, bool>,
            __size: 1,
        },
        NO_SUPER_TYPE,
        false,
    );
    let type_index = type_.ref_index();
    let ref_type = ref_null(type_);
    let mut sig_types: [ValueType; 9] = [
        WASM_I32.to_value_type(),
        ref_type,
        ref_type,
        ref_type,
        ref_type,
        WASM_I32.to_value_type(),
        WASM_I32.to_value_type(),
        WASM_I32.to_value_type(),
        WASM_I32.to_value_type(),
    ];
    let mut sig = Signature::<ValueType>::new(1, 8, &raw mut sig_types as *const ValueType);
    let adder = WasmGCTester::define_function(
        tester,
        &raw mut sig,
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_LOCAL_GET as u8,
                0u8,
                GC_PREFIX as u8,
                EXPR_STRUCT_GET as u8,
                to_byte_module_type_index(type_index),
                0u8,
                EXPR_LOCAL_GET as u8,
                1u8,
                GC_PREFIX as u8,
                EXPR_STRUCT_GET as u8,
                to_byte_module_type_index(type_index),
                0u8,
                EXPR_LOCAL_GET as u8,
                2u8,
                GC_PREFIX as u8,
                EXPR_STRUCT_GET as u8,
                to_byte_module_type_index(type_index),
                0u8,
                EXPR_LOCAL_GET as u8,
                3u8,
                GC_PREFIX as u8,
                EXPR_STRUCT_GET as u8,
                to_byte_module_type_index(type_index),
                0u8,
                EXPR_LOCAL_GET as u8,
                4u8,
                EXPR_LOCAL_GET as u8,
                5u8,
                EXPR_LOCAL_GET as u8,
                6u8,
                EXPR_LOCAL_GET as u8,
                7u8,
                EXPR_I32_ADD as u8,
                EXPR_I32_ADD as u8,
                EXPR_I32_ADD as u8,
                EXPR_I32_ADD as u8,
                EXPR_I32_ADD as u8,
                EXPR_I32_ADD as u8,
                EXPR_I32_ADD as u8,
                EXPR_END as u8,
            ] as *const [u8; 40] as *const u8,
            __size: 40,
        },
    );
    let caller = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (2 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((2i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((2i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW as u8,
                to_byte_module_type_index(type_index),
                EXPR_I32_CONST as u8,
                (4 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((4i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((4i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((4i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((4i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW as u8,
                to_byte_module_type_index(type_index),
                EXPR_I32_CONST as u8,
                (8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((8i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((8i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((8i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((8i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW as u8,
                to_byte_module_type_index(type_index),
                EXPR_I32_CONST as u8,
                (16 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((16i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((16i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((16i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW as u8,
                to_byte_module_type_index(type_index),
                EXPR_I32_CONST as u8,
                (32 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((32i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((32i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((32i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (64 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((64i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((64i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((64i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (128 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((128i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((128i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((128i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((128i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((256i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((256i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((256i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((256i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_CALL_FUNCTION as u8,
                adder,
                EXPR_END as u8,
            ] as *const [u8; 63] as *const u8,
            __size: 63,
        },
    );
    WasmGCTester::compile_module(tester);
    WasmGCTester::check_result(tester, caller as u32, 510);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffCallReftypeParametersTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmLiftoffCallReftypeParametersTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_call_reftype_parameters(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_CALL_REFTYPE_PARAMETERS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_call_reftype_parameters_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_CALL_REFTYPE_PARAMETERS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmLiftoffCallReftypeParametersTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_CallReftypeParameters".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1672,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1672,
            ),
            UniquePtrWasmGCTestRunWasmLiftoffCallReftypeParametersTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmLiftoffCallReftypeParametersTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmLiftoffCallReftypeParametersTest>::new_wasm_gc_test_run_wasm_liftoff_call_reftype_parameters_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanCallReftypeParametersTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmTurbofanCallReftypeParametersTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_call_reftype_parameters(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_CALL_REFTYPE_PARAMETERS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_call_reftype_parameters_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_CALL_REFTYPE_PARAMETERS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmTurbofanCallReftypeParametersTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_CallReftypeParameters".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1672,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1672,
            ),
            UniquePtrWasmGCTestRunWasmTurbofanCallReftypeParametersTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmTurbofanCallReftypeParametersTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmTurbofanCallReftypeParametersTest>::new_wasm_gc_test_run_wasm_turbofan_call_reftype_parameters_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTestRunWasmLiftoffCallReftypeParametersTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_LIFTOFF_CALL_REFTYPE_PARAMETERS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl WasmGCTestRunWasmTurbofanCallReftypeParametersTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_TURBOFAN_CALL_REFTYPE_PARAMETERS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffCallReftypeParametersTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmLiftoffCallReftypeParametersTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmLiftoffCallReftypeParametersTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmLiftoffCallReftypeParametersTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmLiftoffCallReftypeParametersTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmLiftoffCallReftypeParametersTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmLiftoffCallReftypeParametersTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_CALL_REFTYPE_PARAMETERS_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmLiftoffCallReftypeParametersTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmLiftoffCallReftypeParametersTestVtable {
        destroy: WasmGCTestRunWasmLiftoffCallReftypeParametersTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmLiftoffCallReftypeParametersTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmLiftoffCallReftypeParametersTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanCallReftypeParametersTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmTurbofanCallReftypeParametersTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmTurbofanCallReftypeParametersTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmTurbofanCallReftypeParametersTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmTurbofanCallReftypeParametersTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmTurbofanCallReftypeParametersTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmTurbofanCallReftypeParametersTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_CALL_REFTYPE_PARAMETERS_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmTurbofanCallReftypeParametersTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmTurbofanCallReftypeParametersTestVtable {
        destroy: WasmGCTestRunWasmTurbofanCallReftypeParametersTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmTurbofanCallReftypeParametersTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmTurbofanCallReftypeParametersTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_wasm_abstract_type_checks(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let array = WasmGCTester::define_array(tester, WASM_I32.to_value_type(), true, NO_SUPER_TYPE, false);
    let array_index = array.ref_index();
    let struct_type = WasmGCTester::define_struct(
        tester,
        InitializerListValueType {
            __begin: &[pair::<ValueType, bool>::with_u1_independent_value_type(WASM_I32, true)]
                as *const [pair<ValueType, bool>; 1] as *const pair<ValueType, bool>,
            __size: 1,
        },
        NO_SUPER_TYPE,
        false,
    );
    let struct_index = struct_type.ref_index();
    let function_index = WasmGCTester::define_function(
        tester,
        TestSignatures::v_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> { __begin: &[EXPR_END as u8] as *const [u8; 1] as *const u8, __size: 1 },
    );
    let sig_index = ModuleTypeIndex { base: TypeIndex { index: 2 } };
    let sig = HeapType::index(
        sig_index,
        StrongAlias::<SharedFlagTag, bool>::from_move(false),
        RefTypeKind::Function,
        Exactness::AnySubtype,
    );
    // This is just so func_index counts as "declared".
    WasmGCTester::add_global(
        tester,
        ValueType::ref_null(sig),
        false,
        WasmInitExpr::ref_func_const(function_index as u32),
    );
    let struct_check_null = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_REF_NULL as u8,
                to_byte_value_type_code(ANY_REF_CODE),
                GC_PREFIX as u8,
                EXPR_REF_TEST as u8,
                to_byte_value_type_code(STRUCT_REF_CODE),
                EXPR_END as u8,
            ] as *const [u8; 6] as *const u8,
            __size: 6,
        },
    );
    let array_check_null = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_REF_NULL as u8,
                to_byte_value_type_code(ANY_REF_CODE),
                GC_PREFIX as u8,
                EXPR_REF_TEST as u8,
                to_byte_value_type_code(ARRAY_REF_CODE),
                EXPR_END as u8,
            ] as *const [u8; 6] as *const u8,
            __size: 6,
        },
    );
    let i31_check_null = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_REF_NULL as u8,
                to_byte_value_type_code(ANY_REF_CODE),
                GC_PREFIX as u8,
                EXPR_REF_TEST as u8,
                to_byte_value_type_code(I31_REF_CODE),
                EXPR_END as u8,
            ] as *const [u8; 6] as *const u8,
            __size: 6,
        },
    );
    let struct_cast_null = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_REF_NULL as u8,
                to_byte_value_type_code(ANY_REF_CODE),
                GC_PREFIX as u8,
                EXPR_REF_CAST as u8,
                to_byte_value_type_code(STRUCT_REF_CODE),
                EXPR_DROP as u8,
                EXPR_I32_CONST as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_END as u8,
            ] as *const [u8; 13] as *const u8,
            __size: 13,
        },
    );
    let array_cast_null = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_REF_NULL as u8,
                to_byte_value_type_code(ANY_REF_CODE),
                GC_PREFIX as u8,
                EXPR_REF_CAST as u8,
                to_byte_value_type_code(ARRAY_REF_CODE),
                EXPR_DROP as u8,
                EXPR_I32_CONST as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_END as u8,
            ] as *const [u8; 13] as *const u8,
            __size: 13,
        },
    );
    let i31_cast_null = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_REF_NULL as u8,
                to_byte_value_type_code(ANY_REF_CODE),
                GC_PREFIX as u8,
                EXPR_REF_CAST as u8,
                to_byte_value_type_code(I31_REF_CODE),
                EXPR_DROP as u8,
                EXPR_I32_CONST as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_END as u8,
            ] as *const [u8; 13] as *const u8,
            __size: 13,
        },
    );
    let struct_check_success = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[WASM_ANY_REF.base.to_value_type()] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW_DEFAULT as u8,
                to_byte_module_type_index(struct_index),
                EXPR_LOCAL_SET as u8,
                0,
                EXPR_LOCAL_GET as u8,
                0,
                GC_PREFIX as u8,
                EXPR_REF_TEST as u8,
                to_byte_value_type_code(STRUCT_REF_CODE),
                EXPR_END as u8,
            ] as *const [u8; 11] as *const u8,
            __size: 11,
        },
    );
    let struct_check_failure = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[WASM_ANY_REF.base.to_value_type()] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_REF_I31 as u8,
                EXPR_LOCAL_SET as u8,
                0,
                EXPR_LOCAL_GET as u8,
                0,
                GC_PREFIX as u8,
                EXPR_REF_TEST as u8,
                to_byte_value_type_code(STRUCT_REF_CODE),
                EXPR_END as u8,
            ] as *const [u8; 16] as *const u8,
            __size: 16,
        },
    );
    let array_check_success = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[WASM_ANY_REF.base.to_value_type()] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_NEW_DEFAULT as u8,
                to_byte_module_type_index(array_index),
                EXPR_LOCAL_SET as u8,
                0u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                GC_PREFIX as u8,
                EXPR_REF_TEST as u8,
                to_byte_value_type_code(ARRAY_REF_CODE),
                EXPR_END as u8,
            ] as *const [u8; 17] as *const u8,
            __size: 17,
        },
    );
    let array_check_failure = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[WASM_ANY_REF.base.to_value_type()] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW_DEFAULT as u8,
                to_byte_module_type_index(struct_index),
                EXPR_LOCAL_SET as u8,
                0,
                EXPR_LOCAL_GET as u8,
                0,
                GC_PREFIX as u8,
                EXPR_REF_TEST as u8,
                to_byte_value_type_code(ARRAY_REF_CODE),
                EXPR_END as u8,
            ] as *const [u8; 11] as *const u8,
            __size: 11,
        },
    );
    let i31_check_success = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[WASM_ANY_REF.base.to_value_type()] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_REF_I31 as u8,
                EXPR_LOCAL_SET as u8,
                0,
                EXPR_LOCAL_GET as u8,
                0,
                GC_PREFIX as u8,
                EXPR_REF_TEST as u8,
                to_byte_value_type_code(I31_REF_CODE),
                EXPR_END as u8,
            ] as *const [u8; 16] as *const u8,
            __size: 16,
        },
    );
    let i31_check_failure = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[WASM_ANY_REF.base.to_value_type()] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_NEW_DEFAULT as u8,
                to_byte_module_type_index(array_index),
                EXPR_LOCAL_SET as u8,
                0u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                GC_PREFIX as u8,
                EXPR_REF_TEST as u8,
                to_byte_value_type_code(I31_REF_CODE),
                EXPR_END as u8,
            ] as *const [u8; 17] as *const u8,
            __size: 17,
        },
    );
    let struct_cast_success = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[WASM_ANY_REF.base.to_value_type()] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW_DEFAULT as u8,
                to_byte_module_type_index(struct_index),
                EXPR_LOCAL_SET as u8,
                0u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                GC_PREFIX as u8,
                EXPR_REF_CAST as u8,
                to_byte_value_type_code(STRUCT_REF_CODE),
                EXPR_DROP as u8,
                EXPR_I32_CONST as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_END as u8,
            ] as *const [u8; 18] as *const u8,
            __size: 18,
        },
    );
    let struct_cast_failure = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[WASM_ANY_REF.base.to_value_type()] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_REF_I31 as u8,
                EXPR_LOCAL_SET as u8,
                0u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                GC_PREFIX as u8,
                EXPR_REF_CAST as u8,
                to_byte_value_type_code(STRUCT_REF_CODE),
                EXPR_DROP as u8,
                EXPR_I32_CONST as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_END as u8,
            ] as *const [u8; 23] as *const u8,
            __size: 23,
        },
    );
    let array_cast_success = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[WASM_ANY_REF.base.to_value_type()] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_NEW_DEFAULT as u8,
                to_byte_module_type_index(array_index),
                EXPR_LOCAL_SET as u8,
                0u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                GC_PREFIX as u8,
                EXPR_REF_CAST as u8,
                to_byte_value_type_code(ARRAY_REF_CODE),
                EXPR_DROP as u8,
                EXPR_I32_CONST as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_END as u8,
            ] as *const [u8; 24] as *const u8,
            __size: 24,
        },
    );
    let array_cast_failure = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[WASM_ANY_REF.base.to_value_type()] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_REF_I31 as u8,
                EXPR_LOCAL_SET as u8,
                0u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                GC_PREFIX as u8,
                EXPR_REF_CAST as u8,
                to_byte_value_type_code(ARRAY_REF_CODE),
                EXPR_DROP as u8,
                EXPR_I32_CONST as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_END as u8,
            ] as *const [u8; 23] as *const u8,
            __size: 23,
        },
    );
    let i31_cast_success = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[WASM_ANY_REF.base.to_value_type()] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_REF_I31 as u8,
                EXPR_LOCAL_SET as u8,
                0u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                GC_PREFIX as u8,
                EXPR_REF_CAST as u8,
                to_byte_value_type_code(I31_REF_CODE),
                EXPR_DROP as u8,
                EXPR_I32_CONST as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_END as u8,
            ] as *const [u8; 23] as *const u8,
            __size: 23,
        },
    );
    let i31_cast_failure = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[WASM_ANY_REF.base.to_value_type()] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_NEW_DEFAULT as u8,
                to_byte_module_type_index(array_index),
                EXPR_LOCAL_SET as u8,
                0u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                GC_PREFIX as u8,
                EXPR_REF_CAST as u8,
                to_byte_value_type_code(I31_REF_CODE),
                EXPR_DROP as u8,
                EXPR_I32_CONST as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_END as u8,
            ] as *const [u8; 24] as *const u8,
            __size: 24,
        },
    );
    let br_on_struct_taken = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[WASM_ANY_REF.base.to_value_type()] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW_DEFAULT as u8,
                to_byte_module_type_index(struct_index),
                EXPR_LOCAL_SET as u8,
                0u8,
                EXPR_BLOCK as u8,
                if matches!(WASM_STRUCT_REF.base.base.kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
                (HeapType::code(&WASM_STRUCT_REF.heap_type()) & 0x7f) as u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                GC_PREFIX as u8,
                EXPR_BR_ON_CAST as u8,
                1u8,
                0u8,
                to_byte_value_type_code(ANY_REF_CODE),
                to_byte_value_type_code(STRUCT_REF_CODE),
                EXPR_I32_CONST as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_RETURN as u8,
                EXPR_END as u8,
                GC_PREFIX as u8,
                EXPR_REF_TEST as u8,
                to_byte_value_type_code(STRUCT_REF_CODE),
                EXPR_END as u8,
            ] as *const [u8; 28] as *const u8,
            __size: 28,
        },
    );
    let br_on_struct_not_taken = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[WASM_ANY_REF.base.to_value_type()] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_REF_NULL as u8,
                to_byte_value_type_code(NONE_CODE),
                EXPR_LOCAL_SET as u8,
                0u8,
                EXPR_BLOCK as u8,
                if matches!(WASM_STRUCT_REF.base.base.kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
                (HeapType::code(&WASM_STRUCT_REF.heap_type()) & 0x7f) as u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                GC_PREFIX as u8,
                EXPR_BR_ON_CAST as u8,
                1u8,
                0u8,
                to_byte_value_type_code(ANY_REF_CODE),
                to_byte_value_type_code(STRUCT_REF_CODE),
                EXPR_I32_CONST as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_RETURN as u8,
                EXPR_END as u8,
                GC_PREFIX as u8,
                EXPR_REF_TEST as u8,
                to_byte_value_type_code(STRUCT_REF_CODE),
                EXPR_END as u8,
            ] as *const [u8; 27] as *const u8,
            __size: 27,
        },
    );
    let br_on_array_taken = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[WASM_ANY_REF.base.to_value_type()] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_NEW_DEFAULT as u8,
                to_byte_module_type_index(array_index),
                EXPR_LOCAL_SET as u8,
                0u8,
                EXPR_BLOCK as u8,
                if matches!(WASM_ARRAY_REF.base.base.kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
                (HeapType::code(&WASM_ARRAY_REF.heap_type()) & 0x7f) as u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                GC_PREFIX as u8,
                EXPR_BR_ON_CAST as u8,
                1u8,
                0u8,
                to_byte_value_type_code(ANY_REF_CODE),
                to_byte_value_type_code(ARRAY_REF_CODE),
                EXPR_I32_CONST as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_RETURN as u8,
                EXPR_END as u8,
                GC_PREFIX as u8,
                EXPR_REF_TEST as u8,
                to_byte_value_type_code(ARRAY_REF_CODE),
                EXPR_END as u8,
            ] as *const [u8; 34] as *const u8,
            __size: 34,
        },
    );
    let br_on_array_not_taken = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[WASM_ANY_REF.base.to_value_type()] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_REF_I31 as u8,
                EXPR_LOCAL_SET as u8,
                0u8,
                EXPR_BLOCK as u8,
                if matches!(WASM_ARRAY_REF.base.base.kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
                (HeapType::code(&WASM_ARRAY_REF.heap_type()) & 0x7f) as u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                GC_PREFIX as u8,
                EXPR_BR_ON_CAST as u8,
                1u8,
                0u8,
                to_byte_value_type_code(ANY_REF_CODE),
                to_byte_value_type_code(ARRAY_REF_CODE),
                EXPR_I32_CONST as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_RETURN as u8,
                EXPR_END as u8,
                GC_PREFIX as u8,
                EXPR_REF_TEST as u8,
                to_byte_value_type_code(ARRAY_REF_CODE),
                EXPR_END as u8,
            ] as *const [u8; 33] as *const u8,
            __size: 33,
        },
    );
    let br_on_i31_taken = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[WASM_ANY_REF.base.to_value_type()] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_REF_I31 as u8,
                EXPR_LOCAL_SET as u8,
                0u8,
                EXPR_BLOCK as u8,
                if matches!(WASM_I31_REF.base.base.kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
                (HeapType::code(&WASM_I31_REF.heap_type()) & 0x7f) as u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                GC_PREFIX as u8,
                EXPR_BR_ON_CAST as u8,
                1u8,
                0u8,
                to_byte_value_type_code(ANY_REF_CODE),
                to_byte_value_type_code(I31_REF_CODE),
                EXPR_I32_CONST as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_RETURN as u8,
                EXPR_END as u8,
                GC_PREFIX as u8,
                EXPR_REF_TEST as u8,
                to_byte_value_type_code(I31_REF_CODE),
                EXPR_END as u8,
            ] as *const [u8; 33] as *const u8,
            __size: 33,
        },
    );
    let br_on_i31_not_taken = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[WASM_ANY_REF.base.to_value_type()] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_NEW_DEFAULT as u8,
                to_byte_module_type_index(array_index),
                EXPR_LOCAL_SET as u8,
                0u8,
                EXPR_BLOCK as u8,
                if matches!(WASM_I31_REF.base.base.kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
                (HeapType::code(&WASM_I31_REF.heap_type()) & 0x7f) as u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                GC_PREFIX as u8,
                EXPR_BR_ON_CAST as u8,
                1u8,
                0u8,
                to_byte_value_type_code(ANY_REF_CODE),
                to_byte_value_type_code(I31_REF_CODE),
                EXPR_I32_CONST as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_RETURN as u8,
                EXPR_END as u8,
                GC_PREFIX as u8,
                EXPR_REF_TEST as u8,
                to_byte_value_type_code(I31_REF_CODE),
                EXPR_END as u8,
            ] as *const [u8; 34] as *const u8,
            __size: 34,
        },
    );
    let br_on_non_struct_not_taken = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[WASM_ANY_REF.base.to_value_type()] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW_DEFAULT as u8,
                to_byte_module_type_index(struct_index),
                EXPR_LOCAL_SET as u8,
                0u8,
                EXPR_BLOCK as u8,
                if matches!(WASM_ANY_REF.base.base.kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
                (HeapType::code(&WASM_ANY_REF.heap_type()) & 0x7f) as u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                GC_PREFIX as u8,
                EXPR_BR_ON_CAST_FAIL as u8,
                1u8,
                0u8,
                to_byte_value_type_code(ANY_REF_CODE),
                to_byte_value_type_code(STRUCT_REF_CODE),
                EXPR_I32_CONST as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_RETURN as u8,
                EXPR_END as u8,
                GC_PREFIX as u8,
                EXPR_REF_TEST as u8,
                to_byte_value_type_code(STRUCT_REF_CODE),
                EXPR_END as u8,
            ] as *const [u8; 28] as *const u8,
            __size: 28,
        },
    );
    let br_on_non_struct_taken = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[WASM_ANY_REF.base.to_value_type()] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_REF_NULL as u8,
                to_byte_value_type_code(NONE_CODE),
                EXPR_LOCAL_SET as u8,
                0u8,
                EXPR_BLOCK as u8,
                if matches!(WASM_ANY_REF.base.base.kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
                (HeapType::code(&WASM_ANY_REF.heap_type()) & 0x7f) as u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                GC_PREFIX as u8,
                EXPR_BR_ON_CAST_FAIL as u8,
                1u8,
                0u8,
                to_byte_value_type_code(ANY_REF_CODE),
                to_byte_value_type_code(STRUCT_REF_CODE),
                EXPR_I32_CONST as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_RETURN as u8,
                EXPR_END as u8,
                GC_PREFIX as u8,
                EXPR_REF_TEST as u8,
                to_byte_value_type_code(STRUCT_REF_CODE),
                EXPR_END as u8,
            ] as *const [u8; 27] as *const u8,
            __size: 27,
        },
    );
    let br_on_non_array_not_taken = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[WASM_ANY_REF.base.to_value_type()] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_NEW_DEFAULT as u8,
                to_byte_module_type_index(array_index),
                EXPR_LOCAL_SET as u8,
                0u8,
                EXPR_BLOCK as u8,
                if matches!(WASM_ANY_REF.base.base.kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
                (HeapType::code(&WASM_ANY_REF.heap_type()) & 0x7f) as u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                GC_PREFIX as u8,
                EXPR_BR_ON_CAST_FAIL as u8,
                1u8,
                0u8,
                to_byte_value_type_code(ANY_REF_CODE),
                to_byte_value_type_code(ARRAY_REF_CODE),
                EXPR_I32_CONST as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_RETURN as u8,
                EXPR_END as u8,
                GC_PREFIX as u8,
                EXPR_REF_TEST as u8,
                to_byte_value_type_code(ARRAY_REF_CODE),
                EXPR_END as u8,
            ] as *const [u8; 34] as *const u8,
            __size: 34,
        },
    );
    let br_on_non_array_taken = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[WASM_ANY_REF.base.to_value_type()] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_REF_I31 as u8,
                EXPR_LOCAL_SET as u8,
                0u8,
                EXPR_BLOCK as u8,
                if matches!(WASM_ANY_REF.base.base.kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
                (HeapType::code(&WASM_ANY_REF.heap_type()) & 0x7f) as u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                GC_PREFIX as u8,
                EXPR_BR_ON_CAST_FAIL as u8,
                1u8,
                0u8,
                to_byte_value_type_code(ANY_REF_CODE),
                to_byte_value_type_code(ARRAY_REF_CODE),
                EXPR_I32_CONST as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_RETURN as u8,
                EXPR_END as u8,
                GC_PREFIX as u8,
                EXPR_REF_TEST as u8,
                to_byte_value_type_code(ARRAY_REF_CODE),
                EXPR_END as u8,
            ] as *const [u8; 33] as *const u8,
            __size: 33,
        },
    );
    let br_on_non_i31_not_taken = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[WASM_ANY_REF.base.to_value_type()] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_REF_I31 as u8,
                EXPR_LOCAL_SET as u8,
                0u8,
                EXPR_BLOCK as u8,
                if matches!(WASM_ANY_REF.base.base.kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
                (HeapType::code(&WASM_ANY_REF.heap_type()) & 0x7f) as u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                GC_PREFIX as u8,
                EXPR_BR_ON_CAST_FAIL as u8,
                1u8,
                0u8,
                to_byte_value_type_code(ANY_REF_CODE),
                to_byte_value_type_code(I31_REF_CODE),
                EXPR_I32_CONST as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_RETURN as u8,
                EXPR_END as u8,
                GC_PREFIX as u8,
                EXPR_REF_TEST as u8,
                to_byte_value_type_code(I31_REF_CODE),
                EXPR_END as u8,
            ] as *const [u8; 33] as *const u8,
            __size: 33,
        },
    );
    let br_on_non_i31_taken = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[WASM_ANY_REF.base.to_value_type()] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_NEW_DEFAULT as u8,
                to_byte_module_type_index(array_index),
                EXPR_LOCAL_SET as u8,
                0u8,
                EXPR_BLOCK as u8,
                if matches!(WASM_ANY_REF.base.base.kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
                (HeapType::code(&WASM_ANY_REF.heap_type()) & 0x7f) as u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                GC_PREFIX as u8,
                EXPR_BR_ON_CAST_FAIL as u8,
                1u8,
                0u8,
                to_byte_value_type_code(ANY_REF_CODE),
                to_byte_value_type_code(I31_REF_CODE),
                EXPR_I32_CONST as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_RETURN as u8,
                EXPR_END as u8,
                GC_PREFIX as u8,
                EXPR_REF_TEST as u8,
                to_byte_value_type_code(I31_REF_CODE),
                EXPR_END as u8,
            ] as *const [u8; 34] as *const u8,
            __size: 34,
        },
    );
    WasmGCTester::compile_module(tester);
    WasmGCTester::check_result(tester, struct_check_null as u32, 0);
    WasmGCTester::check_result(tester, array_check_null as u32, 0);
    WasmGCTester::check_result(tester, i31_check_null as u32, 0);
    WasmGCTester::check_has_thrown(tester, struct_cast_null as u32, rt::EMPTY.as_ptr());
    WasmGCTester::check_has_thrown(tester, array_cast_null as u32, rt::EMPTY.as_ptr());
    WasmGCTester::check_has_thrown(tester, i31_cast_null as u32, rt::EMPTY.as_ptr());
    WasmGCTester::check_result(tester, struct_check_success as u32, 1);
    WasmGCTester::check_result(tester, array_check_success as u32, 1);
    WasmGCTester::check_result(tester, i31_check_success as u32, 1);
    WasmGCTester::check_result(tester, struct_check_failure as u32, 0);
    WasmGCTester::check_result(tester, array_check_failure as u32, 0);
    WasmGCTester::check_result(tester, i31_check_failure as u32, 0);
    WasmGCTester::check_result(tester, struct_cast_success as u32, 1);
    WasmGCTester::check_result(tester, array_cast_success as u32, 1);
    WasmGCTester::check_result(tester, i31_cast_success as u32, 1);
    WasmGCTester::check_has_thrown(tester, struct_cast_failure as u32, rt::EMPTY.as_ptr());
    WasmGCTester::check_has_thrown(tester, array_cast_failure as u32, rt::EMPTY.as_ptr());
    WasmGCTester::check_has_thrown(tester, i31_cast_failure as u32, rt::EMPTY.as_ptr());
    WasmGCTester::check_result(tester, br_on_struct_taken as u32, 1);
    WasmGCTester::check_result(tester, br_on_struct_not_taken as u32, 0);
    WasmGCTester::check_result(tester, br_on_array_taken as u32, 1);
    WasmGCTester::check_result(tester, br_on_array_not_taken as u32, 0);
    WasmGCTester::check_result(tester, br_on_i31_taken as u32, 1);
    WasmGCTester::check_result(tester, br_on_i31_not_taken as u32, 0);
    WasmGCTester::check_result(tester, br_on_non_struct_taken as u32, 0);
    WasmGCTester::check_result(tester, br_on_non_struct_not_taken as u32, 1);
    WasmGCTester::check_result(tester, br_on_non_array_taken as u32, 0);
    WasmGCTester::check_result(tester, br_on_non_array_not_taken as u32, 1);
    WasmGCTester::check_result(tester, br_on_non_i31_taken as u32, 0);
    WasmGCTester::check_result(tester, br_on_non_i31_not_taken as u32, 1);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffAbstractTypeChecksTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmLiftoffAbstractTypeChecksTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_abstract_type_checks(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_ABSTRACT_TYPE_CHECKS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_abstract_type_checks_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_ABSTRACT_TYPE_CHECKS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmLiftoffAbstractTypeChecksTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_AbstractTypeChecks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1710,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1710,
            ),
            UniquePtrWasmGCTestRunWasmLiftoffAbstractTypeChecksTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmLiftoffAbstractTypeChecksTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmLiftoffAbstractTypeChecksTest>::new_wasm_gc_test_run_wasm_liftoff_abstract_type_checks_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanAbstractTypeChecksTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmTurbofanAbstractTypeChecksTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_abstract_type_checks(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_ABSTRACT_TYPE_CHECKS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_abstract_type_checks_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_ABSTRACT_TYPE_CHECKS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmTurbofanAbstractTypeChecksTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_AbstractTypeChecks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1710,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1710,
            ),
            UniquePtrWasmGCTestRunWasmTurbofanAbstractTypeChecksTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmTurbofanAbstractTypeChecksTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmTurbofanAbstractTypeChecksTest>::new_wasm_gc_test_run_wasm_turbofan_abstract_type_checks_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTestRunWasmLiftoffAbstractTypeChecksTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_LIFTOFF_ABSTRACT_TYPE_CHECKS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl WasmGCTestRunWasmTurbofanAbstractTypeChecksTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_TURBOFAN_ABSTRACT_TYPE_CHECKS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffAbstractTypeChecksTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmLiftoffAbstractTypeChecksTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmLiftoffAbstractTypeChecksTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmLiftoffAbstractTypeChecksTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmLiftoffAbstractTypeChecksTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmLiftoffAbstractTypeChecksTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmLiftoffAbstractTypeChecksTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_ABSTRACT_TYPE_CHECKS_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmLiftoffAbstractTypeChecksTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmLiftoffAbstractTypeChecksTestVtable {
        destroy: WasmGCTestRunWasmLiftoffAbstractTypeChecksTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmLiftoffAbstractTypeChecksTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmLiftoffAbstractTypeChecksTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanAbstractTypeChecksTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmTurbofanAbstractTypeChecksTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmTurbofanAbstractTypeChecksTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmTurbofanAbstractTypeChecksTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmTurbofanAbstractTypeChecksTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmTurbofanAbstractTypeChecksTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmTurbofanAbstractTypeChecksTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_ABSTRACT_TYPE_CHECKS_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmTurbofanAbstractTypeChecksTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmTurbofanAbstractTypeChecksTestVtable {
        destroy: WasmGCTestRunWasmTurbofanAbstractTypeChecksTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmTurbofanAbstractTypeChecksTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmTurbofanAbstractTypeChecksTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// This flushed out a few bugs, so it serves as a regression test. It can also
/// be modified (made to run longer) to measure performance of casts.
pub unsafe fn run_wasm_casts_benchmark(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let super_type = WasmGCTester::define_struct(
        tester,
        InitializerListValueType {
            __begin: &[pair::<ValueType, bool>::with_u1_independent_value_type(WASM_I32, true)]
                as *const [pair<ValueType, bool>; 1] as *const pair<ValueType, bool>,
            __size: 1,
        },
        NO_SUPER_TYPE,
        false,
    );
    let super_type_2 = super_type.ref_index();
    let sub_type = WasmGCTester::define_struct(
        tester,
        InitializerListValueType {
            __begin: &[
                pair::<ValueType, bool>::with_u1_independent_value_type(WASM_I32, true),
                pair::<ValueType, bool>::with_u1_independent_value_type(WASM_I32, true),
            ] as *const [pair<ValueType, bool>; 2] as *const pair<ValueType, bool>,
            __size: 2,
        },
        super_type_2,
        false,
    );
    let sub_type_2 = sub_type.ref_index();
    let list_type =
        WasmGCTester::define_array(tester, WASM_STRUCT_REF.base.to_value_type(), true, NO_SUPER_TYPE, false);
    let list_type_2 = list_type.ref_index();
    let list =
        WasmGCTester::add_global(tester, ValueType::ref_null(list_type), true, WasmInitExpr::ref_null_const(list_type));
    let list_length: u32 = 1024;
    let i: u32 = 0;
    // List = new eqref[kListLength];
    // for (int i = 0; i < kListLength; ) {
    //   List[i] = new Super(i);
    //   i++;
    //   List[i] = new Sub(i, 0);
    //   i++;
    // }
    // return 42;  // Dummy value, due to test framework.
    let prepare = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[WASM_I32.to_value_type()] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                ((list_length & (1u32 << 7).wrapping_sub(1)) | 0x80) as u8,
                (((list_length as i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((list_length as i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((list_length as i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((list_length as i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_NEW_DEFAULT as u8,
                to_byte_module_type_index(list_type_2),
                EXPR_GLOBAL_SET as u8,
                list,
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_LOCAL_SET as u8,
                i as u8,
                EXPR_LOOP as u8,
                VOID_CODE,
                EXPR_GLOBAL_GET as u8,
                list,
                EXPR_LOCAL_GET as u8,
                i as u8,
                EXPR_LOCAL_GET as u8,
                i as u8,
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW as u8,
                to_byte_module_type_index(super_type_2),
                GC_PREFIX as u8,
                EXPR_ARRAY_SET as u8,
                to_byte_module_type_index(list_type_2),
                EXPR_LOCAL_GET as u8,
                i as u8,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_ADD as u8,
                EXPR_LOCAL_SET as u8,
                i as u8,
                EXPR_GLOBAL_GET as u8,
                list,
                EXPR_LOCAL_GET as u8,
                i as u8,
                EXPR_LOCAL_GET as u8,
                i as u8,
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW as u8,
                to_byte_module_type_index(sub_type_2),
                GC_PREFIX as u8,
                EXPR_ARRAY_SET as u8,
                to_byte_module_type_index(list_type_2),
                EXPR_LOCAL_GET as u8,
                i as u8,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_ADD as u8,
                EXPR_LOCAL_SET as u8,
                i as u8,
                EXPR_LOCAL_GET as u8,
                i as u8,
                EXPR_I32_CONST as u8,
                ((list_length & (1u32 << 7).wrapping_sub(1)) | 0x80) as u8,
                (((list_length as i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((list_length as i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((list_length as i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((list_length as i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_NE as u8,
                EXPR_BR_IF as u8,
                0u8,
                EXPR_END as u8,
                EXPR_I32_CONST as u8,
                42 & (1u8 << 7).wrapping_sub(1),
                EXPR_END as u8,
            ] as *const [u8; 72] as *const u8,
            __size: 72,
        },
    );
    let sum: u32 = 1; // Index of the local.
    let loops: u32 = 2;
    let iterations = loops * list_length;
    // sum = 0;
    // for (int i = 0; i < kIterations; i++) {
    //   sum += ref.cast<super>(List[i & kListLength]).x
    // }
    // return sum;
    let main_ = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType> {
            __begin: &[WASM_I32.to_value_type(), WASM_I32.to_value_type(), ValueType::ref_null(list_type)]
                as *const [ValueType; 3] as *const ValueType,
            __size: 3,
        },
        initializer_list::<u8> {
            __begin: &[
                EXPR_GLOBAL_GET as u8,
                list,
                EXPR_LOCAL_SET as u8,
                2u32 as u8,
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_LOCAL_SET as u8,
                sum as u8,
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_LOCAL_SET as u8,
                i as u8,
                EXPR_LOOP as u8,
                VOID_CODE,
                EXPR_LOCAL_GET as u8,
                sum as u8,
                EXPR_LOCAL_GET as u8,
                2u32 as u8,
                EXPR_LOCAL_GET as u8,
                i as u8,
                EXPR_I32_CONST as u8,
                (((list_length - 1) & (1u32 << 7).wrapping_sub(1)) | 0x80) as u8,
                ((((list_length - 1) as i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                ((((list_length - 1) as i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                ((((list_length - 1) as i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                (((list_length - 1) as i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_AND as u8,
                GC_PREFIX as u8,
                EXPR_ARRAY_GET as u8,
                to_byte_module_type_index(list_type_2),
                GC_PREFIX as u8,
                EXPR_REF_CAST as u8,
                to_byte_module_type_index(super_type_2),
                GC_PREFIX as u8,
                EXPR_STRUCT_GET as u8,
                to_byte_module_type_index(super_type_2),
                0u8,
                EXPR_I32_ADD as u8,
                EXPR_LOCAL_SET as u8,
                sum as u8,
                EXPR_LOCAL_GET as u8,
                i as u8,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_ADD as u8,
                EXPR_LOCAL_SET as u8,
                i as u8,
                EXPR_LOCAL_GET as u8,
                i as u8,
                EXPR_I32_CONST as u8,
                ((iterations & (1u32 << 7).wrapping_sub(1)) | 0x80) as u8,
                (((iterations as i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((iterations as i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((iterations as i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((iterations as i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_LT_S as u8,
                EXPR_BR_IF as u8,
                0u8,
                EXPR_END as u8,
                EXPR_LOCAL_GET as u8,
                sum as u8,
                EXPR_END as u8,
            ] as *const [u8; 62] as *const u8,
            __size: 62,
        },
    );
    WasmGCTester::compile_module(tester);
    WasmGCTester::check_result(tester, prepare as u32, 42);
    // Time this section to get a benchmark for subtyping checks.
    // Note: if you bump kIterations or kListLength, you may have to take i32
    // overflow into account.
    WasmGCTester::check_result(tester, main_ as u32, (list_length * (list_length - 1) / 2 * loops) as i32);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffCastsBenchmarkTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmLiftoffCastsBenchmarkTest {
    pub unsafe fn test_body(this: *mut Self) {
        // This flushed out a few bugs, so it serves as a regression test. It can also
        // be modified (made to run longer) to measure performance of casts.
        run_wasm_casts_benchmark(test_execution_tier::LIFTOFF);
    }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_CASTS_BENCHMARK_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_casts_benchmark_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_CASTS_BENCHMARK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmLiftoffCastsBenchmarkTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_CastsBenchmark".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1876,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1876,
            ),
            UniquePtrWasmGCTestRunWasmLiftoffCastsBenchmarkTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmLiftoffCastsBenchmarkTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmLiftoffCastsBenchmarkTest>::new_wasm_gc_test_run_wasm_liftoff_casts_benchmark_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanCastsBenchmarkTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmTurbofanCastsBenchmarkTest {
    pub unsafe fn test_body(this: *mut Self) {
        // This flushed out a few bugs, so it serves as a regression test. It can also
        // be modified (made to run longer) to measure performance of casts.
        run_wasm_casts_benchmark(test_execution_tier::TURBOFAN);
    }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_CASTS_BENCHMARK_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_casts_benchmark_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_CASTS_BENCHMARK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmTurbofanCastsBenchmarkTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_CastsBenchmark".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1876,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1876,
            ),
            UniquePtrWasmGCTestRunWasmTurbofanCastsBenchmarkTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmTurbofanCastsBenchmarkTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmTurbofanCastsBenchmarkTest>::new_wasm_gc_test_run_wasm_turbofan_casts_benchmark_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTestRunWasmLiftoffCastsBenchmarkTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_LIFTOFF_CASTS_BENCHMARK_TEST_VTABLE.0.0.slots as *const rt::Table;
        // This flushed out a few bugs, so it serves as a regression test. It can also
        // be modified (made to run longer) to measure performance of casts.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl WasmGCTestRunWasmTurbofanCastsBenchmarkTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_TURBOFAN_CASTS_BENCHMARK_TEST_VTABLE.0.0.slots as *const rt::Table;
        // This flushed out a few bugs, so it serves as a regression test. It can also
        // be modified (made to run longer) to measure performance of casts.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffCastsBenchmarkTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmLiftoffCastsBenchmarkTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmLiftoffCastsBenchmarkTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmLiftoffCastsBenchmarkTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmLiftoffCastsBenchmarkTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmLiftoffCastsBenchmarkTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmLiftoffCastsBenchmarkTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_CASTS_BENCHMARK_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmLiftoffCastsBenchmarkTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmLiftoffCastsBenchmarkTestVtable {
        destroy: WasmGCTestRunWasmLiftoffCastsBenchmarkTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmLiftoffCastsBenchmarkTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmLiftoffCastsBenchmarkTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanCastsBenchmarkTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmTurbofanCastsBenchmarkTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmTurbofanCastsBenchmarkTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmTurbofanCastsBenchmarkTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmTurbofanCastsBenchmarkTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmTurbofanCastsBenchmarkTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmTurbofanCastsBenchmarkTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_CASTS_BENCHMARK_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmTurbofanCastsBenchmarkTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmTurbofanCastsBenchmarkTestVtable {
        destroy: WasmGCTestRunWasmTurbofanCastsBenchmarkTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmTurbofanCastsBenchmarkTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmTurbofanCastsBenchmarkTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_wasm_global_init_referencing_global(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let from = WasmGCTester::add_global(tester, WASM_I32.to_value_type(), false, WasmInitExpr::new(42));
    let to = WasmGCTester::add_global(tester, WASM_I32.to_value_type(), false, WasmInitExpr::global_get(from as u32));
    let func = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[EXPR_GLOBAL_GET as u8, to, EXPR_END as u8] as *const [u8; 3] as *const u8,
            __size: 3,
        },
    );
    WasmGCTester::compile_module(tester);
    WasmGCTester::check_result(tester, func as u32, 42);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffGlobalInitReferencingGlobalTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmLiftoffGlobalInitReferencingGlobalTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_global_init_referencing_global(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_GLOBAL_INIT_REFERENCING_GLOBAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_global_init_referencing_global_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_GLOBAL_INIT_REFERENCING_GLOBAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmLiftoffGlobalInitReferencingGlobalTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_GlobalInitReferencingGlobal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1962,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1962,
            ),
            UniquePtrWasmGCTestRunWasmLiftoffGlobalInitReferencingGlobalTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmLiftoffGlobalInitReferencingGlobalTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmLiftoffGlobalInitReferencingGlobalTest>::new_wasm_gc_test_run_wasm_liftoff_global_init_referencing_global_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanGlobalInitReferencingGlobalTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmTurbofanGlobalInitReferencingGlobalTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_global_init_referencing_global(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_GLOBAL_INIT_REFERENCING_GLOBAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_global_init_referencing_global_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_GLOBAL_INIT_REFERENCING_GLOBAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmTurbofanGlobalInitReferencingGlobalTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_GlobalInitReferencingGlobal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1962,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1962,
            ),
            UniquePtrWasmGCTestRunWasmTurbofanGlobalInitReferencingGlobalTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmTurbofanGlobalInitReferencingGlobalTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmTurbofanGlobalInitReferencingGlobalTest>::new_wasm_gc_test_run_wasm_turbofan_global_init_referencing_global_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTestRunWasmLiftoffGlobalInitReferencingGlobalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_LIFTOFF_GLOBAL_INIT_REFERENCING_GLOBAL_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl WasmGCTestRunWasmTurbofanGlobalInitReferencingGlobalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_TURBOFAN_GLOBAL_INIT_REFERENCING_GLOBAL_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffGlobalInitReferencingGlobalTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmLiftoffGlobalInitReferencingGlobalTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmLiftoffGlobalInitReferencingGlobalTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmLiftoffGlobalInitReferencingGlobalTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmLiftoffGlobalInitReferencingGlobalTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmLiftoffGlobalInitReferencingGlobalTest),
    pub setup:
        unsafe fn(*mut WasmGCTestRunWasmLiftoffGlobalInitReferencingGlobalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_GLOBAL_INIT_REFERENCING_GLOBAL_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmLiftoffGlobalInitReferencingGlobalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmLiftoffGlobalInitReferencingGlobalTestVtable {
        destroy: WasmGCTestRunWasmLiftoffGlobalInitReferencingGlobalTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmLiftoffGlobalInitReferencingGlobalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmLiftoffGlobalInitReferencingGlobalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanGlobalInitReferencingGlobalTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmTurbofanGlobalInitReferencingGlobalTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmTurbofanGlobalInitReferencingGlobalTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmTurbofanGlobalInitReferencingGlobalTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmTurbofanGlobalInitReferencingGlobalTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmTurbofanGlobalInitReferencingGlobalTest),
    pub setup:
        unsafe fn(*mut WasmGCTestRunWasmTurbofanGlobalInitReferencingGlobalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_GLOBAL_INIT_REFERENCING_GLOBAL_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmTurbofanGlobalInitReferencingGlobalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmTurbofanGlobalInitReferencingGlobalTestVtable {
        destroy: WasmGCTestRunWasmTurbofanGlobalInitReferencingGlobalTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmTurbofanGlobalInitReferencingGlobalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmTurbofanGlobalInitReferencingGlobalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_wasm_gc_tables(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    WasmModuleBuilder::start_recursive_type_group(WasmGCTester::builder(tester));
    let super_struct_type = WasmGCTester::define_struct(
        tester,
        InitializerListValueType {
            __begin: &[pair::<ValueType, bool>::with_u1_independent_value_type(WASM_I32, false)]
                as *const [pair<ValueType, bool>; 1] as *const pair<ValueType, bool>,
            __size: 1,
        },
        NO_SUPER_TYPE,
        false,
    );
    let super_struct = super_struct_type.ref_index();
    let sub_struct_type = WasmGCTester::define_struct(
        tester,
        InitializerListValueType {
            __begin: &[
                pair::<ValueType, bool>::with_u1_independent_value_type(WASM_I32, false),
                pair::<ValueType, bool>::with_u1_independent_value_type(WASM_I32, true),
            ] as *const [pair<ValueType, bool>; 2] as *const pair<ValueType, bool>,
            __size: 2,
        },
        super_struct,
        false,
    );
    let sub_struct = sub_struct_type.ref_index();
    let super_sig = Signature::<ValueType>::build::<Zone>(
        WasmGCTester::zone(tester),
        initializer_list::<ValueType> {
            __begin: &[WASM_I32.to_value_type()] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<ValueType> {
            __begin: &[ref_null(sub_struct_type)] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
    );
    let super_sig_type = WasmGCTester::define_signature(tester, super_sig, NO_SUPER_TYPE, false);
    let super_sig_index = super_sig_type.ref_index();
    let sub_sig = Signature::<ValueType>::build::<Zone>(
        WasmGCTester::zone(tester),
        initializer_list::<ValueType> {
            __begin: &[WASM_I32.to_value_type()] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
        initializer_list::<ValueType> {
            __begin: &[ref_null(super_struct_type)] as *const [ValueType; 1] as *const ValueType,
            __size: 1,
        },
    );
    let sub_sig_type = WasmGCTester::define_signature(tester, sub_sig, super_sig_index, false);
    let sub_sig_index = sub_sig_type.ref_index();
    let unrelated_sig = WasmGCTester::define_signature(tester, sub_sig, super_sig_index, false);
    let unrelated_sig_index = unrelated_sig.ref_index();
    WasmModuleBuilder::end_recursive_type_group(WasmGCTester::builder(tester));
    WasmGCTester::define_table(tester, ref_null(super_sig_type), 10, 10);
    let super_func = WasmGCTester::define_function_module_type_index(
        tester,
        super_sig_index,
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_LOCAL_GET as u8,
                0,
                GC_PREFIX as u8,
                EXPR_STRUCT_GET as u8,
                to_byte_module_type_index(sub_struct),
                0,
                EXPR_LOCAL_GET as u8,
                0,
                GC_PREFIX as u8,
                EXPR_STRUCT_GET as u8,
                to_byte_module_type_index(sub_struct),
                1,
                EXPR_I32_ADD as u8,
                EXPR_END as u8,
            ] as *const [u8; 14] as *const u8,
            __size: 14,
        },
    );
    let sub_func = WasmGCTester::define_function_module_type_index(
        tester,
        sub_sig_index,
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_LOCAL_GET as u8,
                0,
                GC_PREFIX as u8,
                EXPR_STRUCT_GET as u8,
                to_byte_module_type_index(super_struct),
                0,
                EXPR_END as u8,
            ] as *const [u8; 7] as *const u8,
            __size: 7,
        },
    );
    let setup_func = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_REF_NULL as u8,
                to_byte_module_type_index(super_sig_index),
                EXPR_TABLE_SET as u8,
                0u8,
                EXPR_I32_CONST as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_REF_FUNC as u8,
                super_func,
                EXPR_TABLE_SET as u8,
                0u8,
                EXPR_I32_CONST as u8,
                (2 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((2i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((2i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_REF_FUNC as u8,
                sub_func,
                /* -- */ EXPR_TABLE_SET as u8,
                0u8,
                EXPR_I32_CONST as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_END as u8,
            ] as *const [u8; 37] as *const u8,
            __size: 37,
        },
    );
    let super_struct_producer = WasmGCTester::define_function(
        tester,
        Signature::<ValueType>::build::<Zone>(
            WasmGCTester::zone(tester),
            initializer_list::<ValueType> {
                __begin: &[ref_(super_struct_type)] as *const [ValueType; 1] as *const ValueType,
                __size: 1,
            },
            initializer_list::<ValueType>::new(),
        ),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (251 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((-5i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((-5i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((-5i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((-5i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW as u8,
                to_byte_module_type_index(super_struct),
                EXPR_END as u8,
            ] as *const [u8; 10] as *const u8,
            __size: 10,
        },
    );
    let sub_struct_producer = WasmGCTester::define_function(
        tester,
        Signature::<ValueType>::build::<Zone>(
            WasmGCTester::zone(tester),
            initializer_list::<ValueType> {
                __begin: &[ref_(sub_struct_type)] as *const [ValueType; 1] as *const ValueType,
                __size: 1,
            },
            initializer_list::<ValueType>::new(),
        ),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (7 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((7i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((7i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((7i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((7i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (11 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((11i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((11i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((11i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((11i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW as u8,
                to_byte_module_type_index(sub_struct),
                EXPR_END as u8,
            ] as *const [u8; 16] as *const u8,
            __size: 16,
        },
    );
    // Calling a null entry should trap.
    let call_null = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_CALL_FUNCTION as u8,
                sub_struct_producer,
                EXPR_I32_CONST as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_CALL_INDIRECT as u8,
                to_byte_module_type_index(super_sig_index),
                0,
                EXPR_END as u8,
            ] as *const [u8; 12] as *const u8,
            __size: 12,
        },
    );
    // Calling with a signature identical to the type of the table should work,
    // provided the entry has the same signature.
    let call_same_type = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_CALL_FUNCTION as u8,
                sub_struct_producer,
                EXPR_I32_CONST as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_CALL_INDIRECT as u8,
                to_byte_module_type_index(super_sig_index),
                0,
                EXPR_END as u8,
            ] as *const [u8; 12] as *const u8,
            __size: 12,
        },
    );
    // Calling with a signature that is a subtype of the type of the table should
    // work, provided the entry has the same signature.
    let call_subtype = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_CALL_FUNCTION as u8,
                super_struct_producer,
                EXPR_I32_CONST as u8,
                (2 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((2i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((2i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_CALL_INDIRECT as u8,
                to_byte_module_type_index(sub_sig_index),
                0,
                EXPR_END as u8,
            ] as *const [u8; 12] as *const u8,
            __size: 12,
        },
    );
    // Calling with a signature that is a subtype of the type of the table should
    // work, provided the entry has a subtype of the declared signature.
    let call_table_subtype_entry_subtype = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_CALL_FUNCTION as u8,
                sub_struct_producer,
                EXPR_I32_CONST as u8,
                (2 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((2i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((2i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_CALL_INDIRECT as u8,
                to_byte_module_type_index(super_sig_index),
                0,
                EXPR_END as u8,
            ] as *const [u8; 12] as *const u8,
            __size: 12,
        },
    );
    // Calling with a signature that is mismatched to that of the entry should
    // trap.
    let call_type_mismatch = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_CALL_FUNCTION as u8,
                super_struct_producer,
                EXPR_I32_CONST as u8,
                (2 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((2i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((2i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_CALL_INDIRECT as u8,
                to_byte_module_type_index(unrelated_sig_index),
                0,
                EXPR_END as u8,
            ] as *const [u8; 12] as *const u8,
            __size: 12,
        },
    );
    // Getting a table element and then calling it with call_ref should work.
    let table_get_and_call_ref = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_CALL_FUNCTION as u8,
                sub_struct_producer,
                EXPR_I32_CONST as u8,
                (2 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((2i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((2i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((2i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_TABLE_GET as u8,
                0,
                EXPR_CALL_REF as u8,
                to_byte_module_type_index(super_sig_index),
                EXPR_END as u8,
            ] as *const [u8; 13] as *const u8,
            __size: 13,
        },
    );
    // Only here so these functions count as "declared".
    WasmGCTester::add_global(tester, ref_null(super_sig_type), false, WasmInitExpr::ref_func_const(super_func as u32));
    WasmGCTester::add_global(tester, ref_null(sub_sig_type), false, WasmInitExpr::ref_func_const(sub_func as u32));
    WasmGCTester::compile_module(tester);
    WasmGCTester::check_result(tester, setup_func as u32, 0);
    WasmGCTester::check_has_thrown(tester, call_null as u32, rt::EMPTY.as_ptr());
    WasmGCTester::check_result(tester, call_same_type as u32, 18);
    WasmGCTester::check_result(tester, call_subtype as u32, -5);
    WasmGCTester::check_result(tester, call_table_subtype_entry_subtype as u32, 7);
    WasmGCTester::check_has_thrown(tester, call_type_mismatch as u32, rt::EMPTY.as_ptr());
    WasmGCTester::check_result(tester, table_get_and_call_ref as u32, 7);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffGCTablesTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmLiftoffGCTablesTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_gc_tables(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_GC_TABLES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_gc_tables_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_GC_TABLES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmLiftoffGCTablesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_GCTables".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1976,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1976,
            ),
            UniquePtrWasmGCTestRunWasmLiftoffGCTablesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmLiftoffGCTablesTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmLiftoffGCTablesTest>::new_wasm_gc_test_run_wasm_liftoff_gc_tables_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanGCTablesTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmTurbofanGCTablesTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_gc_tables(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_GC_TABLES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_gc_tables_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_GC_TABLES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmTurbofanGCTablesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_GCTables".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1976,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                1976,
            ),
            UniquePtrWasmGCTestRunWasmTurbofanGCTablesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmTurbofanGCTablesTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmTurbofanGCTablesTest>::new_wasm_gc_test_run_wasm_turbofan_gc_tables_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTestRunWasmLiftoffGCTablesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_LIFTOFF_GC_TABLES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl WasmGCTestRunWasmTurbofanGCTablesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_TURBOFAN_GC_TABLES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffGCTablesTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmLiftoffGCTablesTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmLiftoffGCTablesTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmLiftoffGCTablesTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmLiftoffGCTablesTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmLiftoffGCTablesTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmLiftoffGCTablesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_GC_TABLES_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmLiftoffGCTablesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmLiftoffGCTablesTestVtable {
        destroy: WasmGCTestRunWasmLiftoffGCTablesTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmLiftoffGCTablesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmLiftoffGCTablesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanGCTablesTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmTurbofanGCTablesTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmTurbofanGCTablesTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmTurbofanGCTablesTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmTurbofanGCTablesTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmTurbofanGCTablesTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmTurbofanGCTablesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_GC_TABLES_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmTurbofanGCTablesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmTurbofanGCTablesTestVtable {
        destroy: WasmGCTestRunWasmTurbofanGCTablesTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmTurbofanGCTablesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmTurbofanGCTablesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_wasm_js_access(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let type_ = WasmGCTester::define_struct(
        tester,
        InitializerListValueType {
            __begin: &[pair::<ValueType, bool>::with_u1_independent_value_type(WASM_I32, true)]
                as *const [pair<ValueType, bool>; 1] as *const pair<ValueType, bool>,
            __size: 1,
        },
        NO_SUPER_TYPE,
        false,
    );
    let type_index = type_.ref_index();
    let ref_type = ref_(type_);
    let mut supertype_to_i: [ValueType; 2] = [WASM_I32.to_value_type(), WASM_STRUCT_REF.base.to_value_type()];
    let structref = WASM_STRUCT_REF.base.to_value_type();
    let mut sig_t_v = Signature::<ValueType>::new(1, 0, &raw const ref_type);
    let mut sig_super_v = Signature::<ValueType>::new(1, 0, &raw const structref);
    let mut sig_i_super = Signature::<ValueType>::new(1, 1, &raw mut supertype_to_i as *const ValueType);
    WasmGCTester::define_exported_function(
        tester,
        c"typed_producer".as_ptr(),
        &raw mut sig_t_v,
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW as u8,
                to_byte_module_type_index(type_index),
                EXPR_END as u8,
            ] as *const [u8; 10] as *const u8,
            __size: 10,
        },
    );
    // Same code, different signature.
    WasmGCTester::define_exported_function(
        tester,
        c"untyped_producer".as_ptr(),
        &raw mut sig_super_v,
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                GC_PREFIX as u8,
                EXPR_STRUCT_NEW as u8,
                to_byte_module_type_index(type_index),
                EXPR_END as u8,
            ] as *const [u8; 10] as *const u8,
            __size: 10,
        },
    );
    WasmGCTester::define_exported_function(
        tester,
        c"consumer".as_ptr(),
        &raw mut sig_i_super,
        initializer_list::<u8> {
            __begin: &[
                EXPR_LOCAL_GET as u8,
                0,
                GC_PREFIX as u8,
                EXPR_REF_CAST as u8,
                to_byte_module_type_index(type_index),
                GC_PREFIX as u8,
                EXPR_STRUCT_GET as u8,
                to_byte_module_type_index(type_index),
                0,
                EXPR_END as u8,
            ] as *const [u8; 10] as *const u8,
            __size: 10,
        },
    );
    WasmGCTester::compile_module(tester);
    let isolate = WasmGCTester::isolate(tester);
    rt::object!(try_catch = TryCatch::construct(isolate as *mut v8_isolate::Isolate));
    {
        let mut t = rt::room!([*const i8; 2]);
        *(&raw mut t as *mut *const i8) = c"typed_producer".as_ptr();
        *(&raw mut t as *mut *const i8).add(1) = c"untyped_producer".as_ptr();
        let range = initializer_list::<*const i8> { __begin: &raw mut t as *const *const i8, __size: 2 };
        for producer in rt::values(range.begin(), range.end()) {
            let mut maybe_result =
                WasmGCTester::call_exported_function(tester, producer, ConstVector::<DirectHandle<Object>>::new());
            if maybe_result.is_null() {
                {
                    let mut t_3 = rt::room!(Local<Message>);
                    rt::temp!(t_2, Utf8Value);
                    v8_fatal(
                        c"Calling %s failed: %s".as_ptr(),
                        rt::va!(
                            producer,
                            Utf8Value::deref({
                                Utf8Value::construct(
                                    t_2.p(),
                                    isolate as *mut v8_isolate::Isolate,
                                    Local::<Value>::from_local(Message::get(Local::<Message>::arrow({
                                        t_3 = TryCatch::message(try_catch);
                                        &raw const t_3
                                    }))),
                                );
                                t_2.live()
                            })
                        ),
                    )
                }
            }
            {
                let mut args: [DirectHandle<Object>; 1] = [maybe_result.to_handle_checked()];
                maybe_result = WasmGCTester::call_exported_function(
                    tester,
                    c"consumer".as_ptr(),
                    vector_of_array_ref::<DirectHandle<Object>, 1>(&raw mut args).to_object_direct_handle_vector(),
                );
            }
            if maybe_result.is_null() {
                {
                    let mut t_2 = rt::room!(Local<Message>);
                    rt::temp!(t_3, Utf8Value);
                    v8_fatal(
                        c"Calling 'consumer' failed: %s".as_ptr(),
                        rt::va!(Utf8Value::deref({
                            Utf8Value::construct(
                                t_3.p(),
                                isolate as *mut v8_isolate::Isolate,
                                Local::<Value>::from_local(Message::get(Local::<Message>::arrow({
                                    t_2 = TryCatch::message(try_catch);
                                    &raw const t_2
                                }))),
                            );
                            t_3.live()
                        })),
                    )
                }
            }
            let result = maybe_result.to_handle_checked();
            check!(is_smi_object(result.deref_object()), c"IsSmi(*result)");
            check_eq!(
                42,
                cast::<TaggedObject, TaggedSmi, Smi, Object>(result.deref_object()).value(),
                c"42 == Cast<Smi>(*result).value()"
            );
            // Calling {consumer} with any other object (e.g. the Smi we just got as
            // {result}) should trap.
            {
                let mut args: [DirectHandle<Object>; 1] = [result];
                maybe_result = WasmGCTester::call_exported_function(
                    tester,
                    c"consumer".as_ptr(),
                    vector_of_array_ref::<DirectHandle<Object>, 1>(&raw mut args).to_object_direct_handle_vector(),
                );
            }
            check!(maybe_result.is_null(), c"maybe_result.is_null()");
            check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
            TryCatch::reset(try_catch);
            Isolate::clear_exception(isolate);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffJsAccessTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmLiftoffJsAccessTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_js_access(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_JS_ACCESS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_js_access_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_JS_ACCESS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmLiftoffJsAccessTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_JsAccess".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                2086,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                2086,
            ),
            UniquePtrWasmGCTestRunWasmLiftoffJsAccessTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmLiftoffJsAccessTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmLiftoffJsAccessTest>::new_wasm_gc_test_run_wasm_liftoff_js_access_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanJsAccessTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmTurbofanJsAccessTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_js_access(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_JS_ACCESS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_js_access_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_JS_ACCESS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmTurbofanJsAccessTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_JsAccess".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                2086,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                2086,
            ),
            UniquePtrWasmGCTestRunWasmTurbofanJsAccessTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmTurbofanJsAccessTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmTurbofanJsAccessTest>::new_wasm_gc_test_run_wasm_turbofan_js_access_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTestRunWasmLiftoffJsAccessTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_LIFTOFF_JS_ACCESS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl WasmGCTestRunWasmTurbofanJsAccessTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_TURBOFAN_JS_ACCESS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffJsAccessTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmLiftoffJsAccessTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmLiftoffJsAccessTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmLiftoffJsAccessTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmLiftoffJsAccessTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmLiftoffJsAccessTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmLiftoffJsAccessTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_JS_ACCESS_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmLiftoffJsAccessTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmLiftoffJsAccessTestVtable {
        destroy: WasmGCTestRunWasmLiftoffJsAccessTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmLiftoffJsAccessTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmLiftoffJsAccessTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanJsAccessTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmTurbofanJsAccessTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmTurbofanJsAccessTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmTurbofanJsAccessTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmTurbofanJsAccessTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmTurbofanJsAccessTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmTurbofanJsAccessTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_JS_ACCESS_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmTurbofanJsAccessTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmTurbofanJsAccessTestVtable {
        destroy: WasmGCTestRunWasmTurbofanJsAccessTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmTurbofanJsAccessTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmTurbofanJsAccessTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_wasm_wasm_any_convert_extern(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let null = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_REF_NULL as u8,
                to_byte_value_type_code(NO_EXTERN_CODE),
                GC_PREFIX as u8,
                EXPR_ANY_CONVERT_EXTERN as u8,
                EXPR_REF_IS_NULL as u8,
                EXPR_END as u8,
            ] as *const [u8; 6] as *const u8,
            __size: 6,
        },
    );
    WasmGCTester::compile_module(tester);
    WasmGCTester::check_result(tester, null as u32, 1);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffWasmAnyConvertExternTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmLiftoffWasmAnyConvertExternTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_any_convert_extern(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_ANY_CONVERT_EXTERN_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_wasm_any_convert_extern_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_ANY_CONVERT_EXTERN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmLiftoffWasmAnyConvertExternTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_WasmAnyConvertExtern".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                2148,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                2148,
            ),
            UniquePtrWasmGCTestRunWasmLiftoffWasmAnyConvertExternTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmLiftoffWasmAnyConvertExternTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmLiftoffWasmAnyConvertExternTest>::new_wasm_gc_test_run_wasm_liftoff_wasm_any_convert_extern_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanWasmAnyConvertExternTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmTurbofanWasmAnyConvertExternTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_any_convert_extern(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_ANY_CONVERT_EXTERN_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_wasm_any_convert_extern_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_ANY_CONVERT_EXTERN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmTurbofanWasmAnyConvertExternTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_WasmAnyConvertExtern".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                2148,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                2148,
            ),
            UniquePtrWasmGCTestRunWasmTurbofanWasmAnyConvertExternTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmTurbofanWasmAnyConvertExternTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmTurbofanWasmAnyConvertExternTest>::new_wasm_gc_test_run_wasm_turbofan_wasm_any_convert_extern_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTestRunWasmLiftoffWasmAnyConvertExternTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_ANY_CONVERT_EXTERN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl WasmGCTestRunWasmTurbofanWasmAnyConvertExternTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_ANY_CONVERT_EXTERN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffWasmAnyConvertExternTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmAnyConvertExternTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmAnyConvertExternTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmAnyConvertExternTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmAnyConvertExternTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmAnyConvertExternTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmAnyConvertExternTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_ANY_CONVERT_EXTERN_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmLiftoffWasmAnyConvertExternTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmLiftoffWasmAnyConvertExternTestVtable {
        destroy: WasmGCTestRunWasmLiftoffWasmAnyConvertExternTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmLiftoffWasmAnyConvertExternTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmLiftoffWasmAnyConvertExternTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanWasmAnyConvertExternTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmAnyConvertExternTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmAnyConvertExternTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmAnyConvertExternTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmAnyConvertExternTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmAnyConvertExternTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmAnyConvertExternTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_ANY_CONVERT_EXTERN_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmTurbofanWasmAnyConvertExternTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmTurbofanWasmAnyConvertExternTestVtable {
        destroy: WasmGCTestRunWasmTurbofanWasmAnyConvertExternTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmTurbofanWasmAnyConvertExternTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmTurbofanWasmAnyConvertExternTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_wasm_wasm_extern_convert_any(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let null = WasmGCTester::define_function(
        tester,
        TestSignatures::i_v(),
        initializer_list::<ValueType>::new(),
        initializer_list::<u8> {
            __begin: &[
                EXPR_REF_NULL as u8,
                to_byte_value_type_code(NONE_CODE),
                GC_PREFIX as u8,
                EXPR_EXTERN_CONVERT_ANY as u8,
                EXPR_REF_IS_NULL as u8,
                EXPR_END as u8,
            ] as *const [u8; 6] as *const u8,
            __size: 6,
        },
    );
    WasmGCTester::compile_module(tester);
    WasmGCTester::check_result(tester, null as u32, 1);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffWasmExternConvertAnyTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmLiftoffWasmExternConvertAnyTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_extern_convert_any(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_EXTERN_CONVERT_ANY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_wasm_extern_convert_any_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_EXTERN_CONVERT_ANY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmLiftoffWasmExternConvertAnyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_WasmExternConvertAny".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                2161,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                2161,
            ),
            UniquePtrWasmGCTestRunWasmLiftoffWasmExternConvertAnyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmLiftoffWasmExternConvertAnyTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmLiftoffWasmExternConvertAnyTest>::new_wasm_gc_test_run_wasm_liftoff_wasm_extern_convert_any_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanWasmExternConvertAnyTest {
    pub base: WasmExecutionTestBase,
}

impl WasmGCTestRunWasmTurbofanWasmExternConvertAnyTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_extern_convert_any(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_EXTERN_CONVERT_ANY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_wasm_extern_convert_any_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_EXTERN_CONVERT_ANY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmGCTestRunWasmTurbofanWasmExternConvertAnyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_WasmExternConvertAny".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                2161,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/gc-unittest.cc".as_ptr(),
                2161,
            ),
            UniquePtrWasmGCTestRunWasmTurbofanWasmExternConvertAnyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmGCTestRunWasmTurbofanWasmExternConvertAnyTest>>(TestFactoryImplVtable::<WasmGCTestRunWasmTurbofanWasmExternConvertAnyTest>::new_wasm_gc_test_run_wasm_turbofan_wasm_extern_convert_any_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmGCTestRunWasmLiftoffWasmExternConvertAnyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_EXTERN_CONVERT_ANY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl WasmGCTestRunWasmTurbofanWasmExternConvertAnyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_EXTERN_CONVERT_ANY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffWasmExternConvertAnyTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmExternConvertAnyTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmExternConvertAnyTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmExternConvertAnyTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmExternConvertAnyTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmExternConvertAnyTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmLiftoffWasmExternConvertAnyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_EXTERN_CONVERT_ANY_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmLiftoffWasmExternConvertAnyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmLiftoffWasmExternConvertAnyTestVtable {
        destroy: WasmGCTestRunWasmLiftoffWasmExternConvertAnyTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmLiftoffWasmExternConvertAnyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmLiftoffWasmExternConvertAnyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanWasmExternConvertAnyTestVtable {
    pub destroy: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmExternConvertAnyTest),
    pub delete: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmExternConvertAnyTest),
    pub set_up: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmExternConvertAnyTest),
    pub tear_down: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmExternConvertAnyTest),
    pub test_body: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmExternConvertAnyTest),
    pub setup: unsafe fn(*mut WasmGCTestRunWasmTurbofanWasmExternConvertAnyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_EXTERN_CONVERT_ANY_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmGCTestRunWasmTurbofanWasmExternConvertAnyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCTestRunWasmTurbofanWasmExternConvertAnyTestVtable {
        destroy: WasmGCTestRunWasmTurbofanWasmExternConvertAnyTest::destroy,
        delete: |p0| unsafe {
            WasmGCTestRunWasmTurbofanWasmExternConvertAnyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmGCTestRunWasmTurbofanWasmExternConvertAnyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
