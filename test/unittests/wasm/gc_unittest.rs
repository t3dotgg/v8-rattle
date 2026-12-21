// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/gc-unittest.cc

use std::ptr;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_local_handle::Local;
use crate::include::v8_primitive::Utf8Value;
use crate::lib::initializer_list::initializer_list;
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
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::utility::pair;
use crate::src::base::logging::{check, check_eq, check_eq_4, check_ne, cmp_eq_impl_tagged_object, fatal, v8_fatal};
use crate::src::base::macros::bit_cast;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::base::vector::{Vector, vector_of, vector_of_2};
use crate::src::codegen::cpu_features::{CpuFeature, CpuFeatures};
use crate::src::codegen::signature::{FixedSizeSignature, FixedSizeSignature0, FunctionSig};
use crate::src::common::globals::MAX_REGULAR_HEAP_OBJECT_SIZE;
use crate::src::compiler::wasm_compiler::compile_c_wasm_entry;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::{ErrorUtils, ToStringMessageSource};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::objects::casting;
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::heap_object::{is_wasm_array, is_wasm_func_ref, is_wasm_struct};
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball_predicates::is_wasm_null;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::wasm::canonical_types::get_type_canonicalizer;
use crate::src::wasm::struct_types::{ArrayType, BuilderImpl, ComputeOffsets, StructType};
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
use crate::src::wasm::wasm_module::AddressType;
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
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::wasm::value_type::equivalent_numeric_sig};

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
    pub isolate: Ptr<Isolate>,
    pub scope: HandleScope,
    pub instance_object: DirectHandle<WasmInstanceObject>,
    pub trusted_instance_data: DirectHandle<WasmTrustedInstanceData>,
    pub thrower: ErrorThrower,
}

impl WasmGCTester {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.thrower.destroy();
        self.scope.destroy();
        self.builder.destroy();
        self.zone.destroy();
        self.allocator.destroy();
        self.flag_wasm_deopt.destroy();
        self.flag_tierup.destroy();
        self.flag_wasm_dynamic_tiering.destroy();
        self.flag_liftoff_only.destroy();
        self.flag_liftoff.destroy();
    }

    #[inline]
    pub unsafe fn construct(&self, execution_tier: TestExecutionTier) {
        self.flag_liftoff.construct(V8_FLAGS.p().liftoff.p(), execution_tier == test_execution_tier::LIFTOFF);
        self.flag_liftoff_only.construct(V8_FLAGS.p().liftoff_only.p(), execution_tier == test_execution_tier::LIFTOFF);
        self.flag_wasm_dynamic_tiering
            .construct(V8_FLAGS.p().wasm_dynamic_tiering.p(), V8_FLAGS.liftoff_only.to_value() != true);
        self.flag_tierup.construct(V8_FLAGS.p().wasm_tier_up.p(), false);
        self.flag_wasm_deopt
            .construct(V8_FLAGS.p().wasm_deopt.p(), V8_FLAGS.wasm_deopt.to_value() && V8_FLAGS.liftoff.to_value());
        self.allocator.construct();
        self.zone.construct(self.allocator.p(), c"WasmGCTester".p());
        self.builder.construct(self.zone.p());
        self.m().isolate = WasmExecutionTestBase::init_isolate_once();
        self.m().scope = HandleScope::new(self.isolate);
        self.m().instance_object = <DirectHandle<WasmInstanceObject>>::new();
        self.m().trusted_instance_data = <DirectHandle<WasmTrustedInstanceData>>::new();
        self.m().thrower = ErrorThrower::new(self.isolate, c"Test wasm GC".p());
    }

    #[inline]
    pub unsafe fn add_global(&self, type_: ValueType, mutability: bool, init: WasmInitExpr) -> u8 {
        self.builder.add_global(type_, mutability, init) as u8
    }

    #[inline]
    pub unsafe fn define_function(
        &self,
        sig: Ptr<FunctionSig>,
        locals: initializer_list<ValueType>,
        code: initializer_list<u8>,
    ) -> u8 {
        self.define_function_impl(self.builder.add_function(sig), locals, code)
    }

    #[inline]
    pub unsafe fn define_function_module_type_index(
        &self,
        sig_index: ModuleTypeIndex,
        locals: initializer_list<ValueType>,
        code: initializer_list<u8>,
    ) -> u8 {
        self.define_function_impl(self.builder.add_function_module_type_index(sig_index), locals, code)
    }

    #[inline]
    pub unsafe fn define_exported_function(&self, name: Ptr<i8>, sig: Ptr<FunctionSig>, code: initializer_list<u8>) {
        let fun = self.builder.add_function(sig);
        fun.emit_code(code);
        self.builder.add_export(string_view::from_value(name), fun);
    }

    #[inline]
    pub unsafe fn call_exported_function(
        &self,
        name: Ptr<i8>,
        args: Vector<DirectHandle<Object, Handle<Object>>>,
    ) -> MaybeDirectHandle<Object> {
        let func = get_exported_function(self.isolate, self.instance_object, name).to_handle_checked();
        MaybeDirectHandle::from_maybe_handle(Execution::call(
            self.isolate,
            DirectHandle::from_direct_handle_wasm_exported_function(func),
            DirectHandle::from_handle_undefined(self.isolate.factory().undefined_value()),
            args,
        ))
    }

    #[inline]
    pub unsafe fn define_struct(
        &self,
        fields: initializer_list<pair<ValueType, bool>>,
        supertype: ModuleTypeIndex,
        is_final: bool,
    ) -> HeapType {
        let type_builder = BuilderImpl::<StructType, ValueType, Zone>::new(
            self.zone.p(),
            fields.size() as u32,
            false,
            SharedFlag::new(false),
        );
        for field in rt::values(fields.begin(), fields.end()) {
            type_builder.add_field(field.first, field.second, 0);
        }
        HeapType::index(
            self.builder.add_struct_type(type_builder.build(ComputeOffsets::ComputeOffsets), is_final, supertype),
            SharedFlag::new(false),
            RefTypeKind::Struct,
            Exactness::AnySubtype,
        )
    }

    #[inline]
    pub unsafe fn define_array(
        &self,
        element_type: ValueType,
        mutability: bool,
        supertype: ModuleTypeIndex,
        is_final: bool,
    ) -> HeapType {
        HeapType::index(
            self.builder.add_array_type(
                self.zone.make(ArrayType::new(element_type, mutability, SharedFlag::new(false))),
                is_final,
                supertype,
            ),
            SharedFlag::new(false),
            RefTypeKind::Array,
            Exactness::AnySubtype,
        )
    }

    #[inline]
    pub unsafe fn define_signature(
        &self,
        sig: Ptr<FunctionSig>,
        supertype: ModuleTypeIndex,
        is_final: bool,
    ) -> HeapType {
        HeapType::index(
            self.builder.force_add_signature(sig, is_final, supertype),
            SharedFlag::new(false),
            RefTypeKind::Function,
            Exactness::AnySubtype,
        )
    }

    #[inline]
    pub unsafe fn define_table(&self, type_: ValueType, min_size: u32, max_size: u32) -> u8 {
        self.builder.add_table_with_max_size(type_, min_size, max_size, AddressType::I32) as u8
    }

    #[inline]
    pub unsafe fn compile_module(&self) {
        let mut buffer = ZoneBuffer::new(self.zone.p(), ZoneBuffer::INITIAL_SIZE);
        self.builder.write_to(buffer.p());
        let maybe_instance =
            compile_and_instantiate_for_testing(self.isolate, self.thrower.p(), vector_of(buffer.p()).to_vector());
        if self.thrower.error() {
            fatal!(c"%s".p(), self.thrower.error_msg());
        }
        self.m().instance_object = maybe_instance.to_handle_checked();
        self.m().trusted_instance_data =
            direct_handle_tagged::<WasmTrustedInstanceData, _, Handle_2<WasmTrustedInstanceData>>(
                self.instance_object.trusted_data(IsolateForSandbox::from_isolate(self.isolate)),
                self.isolate,
            );
    }

    #[inline]
    pub unsafe fn check_result(&self, function_index: u32, expected: i32) {
        let sig = self.lookup_canonical_sig_for(function_index);
        rt::dcheck!(equivalent_numeric_sig(sig, TestSignatures::i_v()));
        rt::object!(packer = CWasmArgumentsPacker::construct(CWasmArgumentsPacker::total_size(sig) as usize));
        self.check_result_impl(function_index, sig, packer, expected);
    }

    #[inline]
    pub unsafe fn check_result_with_arg(&self, function_index: u32, expected: i32, arg: i32) {
        let sig = self.lookup_canonical_sig_for(function_index);
        rt::dcheck!(equivalent_numeric_sig(sig, TestSignatures::i_i()));
        rt::object!(packer = CWasmArgumentsPacker::construct(CWasmArgumentsPacker::total_size(sig) as usize));
        packer.push(arg);
        self.check_result_impl(function_index, sig, packer, expected);
    }

    #[inline]
    pub unsafe fn get_result_object(&self, function_index: u32) -> MaybeDirectHandle<Object> {
        let sig = self.lookup_canonical_sig_for(function_index);
        // DCHECK_EQ(sig->parameter_count(), 0);
        // DCHECK_EQ(sig->return_count(), 1);
        rt::object!(packer = CWasmArgumentsPacker::construct(CWasmArgumentsPacker::total_size(sig) as usize));
        self.call_function_impl(function_index, sig, packer);
        check!(!self.isolate.has_exception(), c"!isolate_->has_exception()");
        packer.reset();
        MaybeDirectHandle::from_direct_handle_2(direct_handle_tagged::<Object, _, Handle<Object>>(
            TaggedObject::with_usize(packer.pop::<usize>()),
            self.isolate,
        ))
    }

    #[inline]
    pub unsafe fn get_result_object_with_arg(&self, function_index: u32, arg: i32) -> MaybeDirectHandle<Object> {
        let sig = self.lookup_canonical_sig_for(function_index);
        // DCHECK_EQ(sig->parameter_count(), 1);
        // DCHECK_EQ(sig->return_count(), 1);
        // DCHECK(sig->parameters()[0] == WASM_I32);
        rt::object!(packer = CWasmArgumentsPacker::construct(CWasmArgumentsPacker::total_size(sig) as usize));
        packer.push(arg);
        self.call_function_impl(function_index, sig, packer);
        check!(!self.isolate.has_exception(), c"!isolate_->has_exception()");
        packer.reset();
        MaybeDirectHandle::from_direct_handle_2(direct_handle_tagged::<Object, _, Handle<Object>>(
            TaggedObject::with_usize(packer.pop::<usize>()),
            self.isolate,
        ))
    }

    #[inline]
    pub unsafe fn check_has_thrown(&self, function_index: u32, expected: Ptr<i8>) {
        let sig = self.lookup_canonical_sig_for(function_index);
        // DCHECK_EQ(sig->parameter_count(), 0);
        rt::object!(packer = CWasmArgumentsPacker::construct(CWasmArgumentsPacker::total_size(sig) as usize));
        self.check_has_thrown_impl(function_index, sig, packer, expected);
    }

    #[inline]
    pub unsafe fn check_has_thrown_i32(&self, function_index: u32, arg: i32, expected: Ptr<i8>) {
        let sig = self.lookup_canonical_sig_for(function_index);
        // DCHECK_EQ(sig->parameter_count(), 1);
        // DCHECK(sig->parameters()[0] == WASM_I32);
        rt::object!(packer = CWasmArgumentsPacker::construct(CWasmArgumentsPacker::total_size(sig) as usize));
        packer.push(arg);
        self.check_has_thrown_impl(function_index, sig, packer, expected);
    }

    #[inline]
    pub unsafe fn has_simd_support(&self, tier: TestExecutionTier) -> bool {
        // Liftoff does not have a fallback for executing SIMD instructions if
        // SSE4_1 is not available.
        if tier == test_execution_tier::LIFTOFF && !CpuFeatures::is_supported(CpuFeature::SSE4_1) {
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn trusted_instance_data(&self) -> DirectHandle<WasmTrustedInstanceData> { self.trusted_instance_data }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.isolate }

    #[inline]
    pub unsafe fn builder(&self) -> Ptr<WasmModuleBuilder> { self.builder.p() }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.zone.p() }

    #[inline]
    pub unsafe fn lookup_canonical_sig_for(&self, function_index: u32) -> Ptr<CanonicalSig> {
        let module = self.instance_object.trusted_data(IsolateForSandbox::from_isolate(self.isolate)).module();
        let sig_id = module.canonical_sig_id(module.functions.index(function_index as usize).sig_index);
        get_type_canonicalizer().lookup_function_signature(sig_id)
    }

    #[inline]
    pub unsafe fn define_function_impl(
        &self,
        fun: Ptr<WasmFunctionBuilder>,
        locals: initializer_list<ValueType>,
        code: initializer_list<u8>,
    ) -> u8 {
        for local in rt::values(locals.begin(), locals.end()) {
            fun.add_local(local);
        }
        fun.emit_code(code);
        fun.func_index() as u8
    }

    #[inline]
    pub unsafe fn check_result_impl(
        &self,
        function_index: u32,
        sig: Ptr<CanonicalSig>,
        packer: Ptr<CWasmArgumentsPacker>,
        expected: i32,
    ) {
        self.call_function_impl(function_index, sig, packer);
        if self.isolate.has_exception() {
            let message = <DirectHandle<String>>::from_handle(
                ErrorUtils::to_string(
                    self.isolate,
                    direct_handle_tagged(self.isolate.exception(), self.isolate),
                    ToStringMessageSource::CurrentMessageProperty,
                )
                .to_handle_checked(),
            );
            fatal!(c"%s".p(), rt::scoped(message.to_c_string(Ptr::null())).0.get());
        }
        packer.reset();
        check_eq!(expected, packer.pop::<i32>(), c"expected == packer->Pop<int32_t>()");
    }

    #[inline]
    pub unsafe fn check_has_thrown_impl(
        &self,
        function_index: u32,
        sig: Ptr<CanonicalSig>,
        packer: Ptr<CWasmArgumentsPacker>,
        expected: Ptr<i8>,
    ) {
        self.call_function_impl(function_index, sig, packer);
        check!(self.isolate.has_exception(), c"isolate_->has_exception()");
        let message = <DirectHandle<String>>::from_handle(
            ErrorUtils::to_string(
                self.isolate,
                direct_handle_tagged(self.isolate.exception(), self.isolate),
                ToStringMessageSource::CurrentMessageProperty,
            )
            .to_handle_checked(),
        );
        rt::scoped!(
            string,
            message_str =
                string::with_value(rt::scoped(message.to_c_string(Ptr::null())).0.get(), rt::zeroed!(allocator<i8>))
        );
        check_ne!(message_str.find_str(expected, 0), c"message_str.find(expected) != std::string::npos");
        self.isolate.clear_exception();
    }

    #[inline]
    pub unsafe fn call_function_impl(
        &self,
        function_index: u32,
        sig: Ptr<CanonicalSig>,
        packer: Ptr<CWasmArgumentsPacker>,
    ) {
        // The signature must be canonicalized.
        // DCHECK(get_type_canonicalizer()->Contains(sig));
        rt::object!(code_ref_scope = WasmCodeRefScope::construct());
        let wasm_call_target = self.trusted_instance_data.get_call_target(function_index);
        let object_ref =
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_wasm_instance_object(self.instance_object);
        let c_wasm_entry = <DirectHandle<Code>>::from_handle(compile_c_wasm_entry(self.isolate, sig));
        Execution::call_wasm(self.isolate, c_wasm_entry, wasm_call_target, object_ref, packer.argv());
    }
}

impl rt::Destroy for WasmGCTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmGCTester) { WasmGCTester::destroy(&*this) }
}

pub unsafe fn ref_(type_index: HeapType) -> ValueType { ValueType::ref_(type_index) }

pub unsafe fn ref_null(type_index: HeapType) -> ValueType { ValueType::ref_null(type_index) }

pub unsafe fn run_wasm_wasm_basic_struct(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let type_ = tester.define_struct(
        initializer_list::of(&[
            pair::<ValueType, bool>::with_u1_value_type_independent_value_type(WASM_I32, true),
            pair::<ValueType, bool>::with_u1_value_type_independent_value_type(WASM_I32, true),
        ]),
        NO_SUPER_TYPE,
        false,
    );
    let type_index = type_.ref_index();
    let empty_struct = tester.define_struct(initializer_list::new(), NO_SUPER_TYPE, false);
    let empty_struct_index = empty_struct.ref_index();
    let mut ref_type = ref_(type_);
    let mut empty_struct_type = ref_(empty_struct);
    let ref_null_type = ref_null(type_);
    let mut sig_q_v = FunctionSig::new(1, 0, ref_type.p());
    let mut sig_qe_v = FunctionSig::new(1, 0, empty_struct_type.p());
    // Test struct.new and struct.get.
    let get1 = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::new(),
        initializer_list::of(&[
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
            0,
            EXPR_END as u8,
        ]),
    );
    // Test struct.new and struct.get.
    let get2 = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::new(),
        initializer_list::of(&[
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
            1,
            EXPR_END as u8,
        ]),
    );
    // Test struct.new, returning struct reference.
    let get_struct = tester.define_function(
        sig_q_v.p(),
        initializer_list::new(),
        initializer_list::of(&[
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
        ]),
    );
    let get_struct_nominal = tester.define_function(
        sig_q_v.p(),
        initializer_list::new(),
        initializer_list::of(&[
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
        ]),
    );
    // Test struct.new, returning reference to an empty struct.
    let get_empty_struct = tester.define_function(
        sig_qe_v.p(),
        initializer_list::new(),
        initializer_list::of(&[
            GC_PREFIX as u8,
            EXPR_STRUCT_NEW as u8,
            to_byte_module_type_index(empty_struct_index),
            EXPR_END as u8,
        ]),
    );
    // Test struct.set, struct refs types in locals.
    let j_local_index: u8 = 0;
    let j_field_index: u8 = 0;
    let set = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[ref_null_type]),
        initializer_list::of(&[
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
        ]),
    );
    let null_dereference = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::new(),
        initializer_list::of(&[
            EXPR_REF_NULL as u8,
            to_byte_module_type_index(type_index),
            GC_PREFIX as u8,
            EXPR_STRUCT_GET as u8,
            to_byte_module_type_index(type_index),
            0,
            EXPR_END as u8,
        ]),
    );
    tester.compile_module();
    tester.check_result(get1 as u32, 42);
    tester.check_result(get2 as u32, 64);
    check!(
        is_wasm_struct(tester.get_result_object(get_struct as u32).to_handle_checked_2().deref_object()),
        c"IsWasmStruct(*tester.GetResultObject(kGetStruct).ToHandleChecked())"
    );
    check!(
        is_wasm_struct(tester.get_result_object(get_struct_nominal as u32).to_handle_checked_2().deref_object()),
        c"IsWasmStruct( *tester.GetResultObject(kGetStructNominal).ToHandleChecked())"
    );
    check!(
        is_wasm_struct(tester.get_result_object(get_empty_struct as u32).to_handle_checked_2().deref_object()),
        c"IsWasmStruct(*tester.GetResultObject(kGetEmptyStruct).ToHandleChecked())"
    );
    tester.check_result(set as u32, -99);
    tester.check_has_thrown(null_dereference as u32, Ptr::new(rt::EMPTY.as_ptr()));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffWasmBasicStructTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmLiftoffWasmBasicStructTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmLiftoffWasmBasicStructTest {
    pub unsafe fn test_body(&self) { run_wasm_wasm_basic_struct(test_execution_tier::LIFTOFF); }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_WasmBasicStruct".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 294)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 294), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 294), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmLiftoffWasmBasicStructTest>(TestFactoryImpl::<WasmGCTestRunWasmLiftoffWasmBasicStructTest>::new_wasm_gc_test_run_wasm_liftoff_wasm_basic_struct_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanWasmBasicStructTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmTurbofanWasmBasicStructTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmTurbofanWasmBasicStructTest {
    pub unsafe fn test_body(&self) { run_wasm_wasm_basic_struct(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_BASIC_STRUCT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_wasm_basic_struct_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_BASIC_STRUCT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_WasmBasicStruct".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 294)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 294), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 294), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmTurbofanWasmBasicStructTest>(TestFactoryImpl::<WasmGCTestRunWasmTurbofanWasmBasicStructTest>::new_wasm_gc_test_run_wasm_turbofan_wasm_basic_struct_test())).0).release().cast())
    };
}

impl WasmGCTestRunWasmLiftoffWasmBasicStructTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_BASIC_STRUCT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl WasmGCTestRunWasmTurbofanWasmBasicStructTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_BASIC_STRUCT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmLiftoffWasmBasicStructTestVtable {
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmTurbofanWasmBasicStructTestVtable {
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

/// Test struct.get, ref.as_non_null and ref-typed globals.
pub unsafe fn run_wasm_wasm_ref_as_non_null(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let type_ = tester.define_struct(
        initializer_list::of(&[
            pair::<ValueType, bool>::with_u1_value_type_independent_value_type(WASM_I32, true),
            pair::<ValueType, bool>::with_u1_value_type_independent_value_type(WASM_I32, true),
        ]),
        NO_SUPER_TYPE,
        false,
    );
    let type_index = type_.ref_index();
    let ref_types: [ValueType; 1] = [ref_(type_)];
    let ref_null_type = ref_null(type_);
    let global_index = tester.add_global(ref_null_type, true, WasmInitExpr::ref_null_const(type_));
    let field_index: u8 = 0;
    let non_null = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::new(),
        initializer_list::of(&[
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
        ]),
    );
    let null = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::new(),
        initializer_list::of(&[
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
        ]),
    );
    tester.compile_module();
    tester.check_result(non_null as u32, 55);
    tester.check_has_thrown(null as u32, Ptr::new(rt::EMPTY.as_ptr()));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffWasmRefAsNonNullTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmLiftoffWasmRefAsNonNullTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmLiftoffWasmRefAsNonNullTest {
    pub unsafe fn test_body(&self) {
        // Test struct.get, ref.as_non_null and ref-typed globals.
        run_wasm_wasm_ref_as_non_null(test_execution_tier::LIFTOFF);
    }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_REF_AS_NON_NULL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_wasm_ref_as_non_null_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_REF_AS_NON_NULL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_WasmRefAsNonNull".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 369)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 369), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 369), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmLiftoffWasmRefAsNonNullTest>(TestFactoryImpl::<WasmGCTestRunWasmLiftoffWasmRefAsNonNullTest>::new_wasm_gc_test_run_wasm_liftoff_wasm_ref_as_non_null_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanWasmRefAsNonNullTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmTurbofanWasmRefAsNonNullTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmTurbofanWasmRefAsNonNullTest {
    pub unsafe fn test_body(&self) {
        // Test struct.get, ref.as_non_null and ref-typed globals.
        run_wasm_wasm_ref_as_non_null(test_execution_tier::TURBOFAN);
    }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_REF_AS_NON_NULL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_wasm_ref_as_non_null_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_REF_AS_NON_NULL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_WasmRefAsNonNull".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 369)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 369), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 369), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmTurbofanWasmRefAsNonNullTest>(TestFactoryImpl::<WasmGCTestRunWasmTurbofanWasmRefAsNonNullTest>::new_wasm_gc_test_run_wasm_turbofan_wasm_ref_as_non_null_test())).0).release().cast())
    };
}

impl WasmGCTestRunWasmLiftoffWasmRefAsNonNullTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_REF_AS_NON_NULL_TEST_VTABLE));
        // Test struct.get, ref.as_non_null and ref-typed globals.
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl WasmGCTestRunWasmTurbofanWasmRefAsNonNullTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_REF_AS_NON_NULL_TEST_VTABLE));
        // Test struct.get, ref.as_non_null and ref-typed globals.
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmLiftoffWasmRefAsNonNullTestVtable {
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmTurbofanWasmRefAsNonNullTestVtable {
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

pub unsafe fn run_wasm_wasm_ref_as_non_null_skip_check(execution_tier: TestExecutionTier) {
    rt::object!(no_check = FlagScope::<bool>::construct(V8_FLAGS.p().wasm_skip_null_checks.p(), true));
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let type_ = tester.define_struct(
        initializer_list::of(&[
            pair::<ValueType, bool>::with_u1_value_type_independent_value_type(WASM_I32, true),
            pair::<ValueType, bool>::with_u1_value_type_independent_value_type(WASM_I32, true),
        ]),
        NO_SUPER_TYPE,
        false,
    );
    let type_index = type_.ref_index();
    let mut ref_type = ref_(type_);
    let mut sig_q_v = FunctionSig::new(1, 0, ref_type.p());
    let global_index = tester.add_global(ref_null(type_), true, WasmInitExpr::ref_null_const(type_));
    let func = tester.define_function(
        sig_q_v.p(),
        initializer_list::new(),
        initializer_list::of(&[
            EXPR_REF_NULL as u8,
            to_byte_module_type_index(type_index),
            EXPR_GLOBAL_SET as u8,
            global_index,
            EXPR_GLOBAL_GET as u8,
            global_index,
            EXPR_REF_AS_NON_NULL as u8,
            EXPR_END as u8,
        ]),
    );
    tester.compile_module();
    let result = tester.get_result_object(func as u32).to_handle_checked_2();
    // Without null checks, ref.as_non_null can actually return null.
    check!(is_wasm_null(result.deref_object()), c"IsWasmNull(*result)");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffWasmRefAsNonNullSkipCheckTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmLiftoffWasmRefAsNonNullSkipCheckTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmLiftoffWasmRefAsNonNullSkipCheckTest {
    pub unsafe fn test_body(&self) { run_wasm_wasm_ref_as_non_null_skip_check(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_REF_AS_NON_NULL_SKIP_CHECK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_wasm_ref_as_non_null_skip_check_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_REF_AS_NON_NULL_SKIP_CHECK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_WasmRefAsNonNullSkipCheck".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 399)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 399), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 399), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmLiftoffWasmRefAsNonNullSkipCheckTest>(TestFactoryImpl::<WasmGCTestRunWasmLiftoffWasmRefAsNonNullSkipCheckTest>::new_wasm_gc_test_run_wasm_liftoff_wasm_ref_as_non_null_skip_check_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanWasmRefAsNonNullSkipCheckTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmTurbofanWasmRefAsNonNullSkipCheckTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmTurbofanWasmRefAsNonNullSkipCheckTest {
    pub unsafe fn test_body(&self) { run_wasm_wasm_ref_as_non_null_skip_check(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_REF_AS_NON_NULL_SKIP_CHECK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_wasm_ref_as_non_null_skip_check_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_REF_AS_NON_NULL_SKIP_CHECK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_WasmRefAsNonNullSkipCheck".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 399)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 399), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 399), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmTurbofanWasmRefAsNonNullSkipCheckTest>(TestFactoryImpl::<WasmGCTestRunWasmTurbofanWasmRefAsNonNullSkipCheckTest>::new_wasm_gc_test_run_wasm_turbofan_wasm_ref_as_non_null_skip_check_test())).0).release().cast())
    };
}

impl WasmGCTestRunWasmLiftoffWasmRefAsNonNullSkipCheckTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_REF_AS_NON_NULL_SKIP_CHECK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl WasmGCTestRunWasmTurbofanWasmRefAsNonNullSkipCheckTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_REF_AS_NON_NULL_SKIP_CHECK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmLiftoffWasmRefAsNonNullSkipCheckTestVtable {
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmTurbofanWasmRefAsNonNullSkipCheckTestVtable {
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

pub unsafe fn run_wasm_wasm_br_on_null(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let type_ = tester.define_struct(
        initializer_list::of(&[
            pair::<ValueType, bool>::with_u1_value_type_independent_value_type(WASM_I32, true),
            pair::<ValueType, bool>::with_u1_value_type_independent_value_type(WASM_I32, true),
        ]),
        NO_SUPER_TYPE,
        false,
    );
    let type_index = type_.ref_index();
    let ref_types: [ValueType; 1] = [ref_(type_)];
    let ref_null_type = ref_null(type_);
    let local_index: u8 = 0;
    // Branch will be taken.
    // 42 left on stack outside the block (not 52).
    let taken = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[ref_null_type]),
        initializer_list::of(&[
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
            0,
            EXPR_I32_CONST as u8,
            (52 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((52i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((52i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((52i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((52i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_BR as u8,
            0,
            EXPR_END as u8,
            EXPR_END as u8,
        ]),
    );
    let field_index: u8 = 0;
    // Branch will not be taken.
    // 52 left on stack outside the block (not 42).
    let not_taken = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::new(),
        initializer_list::of(&[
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
            0,
            GC_PREFIX as u8,
            EXPR_STRUCT_GET as u8,
            to_byte_module_type_index(type_index),
            field_index,
            EXPR_BR as u8,
            0,
            EXPR_END as u8,
            EXPR_END as u8,
        ]),
    );
    tester.compile_module();
    tester.check_result(taken as u32, 42);
    tester.check_result(not_taken as u32, 52);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffWasmBrOnNullTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmLiftoffWasmBrOnNullTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmLiftoffWasmBrOnNullTest {
    pub unsafe fn test_body(&self) { run_wasm_wasm_br_on_null(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_BR_ON_NULL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_wasm_br_on_null_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_BR_ON_NULL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_WasmBrOnNull".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 420)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 420), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 420), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmLiftoffWasmBrOnNullTest>(TestFactoryImpl::<WasmGCTestRunWasmLiftoffWasmBrOnNullTest>::new_wasm_gc_test_run_wasm_liftoff_wasm_br_on_null_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanWasmBrOnNullTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmTurbofanWasmBrOnNullTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmTurbofanWasmBrOnNullTest {
    pub unsafe fn test_body(&self) { run_wasm_wasm_br_on_null(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_BR_ON_NULL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_wasm_br_on_null_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_BR_ON_NULL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_WasmBrOnNull".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 420)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 420), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 420), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmTurbofanWasmBrOnNullTest>(TestFactoryImpl::<WasmGCTestRunWasmTurbofanWasmBrOnNullTest>::new_wasm_gc_test_run_wasm_turbofan_wasm_br_on_null_test())).0).release().cast())
    };
}

impl WasmGCTestRunWasmLiftoffWasmBrOnNullTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_BR_ON_NULL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl WasmGCTestRunWasmTurbofanWasmBrOnNullTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_BR_ON_NULL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmLiftoffWasmBrOnNullTestVtable {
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmTurbofanWasmBrOnNullTestVtable {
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

pub unsafe fn run_wasm_wasm_br_on_non_null(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let type_ = tester.define_struct(
        initializer_list::of(&[
            pair::<ValueType, bool>::with_u1_value_type_independent_value_type(WASM_I32, true),
            pair::<ValueType, bool>::with_u1_value_type_independent_value_type(WASM_I32, true),
        ]),
        NO_SUPER_TYPE,
        false,
    );
    let type_index = type_.ref_index();
    ref_(type_);
    let ref_null_type = ref_null(type_);
    let field_index: u8 = 0;
    // Branch will be taken, and the block will
    // return struct(52, 62).
    let taken = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[ref_null_type, ref_null_type]),
        initializer_list::of(&[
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
            0,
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
            1,
            EXPR_BLOCK as u8,
            if matches!(ref_(type_).kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
            (ref_(type_).heap_type().code() & 0x7f) as u8,
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_BR_ON_NON_NULL as u8,
            0,
            EXPR_LOCAL_GET as u8,
            1,
            EXPR_REF_AS_NON_NULL as u8,
            EXPR_END as u8,
            GC_PREFIX as u8,
            EXPR_STRUCT_GET as u8,
            to_byte_module_type_index(type_index),
            field_index,
            EXPR_END as u8,
        ]),
    );
    // Branch will not be taken, and the block
    // will return struct(11, 22).
    let not_taken = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[ref_null_type, ref_null_type]),
        initializer_list::of(&[
            EXPR_REF_NULL as u8,
            to_byte_module_type_index(type_index),
            EXPR_LOCAL_SET as u8,
            0,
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
            1,
            EXPR_BLOCK as u8,
            if matches!(ref_(type_).kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
            (ref_(type_).heap_type().code() & 0x7f) as u8,
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_BR_ON_NON_NULL as u8,
            0,
            EXPR_LOCAL_GET as u8,
            1,
            EXPR_REF_AS_NON_NULL as u8,
            EXPR_END as u8,
            GC_PREFIX as u8,
            EXPR_STRUCT_GET as u8,
            to_byte_module_type_index(type_index),
            field_index,
            EXPR_END as u8,
        ]),
    );
    tester.compile_module();
    tester.check_result(taken as u32, 52);
    tester.check_result(not_taken as u32, 11);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffWasmBrOnNonNullTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmLiftoffWasmBrOnNonNullTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmLiftoffWasmBrOnNonNullTest {
    pub unsafe fn test_body(&self) { run_wasm_wasm_br_on_non_null(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_BR_ON_NON_NULL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_wasm_br_on_non_null_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_BR_ON_NON_NULL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_WasmBrOnNonNull".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 456)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 456), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 456), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmLiftoffWasmBrOnNonNullTest>(TestFactoryImpl::<WasmGCTestRunWasmLiftoffWasmBrOnNonNullTest>::new_wasm_gc_test_run_wasm_liftoff_wasm_br_on_non_null_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanWasmBrOnNonNullTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmTurbofanWasmBrOnNonNullTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmTurbofanWasmBrOnNonNullTest {
    pub unsafe fn test_body(&self) { run_wasm_wasm_br_on_non_null(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_BR_ON_NON_NULL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_wasm_br_on_non_null_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_BR_ON_NON_NULL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_WasmBrOnNonNull".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 456)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 456), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 456), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmTurbofanWasmBrOnNonNullTest>(TestFactoryImpl::<WasmGCTestRunWasmTurbofanWasmBrOnNonNullTest>::new_wasm_gc_test_run_wasm_turbofan_wasm_br_on_non_null_test())).0).release().cast())
    };
}

impl WasmGCTestRunWasmLiftoffWasmBrOnNonNullTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_BR_ON_NON_NULL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl WasmGCTestRunWasmTurbofanWasmBrOnNonNullTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_BR_ON_NON_NULL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmLiftoffWasmBrOnNonNullTestVtable {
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmTurbofanWasmBrOnNonNullTestVtable {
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

pub unsafe fn run_wasm_ref_cast(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let supertype = tester.define_struct(
        initializer_list::of(&[pair::<ValueType, bool>::with_u1_value_type_independent_value_type(WASM_I32, true)]),
        NO_SUPER_TYPE,
        false,
    );
    let supertype_index = supertype.ref_index();
    let subtype1 = tester.define_struct(
        initializer_list::of(&[
            pair::<ValueType, bool>::with_u1_value_type_independent_value_type(WASM_I32, true),
            pair::<ValueType, bool>::with_u1_value_type_independent_value_type(WASM_F32, false),
        ]),
        supertype_index,
        false,
    );
    let subtype1_index = subtype1.ref_index();
    let subtype2 = tester.define_struct(
        initializer_list::of(&[
            pair::<ValueType, bool>::with_u1_value_type_independent_value_type(WASM_I32, true),
            pair::<ValueType, bool>::with_u1_value_type_independent_value_type(WASM_I64, false),
        ]),
        supertype_index,
        false,
    );
    let subtype2_index = subtype2.ref_index();
    let mut super_sig = rt::room!(FixedSizeSignature<ValueType, 1, 1, 2>);
    {
        rt::local!(FixedSizeSignature<ValueType, 0, 1, 1>, mut t = FixedSizeSignature0::<ValueType>::params_with_param_type(ValueType::ref_null(subtype1)));
        t.returns(super_sig.p(), ValueType::ref_null(supertype));
    }
    let mut sub_sig1 = rt::room!(FixedSizeSignature<ValueType, 1, 1, 2>);
    {
        rt::local!(FixedSizeSignature<ValueType, 0, 1, 1>, mut t = FixedSizeSignature0::<ValueType>::params_with_param_type(ValueType::ref_null(supertype)));
        t.returns(sub_sig1.p(), ValueType::ref_null(subtype1));
    }
    let mut sub_sig2 = rt::room!(FixedSizeSignature<ValueType, 1, 1, 2>);
    {
        rt::local!(FixedSizeSignature<ValueType, 0, 1, 1>, mut t = FixedSizeSignature0::<ValueType>::params_with_param_type(ValueType::ref_null(supertype)));
        t.returns(sub_sig2.p(), ValueType::ref_null(subtype2));
    }
    let function_type = tester.define_signature(super_sig.p().cast(), NO_SUPER_TYPE, false);
    let function_type_index = function_type.ref_index();
    let function_subtype1 = tester.define_signature(sub_sig1.p().cast(), function_type_index, false);
    let function_subtype1_index = function_subtype1.ref_index();
    let function_subtype2 = tester.define_signature(sub_sig2.p().cast(), function_type_index, false);
    let function_subtype2_index = function_subtype2.ref_index();
    let function_index = tester.define_function_module_type_index(
        function_subtype1_index,
        initializer_list::new(),
        initializer_list::of(&[
            EXPR_I32_CONST as u8,
            (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_F32_CONST as u8,
            bit_cast::<i32, f32>(Ptr::to(&mut 2e01)) as u8,
            (bit_cast::<u32, f32>(Ptr::to(&mut 2e01)) >> 8) as u8,
            (bit_cast::<u32, f32>(Ptr::to(&mut 2e01)) >> 16) as u8,
            (bit_cast::<u32, f32>(Ptr::to(&mut 2e01)) >> 24) as u8,
            GC_PREFIX as u8,
            EXPR_STRUCT_NEW as u8,
            to_byte_module_type_index(subtype1_index),
            EXPR_END as u8,
        ]),
    );
    // Just so this function counts as "declared".
    tester.add_global(ValueType::ref_null(function_type), false, WasmInitExpr::ref_func_const(function_index as u32));
    let test_successful = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[ValueType::ref_null(supertype)]),
        initializer_list::of(&[
            EXPR_I32_CONST as u8,
            (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_F32_CONST as u8,
            bit_cast::<i32, f32>(Ptr::to(&mut 2e01)) as u8,
            (bit_cast::<u32, f32>(Ptr::to(&mut 2e01)) >> 8) as u8,
            (bit_cast::<u32, f32>(Ptr::to(&mut 2e01)) >> 16) as u8,
            (bit_cast::<u32, f32>(Ptr::to(&mut 2e01)) >> 24) as u8,
            GC_PREFIX as u8,
            EXPR_STRUCT_NEW as u8,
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
        ]),
    );
    let test_failed = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[ValueType::ref_null(supertype)]),
        initializer_list::of(&[
            EXPR_I32_CONST as u8,
            (10 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((10i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((10i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((10i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((10i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_F32_CONST as u8,
            bit_cast::<i32, f32>(Ptr::to(&mut 2e01)) as u8,
            (bit_cast::<u32, f32>(Ptr::to(&mut 2e01)) >> 8) as u8,
            (bit_cast::<u32, f32>(Ptr::to(&mut 2e01)) >> 16) as u8,
            (bit_cast::<u32, f32>(Ptr::to(&mut 2e01)) >> 24) as u8,
            GC_PREFIX as u8,
            EXPR_STRUCT_NEW as u8,
            to_byte_module_type_index(subtype1_index),
            EXPR_LOCAL_SET as u8,
            0,
            EXPR_LOCAL_GET as u8,
            0,
            GC_PREFIX as u8,
            EXPR_REF_CAST as u8,
            to_byte_module_type_index(subtype2_index),
            GC_PREFIX as u8,
            EXPR_STRUCT_GET as u8,
            to_byte_module_type_index(subtype2_index),
            0,
            EXPR_END as u8,
        ]),
    );
    let func_test_successful_super = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[ValueType::ref_null(function_type)]),
        initializer_list::of(&[
            EXPR_REF_FUNC as u8,
            function_index,
            EXPR_LOCAL_SET as u8,
            0,
            EXPR_LOCAL_GET as u8,
            0,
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
        ]),
    );
    let func_test_successful_sub = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[ValueType::ref_null(function_type)]),
        initializer_list::of(&[
            EXPR_REF_FUNC as u8,
            function_index,
            EXPR_LOCAL_SET as u8,
            0,
            EXPR_LOCAL_GET as u8,
            0,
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
        ]),
    );
    let func_test_failed = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[ValueType::ref_null(function_type)]),
        initializer_list::of(&[
            EXPR_REF_FUNC as u8,
            function_index,
            EXPR_LOCAL_SET as u8,
            0,
            EXPR_LOCAL_GET as u8,
            0,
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
        ]),
    );
    tester.compile_module();
    tester.check_result(test_successful as u32, 10);
    tester.check_has_thrown(test_failed as u32, Ptr::new(rt::EMPTY.as_ptr()));
    tester.check_result(func_test_successful_super as u32, 0);
    tester.check_result(func_test_successful_sub as u32, 0);
    tester.check_has_thrown(func_test_failed as u32, Ptr::new(rt::EMPTY.as_ptr()));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffRefCastTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmLiftoffRefCastTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmLiftoffRefCastTest {
    pub unsafe fn test_body(&self) { run_wasm_ref_cast(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_REF_CAST_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_ref_cast_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_REF_CAST_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_RefCast".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 496)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 496), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 496), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmLiftoffRefCastTest>(TestFactoryImpl::<WasmGCTestRunWasmLiftoffRefCastTest>::new_wasm_gc_test_run_wasm_liftoff_ref_cast_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanRefCastTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmTurbofanRefCastTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmTurbofanRefCastTest {
    pub unsafe fn test_body(&self) { run_wasm_ref_cast(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_REF_CAST_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_ref_cast_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_REF_CAST_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_RefCast".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 496)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 496), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 496), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmTurbofanRefCastTest>(TestFactoryImpl::<WasmGCTestRunWasmTurbofanRefCastTest>::new_wasm_gc_test_run_wasm_turbofan_ref_cast_test())).0).release().cast())
    };
}

impl WasmGCTestRunWasmLiftoffRefCastTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_LIFTOFF_REF_CAST_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl WasmGCTestRunWasmTurbofanRefCastTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_TURBOFAN_REF_CAST_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmLiftoffRefCastTestVtable {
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmTurbofanRefCastTestVtable {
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

pub unsafe fn run_wasm_ref_cast_no_checks(execution_tier: TestExecutionTier) {
    rt::object!(scope = FlagScope::<bool>::construct(V8_FLAGS.p().wasm_assume_ref_cast_succeeds.p(), true));
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let supertype = tester.define_struct(
        initializer_list::of(&[pair::<ValueType, bool>::with_u1_value_type_independent_value_type(WASM_I32, true)]),
        NO_SUPER_TYPE,
        false,
    );
    let supertype_index = supertype.ref_index();
    let subtype1 = tester.define_struct(
        initializer_list::of(&[
            pair::<ValueType, bool>::with_u1_value_type_independent_value_type(WASM_I32, true),
            pair::<ValueType, bool>::with_u1_value_type_independent_value_type(WASM_F32, true),
        ]),
        supertype_index,
        false,
    );
    let subtype1_index = subtype1.ref_index();
    let test_successful = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[ValueType::ref_null(supertype)]),
        initializer_list::of(&[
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
        ]),
    );
    tester.compile_module();
    tester.check_result(test_successful as u32, 0);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffRefCastNoChecksTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmLiftoffRefCastNoChecksTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmLiftoffRefCastNoChecksTest {
    pub unsafe fn test_body(&self) { run_wasm_ref_cast_no_checks(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_REF_CAST_NO_CHECKS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_ref_cast_no_checks_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_REF_CAST_NO_CHECKS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_RefCastNoChecks".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 573)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 573), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 573), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmLiftoffRefCastNoChecksTest>(TestFactoryImpl::<WasmGCTestRunWasmLiftoffRefCastNoChecksTest>::new_wasm_gc_test_run_wasm_liftoff_ref_cast_no_checks_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanRefCastNoChecksTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmTurbofanRefCastNoChecksTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmTurbofanRefCastNoChecksTest {
    pub unsafe fn test_body(&self) { run_wasm_ref_cast_no_checks(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_REF_CAST_NO_CHECKS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_ref_cast_no_checks_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_REF_CAST_NO_CHECKS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_RefCastNoChecks".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 573)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 573), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 573), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmTurbofanRefCastNoChecksTest>(TestFactoryImpl::<WasmGCTestRunWasmTurbofanRefCastNoChecksTest>::new_wasm_gc_test_run_wasm_turbofan_ref_cast_no_checks_test())).0).release().cast())
    };
}

impl WasmGCTestRunWasmLiftoffRefCastNoChecksTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_LIFTOFF_REF_CAST_NO_CHECKS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl WasmGCTestRunWasmTurbofanRefCastNoChecksTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_TURBOFAN_REF_CAST_NO_CHECKS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmLiftoffRefCastNoChecksTestVtable {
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmTurbofanRefCastNoChecksTestVtable {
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

pub unsafe fn run_wasm_ref_cast_abstract_no_checks(execution_tier: TestExecutionTier) {
    rt::object!(scope = FlagScope::<bool>::construct(V8_FLAGS.p().wasm_assume_ref_cast_succeeds.p(), true));
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let struct_type = tester.define_struct(
        initializer_list::of(&[pair::<ValueType, bool>::with_u1_value_type_independent_value_type(WASM_I32, true)]),
        NO_SUPER_TYPE,
        false,
    );
    let struct_index = struct_type.ref_index();
    let test_successful = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[WASM_ANY_REF.to_value_type()]),
        initializer_list::of(&[
            GC_PREFIX as u8,
            EXPR_STRUCT_NEW_DEFAULT as u8,
            to_byte_module_type_index(struct_index),
            EXPR_LOCAL_SET as u8,
            0,
            EXPR_LOCAL_GET as u8,
            0,
            GC_PREFIX as u8,
            EXPR_REF_CAST as u8,
            to_byte_value_type_code(STRUCT_REF_CODE),
            GC_PREFIX as u8,
            EXPR_REF_CAST as u8,
            to_byte_module_type_index(struct_index),
            GC_PREFIX as u8,
            EXPR_STRUCT_GET as u8,
            to_byte_module_type_index(struct_index),
            0,
            EXPR_END as u8,
        ]),
    );
    tester.compile_module();
    tester.check_result(test_successful as u32, 0);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffRefCastAbstractNoChecksTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmLiftoffRefCastAbstractNoChecksTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmLiftoffRefCastAbstractNoChecksTest {
    pub unsafe fn test_body(&self) { run_wasm_ref_cast_abstract_no_checks(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_REF_CAST_ABSTRACT_NO_CHECKS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_ref_cast_abstract_no_checks_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_REF_CAST_ABSTRACT_NO_CHECKS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_RefCastAbstractNoChecks".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 594)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 594), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 594), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmLiftoffRefCastAbstractNoChecksTest>(TestFactoryImpl::<WasmGCTestRunWasmLiftoffRefCastAbstractNoChecksTest>::new_wasm_gc_test_run_wasm_liftoff_ref_cast_abstract_no_checks_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanRefCastAbstractNoChecksTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmTurbofanRefCastAbstractNoChecksTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmTurbofanRefCastAbstractNoChecksTest {
    pub unsafe fn test_body(&self) { run_wasm_ref_cast_abstract_no_checks(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_REF_CAST_ABSTRACT_NO_CHECKS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_ref_cast_abstract_no_checks_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_REF_CAST_ABSTRACT_NO_CHECKS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_RefCastAbstractNoChecks".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 594)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 594), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 594), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmTurbofanRefCastAbstractNoChecksTest>(TestFactoryImpl::<WasmGCTestRunWasmTurbofanRefCastAbstractNoChecksTest>::new_wasm_gc_test_run_wasm_turbofan_ref_cast_abstract_no_checks_test())).0).release().cast())
    };
}

impl WasmGCTestRunWasmLiftoffRefCastAbstractNoChecksTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_LIFTOFF_REF_CAST_ABSTRACT_NO_CHECKS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl WasmGCTestRunWasmTurbofanRefCastAbstractNoChecksTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_TURBOFAN_REF_CAST_ABSTRACT_NO_CHECKS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmLiftoffRefCastAbstractNoChecksTestVtable {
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmTurbofanRefCastAbstractNoChecksTestVtable {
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

pub unsafe fn run_wasm_br_on_cast(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let type_ = tester.define_struct(
        initializer_list::of(&[pair::<ValueType, bool>::with_u1_value_type_independent_value_type(WASM_I32, true)]),
        NO_SUPER_TYPE,
        false,
    );
    let type_index = type_.ref_index();
    let other_type = tester.define_struct(
        initializer_list::of(&[pair::<ValueType, bool>::with_u1_value_type_independent_value_type(WASM_F32, true)]),
        NO_SUPER_TYPE,
        false,
    );
    let other_type_index = other_type.ref_index();
    // Pipe a struct through a local so it's statically typed
    // as structref.
    // The type check fails, so this branch isn't taken.
    // This branch is taken.
    // Not executed due to the branch.
    let test_struct_static = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[WASM_I32.to_value_type(), WASM_STRUCT_REF.to_value_type()]),
        initializer_list::of(&[
            EXPR_BLOCK as u8,
            if matches!(ValueType::ref_null(type_).kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
            (ValueType::ref_null(type_).heap_type().code() & 0x7f) as u8,
            EXPR_I32_CONST as u8,
            (111 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((111i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((111i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((111i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((111i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_LOCAL_SET as u8,
            0,
            EXPR_F32_CONST as u8,
            bit_cast::<i32, _>(Ptr::to(&mut (1.0f64 as f32))) as u8,
            (bit_cast::<u32, _>(Ptr::to(&mut (1.0f64 as f32))) >> 8) as u8,
            (bit_cast::<u32, _>(Ptr::to(&mut (1.0f64 as f32))) >> 16) as u8,
            (bit_cast::<u32, _>(Ptr::to(&mut (1.0f64 as f32))) >> 24) as u8,
            GC_PREFIX as u8,
            EXPR_STRUCT_NEW as u8,
            to_byte_module_type_index(other_type_index),
            EXPR_LOCAL_SET as u8,
            1,
            EXPR_LOCAL_GET as u8,
            1,
            GC_PREFIX as u8,
            EXPR_BR_ON_CAST as u8,
            1,
            0,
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
            0,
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
            1,
            EXPR_LOCAL_GET as u8,
            1,
            GC_PREFIX as u8,
            EXPR_BR_ON_CAST as u8,
            1,
            0,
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
            0,
            EXPR_END as u8,
            GC_PREFIX as u8,
            EXPR_STRUCT_GET as u8,
            to_byte_module_type_index(type_index),
            0,
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_I32_ADD as u8,
            EXPR_END as u8,
        ]),
    );
    // Pipe a struct through a local so it's statically typed as
    // structref.
    // The type check fails, so this branch isn't taken.
    // This branch is taken.
    // Not executed due to the branch.
    let test_struct_static_null = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[WASM_I32.to_value_type(), WASM_STRUCT_REF.to_value_type()]),
        initializer_list::of(&[
            EXPR_BLOCK as u8,
            if matches!(ValueType::ref_null(type_).kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
            (ValueType::ref_null(type_).heap_type().code() & 0x7f) as u8,
            EXPR_I32_CONST as u8,
            (111 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((111i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((111i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((111i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((111i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_LOCAL_SET as u8,
            0,
            EXPR_F32_CONST as u8,
            bit_cast::<i32, _>(Ptr::to(&mut (1.0f64 as f32))) as u8,
            (bit_cast::<u32, _>(Ptr::to(&mut (1.0f64 as f32))) >> 8) as u8,
            (bit_cast::<u32, _>(Ptr::to(&mut (1.0f64 as f32))) >> 16) as u8,
            (bit_cast::<u32, _>(Ptr::to(&mut (1.0f64 as f32))) >> 24) as u8,
            GC_PREFIX as u8,
            EXPR_STRUCT_NEW as u8,
            to_byte_module_type_index(other_type_index),
            EXPR_LOCAL_SET as u8,
            1,
            EXPR_LOCAL_GET as u8,
            1,
            GC_PREFIX as u8,
            EXPR_BR_ON_CAST as u8,
            1,
            0,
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
            0,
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
            1,
            EXPR_LOCAL_GET as u8,
            1,
            GC_PREFIX as u8,
            EXPR_BR_ON_CAST as u8,
            3,
            0,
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
            0,
            EXPR_END as u8,
            GC_PREFIX as u8,
            EXPR_STRUCT_GET as u8,
            to_byte_module_type_index(type_index),
            0,
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_I32_ADD as u8,
            EXPR_END as u8,
        ]),
    );
    // Not taken for nullref.
    let test_null = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[WASM_I32.to_value_type(), WASM_STRUCT_REF.to_value_type()]),
        initializer_list::of(&[
            /* Traps */ EXPR_BLOCK as u8,
            if matches!(ValueType::ref_null(type_).kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
            (ValueType::ref_null(type_).heap_type().code() & 0x7f) as u8,
            EXPR_I32_CONST as u8,
            (111 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((111i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((111i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((111i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((111i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_LOCAL_SET as u8,
            0,
            /* Put a nullref onto the value stack. */ EXPR_LOCAL_GET as u8,
            1,
            GC_PREFIX as u8,
            EXPR_BR_ON_CAST as u8,
            1,
            0,
            to_byte_value_type_code(STRUCT_REF_CODE),
            to_byte_module_type_index(type_index),
            GC_PREFIX as u8,
            EXPR_REF_CAST as u8,
            to_byte_module_type_index(type_index),
            EXPR_END as u8,
            EXPR_DROP as u8,
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_END as u8,
        ]),
    );
    // "br_on_cast null" also branches on null, treating it as a successful cast.
    // Taken for nullref with br_on_cast null.
    let test_null_null = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[WASM_I32.to_value_type(), WASM_STRUCT_REF.to_value_type()]),
        initializer_list::of(&[
            EXPR_BLOCK as u8,
            if matches!(ValueType::ref_null(type_).kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
            (ValueType::ref_null(type_).heap_type().code() & 0x7f) as u8,
            EXPR_I32_CONST as u8,
            (111 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((111i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((111i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((111i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((111i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_LOCAL_SET as u8,
            0,
            /* Put a nullref onto the value stack. */ EXPR_LOCAL_GET as u8,
            1,
            GC_PREFIX as u8,
            EXPR_BR_ON_CAST as u8,
            3,
            0,
            to_byte_value_type_code(STRUCT_REF_CODE),
            to_byte_module_type_index(type_index),
            GC_PREFIX as u8,
            EXPR_REF_CAST as u8,
            to_byte_module_type_index(type_index),
            EXPR_END as u8,
            EXPR_DROP as u8,
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_END as u8,
        ]),
    );
    // The inner block should take the early branch with a struct
    // on the stack.
    // Returning 123 is the unreachable failure case.
    // The outer block catches the struct left behind by the inner block
    // and reads its field.
    let typed_after_branch = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[WASM_I32.to_value_type(), WASM_STRUCT_REF.to_value_type()]),
        initializer_list::of(&[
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
            1,
            EXPR_BLOCK as u8,
            I32_CODE,
            EXPR_BLOCK as u8,
            if matches!(ValueType::ref_(type_).kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
            (ValueType::ref_(type_).heap_type().code() & 0x7f) as u8,
            EXPR_LOCAL_GET as u8,
            1,
            GC_PREFIX as u8,
            EXPR_BR_ON_CAST as u8,
            1,
            0,
            to_byte_value_type_code(STRUCT_REF_CODE),
            to_byte_module_type_index(type_index),
            EXPR_I32_CONST as u8,
            (123 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((123i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((123i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((123i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((123i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_BR as u8,
            1,
            EXPR_END as u8,
            GC_PREFIX as u8,
            EXPR_STRUCT_GET as u8,
            to_byte_module_type_index(type_index),
            0,
            EXPR_END as u8,
            EXPR_END as u8,
        ]),
    );
    tester.compile_module();
    tester.check_result(test_struct_static as u32, 222);
    tester.check_result(test_struct_static_null as u32, 222);
    tester.check_has_thrown(test_null as u32, Ptr::new(rt::EMPTY.as_ptr()));
    tester.check_result(test_null_null as u32, 111);
    tester.check_result(typed_after_branch as u32, 42);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffBrOnCastTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmLiftoffBrOnCastTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmLiftoffBrOnCastTest {
    pub unsafe fn test_body(&self) { run_wasm_br_on_cast(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_BR_ON_CAST_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_br_on_cast_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_BR_ON_CAST_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_BrOnCast".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 614)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 614), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 614), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmLiftoffBrOnCastTest>(TestFactoryImpl::<WasmGCTestRunWasmLiftoffBrOnCastTest>::new_wasm_gc_test_run_wasm_liftoff_br_on_cast_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanBrOnCastTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmTurbofanBrOnCastTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmTurbofanBrOnCastTest {
    pub unsafe fn test_body(&self) { run_wasm_br_on_cast(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_BR_ON_CAST_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_br_on_cast_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_BR_ON_CAST_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_BrOnCast".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 614)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 614), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 614), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmTurbofanBrOnCastTest>(TestFactoryImpl::<WasmGCTestRunWasmTurbofanBrOnCastTest>::new_wasm_gc_test_run_wasm_turbofan_br_on_cast_test())).0).release().cast())
    };
}

impl WasmGCTestRunWasmLiftoffBrOnCastTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_LIFTOFF_BR_ON_CAST_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl WasmGCTestRunWasmTurbofanBrOnCastTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_TURBOFAN_BR_ON_CAST_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmLiftoffBrOnCastTestVtable {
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmTurbofanBrOnCastTestVtable {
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

pub unsafe fn run_wasm_br_on_cast_fail(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let heaptype0 = tester.define_struct(
        initializer_list::of(&[pair::<ValueType, bool>::with_u1_value_type_independent_value_type(WASM_I32, true)]),
        NO_SUPER_TYPE,
        false,
    );
    let type0 = heaptype0.ref_index();
    let heaptype1 = tester.define_struct(
        initializer_list::of(&[
            pair::<ValueType, bool>::with_u1_value_type_independent_value_type(WASM_I64, true),
            pair::<ValueType, bool>::with_u1_value_type_independent_value_type(WASM_I32, true),
        ]),
        NO_SUPER_TYPE,
        false,
    );
    let type1 = heaptype1.ref_index();
    let field0_value: i32 = 5;
    let field1_value: i32 = 25;
    let null_value: i32 = 45;
    let branch_taken = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[WASM_STRUCT_REF.to_value_type()]),
        initializer_list::of(&[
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
            0,
            EXPR_BLOCK as u8,
            VOID_CODE,
            EXPR_BLOCK as u8,
            if matches!(WASM_STRUCT_REF.kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
            (WASM_STRUCT_REF.heap_type().code() & 0x7f) as u8,
            EXPR_LOCAL_GET as u8,
            0,
            GC_PREFIX as u8,
            EXPR_BR_ON_CAST_FAIL as u8,
            1,
            0,
            to_byte_value_type_code(STRUCT_REF_CODE),
            to_byte_module_type_index(type0),
            GC_PREFIX as u8,
            EXPR_STRUCT_GET as u8,
            to_byte_module_type_index(type0),
            0,
            EXPR_RETURN as u8,
            EXPR_END as u8,
            EXPR_BR_ON_NULL as u8,
            0,
            GC_PREFIX as u8,
            EXPR_REF_CAST as u8,
            to_byte_module_type_index(type1),
            GC_PREFIX as u8,
            EXPR_STRUCT_GET as u8,
            to_byte_module_type_index(type1),
            1,
            EXPR_RETURN as u8,
            EXPR_END as u8,
            EXPR_I32_CONST as u8,
            ((null_value & ((1 << 7) - 1)) | 0x80) as u8,
            (((null_value >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((null_value >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((null_value >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((null_value >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_END as u8,
        ]),
    );
    let branch_not_taken = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[WASM_STRUCT_REF.to_value_type()]),
        initializer_list::of(&[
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
            0,
            EXPR_BLOCK as u8,
            VOID_CODE,
            EXPR_BLOCK as u8,
            if matches!(WASM_STRUCT_REF.kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
            (WASM_STRUCT_REF.heap_type().code() & 0x7f) as u8,
            EXPR_LOCAL_GET as u8,
            0,
            GC_PREFIX as u8,
            EXPR_BR_ON_CAST_FAIL as u8,
            1,
            0,
            to_byte_value_type_code(STRUCT_REF_CODE),
            to_byte_module_type_index(type0),
            GC_PREFIX as u8,
            EXPR_STRUCT_GET as u8,
            to_byte_module_type_index(type0),
            0,
            EXPR_RETURN as u8,
            EXPR_END as u8,
            EXPR_BR_ON_NULL as u8,
            0,
            GC_PREFIX as u8,
            EXPR_REF_CAST as u8,
            to_byte_module_type_index(type1),
            GC_PREFIX as u8,
            EXPR_STRUCT_GET as u8,
            to_byte_module_type_index(type1),
            1,
            EXPR_RETURN as u8,
            EXPR_END as u8,
            EXPR_I32_CONST as u8,
            ((null_value & ((1 << 7) - 1)) | 0x80) as u8,
            (((null_value >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((null_value >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((null_value >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((null_value >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_END as u8,
        ]),
    );
    let null = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[WASM_STRUCT_REF.to_value_type()]),
        initializer_list::of(&[
            EXPR_REF_NULL as u8,
            to_byte_module_type_index(type0),
            EXPR_LOCAL_SET as u8,
            0,
            EXPR_BLOCK as u8,
            VOID_CODE,
            EXPR_BLOCK as u8,
            if matches!(WASM_STRUCT_REF.kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
            (WASM_STRUCT_REF.heap_type().code() & 0x7f) as u8,
            EXPR_LOCAL_GET as u8,
            0,
            GC_PREFIX as u8,
            EXPR_BR_ON_CAST_FAIL as u8,
            1,
            0,
            to_byte_value_type_code(STRUCT_REF_CODE),
            to_byte_module_type_index(type0),
            GC_PREFIX as u8,
            EXPR_STRUCT_GET as u8,
            to_byte_module_type_index(type0),
            0,
            EXPR_RETURN as u8,
            EXPR_END as u8,
            EXPR_BR_ON_NULL as u8,
            0,
            GC_PREFIX as u8,
            EXPR_REF_CAST as u8,
            to_byte_module_type_index(type1),
            GC_PREFIX as u8,
            EXPR_STRUCT_GET as u8,
            to_byte_module_type_index(type1),
            1,
            EXPR_RETURN as u8,
            EXPR_END as u8,
            EXPR_I32_CONST as u8,
            ((null_value & ((1 << 7) - 1)) | 0x80) as u8,
            (((null_value >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((null_value >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((null_value >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((null_value >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_END as u8,
        ]),
    );
    let unrelated_types = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[ValueType::ref_null(heaptype1)]),
        initializer_list::of(&[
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
            0,
            EXPR_BLOCK as u8,
            VOID_CODE,
            EXPR_BLOCK as u8,
            if matches!(WASM_STRUCT_REF.kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
            (WASM_STRUCT_REF.heap_type().code() & 0x7f) as u8,
            EXPR_LOCAL_GET as u8,
            0,
            GC_PREFIX as u8,
            EXPR_BR_ON_CAST_FAIL as u8,
            1,
            0,
            to_byte_value_type_code(STRUCT_REF_CODE),
            to_byte_module_type_index(type0),
            GC_PREFIX as u8,
            EXPR_STRUCT_GET as u8,
            to_byte_module_type_index(type0),
            0,
            EXPR_RETURN as u8,
            EXPR_END as u8,
            EXPR_BR_ON_NULL as u8,
            0,
            GC_PREFIX as u8,
            EXPR_REF_CAST as u8,
            to_byte_module_type_index(type1),
            GC_PREFIX as u8,
            EXPR_STRUCT_GET as u8,
            to_byte_module_type_index(type1),
            1,
            EXPR_RETURN as u8,
            EXPR_END as u8,
            EXPR_I32_CONST as u8,
            ((null_value & ((1 << 7) - 1)) | 0x80) as u8,
            (((null_value >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((null_value >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((null_value >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((null_value >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_END as u8,
        ]),
    );
    let branch_taken_static = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[WASM_STRUCT_REF.to_value_type()]),
        initializer_list::of(&[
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
            0,
            EXPR_BLOCK as u8,
            VOID_CODE,
            EXPR_BLOCK as u8,
            if matches!(WASM_STRUCT_REF.kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
            (WASM_STRUCT_REF.heap_type().code() & 0x7f) as u8,
            EXPR_LOCAL_GET as u8,
            0,
            GC_PREFIX as u8,
            EXPR_BR_ON_CAST_FAIL as u8,
            1,
            0,
            to_byte_value_type_code(STRUCT_REF_CODE),
            to_byte_module_type_index(type0),
            GC_PREFIX as u8,
            EXPR_STRUCT_GET as u8,
            to_byte_module_type_index(type0),
            0,
            EXPR_RETURN as u8,
            EXPR_END as u8,
            EXPR_BR_ON_NULL as u8,
            0,
            GC_PREFIX as u8,
            EXPR_REF_CAST as u8,
            to_byte_module_type_index(type1),
            GC_PREFIX as u8,
            EXPR_STRUCT_GET as u8,
            to_byte_module_type_index(type1),
            1,
            EXPR_RETURN as u8,
            EXPR_END as u8,
            EXPR_I32_CONST as u8,
            ((null_value & ((1 << 7) - 1)) | 0x80) as u8,
            (((null_value >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((null_value >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((null_value >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((null_value >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_END as u8,
        ]),
    );
    tester.compile_module();
    tester.check_result(branch_taken as u32, field1_value);
    tester.check_result(branch_taken_static as u32, field1_value);
    tester.check_result(branch_not_taken as u32, field0_value);
    tester.check_result(null as u32, null_value);
    tester.check_result(unrelated_types as u32, field1_value);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffBrOnCastFailTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmLiftoffBrOnCastFailTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmLiftoffBrOnCastFailTest {
    pub unsafe fn test_body(&self) { run_wasm_br_on_cast_fail(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_BR_ON_CAST_FAIL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_br_on_cast_fail_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_BR_ON_CAST_FAIL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_BrOnCastFail".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 710)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 710), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 710), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmLiftoffBrOnCastFailTest>(TestFactoryImpl::<WasmGCTestRunWasmLiftoffBrOnCastFailTest>::new_wasm_gc_test_run_wasm_liftoff_br_on_cast_fail_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanBrOnCastFailTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmTurbofanBrOnCastFailTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmTurbofanBrOnCastFailTest {
    pub unsafe fn test_body(&self) { run_wasm_br_on_cast_fail(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_BR_ON_CAST_FAIL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_br_on_cast_fail_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_BR_ON_CAST_FAIL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_BrOnCastFail".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 710)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 710), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 710), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmTurbofanBrOnCastFailTest>(TestFactoryImpl::<WasmGCTestRunWasmTurbofanBrOnCastFailTest>::new_wasm_gc_test_run_wasm_turbofan_br_on_cast_fail_test())).0).release().cast())
    };
}

impl WasmGCTestRunWasmLiftoffBrOnCastFailTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_LIFTOFF_BR_ON_CAST_FAIL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl WasmGCTestRunWasmTurbofanBrOnCastFailTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_TURBOFAN_BR_ON_CAST_FAIL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmLiftoffBrOnCastFailTestVtable {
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmTurbofanBrOnCastFailTestVtable {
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

pub unsafe fn run_wasm_wasm_ref_eq(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let type_ = tester.define_struct(
        initializer_list::of(&[
            pair::<ValueType, bool>::with_u1_value_type_independent_value_type(WASM_I32, true),
            pair::<ValueType, bool>::with_u1_value_type_independent_value_type(WASM_I32, true),
        ]),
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
    let func = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[ref_null_type]),
        initializer_list::of(&[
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
        ]),
    );
    tester.compile_module();
    tester.check_result(func as u32, 9);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffWasmRefEqTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmLiftoffWasmRefEqTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmLiftoffWasmRefEqTest {
    pub unsafe fn test_body(&self) { run_wasm_wasm_ref_eq(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_REF_EQ_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_wasm_ref_eq_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_REF_EQ_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_WasmRefEq".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 779)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 779), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 779), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmLiftoffWasmRefEqTest>(TestFactoryImpl::<WasmGCTestRunWasmLiftoffWasmRefEqTest>::new_wasm_gc_test_run_wasm_liftoff_wasm_ref_eq_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanWasmRefEqTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmTurbofanWasmRefEqTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmTurbofanWasmRefEqTest {
    pub unsafe fn test_body(&self) { run_wasm_wasm_ref_eq(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_REF_EQ_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_wasm_ref_eq_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_REF_EQ_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_WasmRefEq".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 779)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 779), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 779), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmTurbofanWasmRefEqTest>(TestFactoryImpl::<WasmGCTestRunWasmTurbofanWasmRefEqTest>::new_wasm_gc_test_run_wasm_turbofan_wasm_ref_eq_test())).0).release().cast())
    };
}

impl WasmGCTestRunWasmLiftoffWasmRefEqTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_REF_EQ_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl WasmGCTestRunWasmTurbofanWasmRefEqTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_REF_EQ_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmLiftoffWasmRefEqTestVtable {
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmTurbofanWasmRefEqTestVtable {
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

pub unsafe fn run_wasm_wasm_packed_struct_u(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let type_ = tester.define_struct(
        initializer_list::of(&[
            pair::<ValueType, bool>::with_u1_value_type_independent_value_type(WASM_I8, true),
            pair::<ValueType, bool>::with_u1_value_type_independent_value_type(WASM_I16, true),
            pair::<ValueType, bool>::with_u1_value_type_independent_value_type(WASM_I32, true),
        ]),
        NO_SUPER_TYPE,
        false,
    );
    let type_index = type_.ref_index();
    let struct_type = ref_null(type_);
    let local_index: u8 = 0;
    let expected_output_0: i32 = 0x1234;
    let expected_output_1: i32 = -1;
    let f0 = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[struct_type]),
        initializer_list::of(&[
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
            0,
            EXPR_END as u8,
        ]),
    );
    let f1 = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[struct_type]),
        initializer_list::of(&[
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
            1,
            EXPR_END as u8,
        ]),
    );
    tester.compile_module();
    tester.check_result(f0 as u32, expected_output_0 as u8 as i32);
    tester.check_result(f1 as u32, expected_output_1 as u16 as i32);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffWasmPackedStructUTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmLiftoffWasmPackedStructUTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmLiftoffWasmPackedStructUTest {
    pub unsafe fn test_body(&self) { run_wasm_wasm_packed_struct_u(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_PACKED_STRUCT_U_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_wasm_packed_struct_u_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_PACKED_STRUCT_U_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_WasmPackedStructU".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 817)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 817), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 817), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmLiftoffWasmPackedStructUTest>(TestFactoryImpl::<WasmGCTestRunWasmLiftoffWasmPackedStructUTest>::new_wasm_gc_test_run_wasm_liftoff_wasm_packed_struct_u_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanWasmPackedStructUTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmTurbofanWasmPackedStructUTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmTurbofanWasmPackedStructUTest {
    pub unsafe fn test_body(&self) { run_wasm_wasm_packed_struct_u(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_PACKED_STRUCT_U_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_wasm_packed_struct_u_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_PACKED_STRUCT_U_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_WasmPackedStructU".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 817)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 817), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 817), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmTurbofanWasmPackedStructUTest>(TestFactoryImpl::<WasmGCTestRunWasmTurbofanWasmPackedStructUTest>::new_wasm_gc_test_run_wasm_turbofan_wasm_packed_struct_u_test())).0).release().cast())
    };
}

impl WasmGCTestRunWasmLiftoffWasmPackedStructUTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_PACKED_STRUCT_U_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl WasmGCTestRunWasmTurbofanWasmPackedStructUTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_PACKED_STRUCT_U_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmLiftoffWasmPackedStructUTestVtable {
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmTurbofanWasmPackedStructUTestVtable {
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

pub unsafe fn run_wasm_wasm_packed_struct_s(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let type_ = tester.define_struct(
        initializer_list::of(&[
            pair::<ValueType, bool>::with_u1_value_type_independent_value_type(WASM_I8, true),
            pair::<ValueType, bool>::with_u1_value_type_independent_value_type(WASM_I16, true),
            pair::<ValueType, bool>::with_u1_value_type_independent_value_type(WASM_I32, true),
        ]),
        NO_SUPER_TYPE,
        false,
    );
    let type_index = type_.ref_index();
    let struct_type = ref_null(type_);
    let local_index: u8 = 0;
    let expected_output_0: i32 = 0x80;
    let expected_output_1: i32 = 42;
    let f0 = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[struct_type]),
        initializer_list::of(&[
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
            0,
            EXPR_END as u8,
        ]),
    );
    let f1 = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[struct_type]),
        initializer_list::of(&[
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
            1,
            EXPR_END as u8,
        ]),
    );
    tester.compile_module();
    tester.check_result(f0 as u32, expected_output_0 as i8 as i32);
    tester.check_result(f1 as u32, expected_output_1 as i16 as i32);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffWasmPackedStructSTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmLiftoffWasmPackedStructSTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmLiftoffWasmPackedStructSTest {
    pub unsafe fn test_body(&self) { run_wasm_wasm_packed_struct_s(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_PACKED_STRUCT_S_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_wasm_packed_struct_s_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_PACKED_STRUCT_S_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_WasmPackedStructS".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 853)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 853), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 853), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmLiftoffWasmPackedStructSTest>(TestFactoryImpl::<WasmGCTestRunWasmLiftoffWasmPackedStructSTest>::new_wasm_gc_test_run_wasm_liftoff_wasm_packed_struct_s_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanWasmPackedStructSTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmTurbofanWasmPackedStructSTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmTurbofanWasmPackedStructSTest {
    pub unsafe fn test_body(&self) { run_wasm_wasm_packed_struct_s(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_PACKED_STRUCT_S_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_wasm_packed_struct_s_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_PACKED_STRUCT_S_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_WasmPackedStructS".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 853)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 853), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 853), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmTurbofanWasmPackedStructSTest>(TestFactoryImpl::<WasmGCTestRunWasmTurbofanWasmPackedStructSTest>::new_wasm_gc_test_run_wasm_turbofan_wasm_packed_struct_s_test())).0).release().cast())
    };
}

impl WasmGCTestRunWasmLiftoffWasmPackedStructSTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_PACKED_STRUCT_S_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl WasmGCTestRunWasmTurbofanWasmPackedStructSTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_PACKED_STRUCT_S_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmLiftoffWasmPackedStructSTestVtable {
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmTurbofanWasmPackedStructSTestVtable {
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

pub unsafe fn run_wasm_wasm_basic_array(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    if !tester.has_simd_support(execution_tier) {
        return;
    }
    let type_ = tester.define_array(WASM_I32.to_value_type(), true, NO_SUPER_TYPE, false);
    let type_index = type_.ref_index();
    let fp_type = tester.define_array(WASM_F64.to_value_type(), true, NO_SUPER_TYPE, false);
    let fp_type_index = fp_type.ref_index();
    let immut_type = tester.define_array(WASM_I32.to_value_type(), false, NO_SUPER_TYPE, false);
    let immut_type_index = immut_type.ref_index();
    let mut ref_types: [ValueType; 1] = [ref_(type_)];
    let mut sig_q_v = FunctionSig::new(1, 0, ref_types.p().cast());
    let ref_null_type = ref_null(type_);
    // f: a = [12, 12, 12]; a[1] = 42; return a[arg0]
    let local_index: u8 = 1;
    let get_elem = tester.define_function(
        TestSignatures::i_i(),
        initializer_list::of(&[ref_null_type]),
        initializer_list::of(&[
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
            0,
            GC_PREFIX as u8,
            EXPR_ARRAY_GET as u8,
            to_byte_module_type_index(type_index),
            EXPR_END as u8,
        ]),
    );
    // Reads and returns an array's length.
    let get_length = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::new(),
        initializer_list::of(&[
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
        ]),
    );
    // Create an array of length 2, initialized to [42, 42].
    let allocate = tester.define_function(
        sig_q_v.p(),
        initializer_list::new(),
        initializer_list::of(&[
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
        ]),
    );
    let allocate_static = tester.define_function(
        sig_q_v.p(),
        initializer_list::new(),
        initializer_list::of(&[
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
        ]),
    );
    let init = tester.define_function(
        sig_q_v.p(),
        initializer_list::new(),
        initializer_list::of(&[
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
            3,
            EXPR_END as u8,
        ]),
    );
    let immutable = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::new(),
        initializer_list::of(&[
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
            2,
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
        ]),
    );
    let long_length: u32 = 1 << 16;
    let allocate_large = tester.define_function(
        sig_q_v.p(),
        initializer_list::new(),
        initializer_list::of(&[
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
        ]),
    );
    let mut array_type = ArrayType::new(WASM_I32.to_value_type(), true, SharedFlag::new(false));
    let too_long = WasmArray::max_length(array_type.p()).wrapping_add(1) as u32;
    let allocate_too_large = tester.define_function(
        sig_q_v.p(),
        initializer_list::new(),
        initializer_list::of(&[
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
        ]),
    );
    // Tests that fp arrays work properly.
    // f: a = [10.0, 10.0, 10.0]; a[1] = 42.42; return static_cast<int64>(a[1]);
    let result_value: f64 = 42.42;
    let test_fp_array = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[ref_null(fp_type)]),
        initializer_list::of(&[
            EXPR_F64_CONST as u8,
            bit_cast::<usize, f64>(Ptr::to(&mut 10.0)) as u8,
            (bit_cast::<usize, f64>(Ptr::to(&mut 10.0)) >> 8) as u8,
            (bit_cast::<usize, f64>(Ptr::to(&mut 10.0)) >> 16) as u8,
            (bit_cast::<usize, f64>(Ptr::to(&mut 10.0)) >> 24) as u8,
            (bit_cast::<usize, f64>(Ptr::to(&mut 10.0)) >> 32) as u8,
            (bit_cast::<usize, f64>(Ptr::to(&mut 10.0)) >> 40) as u8,
            (bit_cast::<usize, f64>(Ptr::to(&mut 10.0)) >> 48) as u8,
            (bit_cast::<usize, f64>(Ptr::to(&mut 10.0)) >> 56) as u8,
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
            0,
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_I32_CONST as u8,
            (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_F64_CONST as u8,
            bit_cast::<usize, f64>(Ptr::to(&mut { result_value })) as u8,
            (bit_cast::<usize, f64>(Ptr::to(&mut { result_value })) >> 8) as u8,
            (bit_cast::<usize, f64>(Ptr::to(&mut { result_value })) >> 16) as u8,
            (bit_cast::<usize, f64>(Ptr::to(&mut { result_value })) >> 24) as u8,
            (bit_cast::<usize, f64>(Ptr::to(&mut { result_value })) >> 32) as u8,
            (bit_cast::<usize, f64>(Ptr::to(&mut { result_value })) >> 40) as u8,
            (bit_cast::<usize, f64>(Ptr::to(&mut { result_value })) >> 48) as u8,
            (bit_cast::<usize, f64>(Ptr::to(&mut { result_value })) >> 56) as u8,
            GC_PREFIX as u8,
            EXPR_ARRAY_SET as u8,
            to_byte_module_type_index(fp_type_index),
            EXPR_LOCAL_GET as u8,
            0,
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
        ]),
    );
    tester.compile_module();
    tester.check_result_with_arg(get_elem as u32, 12, 0);
    tester.check_result_with_arg(get_elem as u32, 42, 1);
    tester.check_result_with_arg(get_elem as u32, 12, 2);
    tester.check_has_thrown_i32(get_elem as u32, 3, Ptr::new(rt::EMPTY.as_ptr()));
    tester.check_has_thrown_i32(get_elem as u32, -1, Ptr::new(rt::EMPTY.as_ptr()));
    tester.check_result(get_length as u32, 42);
    tester.check_result(immutable as u32, 42);
    tester.check_result(test_fp_array as u32, rt::f64_to_i32(result_value));
    let mut h_result = tester.get_result_object(allocate as u32).to_handle_checked_2();
    check!(is_wasm_array(h_result.deref_object()), c"IsWasmArray(*h_result)");
    check_eq_4!(
        2,
        cast::<WasmArray, Object, _, DirectHandle<WasmArray>>(h_result).length(),
        c"2 == Cast<WasmArray>(h_result)->length()"
    );
    h_result = tester.get_result_object(allocate_static as u32).to_handle_checked_2();
    check!(is_wasm_array(h_result.deref_object()), c"IsWasmArray(*h_result)");
    check_eq_4!(
        2,
        cast::<WasmArray, Object, _, DirectHandle<WasmArray>>(h_result).length(),
        c"2 == Cast<WasmArray>(h_result)->length()"
    );
    let init_result = tester.get_result_object(init as u32).to_handle_checked_2();
    check!(is_wasm_array(init_result.deref_object()), c"IsWasmArray(*init_result)");
    check_eq_4!(
        3,
        cast::<WasmArray, Object, _, DirectHandle<WasmArray>>(init_result).length(),
        c"3 == Cast<WasmArray>(init_result)->length()"
    );
    check_eq!(
        10,
        cast::<WasmArray, Object, _, DirectHandle<WasmArray>>(init_result).get_element(0).to_i32(),
        c"10 == Cast<WasmArray>(init_result)->GetElement(0).to_i32()"
    );
    check_eq!(
        20,
        cast::<WasmArray, Object, _, DirectHandle<WasmArray>>(init_result).get_element(1).to_i32(),
        c"20 == Cast<WasmArray>(init_result)->GetElement(1).to_i32()"
    );
    check_eq!(
        30,
        cast::<WasmArray, Object, _, DirectHandle<WasmArray>>(init_result).get_element(2).to_i32(),
        c"30 == Cast<WasmArray>(init_result)->GetElement(2).to_i32()"
    );
    let maybe_large_result = tester.get_result_object(allocate_large as u32);
    let large_result = maybe_large_result.to_handle_checked_2();
    check!(is_wasm_array(large_result.deref_object()), c"IsWasmArray(*large_result)");
    check!(
        cast::<WasmArray, Object, _, DirectHandle<WasmArray>>(large_result).size() > MAX_REGULAR_HEAP_OBJECT_SIZE,
        c"Cast<WasmArray>(large_result)->Size() > kMaxRegularHeapObjectSize"
    );
    tester.check_has_thrown(allocate_too_large as u32, c"requested new array is too large".p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffWasmBasicArrayTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmLiftoffWasmBasicArrayTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmLiftoffWasmBasicArrayTest {
    pub unsafe fn test_body(&self) { run_wasm_wasm_basic_array(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_BASIC_ARRAY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_wasm_basic_array_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_BASIC_ARRAY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_WasmBasicArray".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 889)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 889), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 889), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmLiftoffWasmBasicArrayTest>(TestFactoryImpl::<WasmGCTestRunWasmLiftoffWasmBasicArrayTest>::new_wasm_gc_test_run_wasm_liftoff_wasm_basic_array_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanWasmBasicArrayTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmTurbofanWasmBasicArrayTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmTurbofanWasmBasicArrayTest {
    pub unsafe fn test_body(&self) { run_wasm_wasm_basic_array(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_BASIC_ARRAY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_wasm_basic_array_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_BASIC_ARRAY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_WasmBasicArray".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 889)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 889), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 889), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmTurbofanWasmBasicArrayTest>(TestFactoryImpl::<WasmGCTestRunWasmTurbofanWasmBasicArrayTest>::new_wasm_gc_test_run_wasm_turbofan_wasm_basic_array_test())).0).release().cast())
    };
}

impl WasmGCTestRunWasmLiftoffWasmBasicArrayTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_BASIC_ARRAY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl WasmGCTestRunWasmTurbofanWasmBasicArrayTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_BASIC_ARRAY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmLiftoffWasmBasicArrayTestVtable {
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmTurbofanWasmBasicArrayTestVtable {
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

pub unsafe fn run_wasm_wasm_packed_array_u(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let array = tester.define_array(WASM_I8.to_value_type(), true, NO_SUPER_TYPE, false);
    let array_index = array.ref_index();
    let array_type = ref_null(array);
    let param_index: u8 = 0;
    let local_index: u8 = 1;
    let expected_output_3: i32 = 258;
    let f = tester.define_function(
        TestSignatures::i_i(),
        initializer_list::of(&[array_type]),
        initializer_list::of(&[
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
        ]),
    );
    tester.compile_module();
    tester.check_result_with_arg(f as u32, 1, 0);
    tester.check_result_with_arg(f as u32, 10, 1);
    tester.check_result_with_arg(f as u32, 200, 2);
    // Only the 2 lsb's of 258 should be stored in the array.
    tester.check_result_with_arg(f as u32, expected_output_3 as u8 as i32, 3);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffWasmPackedArrayUTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmLiftoffWasmPackedArrayUTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmLiftoffWasmPackedArrayUTest {
    pub unsafe fn test_body(&self) { run_wasm_wasm_packed_array_u(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_PACKED_ARRAY_U_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_wasm_packed_array_u_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_PACKED_ARRAY_U_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_WasmPackedArrayU".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1006)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1006), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1006), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmLiftoffWasmPackedArrayUTest>(TestFactoryImpl::<WasmGCTestRunWasmLiftoffWasmPackedArrayUTest>::new_wasm_gc_test_run_wasm_liftoff_wasm_packed_array_u_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanWasmPackedArrayUTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmTurbofanWasmPackedArrayUTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmTurbofanWasmPackedArrayUTest {
    pub unsafe fn test_body(&self) { run_wasm_wasm_packed_array_u(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_PACKED_ARRAY_U_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_wasm_packed_array_u_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_PACKED_ARRAY_U_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_WasmPackedArrayU".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1006)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1006), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1006), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmTurbofanWasmPackedArrayUTest>(TestFactoryImpl::<WasmGCTestRunWasmTurbofanWasmPackedArrayUTest>::new_wasm_gc_test_run_wasm_turbofan_wasm_packed_array_u_test())).0).release().cast())
    };
}

impl WasmGCTestRunWasmLiftoffWasmPackedArrayUTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_PACKED_ARRAY_U_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl WasmGCTestRunWasmTurbofanWasmPackedArrayUTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_PACKED_ARRAY_U_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmLiftoffWasmPackedArrayUTestVtable {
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmTurbofanWasmPackedArrayUTestVtable {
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

pub unsafe fn run_wasm_wasm_packed_array_s(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let array = tester.define_array(WASM_I16.to_value_type(), true, NO_SUPER_TYPE, false);
    let array_index = array.ref_index();
    let array_type = ref_null(array);
    let array_elements: [i32; 4] = [0x12345678, 10, 0xFEDC, 0xFF1234];
    let param_index: u8 = 0;
    let local_index: u8 = 1;
    let f = tester.define_function(
        TestSignatures::i_i(),
        initializer_list::of(&[array_type]),
        initializer_list::of(&[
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
        ]),
    );
    tester.compile_module();
    // Exactly the 2 lsb's should be stored by array.new.
    tester.check_result_with_arg(f as u32, array_elements[0] as i16 as i32, 0);
    tester.check_result_with_arg(f as u32, array_elements[1] as i16 as i32, 1);
    // Sign should be extended.
    tester.check_result_with_arg(f as u32, array_elements[2] as i16 as i32, 2);
    // Exactly the 2 lsb's should be stored by array.set.
    tester.check_result_with_arg(f as u32, array_elements[3] as i16 as i32, 3);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffWasmPackedArraySTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmLiftoffWasmPackedArraySTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmLiftoffWasmPackedArraySTest {
    pub unsafe fn test_body(&self) { run_wasm_wasm_packed_array_s(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_PACKED_ARRAY_S_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_wasm_packed_array_s_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_PACKED_ARRAY_S_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_WasmPackedArrayS".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1041)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1041), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1041), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmLiftoffWasmPackedArraySTest>(TestFactoryImpl::<WasmGCTestRunWasmLiftoffWasmPackedArraySTest>::new_wasm_gc_test_run_wasm_liftoff_wasm_packed_array_s_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanWasmPackedArraySTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmTurbofanWasmPackedArraySTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmTurbofanWasmPackedArraySTest {
    pub unsafe fn test_body(&self) { run_wasm_wasm_packed_array_s(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_PACKED_ARRAY_S_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_wasm_packed_array_s_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_PACKED_ARRAY_S_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_WasmPackedArrayS".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1041)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1041), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1041), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmTurbofanWasmPackedArraySTest>(TestFactoryImpl::<WasmGCTestRunWasmTurbofanWasmPackedArraySTest>::new_wasm_gc_test_run_wasm_turbofan_wasm_packed_array_s_test())).0).release().cast())
    };
}

impl WasmGCTestRunWasmLiftoffWasmPackedArraySTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_PACKED_ARRAY_S_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl WasmGCTestRunWasmTurbofanWasmPackedArraySTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_PACKED_ARRAY_S_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmLiftoffWasmPackedArraySTestVtable {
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmTurbofanWasmPackedArraySTestVtable {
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

pub unsafe fn run_wasm_wasm_array_copy(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let array32 = tester.define_array(WASM_I32.to_value_type(), true, NO_SUPER_TYPE, false);
    let array32_index = array32.ref_index();
    let array16 = tester.define_array(WASM_I16.to_value_type(), true, NO_SUPER_TYPE, false);
    let array16_index = array16.ref_index();
    let arrayref = tester.define_array(ref_null(array32), true, NO_SUPER_TYPE, false);
    let arrayref_index = arrayref.ref_index();
    // Copies i32 ranges: local1[0..3] to local2[6..9].
    let copy_i32 = tester.define_function(
        TestSignatures::i_i(),
        initializer_list::of(&[ref_null(array32), ref_null(array32)]),
        initializer_list::of(&[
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
            1,
            EXPR_LOCAL_GET as u8,
            1,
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
            1,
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
            1,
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
            1,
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
            2,
            EXPR_LOCAL_GET as u8,
            2,
            EXPR_I32_CONST as u8,
            (6 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((6i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((6i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((6i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((6i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_LOCAL_GET as u8,
            1,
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
            2,
            EXPR_LOCAL_GET as u8,
            0,
            GC_PREFIX as u8,
            EXPR_ARRAY_GET as u8,
            to_byte_module_type_index(array32_index),
            EXPR_END as u8,
        ]),
    );
    // Copies i16 ranges: local1[0..3] to local2[6..9].
    let copy_i16 = tester.define_function(
        TestSignatures::i_i(),
        initializer_list::of(&[ref_null(array16), ref_null(array16)]),
        initializer_list::of(&[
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
            1,
            EXPR_LOCAL_GET as u8,
            1,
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
            1,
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
            1,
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
            1,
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
            2,
            EXPR_LOCAL_GET as u8,
            2,
            EXPR_I32_CONST as u8,
            (6 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((6i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((6i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((6i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((6i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_LOCAL_GET as u8,
            1,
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
            2,
            EXPR_LOCAL_GET as u8,
            0,
            GC_PREFIX as u8,
            EXPR_ARRAY_GET_S as u8,
            to_byte_module_type_index(array16_index),
            EXPR_END as u8,
        ]),
    );
    // Copies reference ranges: local1[0..3] to local2[6..9].
    let copy_ref = tester.define_function(
        FunctionSig::build(
            tester.zone(),
            initializer_list::of(&[ref_null(array32)]),
            initializer_list::of(&[WASM_I32.to_value_type()]),
        ),
        initializer_list::of(&[ref_null(arrayref), ref_null(arrayref)]),
        initializer_list::of(&[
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
            1,
            EXPR_LOCAL_GET as u8,
            1,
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
            1,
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
            1,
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
            1,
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
            2,
            EXPR_LOCAL_GET as u8,
            2,
            EXPR_I32_CONST as u8,
            (6 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((6i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((6i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((6i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((6i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_LOCAL_GET as u8,
            1,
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
            2,
            EXPR_LOCAL_GET as u8,
            0,
            GC_PREFIX as u8,
            EXPR_ARRAY_GET as u8,
            to_byte_module_type_index(arrayref_index),
            EXPR_END as u8,
        ]),
    );
    // Copies overlapping reference ranges: local1[0..3] to local1[2..5].
    let copy_ref_overlapping = tester.define_function(
        FunctionSig::build(
            tester.zone(),
            initializer_list::of(&[ref_null(array32)]),
            initializer_list::of(&[WASM_I32.to_value_type()]),
        ),
        initializer_list::of(&[ref_null(arrayref)]),
        initializer_list::of(&[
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
            1,
            EXPR_LOCAL_GET as u8,
            1,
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
            1,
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
            1,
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
            1,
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
            1,
            EXPR_I32_CONST as u8,
            (2 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((2i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((2i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((2i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((2i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_LOCAL_GET as u8,
            1,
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
            1,
            EXPR_LOCAL_GET as u8,
            0,
            GC_PREFIX as u8,
            EXPR_ARRAY_GET as u8,
            to_byte_module_type_index(arrayref_index),
            EXPR_END as u8,
        ]),
    );
    let oob_source = tester.define_function(
        TestSignatures::v_v(),
        initializer_list::of(&[ref_null(array32), ref_null(array32)]),
        initializer_list::of(&[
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
            0,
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
            1,
            EXPR_LOCAL_GET as u8,
            1,
            EXPR_I32_CONST as u8,
            (6 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((6i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((6i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((6i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((6i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_LOCAL_GET as u8,
            0,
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
        ]),
    );
    let oob_destination = tester.define_function(
        TestSignatures::v_v(),
        initializer_list::of(&[ref_null(array32), ref_null(array32)]),
        initializer_list::of(&[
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
            0,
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
            1,
            EXPR_LOCAL_GET as u8,
            1,
            EXPR_I32_CONST as u8,
            (6 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((6i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((6i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((6i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((6i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_LOCAL_GET as u8,
            0,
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
        ]),
    );
    let zero_length = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[ref_null(arrayref), ref_null(arrayref)]),
        initializer_list::of(&[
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
            0,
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
            1,
            EXPR_LOCAL_GET as u8,
            1,
            EXPR_I32_CONST as u8,
            (6 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((6i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((6i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((6i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((6i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_LOCAL_GET as u8,
            0,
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
        ]),
    );
    tester.compile_module();
    tester.check_result_with_arg(copy_i32 as u32, 0, 5);
    tester.check_result_with_arg(copy_i32 as u32, 0, 6);
    tester.check_result_with_arg(copy_i32 as u32, 1, 7);
    tester.check_result_with_arg(copy_i32 as u32, 2, 8);
    tester.check_result_with_arg(copy_i32 as u32, 3, 9);
    tester.check_result_with_arg(copy_i16 as u32, 0, 5);
    tester.check_result_with_arg(copy_i16 as u32, 0, 6);
    tester.check_result_with_arg(copy_i16 as u32, 1, 7);
    tester.check_result_with_arg(copy_i16 as u32, 2, 8);
    tester.check_result_with_arg(copy_i16 as u32, 3, 9);
    let result5 = tester.get_result_object_with_arg(copy_ref as u32, 5).to_handle_checked_2();
    check!(is_wasm_null(result5.deref_object()), c"IsWasmNull(*result5)");
    let mut i: i32 = 6;
    while i <= 9 {
        let res = tester.get_result_object_with_arg(copy_ref as u32, i).to_handle_checked_2();
        check!(is_wasm_array(res.deref_object()), c"IsWasmArray(*res)");
        check_eq!(
            cast::<WasmArray, Object, _, DirectHandle<WasmArray>>(res).length(),
            i as u32,
            c"Cast<WasmArray>(res)->length() == static_cast<uint32_t>(i)"
        );
        i += 1;
    }
    check!(
        is_wasm_null(
            tester.get_result_object_with_arg(copy_ref_overlapping as u32, 6).to_handle_checked_2().deref_object()
        ),
        c"IsWasmNull( *tester.GetResultObject(kCopyRefOverlapping, 6).ToHandleChecked())"
    );
    let res0 = tester.get_result_object_with_arg(copy_ref_overlapping as u32, 0).to_handle_checked_2();
    check!(is_wasm_array(res0.deref_object()), c"IsWasmArray(*res0)");
    check_eq!(
        cast::<WasmArray, Object, _, DirectHandle<WasmArray>>(res0).length(),
        2,
        c"Cast<WasmArray>(res0)->length() == static_cast<uint32_t>(2)"
    );
    let mut i: i32 = 2;
    while i <= 5 {
        let res = tester.get_result_object_with_arg(copy_ref_overlapping as u32, i).to_handle_checked_2();
        check!(is_wasm_array(res.deref_object()), c"IsWasmArray(*res)");
        check_eq!(
            cast::<WasmArray, Object, _, DirectHandle<WasmArray>>(res).length(),
            i as u32,
            c"Cast<WasmArray>(res)->length() == static_cast<uint32_t>(i)"
        );
        i += 1;
    }
    tester.check_has_thrown(oob_source as u32, Ptr::new(rt::EMPTY.as_ptr()));
    tester.check_has_thrown(oob_destination as u32, Ptr::new(rt::EMPTY.as_ptr()));
    tester.check_result(zero_length as u32, 0); // Does not throw.
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffWasmArrayCopyTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmLiftoffWasmArrayCopyTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmLiftoffWasmArrayCopyTest {
    pub unsafe fn test_body(&self) { run_wasm_wasm_array_copy(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_ARRAY_COPY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_wasm_array_copy_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_ARRAY_COPY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_WasmArrayCopy".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1076)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1076), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1076), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmLiftoffWasmArrayCopyTest>(TestFactoryImpl::<WasmGCTestRunWasmLiftoffWasmArrayCopyTest>::new_wasm_gc_test_run_wasm_liftoff_wasm_array_copy_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanWasmArrayCopyTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmTurbofanWasmArrayCopyTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmTurbofanWasmArrayCopyTest {
    pub unsafe fn test_body(&self) { run_wasm_wasm_array_copy(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_ARRAY_COPY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_wasm_array_copy_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_ARRAY_COPY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_WasmArrayCopy".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1076)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1076), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1076), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmTurbofanWasmArrayCopyTest>(TestFactoryImpl::<WasmGCTestRunWasmTurbofanWasmArrayCopyTest>::new_wasm_gc_test_run_wasm_turbofan_wasm_array_copy_test())).0).release().cast())
    };
}

impl WasmGCTestRunWasmLiftoffWasmArrayCopyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_ARRAY_COPY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl WasmGCTestRunWasmTurbofanWasmArrayCopyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_ARRAY_COPY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmLiftoffWasmArrayCopyTestVtable {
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmTurbofanWasmArrayCopyTestVtable {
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

pub unsafe fn run_wasm_new_default(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    if !tester.has_simd_support(execution_tier) {
        return;
    }
    tester.builder().start_recursive_type_group();
    let struct_heaptype = tester.define_struct(
        initializer_list::of(&[
            pair::<ValueType, bool>::with_u1_value_type_independent_value_type(WASM_I32, true),
            pair::<ValueType, bool>::with_u1_value_type_independent_value_type(WASM_F64, true),
            pair::with_u1(
                ValueType::ref_null_module_type_index(
                    ModuleTypeIndex { base: TypeIndex { index: 0 } },
                    SharedFlag::new(false),
                    RefTypeKind::Struct,
                ),
                true,
            ),
        ]),
        NO_SUPER_TYPE,
        false,
    );
    tester.builder().end_recursive_type_group();
    let struct_type = struct_heaptype.ref_index();
    let array_heaptype = tester.define_array(WASM_I32.to_value_type(), true, NO_SUPER_TYPE, false);
    let array_type = array_heaptype.ref_index();
    // Returns: struct[0] + f64_to_i32(struct[1]) + (struct[2].is_null ^ 1) == 0.
    let allocate_struct = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[ref_null(struct_heaptype)]),
        initializer_list::of(&[
            GC_PREFIX as u8,
            EXPR_STRUCT_NEW_DEFAULT as u8,
            to_byte_module_type_index(struct_type),
            EXPR_LOCAL_SET as u8,
            0,
            EXPR_LOCAL_GET as u8,
            0,
            GC_PREFIX as u8,
            EXPR_STRUCT_GET as u8,
            to_byte_module_type_index(struct_type),
            0,
            EXPR_LOCAL_GET as u8,
            0,
            GC_PREFIX as u8,
            EXPR_STRUCT_GET as u8,
            to_byte_module_type_index(struct_type),
            1,
            EXPR_I32_S_CONVERT_F64 as u8,
            EXPR_I32_ADD as u8,
            EXPR_LOCAL_GET as u8,
            0,
            GC_PREFIX as u8,
            EXPR_STRUCT_GET as u8,
            to_byte_module_type_index(struct_type),
            2,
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
        ]),
    );
    let allocate_array = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[ref_null(array_heaptype)]),
        initializer_list::of(&[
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
            0,
            EXPR_LOCAL_GET as u8,
            0,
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
            0,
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
        ]),
    );
    tester.compile_module();
    tester.check_result(allocate_struct as u32, 0);
    tester.check_result(allocate_array as u32, 0);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffNewDefaultTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmLiftoffNewDefaultTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmLiftoffNewDefaultTest {
    pub unsafe fn test_body(&self) { run_wasm_new_default(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_NEW_DEFAULT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_new_default_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_NEW_DEFAULT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_NewDefault".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1232)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1232), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1232), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmLiftoffNewDefaultTest>(TestFactoryImpl::<WasmGCTestRunWasmLiftoffNewDefaultTest>::new_wasm_gc_test_run_wasm_liftoff_new_default_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanNewDefaultTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmTurbofanNewDefaultTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmTurbofanNewDefaultTest {
    pub unsafe fn test_body(&self) { run_wasm_new_default(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_NEW_DEFAULT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_new_default_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_NEW_DEFAULT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_NewDefault".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1232)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1232), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1232), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmTurbofanNewDefaultTest>(TestFactoryImpl::<WasmGCTestRunWasmTurbofanNewDefaultTest>::new_wasm_gc_test_run_wasm_turbofan_new_default_test())).0).release().cast())
    };
}

impl WasmGCTestRunWasmLiftoffNewDefaultTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_LIFTOFF_NEW_DEFAULT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl WasmGCTestRunWasmTurbofanNewDefaultTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_TURBOFAN_NEW_DEFAULT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmLiftoffNewDefaultTestVtable {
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmTurbofanNewDefaultTestVtable {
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

pub unsafe fn run_wasm_ref_trivial_casts_static(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let type_ = tester.define_struct(
        initializer_list::of(&[pair::<ValueType, bool>::with_u1_value_type_independent_value_type(WASM_I32, true)]),
        NO_SUPER_TYPE,
        false,
    );
    let type_index = type_.ref_index();
    let subtype = tester.define_struct(
        initializer_list::of(&[
            pair::<ValueType, bool>::with_u1_value_type_independent_value_type(WASM_I32, true),
            pair::<ValueType, bool>::with_u1_value_type_independent_value_type(WASM_S128, true),
        ]),
        type_index,
        false,
    );
    let subtype_index = subtype.ref_index();
    let subtype2 = tester.define_struct(
        initializer_list::of(&[
            pair::<ValueType, bool>::with_u1_value_type_independent_value_type(WASM_I32, true),
            pair::<ValueType, bool>::with_u1_value_type_independent_value_type(WASM_F64, true),
        ]),
        type_index,
        false,
    );
    let subtype2_index = subtype2.ref_index();
    let ref_test_null = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::new(),
        initializer_list::of(&[
            EXPR_REF_NULL as u8,
            to_byte_module_type_index(type_index),
            GC_PREFIX as u8,
            EXPR_REF_TEST as u8,
            to_byte_module_type_index(subtype_index),
            EXPR_END as u8,
        ]),
    );
    // Upcasts should be optimized away for nominal types.
    let ref_test_upcast = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::new(),
        initializer_list::of(&[
            GC_PREFIX as u8,
            EXPR_STRUCT_NEW_DEFAULT as u8,
            to_byte_module_type_index(subtype_index),
            GC_PREFIX as u8,
            EXPR_REF_TEST as u8,
            to_byte_module_type_index(type_index),
            EXPR_END as u8,
        ]),
    );
    let ref_test_upcast_null = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::new(),
        initializer_list::of(&[
            EXPR_REF_NULL as u8,
            to_byte_module_type_index(subtype_index),
            GC_PREFIX as u8,
            EXPR_REF_TEST as u8,
            to_byte_module_type_index(type_index),
            EXPR_END as u8,
        ]),
    );
    let ref_test_unrelated_nullable = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[ref_null(subtype)]),
        initializer_list::of(&[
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
        ]),
    );
    let ref_test_unrelated_null = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::new(),
        initializer_list::of(&[
            EXPR_REF_NULL as u8,
            to_byte_module_type_index(subtype_index),
            GC_PREFIX as u8,
            EXPR_REF_TEST as u8,
            to_byte_module_type_index(subtype2_index),
            EXPR_END as u8,
        ]),
    );
    let ref_test_unrelated_non_nullable = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::new(),
        initializer_list::of(&[
            GC_PREFIX as u8,
            EXPR_STRUCT_NEW_DEFAULT as u8,
            to_byte_module_type_index(type_index),
            GC_PREFIX as u8,
            EXPR_REF_TEST as u8,
            to_byte_module_type_index(subtype2_index),
            EXPR_END as u8,
        ]),
    );
    let ref_cast_null = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::new(),
        initializer_list::of(&[
            EXPR_REF_NULL as u8,
            to_byte_module_type_index(type_index),
            GC_PREFIX as u8,
            EXPR_REF_CAST as u8,
            to_byte_module_type_index(subtype_index),
            EXPR_REF_IS_NULL as u8,
            EXPR_END as u8,
        ]),
    );
    let ref_cast_upcast = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::new(),
        initializer_list::of(&[
            GC_PREFIX as u8,
            EXPR_STRUCT_NEW_DEFAULT as u8,
            to_byte_module_type_index(subtype_index),
            GC_PREFIX as u8,
            EXPR_REF_CAST as u8,
            to_byte_module_type_index(type_index),
            EXPR_REF_IS_NULL as u8,
            EXPR_END as u8,
        ]),
    );
    let ref_cast_upcast_null = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::new(),
        initializer_list::of(&[
            EXPR_REF_NULL as u8,
            to_byte_module_type_index(subtype_index),
            GC_PREFIX as u8,
            EXPR_REF_CAST as u8,
            to_byte_module_type_index(type_index),
            EXPR_REF_IS_NULL as u8,
            EXPR_END as u8,
        ]),
    );
    let br_on_cast_null = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::new(),
        initializer_list::of(&[
            EXPR_BLOCK as u8,
            if matches!(ref_null(subtype).kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
            (ref_null(subtype).heap_type().code() & 0x7f) as u8,
            EXPR_REF_NULL as u8,
            to_byte_module_type_index(type_index),
            GC_PREFIX as u8,
            EXPR_BR_ON_CAST as u8,
            1,
            0,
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
        ]),
    );
    // Real upcasts are invalid for br_on_cast. Casting to the same type is
    // however similar to an upcast.
    let br_on_cast_upcast = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::new(),
        initializer_list::of(&[
            EXPR_BLOCK as u8,
            if matches!(ref_null(type_).kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
            (ref_null(type_).heap_type().code() & 0x7f) as u8,
            GC_PREFIX as u8,
            EXPR_STRUCT_NEW_DEFAULT as u8,
            to_byte_module_type_index(type_index),
            GC_PREFIX as u8,
            EXPR_BR_ON_CAST as u8,
            1,
            0,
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
        ]),
    );
    let br_on_cast_upcast_null = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::new(),
        initializer_list::of(&[
            EXPR_BLOCK as u8,
            if matches!(ref_null(type_).kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
            (ref_null(type_).heap_type().code() & 0x7f) as u8,
            EXPR_REF_NULL as u8,
            to_byte_module_type_index(type_index),
            GC_PREFIX as u8,
            EXPR_BR_ON_CAST as u8,
            1,
            0,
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
        ]),
    );
    let br_on_cast_fail_null = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::new(),
        initializer_list::of(&[
            EXPR_BLOCK as u8,
            if matches!(ref_null(type_).kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
            (ref_null(type_).heap_type().code() & 0x7f) as u8,
            EXPR_REF_NULL as u8,
            to_byte_module_type_index(type_index),
            GC_PREFIX as u8,
            EXPR_BR_ON_CAST_FAIL as u8,
            1,
            0,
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
        ]),
    );
    // Real upcasts are invalid for br_on_cast. Casting to the same type is
    // however similar to an upcast.
    let br_on_cast_fail_upcast = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::new(),
        initializer_list::of(&[
            EXPR_BLOCK as u8,
            if matches!(ref_null(subtype).kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
            (ref_null(subtype).heap_type().code() & 0x7f) as u8,
            GC_PREFIX as u8,
            EXPR_STRUCT_NEW_DEFAULT as u8,
            to_byte_module_type_index(subtype_index),
            GC_PREFIX as u8,
            EXPR_BR_ON_CAST_FAIL as u8,
            1,
            0,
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
        ]),
    );
    let br_on_cast_fail_upcast_null = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::new(),
        initializer_list::of(&[
            EXPR_BLOCK as u8,
            if matches!(ref_null(subtype).kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
            (ref_null(subtype).heap_type().code() & 0x7f) as u8,
            EXPR_REF_NULL as u8,
            to_byte_module_type_index(subtype_index),
            GC_PREFIX as u8,
            EXPR_BR_ON_CAST_FAIL as u8,
            1,
            0,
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
        ]),
    );
    tester.compile_module();
    tester.check_result(ref_test_null as u32, 0);
    tester.check_result(ref_test_upcast as u32, 1);
    tester.check_result(ref_test_upcast_null as u32, 0);
    tester.check_result(ref_test_unrelated_nullable as u32, 0);
    tester.check_result(ref_test_unrelated_null as u32, 0);
    tester.check_result(ref_test_unrelated_non_nullable as u32, 0);
    tester.check_has_thrown(ref_cast_null as u32, Ptr::new(rt::EMPTY.as_ptr()));
    tester.check_result(ref_cast_upcast as u32, 0);
    tester.check_has_thrown(ref_cast_upcast_null as u32, Ptr::new(rt::EMPTY.as_ptr()));
    tester.check_result(br_on_cast_null as u32, 0);
    tester.check_result(br_on_cast_upcast as u32, 1);
    tester.check_result(br_on_cast_upcast_null as u32, 0);
    tester.check_result(br_on_cast_fail_null as u32, 1);
    tester.check_result(br_on_cast_fail_upcast as u32, 0);
    tester.check_result(br_on_cast_fail_upcast_null as u32, 1);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffRefTrivialCastsStaticTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmLiftoffRefTrivialCastsStaticTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmLiftoffRefTrivialCastsStaticTest {
    pub unsafe fn test_body(&self) { run_wasm_ref_trivial_casts_static(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_REF_TRIVIAL_CASTS_STATIC_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_ref_trivial_casts_static_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_REF_TRIVIAL_CASTS_STATIC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_RefTrivialCastsStatic".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1273)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1273), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1273), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmLiftoffRefTrivialCastsStaticTest>(TestFactoryImpl::<WasmGCTestRunWasmLiftoffRefTrivialCastsStaticTest>::new_wasm_gc_test_run_wasm_liftoff_ref_trivial_casts_static_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanRefTrivialCastsStaticTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmTurbofanRefTrivialCastsStaticTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmTurbofanRefTrivialCastsStaticTest {
    pub unsafe fn test_body(&self) { run_wasm_ref_trivial_casts_static(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_REF_TRIVIAL_CASTS_STATIC_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_ref_trivial_casts_static_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_REF_TRIVIAL_CASTS_STATIC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_RefTrivialCastsStatic".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1273)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1273), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1273), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmTurbofanRefTrivialCastsStaticTest>(TestFactoryImpl::<WasmGCTestRunWasmTurbofanRefTrivialCastsStaticTest>::new_wasm_gc_test_run_wasm_turbofan_ref_trivial_casts_static_test())).0).release().cast())
    };
}

impl WasmGCTestRunWasmLiftoffRefTrivialCastsStaticTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_LIFTOFF_REF_TRIVIAL_CASTS_STATIC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl WasmGCTestRunWasmTurbofanRefTrivialCastsStaticTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_TURBOFAN_REF_TRIVIAL_CASTS_STATIC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmLiftoffRefTrivialCastsStaticTestVtable {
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmTurbofanRefTrivialCastsStaticTestVtable {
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

pub unsafe fn run_wasm_trivial_abstract_casts(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let type_ = tester.define_array(WASM_I32.to_value_type(), true, NO_SUPER_TYPE, false);
    let type_index = type_.ref_index();
    let struct_type = tester.define_struct(
        initializer_list::of(&[pair::<ValueType, bool>::with_u1_value_type_independent_value_type(WASM_I32, true)]),
        NO_SUPER_TYPE,
        false,
    );
    let struct_type_index = struct_type.ref_index();
    let is_array_null = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::new(),
        initializer_list::of(&[
            EXPR_REF_NULL as u8,
            to_byte_value_type_code(ANY_REF_CODE),
            GC_PREFIX as u8,
            EXPR_REF_TEST as u8,
            to_byte_value_type_code(ARRAY_REF_CODE),
            EXPR_END as u8,
        ]),
    );
    let is_array_upcast = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::new(),
        initializer_list::of(&[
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
        ]),
    );
    let is_array_upcast_nullable = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[ValueType::ref_null(type_)]),
        initializer_list::of(&[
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
            0,
            EXPR_LOCAL_GET as u8,
            0,
            GC_PREFIX as u8,
            EXPR_REF_TEST as u8,
            to_byte_value_type_code(ARRAY_REF_CODE),
            EXPR_END as u8,
        ]),
    );
    let is_array_upcast_null = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::new(),
        initializer_list::of(&[
            EXPR_REF_NULL as u8,
            to_byte_module_type_index(type_index),
            GC_PREFIX as u8,
            EXPR_REF_TEST as u8,
            to_byte_value_type_code(ARRAY_REF_CODE),
            EXPR_END as u8,
        ]),
    );
    let is_array_unrelated = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[ValueType::ref_null(struct_type)]),
        initializer_list::of(&[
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
        ]),
    );
    let is_array_unrelated_null = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::new(),
        initializer_list::of(&[
            EXPR_REF_NULL as u8,
            to_byte_value_type_code(I31_REF_CODE),
            GC_PREFIX as u8,
            EXPR_REF_TEST as u8,
            to_byte_value_type_code(ARRAY_REF_CODE),
            EXPR_END as u8,
        ]),
    );
    let is_array_unrelated_non_nullable = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::new(),
        initializer_list::of(&[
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
        ]),
    );
    let as_array_null = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::new(),
        initializer_list::of(&[
            EXPR_REF_NULL as u8,
            to_byte_value_type_code(ANY_REF_CODE),
            GC_PREFIX as u8,
            EXPR_REF_CAST as u8,
            to_byte_value_type_code(ARRAY_REF_CODE),
            EXPR_REF_IS_NULL as u8,
            EXPR_END as u8,
        ]),
    );
    let as_array_upcast = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::new(),
        initializer_list::of(&[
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
        ]),
    );
    let as_array_upcast_nullable = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[ValueType::ref_null(type_)]),
        initializer_list::of(&[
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
            0,
            EXPR_LOCAL_GET as u8,
            0,
            GC_PREFIX as u8,
            EXPR_REF_CAST as u8,
            to_byte_value_type_code(ARRAY_REF_CODE),
            EXPR_REF_IS_NULL as u8,
            EXPR_END as u8,
        ]),
    );
    let as_array_upcast_null = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::new(),
        initializer_list::of(&[
            EXPR_REF_NULL as u8,
            to_byte_module_type_index(type_index),
            GC_PREFIX as u8,
            EXPR_REF_CAST as u8,
            to_byte_value_type_code(ARRAY_REF_CODE),
            EXPR_REF_IS_NULL as u8,
            EXPR_END as u8,
        ]),
    );
    let as_array_unrelated = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[ValueType::ref_null(struct_type)]),
        initializer_list::of(&[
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
        ]),
    );
    let as_array_unrelated_null = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::new(),
        initializer_list::of(&[
            EXPR_REF_NULL as u8,
            to_byte_value_type_code(I31_REF_CODE),
            GC_PREFIX as u8,
            EXPR_REF_CAST as u8,
            to_byte_value_type_code(ARRAY_REF_CODE),
            EXPR_REF_IS_NULL as u8,
            EXPR_END as u8,
        ]),
    );
    let as_array_unrelated_non_nullable = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::new(),
        initializer_list::of(&[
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
        ]),
    );
    tester.compile_module();
    tester.check_result(is_array_null as u32, 0);
    tester.check_result(is_array_upcast as u32, 1);
    tester.check_result(is_array_upcast_nullable as u32, 1);
    tester.check_result(is_array_upcast_null as u32, 0);
    tester.check_result(is_array_unrelated as u32, 0);
    tester.check_result(is_array_unrelated_null as u32, 0);
    tester.check_result(is_array_unrelated_non_nullable as u32, 0);
    tester.check_has_thrown(as_array_null as u32, Ptr::new(rt::EMPTY.as_ptr()));
    tester.check_result(as_array_upcast as u32, 0);
    tester.check_result(as_array_upcast_nullable as u32, 0);
    tester.check_has_thrown(as_array_upcast_null as u32, Ptr::new(rt::EMPTY.as_ptr()));
    tester.check_has_thrown(as_array_unrelated as u32, Ptr::new(rt::EMPTY.as_ptr()));
    tester.check_has_thrown(as_array_unrelated_null as u32, Ptr::new(rt::EMPTY.as_ptr()));
    tester.check_has_thrown(as_array_unrelated_non_nullable as u32, Ptr::new(rt::EMPTY.as_ptr()));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffTrivialAbstractCastsTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmLiftoffTrivialAbstractCastsTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmLiftoffTrivialAbstractCastsTest {
    pub unsafe fn test_body(&self) { run_wasm_trivial_abstract_casts(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_TRIVIAL_ABSTRACT_CASTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_trivial_abstract_casts_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_TRIVIAL_ABSTRACT_CASTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_TrivialAbstractCasts".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1391)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1391), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1391), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmLiftoffTrivialAbstractCastsTest>(TestFactoryImpl::<WasmGCTestRunWasmLiftoffTrivialAbstractCastsTest>::new_wasm_gc_test_run_wasm_liftoff_trivial_abstract_casts_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanTrivialAbstractCastsTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmTurbofanTrivialAbstractCastsTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmTurbofanTrivialAbstractCastsTest {
    pub unsafe fn test_body(&self) { run_wasm_trivial_abstract_casts(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_TRIVIAL_ABSTRACT_CASTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_trivial_abstract_casts_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_TRIVIAL_ABSTRACT_CASTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_TrivialAbstractCasts".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1391)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1391), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1391), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmTurbofanTrivialAbstractCastsTest>(TestFactoryImpl::<WasmGCTestRunWasmTurbofanTrivialAbstractCastsTest>::new_wasm_gc_test_run_wasm_turbofan_trivial_abstract_casts_test())).0).release().cast())
    };
}

impl WasmGCTestRunWasmLiftoffTrivialAbstractCastsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_LIFTOFF_TRIVIAL_ABSTRACT_CASTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl WasmGCTestRunWasmTurbofanTrivialAbstractCastsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_TURBOFAN_TRIVIAL_ABSTRACT_CASTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmLiftoffTrivialAbstractCastsTestVtable {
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmTurbofanTrivialAbstractCastsTestVtable {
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

pub unsafe fn run_wasm_array_new_map(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let type_ = tester.define_array(WASM_I32.to_value_type(), true, NO_SUPER_TYPE, false);
    let type_index = type_.ref_index();
    let mut array_type = ValueType::ref_(type_);
    let mut sig = FunctionSig::new(1, 0, array_type.p());
    let array_new = tester.define_function(
        sig.p(),
        initializer_list::new(),
        initializer_list::of(&[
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
        ]),
    );
    tester.compile_module();
    let result = tester.get_result_object(array_new as u32).to_handle_checked_2();
    check!(is_wasm_array(result.deref_object()), c"IsWasmArray(*result)");
    let _cmp = cmp_eq_impl_tagged_object(
        cast::<WasmArray, Object, _, DirectHandle<WasmArray>>(result).map(),
        tester.trusted_instance_data().managed_object_maps().get(type_index.index),
    );
    rt::check!(_cmp, v8_fatal, c"Cast<WasmArray>(result)->map() == tester.trusted_instance_data()->managed_object_maps()->get( type_index.index)");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffArrayNewMapTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmLiftoffArrayNewMapTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmLiftoffArrayNewMapTest {
    pub unsafe fn test_body(&self) { run_wasm_array_new_map(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_ARRAY_NEW_MAP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_array_new_map_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_ARRAY_NEW_MAP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_ArrayNewMap".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1481)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1481), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1481), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmLiftoffArrayNewMapTest>(TestFactoryImpl::<WasmGCTestRunWasmLiftoffArrayNewMapTest>::new_wasm_gc_test_run_wasm_liftoff_array_new_map_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanArrayNewMapTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmTurbofanArrayNewMapTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmTurbofanArrayNewMapTest {
    pub unsafe fn test_body(&self) { run_wasm_array_new_map(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_ARRAY_NEW_MAP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_array_new_map_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_ARRAY_NEW_MAP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_ArrayNewMap".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1481)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1481), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1481), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmTurbofanArrayNewMapTest>(TestFactoryImpl::<WasmGCTestRunWasmTurbofanArrayNewMapTest>::new_wasm_gc_test_run_wasm_turbofan_array_new_map_test())).0).release().cast())
    };
}

impl WasmGCTestRunWasmLiftoffArrayNewMapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_LIFTOFF_ARRAY_NEW_MAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl WasmGCTestRunWasmTurbofanArrayNewMapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_TURBOFAN_ARRAY_NEW_MAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmLiftoffArrayNewMapTestVtable {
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmTurbofanArrayNewMapTestVtable {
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

pub unsafe fn run_wasm_function_refs(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let func_index = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::new(),
        initializer_list::of(&[
            EXPR_I32_CONST as u8,
            (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_END as u8,
        ]),
    );
    let sig_index = ModuleTypeIndex { base: TypeIndex { index: 0 } };
    let sig = HeapType::index(sig_index, SharedFlag::new(false), RefTypeKind::Function, Exactness::AnySubtype);
    let other_sig = tester.define_signature(TestSignatures::d_d(), NO_SUPER_TYPE, false);
    let other_sig_index = other_sig.ref_index();
    // This is just so func_index counts as "declared".
    tester.add_global(ValueType::ref_null(sig), false, WasmInitExpr::ref_func_const(func_index as u32));
    let mut func_type = ValueType::ref_null(sig);
    let mut sig_func = FunctionSig::new(1, 0, func_type.p());
    let cast = tester.define_function(
        sig_func.p(),
        initializer_list::of(&[WASM_FUNC_REF.to_value_type()]),
        initializer_list::of(&[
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
        ]),
    );
    let cast_reference = tester.define_function(
        sig_func.p(),
        initializer_list::new(),
        initializer_list::of(&[EXPR_REF_FUNC as u8, func_index, EXPR_END as u8]),
    );
    let test = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[WASM_FUNC_REF.to_value_type()]),
        initializer_list::of(&[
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
        ]),
    );
    let test_fail = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[WASM_FUNC_REF.to_value_type()]),
        initializer_list::of(&[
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
        ]),
    );
    tester.compile_module();
    let i_isolate = WasmExecutionTestBase::current_i_isolate();
    let result_cast = tester.get_result_object(cast as u32).to_handle_checked_2();
    check!(is_wasm_func_ref(result_cast.deref_object()), c"IsWasmFuncRef(*result_cast)");
    let result_cast_internal = <DirectHandle<WasmInternalFunction>>::with_object(
        casting::cast::<WasmFuncRef, Object, _, Tagged<WasmFuncRef>>(result_cast.deref_object())
            .internal(IsolateForSandbox::from_isolate(i_isolate)),
        i_isolate,
    );
    let cast_function = WasmInternalFunction::get_or_create_external(result_cast_internal);
    let result_cast_reference = tester.get_result_object(cast_reference as u32).to_handle_checked_2();
    check!(is_wasm_func_ref(result_cast_reference.deref_object()), c"IsWasmFuncRef(*result_cast_reference)");
    let result_cast_reference_internal = <DirectHandle<WasmInternalFunction>>::with_object(
        casting::cast::<WasmFuncRef, Object, _, Tagged<WasmFuncRef>>(result_cast_reference.deref_object())
            .internal(IsolateForSandbox::from_isolate(i_isolate)),
        i_isolate,
    );
    let cast_function_reference = WasmInternalFunction::get_or_create_external(result_cast_reference_internal);
    check_eq!(cast_function.code(IsolateForSandbox::from_isolate(i_isolate)).instruction_start(), cast_function_reference.code(IsolateForSandbox::from_isolate(i_isolate)).instruction_start(), c"cast_function->code(i_isolate)->instruction_start() == cast_function_reference->code(i_isolate)->instruction_start()");
    tester.check_result(test as u32, 1);
    tester.check_result(test_fail as u32, 0);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffFunctionRefsTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmLiftoffFunctionRefsTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmLiftoffFunctionRefsTest {
    pub unsafe fn test_body(&self) { run_wasm_function_refs(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_FUNCTION_REFS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_function_refs_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_FUNCTION_REFS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_FunctionRefs".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1502)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1502), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1502), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmLiftoffFunctionRefsTest>(TestFactoryImpl::<WasmGCTestRunWasmLiftoffFunctionRefsTest>::new_wasm_gc_test_run_wasm_liftoff_function_refs_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanFunctionRefsTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmTurbofanFunctionRefsTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmTurbofanFunctionRefsTest {
    pub unsafe fn test_body(&self) { run_wasm_function_refs(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_FUNCTION_REFS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_function_refs_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_FUNCTION_REFS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_FunctionRefs".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1502)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1502), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1502), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmTurbofanFunctionRefsTest>(TestFactoryImpl::<WasmGCTestRunWasmTurbofanFunctionRefsTest>::new_wasm_gc_test_run_wasm_turbofan_function_refs_test())).0).release().cast())
    };
}

impl WasmGCTestRunWasmLiftoffFunctionRefsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_LIFTOFF_FUNCTION_REFS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl WasmGCTestRunWasmTurbofanFunctionRefsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_TURBOFAN_FUNCTION_REFS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmLiftoffFunctionRefsTestVtable {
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmTurbofanFunctionRefsTestVtable {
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

pub unsafe fn run_wasm_call_ref(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let sig = tester.define_signature(TestSignatures::i_ii(), NO_SUPER_TYPE, false);
    let sig_index = sig.ref_index();
    let callee = tester.define_function_module_type_index(
        sig_index,
        initializer_list::new(),
        initializer_list::of(&[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_I32_ADD as u8, EXPR_END as u8]),
    );
    let caller = tester.define_function(
        TestSignatures::i_i(),
        initializer_list::new(),
        initializer_list::of(&[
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
        ]),
    );
    // This is just so func_index counts as "declared".
    tester.add_global(ValueType::ref_null(sig), false, WasmInitExpr::ref_func_const(callee as u32));
    tester.compile_module();
    tester.check_result_with_arg(caller as u32, 47, 5);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffCallRefTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmLiftoffCallRefTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmLiftoffCallRefTest {
    pub unsafe fn test_body(&self) { run_wasm_call_ref(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_CALL_REF_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_call_ref_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_CALL_REF_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_CallRef".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1565)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1565), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1565), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmLiftoffCallRefTest>(TestFactoryImpl::<WasmGCTestRunWasmLiftoffCallRefTest>::new_wasm_gc_test_run_wasm_liftoff_call_ref_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanCallRefTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmTurbofanCallRefTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmTurbofanCallRefTest {
    pub unsafe fn test_body(&self) { run_wasm_call_ref(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_CALL_REF_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_call_ref_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_CALL_REF_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_CallRef".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1565)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1565), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1565), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmTurbofanCallRefTest>(TestFactoryImpl::<WasmGCTestRunWasmTurbofanCallRefTest>::new_wasm_gc_test_run_wasm_turbofan_call_ref_test())).0).release().cast())
    };
}

impl WasmGCTestRunWasmLiftoffCallRefTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_LIFTOFF_CALL_REF_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl WasmGCTestRunWasmTurbofanCallRefTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_TURBOFAN_CALL_REF_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmLiftoffCallRefTestVtable {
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmTurbofanCallRefTestVtable {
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

/// Test that calling a function expecting any ref accepts the abstract null
/// type argument (nullref, nullfuncref, nullexternref).
pub unsafe fn run_wasm_call_abstract_null_type_implicit_conversion(execution_tier: TestExecutionTier) {
    let struct0 = HeapType::index(
        ModuleTypeIndex { base: TypeIndex { index: 0 } },
        SharedFlag::new(false),
        RefTypeKind::Struct,
        Exactness::AnySubtype,
    );
    let array1 = HeapType::index(
        ModuleTypeIndex { base: TypeIndex { index: 1 } },
        SharedFlag::new(false),
        RefTypeKind::Array,
        Exactness::AnySubtype,
    );
    let func2 = HeapType::index(
        ModuleTypeIndex { base: TypeIndex { index: 2 } },
        SharedFlag::new(false),
        RefTypeKind::Function,
        Exactness::AnySubtype,
    );
    let null_ref_types: [RunWasmCallAbstractNullTypeImplicitConversionStruct; 11] = [
        /* -- */
        RunWasmCallAbstractNullTypeImplicitConversionStruct {
            super_type: WASM_FUNC_REF.to_value_type(),
            sub_type_code: NO_FUNC_CODE,
        },
        /* -- */
        RunWasmCallAbstractNullTypeImplicitConversionStruct {
            super_type: WASM_EQ_REF.to_value_type(),
            sub_type_code: NONE_CODE,
        },
        /* -- */
        RunWasmCallAbstractNullTypeImplicitConversionStruct {
            super_type: WASM_I31_REF.to_value_type(),
            sub_type_code: NONE_CODE,
        },
        /* -- */
        RunWasmCallAbstractNullTypeImplicitConversionStruct {
            super_type: WASM_STRUCT_REF.to_value_type(),
            sub_type_code: NONE_CODE,
        },
        /* -- */
        RunWasmCallAbstractNullTypeImplicitConversionStruct {
            super_type: WASM_ARRAY_REF.to_value_type(),
            sub_type_code: NONE_CODE,
        },
        /* -- */
        RunWasmCallAbstractNullTypeImplicitConversionStruct {
            super_type: WASM_ANY_REF.to_value_type(),
            sub_type_code: NONE_CODE,
        },
        /* -- */
        RunWasmCallAbstractNullTypeImplicitConversionStruct {
            super_type: WASM_EXTERN_REF.to_value_type(),
            sub_type_code: NO_EXTERN_CODE,
        },
        /* -- */
        RunWasmCallAbstractNullTypeImplicitConversionStruct {
            super_type: WASM_EXN_REF.to_value_type(),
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
    for at_1 in rt::each_in(null_ref_types.p()) {
        let RunWasmCallAbstractNullTypeImplicitConversionStruct { super_type, sub_type_code } = *at_1;
        check!(super_type.is_nullable(), c"super_type.is_nullable()");
        rt::object!(tester = WasmGCTester::construct(execution_tier));
        let struct_type = tester.define_struct(
            initializer_list::of(&[pair::<ValueType, bool>::with_u1_value_type_independent_value_type(WASM_I32, true)]),
            NO_SUPER_TYPE,
            false,
        );
        let _cmp = cmp_eq_impl_heap_type(struct_type, struct0);
        rt::check!(_cmp, v8_fatal, c"struct_type == struct0");
        let array_type = tester.define_array(WASM_I32.to_value_type(), true, NO_SUPER_TYPE, false);
        let _cmp = cmp_eq_impl_heap_type(array_type, array1);
        rt::check!(_cmp, v8_fatal, c"array_type == array1");
        let mut i32_ = WASM_I32.to_value_type();
        let mut dummy_sig = FunctionSig::new(1, 0, i32_.p());
        let sig_type = tester.define_signature(dummy_sig.p(), NO_SUPER_TYPE, false);
        let _cmp = cmp_eq_impl_heap_type(sig_type, func2);
        rt::check!(_cmp, v8_fatal, c"sig_type == func2");
        let mut ref_sig_types: [ValueType; 2] = [WASM_I32.to_value_type(), super_type];
        let mut sig_ref = FunctionSig::new(1, 1, ref_sig_types.p().cast());
        let callee = tester.define_function(
            sig_ref.p(),
            initializer_list::new(),
            initializer_list::of(&[EXPR_LOCAL_GET as u8, 0, EXPR_REF_IS_NULL as u8, EXPR_END as u8]),
        );
        let caller = tester.define_function(
            TestSignatures::i_v(),
            initializer_list::new(),
            initializer_list::of(&[
                EXPR_REF_NULL as u8,
                to_byte_value_type_code(sub_type_code),
                EXPR_CALL_FUNCTION as u8,
                callee,
                EXPR_END as u8,
            ]),
        );
        tester.compile_module();
        tester.check_result(caller as u32, 1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffCallAbstractNullTypeImplicitConversionTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmLiftoffCallAbstractNullTypeImplicitConversionTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmLiftoffCallAbstractNullTypeImplicitConversionTest {
    pub unsafe fn test_body(&self) {
        // Test that calling a function expecting any ref accepts the abstract null
        // type argument (nullref, nullfuncref, nullexternref).
        run_wasm_call_abstract_null_type_implicit_conversion(test_execution_tier::LIFTOFF);
    }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_CALL_ABSTRACT_NULL_TYPE_IMPLICIT_CONVERSION_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_call_abstract_null_type_implicit_conversion_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_CALL_ABSTRACT_NULL_TYPE_IMPLICIT_CONVERSION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_CallAbstractNullTypeImplicitConversion".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1589)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1589), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1589), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmLiftoffCallAbstractNullTypeImplicitConversionTest>(TestFactoryImpl::<WasmGCTestRunWasmLiftoffCallAbstractNullTypeImplicitConversionTest>::new_wasm_gc_test_run_wasm_liftoff_call_abstract_null_type_implicit_conversion_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanCallAbstractNullTypeImplicitConversionTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmTurbofanCallAbstractNullTypeImplicitConversionTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmTurbofanCallAbstractNullTypeImplicitConversionTest {
    pub unsafe fn test_body(&self) {
        // Test that calling a function expecting any ref accepts the abstract null
        // type argument (nullref, nullfuncref, nullexternref).
        run_wasm_call_abstract_null_type_implicit_conversion(test_execution_tier::TURBOFAN);
    }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_CALL_ABSTRACT_NULL_TYPE_IMPLICIT_CONVERSION_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_call_abstract_null_type_implicit_conversion_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_CALL_ABSTRACT_NULL_TYPE_IMPLICIT_CONVERSION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_CallAbstractNullTypeImplicitConversion".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1589)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1589), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1589), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmTurbofanCallAbstractNullTypeImplicitConversionTest>(TestFactoryImpl::<WasmGCTestRunWasmTurbofanCallAbstractNullTypeImplicitConversionTest>::new_wasm_gc_test_run_wasm_turbofan_call_abstract_null_type_implicit_conversion_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_LIFTOFF_CALL_ABSTRACT_NULL_TYPE_IMPLICIT_CONVERSION_TEST_VTABLE));
        // Test that calling a function expecting any ref accepts the abstract null
        // type argument (nullref, nullfuncref, nullexternref).
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl WasmGCTestRunWasmTurbofanCallAbstractNullTypeImplicitConversionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            WASM_GC_TEST_RUN_WASM_TURBOFAN_CALL_ABSTRACT_NULL_TYPE_IMPLICIT_CONVERSION_TEST_VTABLE
        ));
        // Test that calling a function expecting any ref accepts the abstract null
        // type argument (nullref, nullfuncref, nullexternref).
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmLiftoffCallAbstractNullTypeImplicitConversionTestVtable {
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmTurbofanCallAbstractNullTypeImplicitConversionTestVtable {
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

pub unsafe fn run_wasm_cast_null_ref(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let to_non_null = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::new(),
        initializer_list::of(&[
            EXPR_REF_NULL as u8,
            to_byte_value_type_code(NONE_CODE),
            EXPR_REF_AS_NON_NULL as u8,
            EXPR_REF_IS_NULL as u8,
            EXPR_END as u8,
        ]),
    );
    let to_array = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::new(),
        initializer_list::of(&[
            EXPR_REF_NULL as u8,
            to_byte_value_type_code(NONE_CODE),
            GC_PREFIX as u8,
            EXPR_REF_CAST as u8,
            to_byte_value_type_code(ARRAY_REF_CODE),
            EXPR_REF_IS_NULL as u8,
            EXPR_END as u8,
        ]),
    );
    let to_struct = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::new(),
        initializer_list::of(&[
            EXPR_REF_NULL as u8,
            to_byte_value_type_code(NONE_CODE),
            GC_PREFIX as u8,
            EXPR_REF_CAST as u8,
            to_byte_value_type_code(STRUCT_REF_CODE),
            EXPR_REF_IS_NULL as u8,
            EXPR_END as u8,
        ]),
    );
    let to_i31 = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::new(),
        initializer_list::of(&[
            EXPR_REF_NULL as u8,
            to_byte_value_type_code(NONE_CODE),
            GC_PREFIX as u8,
            EXPR_REF_CAST as u8,
            to_byte_value_type_code(I31_REF_CODE),
            EXPR_REF_IS_NULL as u8,
            EXPR_END as u8,
        ]),
    );
    let struct_idx = tester
        .define_struct(
            initializer_list::of(&[pair::<ValueType, bool>::with_u1_value_type_independent_value_type(WASM_I32, true)]),
            NO_SUPER_TYPE,
            false,
        )
        .ref_index();
    let to_struct_idx = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::new(),
        initializer_list::of(&[
            EXPR_REF_NULL as u8,
            to_byte_value_type_code(NONE_CODE),
            GC_PREFIX as u8,
            EXPR_REF_CAST as u8,
            to_byte_module_type_index(struct_idx),
            EXPR_REF_IS_NULL as u8,
            EXPR_END as u8,
        ]),
    );
    tester.compile_module();
    // ref.cast traps on null.
    tester.check_has_thrown(to_non_null as u32, Ptr::new(rt::EMPTY.as_ptr()));
    tester.check_has_thrown(to_array as u32, Ptr::new(rt::EMPTY.as_ptr()));
    tester.check_has_thrown(to_struct as u32, Ptr::new(rt::EMPTY.as_ptr()));
    tester.check_has_thrown(to_i31 as u32, Ptr::new(rt::EMPTY.as_ptr()));
    tester.check_has_thrown(to_struct_idx as u32, Ptr::new(rt::EMPTY.as_ptr()));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffCastNullRefTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmLiftoffCastNullRefTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmLiftoffCastNullRefTest {
    pub unsafe fn test_body(&self) { run_wasm_cast_null_ref(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_CAST_NULL_REF_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_cast_null_ref_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_CAST_NULL_REF_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_CastNullRef".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1638)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1638), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1638), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmLiftoffCastNullRefTest>(TestFactoryImpl::<WasmGCTestRunWasmLiftoffCastNullRefTest>::new_wasm_gc_test_run_wasm_liftoff_cast_null_ref_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanCastNullRefTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmTurbofanCastNullRefTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmTurbofanCastNullRefTest {
    pub unsafe fn test_body(&self) { run_wasm_cast_null_ref(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_CAST_NULL_REF_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_cast_null_ref_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_CAST_NULL_REF_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_CastNullRef".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1638)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1638), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1638), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmTurbofanCastNullRefTest>(TestFactoryImpl::<WasmGCTestRunWasmTurbofanCastNullRefTest>::new_wasm_gc_test_run_wasm_turbofan_cast_null_ref_test())).0).release().cast())
    };
}

impl WasmGCTestRunWasmLiftoffCastNullRefTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_LIFTOFF_CAST_NULL_REF_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl WasmGCTestRunWasmTurbofanCastNullRefTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_TURBOFAN_CAST_NULL_REF_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmLiftoffCastNullRefTestVtable {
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmTurbofanCastNullRefTestVtable {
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

pub unsafe fn run_wasm_call_reftype_parameters(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let type_ = tester.define_struct(
        initializer_list::of(&[pair::<ValueType, bool>::with_u1_value_type_independent_value_type(WASM_I32, true)]),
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
    let mut sig = FunctionSig::new(1, 8, sig_types.p().cast());
    let adder = tester.define_function(
        sig.p(),
        initializer_list::new(),
        initializer_list::of(&[
            EXPR_LOCAL_GET as u8,
            0,
            GC_PREFIX as u8,
            EXPR_STRUCT_GET as u8,
            to_byte_module_type_index(type_index),
            0,
            EXPR_LOCAL_GET as u8,
            1,
            GC_PREFIX as u8,
            EXPR_STRUCT_GET as u8,
            to_byte_module_type_index(type_index),
            0,
            EXPR_LOCAL_GET as u8,
            2,
            GC_PREFIX as u8,
            EXPR_STRUCT_GET as u8,
            to_byte_module_type_index(type_index),
            0,
            EXPR_LOCAL_GET as u8,
            3,
            GC_PREFIX as u8,
            EXPR_STRUCT_GET as u8,
            to_byte_module_type_index(type_index),
            0,
            EXPR_LOCAL_GET as u8,
            4,
            EXPR_LOCAL_GET as u8,
            5,
            EXPR_LOCAL_GET as u8,
            6,
            EXPR_LOCAL_GET as u8,
            7,
            EXPR_I32_ADD as u8,
            EXPR_I32_ADD as u8,
            EXPR_I32_ADD as u8,
            EXPR_I32_ADD as u8,
            EXPR_I32_ADD as u8,
            EXPR_I32_ADD as u8,
            EXPR_I32_ADD as u8,
            EXPR_END as u8,
        ]),
    );
    let caller = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::new(),
        initializer_list::of(&[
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
        ]),
    );
    tester.compile_module();
    tester.check_result(caller as u32, 510);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffCallReftypeParametersTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmLiftoffCallReftypeParametersTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmLiftoffCallReftypeParametersTest {
    pub unsafe fn test_body(&self) { run_wasm_call_reftype_parameters(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_CALL_REFTYPE_PARAMETERS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_call_reftype_parameters_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_CALL_REFTYPE_PARAMETERS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_CallReftypeParameters".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1672)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1672), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1672), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmLiftoffCallReftypeParametersTest>(TestFactoryImpl::<WasmGCTestRunWasmLiftoffCallReftypeParametersTest>::new_wasm_gc_test_run_wasm_liftoff_call_reftype_parameters_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanCallReftypeParametersTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmTurbofanCallReftypeParametersTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmTurbofanCallReftypeParametersTest {
    pub unsafe fn test_body(&self) { run_wasm_call_reftype_parameters(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_CALL_REFTYPE_PARAMETERS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_call_reftype_parameters_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_CALL_REFTYPE_PARAMETERS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_CallReftypeParameters".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1672)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1672), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1672), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmTurbofanCallReftypeParametersTest>(TestFactoryImpl::<WasmGCTestRunWasmTurbofanCallReftypeParametersTest>::new_wasm_gc_test_run_wasm_turbofan_call_reftype_parameters_test())).0).release().cast())
    };
}

impl WasmGCTestRunWasmLiftoffCallReftypeParametersTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_LIFTOFF_CALL_REFTYPE_PARAMETERS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl WasmGCTestRunWasmTurbofanCallReftypeParametersTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_TURBOFAN_CALL_REFTYPE_PARAMETERS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmLiftoffCallReftypeParametersTestVtable {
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmTurbofanCallReftypeParametersTestVtable {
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

pub unsafe fn run_wasm_abstract_type_checks(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let array = tester.define_array(WASM_I32.to_value_type(), true, NO_SUPER_TYPE, false);
    let array_index = array.ref_index();
    let struct_type = tester.define_struct(
        initializer_list::of(&[pair::<ValueType, bool>::with_u1_value_type_independent_value_type(WASM_I32, true)]),
        NO_SUPER_TYPE,
        false,
    );
    let struct_index = struct_type.ref_index();
    let function_index =
        tester.define_function(TestSignatures::v_v(), initializer_list::new(), initializer_list::of(&[EXPR_END as u8]));
    let sig_index = ModuleTypeIndex { base: TypeIndex { index: 2 } };
    let sig = HeapType::index(sig_index, SharedFlag::new(false), RefTypeKind::Function, Exactness::AnySubtype);
    // This is just so func_index counts as "declared".
    tester.add_global(ValueType::ref_null(sig), false, WasmInitExpr::ref_func_const(function_index as u32));
    let struct_check_null = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::new(),
        initializer_list::of(&[
            EXPR_REF_NULL as u8,
            to_byte_value_type_code(ANY_REF_CODE),
            GC_PREFIX as u8,
            EXPR_REF_TEST as u8,
            to_byte_value_type_code(STRUCT_REF_CODE),
            EXPR_END as u8,
        ]),
    );
    let array_check_null = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::new(),
        initializer_list::of(&[
            EXPR_REF_NULL as u8,
            to_byte_value_type_code(ANY_REF_CODE),
            GC_PREFIX as u8,
            EXPR_REF_TEST as u8,
            to_byte_value_type_code(ARRAY_REF_CODE),
            EXPR_END as u8,
        ]),
    );
    let i31_check_null = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::new(),
        initializer_list::of(&[
            EXPR_REF_NULL as u8,
            to_byte_value_type_code(ANY_REF_CODE),
            GC_PREFIX as u8,
            EXPR_REF_TEST as u8,
            to_byte_value_type_code(I31_REF_CODE),
            EXPR_END as u8,
        ]),
    );
    let struct_cast_null = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::new(),
        initializer_list::of(&[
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
        ]),
    );
    let array_cast_null = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::new(),
        initializer_list::of(&[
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
        ]),
    );
    let i31_cast_null = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::new(),
        initializer_list::of(&[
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
        ]),
    );
    let struct_check_success = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[WASM_ANY_REF.to_value_type()]),
        initializer_list::of(&[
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
        ]),
    );
    let struct_check_failure = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[WASM_ANY_REF.to_value_type()]),
        initializer_list::of(&[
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
        ]),
    );
    let array_check_success = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[WASM_ANY_REF.to_value_type()]),
        initializer_list::of(&[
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
            0,
            EXPR_LOCAL_GET as u8,
            0,
            GC_PREFIX as u8,
            EXPR_REF_TEST as u8,
            to_byte_value_type_code(ARRAY_REF_CODE),
            EXPR_END as u8,
        ]),
    );
    let array_check_failure = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[WASM_ANY_REF.to_value_type()]),
        initializer_list::of(&[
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
        ]),
    );
    let i31_check_success = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[WASM_ANY_REF.to_value_type()]),
        initializer_list::of(&[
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
        ]),
    );
    let i31_check_failure = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[WASM_ANY_REF.to_value_type()]),
        initializer_list::of(&[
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
            0,
            EXPR_LOCAL_GET as u8,
            0,
            GC_PREFIX as u8,
            EXPR_REF_TEST as u8,
            to_byte_value_type_code(I31_REF_CODE),
            EXPR_END as u8,
        ]),
    );
    let struct_cast_success = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[WASM_ANY_REF.to_value_type()]),
        initializer_list::of(&[
            GC_PREFIX as u8,
            EXPR_STRUCT_NEW_DEFAULT as u8,
            to_byte_module_type_index(struct_index),
            EXPR_LOCAL_SET as u8,
            0,
            EXPR_LOCAL_GET as u8,
            0,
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
        ]),
    );
    let struct_cast_failure = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[WASM_ANY_REF.to_value_type()]),
        initializer_list::of(&[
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
        ]),
    );
    let array_cast_success = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[WASM_ANY_REF.to_value_type()]),
        initializer_list::of(&[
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
            0,
            EXPR_LOCAL_GET as u8,
            0,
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
        ]),
    );
    let array_cast_failure = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[WASM_ANY_REF.to_value_type()]),
        initializer_list::of(&[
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
        ]),
    );
    let i31_cast_success = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[WASM_ANY_REF.to_value_type()]),
        initializer_list::of(&[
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
        ]),
    );
    let i31_cast_failure = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[WASM_ANY_REF.to_value_type()]),
        initializer_list::of(&[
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
            0,
            EXPR_LOCAL_GET as u8,
            0,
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
        ]),
    );
    let br_on_struct_taken = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[WASM_ANY_REF.to_value_type()]),
        initializer_list::of(&[
            GC_PREFIX as u8,
            EXPR_STRUCT_NEW_DEFAULT as u8,
            to_byte_module_type_index(struct_index),
            EXPR_LOCAL_SET as u8,
            0,
            EXPR_BLOCK as u8,
            if matches!(WASM_STRUCT_REF.kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
            (WASM_STRUCT_REF.heap_type().code() & 0x7f) as u8,
            EXPR_LOCAL_GET as u8,
            0,
            GC_PREFIX as u8,
            EXPR_BR_ON_CAST as u8,
            1,
            0,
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
        ]),
    );
    let br_on_struct_not_taken = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[WASM_ANY_REF.to_value_type()]),
        initializer_list::of(&[
            EXPR_REF_NULL as u8,
            to_byte_value_type_code(NONE_CODE),
            EXPR_LOCAL_SET as u8,
            0,
            EXPR_BLOCK as u8,
            if matches!(WASM_STRUCT_REF.kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
            (WASM_STRUCT_REF.heap_type().code() & 0x7f) as u8,
            EXPR_LOCAL_GET as u8,
            0,
            GC_PREFIX as u8,
            EXPR_BR_ON_CAST as u8,
            1,
            0,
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
        ]),
    );
    let br_on_array_taken = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[WASM_ANY_REF.to_value_type()]),
        initializer_list::of(&[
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
            0,
            EXPR_BLOCK as u8,
            if matches!(WASM_ARRAY_REF.kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
            (WASM_ARRAY_REF.heap_type().code() & 0x7f) as u8,
            EXPR_LOCAL_GET as u8,
            0,
            GC_PREFIX as u8,
            EXPR_BR_ON_CAST as u8,
            1,
            0,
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
        ]),
    );
    let br_on_array_not_taken = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[WASM_ANY_REF.to_value_type()]),
        initializer_list::of(&[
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
            EXPR_BLOCK as u8,
            if matches!(WASM_ARRAY_REF.kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
            (WASM_ARRAY_REF.heap_type().code() & 0x7f) as u8,
            EXPR_LOCAL_GET as u8,
            0,
            GC_PREFIX as u8,
            EXPR_BR_ON_CAST as u8,
            1,
            0,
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
        ]),
    );
    let br_on_i31_taken = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[WASM_ANY_REF.to_value_type()]),
        initializer_list::of(&[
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
            EXPR_BLOCK as u8,
            if matches!(WASM_I31_REF.kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
            (WASM_I31_REF.heap_type().code() & 0x7f) as u8,
            EXPR_LOCAL_GET as u8,
            0,
            GC_PREFIX as u8,
            EXPR_BR_ON_CAST as u8,
            1,
            0,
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
        ]),
    );
    let br_on_i31_not_taken = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[WASM_ANY_REF.to_value_type()]),
        initializer_list::of(&[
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
            0,
            EXPR_BLOCK as u8,
            if matches!(WASM_I31_REF.kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
            (WASM_I31_REF.heap_type().code() & 0x7f) as u8,
            EXPR_LOCAL_GET as u8,
            0,
            GC_PREFIX as u8,
            EXPR_BR_ON_CAST as u8,
            1,
            0,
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
        ]),
    );
    let br_on_non_struct_not_taken = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[WASM_ANY_REF.to_value_type()]),
        initializer_list::of(&[
            GC_PREFIX as u8,
            EXPR_STRUCT_NEW_DEFAULT as u8,
            to_byte_module_type_index(struct_index),
            EXPR_LOCAL_SET as u8,
            0,
            EXPR_BLOCK as u8,
            if matches!(WASM_ANY_REF.kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
            (WASM_ANY_REF.heap_type().code() & 0x7f) as u8,
            EXPR_LOCAL_GET as u8,
            0,
            GC_PREFIX as u8,
            EXPR_BR_ON_CAST_FAIL as u8,
            1,
            0,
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
        ]),
    );
    let br_on_non_struct_taken = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[WASM_ANY_REF.to_value_type()]),
        initializer_list::of(&[
            EXPR_REF_NULL as u8,
            to_byte_value_type_code(NONE_CODE),
            EXPR_LOCAL_SET as u8,
            0,
            EXPR_BLOCK as u8,
            if matches!(WASM_ANY_REF.kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
            (WASM_ANY_REF.heap_type().code() & 0x7f) as u8,
            EXPR_LOCAL_GET as u8,
            0,
            GC_PREFIX as u8,
            EXPR_BR_ON_CAST_FAIL as u8,
            1,
            0,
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
        ]),
    );
    let br_on_non_array_not_taken = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[WASM_ANY_REF.to_value_type()]),
        initializer_list::of(&[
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
            0,
            EXPR_BLOCK as u8,
            if matches!(WASM_ANY_REF.kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
            (WASM_ANY_REF.heap_type().code() & 0x7f) as u8,
            EXPR_LOCAL_GET as u8,
            0,
            GC_PREFIX as u8,
            EXPR_BR_ON_CAST_FAIL as u8,
            1,
            0,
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
        ]),
    );
    let br_on_non_array_taken = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[WASM_ANY_REF.to_value_type()]),
        initializer_list::of(&[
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
            EXPR_BLOCK as u8,
            if matches!(WASM_ANY_REF.kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
            (WASM_ANY_REF.heap_type().code() & 0x7f) as u8,
            EXPR_LOCAL_GET as u8,
            0,
            GC_PREFIX as u8,
            EXPR_BR_ON_CAST_FAIL as u8,
            1,
            0,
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
        ]),
    );
    let br_on_non_i31_not_taken = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[WASM_ANY_REF.to_value_type()]),
        initializer_list::of(&[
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
            EXPR_BLOCK as u8,
            if matches!(WASM_ANY_REF.kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
            (WASM_ANY_REF.heap_type().code() & 0x7f) as u8,
            EXPR_LOCAL_GET as u8,
            0,
            GC_PREFIX as u8,
            EXPR_BR_ON_CAST_FAIL as u8,
            1,
            0,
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
        ]),
    );
    let br_on_non_i31_taken = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[WASM_ANY_REF.to_value_type()]),
        initializer_list::of(&[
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
            0,
            EXPR_BLOCK as u8,
            if matches!(WASM_ANY_REF.kind(), ValueKind::Ref) { REF_CODE } else { REF_NULL_CODE },
            (WASM_ANY_REF.heap_type().code() & 0x7f) as u8,
            EXPR_LOCAL_GET as u8,
            0,
            GC_PREFIX as u8,
            EXPR_BR_ON_CAST_FAIL as u8,
            1,
            0,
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
        ]),
    );
    tester.compile_module();
    tester.check_result(struct_check_null as u32, 0);
    tester.check_result(array_check_null as u32, 0);
    tester.check_result(i31_check_null as u32, 0);
    tester.check_has_thrown(struct_cast_null as u32, Ptr::new(rt::EMPTY.as_ptr()));
    tester.check_has_thrown(array_cast_null as u32, Ptr::new(rt::EMPTY.as_ptr()));
    tester.check_has_thrown(i31_cast_null as u32, Ptr::new(rt::EMPTY.as_ptr()));
    tester.check_result(struct_check_success as u32, 1);
    tester.check_result(array_check_success as u32, 1);
    tester.check_result(i31_check_success as u32, 1);
    tester.check_result(struct_check_failure as u32, 0);
    tester.check_result(array_check_failure as u32, 0);
    tester.check_result(i31_check_failure as u32, 0);
    tester.check_result(struct_cast_success as u32, 1);
    tester.check_result(array_cast_success as u32, 1);
    tester.check_result(i31_cast_success as u32, 1);
    tester.check_has_thrown(struct_cast_failure as u32, Ptr::new(rt::EMPTY.as_ptr()));
    tester.check_has_thrown(array_cast_failure as u32, Ptr::new(rt::EMPTY.as_ptr()));
    tester.check_has_thrown(i31_cast_failure as u32, Ptr::new(rt::EMPTY.as_ptr()));
    tester.check_result(br_on_struct_taken as u32, 1);
    tester.check_result(br_on_struct_not_taken as u32, 0);
    tester.check_result(br_on_array_taken as u32, 1);
    tester.check_result(br_on_array_not_taken as u32, 0);
    tester.check_result(br_on_i31_taken as u32, 1);
    tester.check_result(br_on_i31_not_taken as u32, 0);
    tester.check_result(br_on_non_struct_taken as u32, 0);
    tester.check_result(br_on_non_struct_not_taken as u32, 1);
    tester.check_result(br_on_non_array_taken as u32, 0);
    tester.check_result(br_on_non_array_not_taken as u32, 1);
    tester.check_result(br_on_non_i31_taken as u32, 0);
    tester.check_result(br_on_non_i31_not_taken as u32, 1);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffAbstractTypeChecksTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmLiftoffAbstractTypeChecksTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmLiftoffAbstractTypeChecksTest {
    pub unsafe fn test_body(&self) { run_wasm_abstract_type_checks(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_ABSTRACT_TYPE_CHECKS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_abstract_type_checks_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_ABSTRACT_TYPE_CHECKS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_AbstractTypeChecks".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1710)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1710), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1710), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmLiftoffAbstractTypeChecksTest>(TestFactoryImpl::<WasmGCTestRunWasmLiftoffAbstractTypeChecksTest>::new_wasm_gc_test_run_wasm_liftoff_abstract_type_checks_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanAbstractTypeChecksTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmTurbofanAbstractTypeChecksTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmTurbofanAbstractTypeChecksTest {
    pub unsafe fn test_body(&self) { run_wasm_abstract_type_checks(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_ABSTRACT_TYPE_CHECKS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_abstract_type_checks_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_ABSTRACT_TYPE_CHECKS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_AbstractTypeChecks".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1710)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1710), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1710), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmTurbofanAbstractTypeChecksTest>(TestFactoryImpl::<WasmGCTestRunWasmTurbofanAbstractTypeChecksTest>::new_wasm_gc_test_run_wasm_turbofan_abstract_type_checks_test())).0).release().cast())
    };
}

impl WasmGCTestRunWasmLiftoffAbstractTypeChecksTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_LIFTOFF_ABSTRACT_TYPE_CHECKS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl WasmGCTestRunWasmTurbofanAbstractTypeChecksTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_TURBOFAN_ABSTRACT_TYPE_CHECKS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmLiftoffAbstractTypeChecksTestVtable {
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmTurbofanAbstractTypeChecksTestVtable {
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

/// This flushed out a few bugs, so it serves as a regression test. It can also
/// be modified (made to run longer) to measure performance of casts.
pub unsafe fn run_wasm_casts_benchmark(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let super_type = tester.define_struct(
        initializer_list::of(&[pair::<ValueType, bool>::with_u1_value_type_independent_value_type(WASM_I32, true)]),
        NO_SUPER_TYPE,
        false,
    );
    let super_type_2 = super_type.ref_index();
    let sub_type = tester.define_struct(
        initializer_list::of(&[
            pair::<ValueType, bool>::with_u1_value_type_independent_value_type(WASM_I32, true),
            pair::<ValueType, bool>::with_u1_value_type_independent_value_type(WASM_I32, true),
        ]),
        super_type_2,
        false,
    );
    let sub_type_2 = sub_type.ref_index();
    let list_type = tester.define_array(WASM_STRUCT_REF.to_value_type(), true, NO_SUPER_TYPE, false);
    let list_type_2 = list_type.ref_index();
    let list = tester.add_global(ValueType::ref_null(list_type), true, WasmInitExpr::ref_null_const(list_type));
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
    let prepare = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[WASM_I32.to_value_type()]),
        initializer_list::of(&[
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
            0,
            EXPR_END as u8,
            EXPR_I32_CONST as u8,
            42 & (1u8 << 7).wrapping_sub(1),
            EXPR_END as u8,
        ]),
    );
    let sum: u32 = 1; // Index of the local.
    let loops: u32 = 2;
    let iterations = loops * list_length;
    // sum = 0;
    // for (int i = 0; i < kIterations; i++) {
    //   sum += ref.cast<super>(List[i & kListLength]).x
    // }
    // return sum;
    let main_ = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::of(&[WASM_I32.to_value_type(), WASM_I32.to_value_type(), ValueType::ref_null(list_type)]),
        initializer_list::of(&[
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
            0,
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
            0,
            EXPR_END as u8,
            EXPR_LOCAL_GET as u8,
            sum as u8,
            EXPR_END as u8,
        ]),
    );
    tester.compile_module();
    tester.check_result(prepare as u32, 42);
    // Time this section to get a benchmark for subtyping checks.
    // Note: if you bump kIterations or kListLength, you may have to take i32
    // overflow into account.
    tester.check_result(main_ as u32, (list_length * (list_length - 1) / 2 * loops) as i32);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffCastsBenchmarkTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmLiftoffCastsBenchmarkTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmLiftoffCastsBenchmarkTest {
    pub unsafe fn test_body(&self) {
        // This flushed out a few bugs, so it serves as a regression test. It can also
        // be modified (made to run longer) to measure performance of casts.
        run_wasm_casts_benchmark(test_execution_tier::LIFTOFF);
    }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_CASTS_BENCHMARK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_casts_benchmark_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_CASTS_BENCHMARK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_CastsBenchmark".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1876)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1876), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1876), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmLiftoffCastsBenchmarkTest>(TestFactoryImpl::<WasmGCTestRunWasmLiftoffCastsBenchmarkTest>::new_wasm_gc_test_run_wasm_liftoff_casts_benchmark_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanCastsBenchmarkTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmTurbofanCastsBenchmarkTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmTurbofanCastsBenchmarkTest {
    pub unsafe fn test_body(&self) {
        // This flushed out a few bugs, so it serves as a regression test. It can also
        // be modified (made to run longer) to measure performance of casts.
        run_wasm_casts_benchmark(test_execution_tier::TURBOFAN);
    }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_CASTS_BENCHMARK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_casts_benchmark_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_CASTS_BENCHMARK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_CastsBenchmark".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1876)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1876), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1876), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmTurbofanCastsBenchmarkTest>(TestFactoryImpl::<WasmGCTestRunWasmTurbofanCastsBenchmarkTest>::new_wasm_gc_test_run_wasm_turbofan_casts_benchmark_test())).0).release().cast())
    };
}

impl WasmGCTestRunWasmLiftoffCastsBenchmarkTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_LIFTOFF_CASTS_BENCHMARK_TEST_VTABLE));
        // This flushed out a few bugs, so it serves as a regression test. It can also
        // be modified (made to run longer) to measure performance of casts.
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl WasmGCTestRunWasmTurbofanCastsBenchmarkTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_TURBOFAN_CASTS_BENCHMARK_TEST_VTABLE));
        // This flushed out a few bugs, so it serves as a regression test. It can also
        // be modified (made to run longer) to measure performance of casts.
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmLiftoffCastsBenchmarkTestVtable {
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmTurbofanCastsBenchmarkTestVtable {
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

pub unsafe fn run_wasm_global_init_referencing_global(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let from = tester.add_global(WASM_I32.to_value_type(), false, WasmInitExpr::new(42));
    let to = tester.add_global(WASM_I32.to_value_type(), false, WasmInitExpr::global_get(from as u32));
    let func = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::new(),
        initializer_list::of(&[EXPR_GLOBAL_GET as u8, to, EXPR_END as u8]),
    );
    tester.compile_module();
    tester.check_result(func as u32, 42);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffGlobalInitReferencingGlobalTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmLiftoffGlobalInitReferencingGlobalTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmLiftoffGlobalInitReferencingGlobalTest {
    pub unsafe fn test_body(&self) { run_wasm_global_init_referencing_global(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_GLOBAL_INIT_REFERENCING_GLOBAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_global_init_referencing_global_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_GLOBAL_INIT_REFERENCING_GLOBAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_GlobalInitReferencingGlobal".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1962)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1962), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1962), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmLiftoffGlobalInitReferencingGlobalTest>(TestFactoryImpl::<WasmGCTestRunWasmLiftoffGlobalInitReferencingGlobalTest>::new_wasm_gc_test_run_wasm_liftoff_global_init_referencing_global_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanGlobalInitReferencingGlobalTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmTurbofanGlobalInitReferencingGlobalTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmTurbofanGlobalInitReferencingGlobalTest {
    pub unsafe fn test_body(&self) { run_wasm_global_init_referencing_global(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_GLOBAL_INIT_REFERENCING_GLOBAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_global_init_referencing_global_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_GLOBAL_INIT_REFERENCING_GLOBAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_GlobalInitReferencingGlobal".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1962)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1962), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1962), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmTurbofanGlobalInitReferencingGlobalTest>(TestFactoryImpl::<WasmGCTestRunWasmTurbofanGlobalInitReferencingGlobalTest>::new_wasm_gc_test_run_wasm_turbofan_global_init_referencing_global_test())).0).release().cast())
    };
}

impl WasmGCTestRunWasmLiftoffGlobalInitReferencingGlobalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_LIFTOFF_GLOBAL_INIT_REFERENCING_GLOBAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl WasmGCTestRunWasmTurbofanGlobalInitReferencingGlobalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_TURBOFAN_GLOBAL_INIT_REFERENCING_GLOBAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmLiftoffGlobalInitReferencingGlobalTestVtable {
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmTurbofanGlobalInitReferencingGlobalTestVtable {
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

pub unsafe fn run_wasm_gc_tables(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    tester.builder().start_recursive_type_group();
    let super_struct_type = tester.define_struct(
        initializer_list::of(&[pair::<ValueType, bool>::with_u1_value_type_independent_value_type(WASM_I32, false)]),
        NO_SUPER_TYPE,
        false,
    );
    let super_struct = super_struct_type.ref_index();
    let sub_struct_type = tester.define_struct(
        initializer_list::of(&[
            pair::<ValueType, bool>::with_u1_value_type_independent_value_type(WASM_I32, false),
            pair::<ValueType, bool>::with_u1_value_type_independent_value_type(WASM_I32, true),
        ]),
        super_struct,
        false,
    );
    let sub_struct = sub_struct_type.ref_index();
    let super_sig = FunctionSig::build(
        tester.zone(),
        initializer_list::of(&[WASM_I32.to_value_type()]),
        initializer_list::of(&[ref_null(sub_struct_type)]),
    );
    let super_sig_type = tester.define_signature(super_sig, NO_SUPER_TYPE, false);
    let super_sig_index = super_sig_type.ref_index();
    let sub_sig = FunctionSig::build(
        tester.zone(),
        initializer_list::of(&[WASM_I32.to_value_type()]),
        initializer_list::of(&[ref_null(super_struct_type)]),
    );
    let sub_sig_type = tester.define_signature(sub_sig, super_sig_index, false);
    let sub_sig_index = sub_sig_type.ref_index();
    let unrelated_sig = tester.define_signature(sub_sig, super_sig_index, false);
    let unrelated_sig_index = unrelated_sig.ref_index();
    tester.builder().end_recursive_type_group();
    tester.define_table(ref_null(super_sig_type), 10, 10);
    let super_func = tester.define_function_module_type_index(
        super_sig_index,
        initializer_list::new(),
        initializer_list::of(&[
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
        ]),
    );
    let sub_func = tester.define_function_module_type_index(
        sub_sig_index,
        initializer_list::new(),
        initializer_list::of(&[
            EXPR_LOCAL_GET as u8,
            0,
            GC_PREFIX as u8,
            EXPR_STRUCT_GET as u8,
            to_byte_module_type_index(super_struct),
            0,
            EXPR_END as u8,
        ]),
    );
    let setup_func = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::new(),
        initializer_list::of(&[
            EXPR_I32_CONST as u8,
            (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_REF_NULL as u8,
            to_byte_module_type_index(super_sig_index),
            EXPR_TABLE_SET as u8,
            0,
            EXPR_I32_CONST as u8,
            (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_REF_FUNC as u8,
            super_func,
            EXPR_TABLE_SET as u8,
            0,
            EXPR_I32_CONST as u8,
            (2 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((2i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((2i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((2i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((2i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_REF_FUNC as u8,
            sub_func,
            /* -- */ EXPR_TABLE_SET as u8,
            0,
            EXPR_I32_CONST as u8,
            (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_END as u8,
        ]),
    );
    let super_struct_producer = tester.define_function(
        FunctionSig::build(tester.zone(), initializer_list::of(&[ref_(super_struct_type)]), initializer_list::new()),
        initializer_list::new(),
        initializer_list::of(&[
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
        ]),
    );
    let sub_struct_producer = tester.define_function(
        FunctionSig::build(tester.zone(), initializer_list::of(&[ref_(sub_struct_type)]), initializer_list::new()),
        initializer_list::new(),
        initializer_list::of(&[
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
        ]),
    );
    // Calling a null entry should trap.
    let call_null = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::new(),
        initializer_list::of(&[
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
        ]),
    );
    // Calling with a signature identical to the type of the table should work,
    // provided the entry has the same signature.
    let call_same_type = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::new(),
        initializer_list::of(&[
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
        ]),
    );
    // Calling with a signature that is a subtype of the type of the table should
    // work, provided the entry has the same signature.
    let call_subtype = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::new(),
        initializer_list::of(&[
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
        ]),
    );
    // Calling with a signature that is a subtype of the type of the table should
    // work, provided the entry has a subtype of the declared signature.
    let call_table_subtype_entry_subtype = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::new(),
        initializer_list::of(&[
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
        ]),
    );
    // Calling with a signature that is mismatched to that of the entry should
    // trap.
    let call_type_mismatch = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::new(),
        initializer_list::of(&[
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
        ]),
    );
    // Getting a table element and then calling it with call_ref should work.
    let table_get_and_call_ref = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::new(),
        initializer_list::of(&[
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
        ]),
    );
    // Only here so these functions count as "declared".
    tester.add_global(ref_null(super_sig_type), false, WasmInitExpr::ref_func_const(super_func as u32));
    tester.add_global(ref_null(sub_sig_type), false, WasmInitExpr::ref_func_const(sub_func as u32));
    tester.compile_module();
    tester.check_result(setup_func as u32, 0);
    tester.check_has_thrown(call_null as u32, Ptr::new(rt::EMPTY.as_ptr()));
    tester.check_result(call_same_type as u32, 18);
    tester.check_result(call_subtype as u32, -5);
    tester.check_result(call_table_subtype_entry_subtype as u32, 7);
    tester.check_has_thrown(call_type_mismatch as u32, Ptr::new(rt::EMPTY.as_ptr()));
    tester.check_result(table_get_and_call_ref as u32, 7);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffGCTablesTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmLiftoffGCTablesTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmLiftoffGCTablesTest {
    pub unsafe fn test_body(&self) { run_wasm_gc_tables(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_GC_TABLES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_gc_tables_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_GC_TABLES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_GCTables".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1976)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1976), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1976), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmLiftoffGCTablesTest>(TestFactoryImpl::<WasmGCTestRunWasmLiftoffGCTablesTest>::new_wasm_gc_test_run_wasm_liftoff_gc_tables_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanGCTablesTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmTurbofanGCTablesTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmTurbofanGCTablesTest {
    pub unsafe fn test_body(&self) { run_wasm_gc_tables(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_GC_TABLES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_gc_tables_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_GC_TABLES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_GCTables".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1976)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1976), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 1976), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmTurbofanGCTablesTest>(TestFactoryImpl::<WasmGCTestRunWasmTurbofanGCTablesTest>::new_wasm_gc_test_run_wasm_turbofan_gc_tables_test())).0).release().cast())
    };
}

impl WasmGCTestRunWasmLiftoffGCTablesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_LIFTOFF_GC_TABLES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl WasmGCTestRunWasmTurbofanGCTablesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_TURBOFAN_GC_TABLES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmLiftoffGCTablesTestVtable {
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmTurbofanGCTablesTestVtable {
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

pub unsafe fn run_wasm_js_access(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let type_ = tester.define_struct(
        initializer_list::of(&[pair::<ValueType, bool>::with_u1_value_type_independent_value_type(WASM_I32, true)]),
        NO_SUPER_TYPE,
        false,
    );
    let type_index = type_.ref_index();
    let mut ref_type = ref_(type_);
    let mut supertype_to_i: [ValueType; 2] = [WASM_I32.to_value_type(), WASM_STRUCT_REF.to_value_type()];
    let mut structref = WASM_STRUCT_REF.to_value_type();
    let mut sig_t_v = FunctionSig::new(1, 0, ref_type.p());
    let mut sig_super_v = FunctionSig::new(1, 0, structref.p());
    let mut sig_i_super = FunctionSig::new(1, 1, supertype_to_i.p().cast());
    tester.define_exported_function(
        c"typed_producer".p(),
        sig_t_v.p(),
        initializer_list::of(&[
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
        ]),
    );
    // Same code, different signature.
    tester.define_exported_function(
        c"untyped_producer".p(),
        sig_super_v.p(),
        initializer_list::of(&[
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
        ]),
    );
    tester.define_exported_function(
        c"consumer".p(),
        sig_i_super.p(),
        initializer_list::of(&[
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
        ]),
    );
    tester.compile_module();
    let isolate = tester.isolate();
    rt::object!(try_catch = TryCatch::construct(isolate.cast()));
    let mut t = rt::room!([Ptr<i8>; 2]);
    *t.p().cast::<Ptr<i8>>().m() = c"typed_producer".p();
    *t.p().cast::<Ptr<i8>>().add(1).m() = c"untyped_producer".p();
    let range = initializer_list::<Ptr<i8>>::of(t.p().raw());
    for producer in rt::values(range.begin(), range.end()) {
        let mut maybe_result = tester.call_exported_function(producer, Vector::new());
        if maybe_result.is_null() {
            {
                rt::temp!(t_2, Utf8Value);
                t_2.p().construct(isolate.cast(), Local::from_local(try_catch.message().get()));
                v8_fatal(c"Calling %s failed: %s".p(), rt::va!(producer, (*t_2.live()).deref_mut()))
            }
        }
        {
            let mut args: [DirectHandle<Object, Handle<Object>>; 1] = [maybe_result.to_handle_checked_2()];
            maybe_result = tester.call_exported_function(c"consumer".p(), vector_of_2(args.p()).to_vector());
        }
        if maybe_result.is_null() {
            {
                rt::temp!(t_2, Utf8Value);
                t_2.p().construct(isolate.cast(), Local::from_local(try_catch.message().get()));
                v8_fatal(c"Calling 'consumer' failed: %s".p(), rt::va!((*t_2.live()).deref_mut()))
            }
        }
        let result = maybe_result.to_handle_checked_2();
        check!(is_smi_object(result.deref_object()), c"IsSmi(*result)");
        check_eq!(
            42,
            cast::<Smi, Object, _, TaggedSmi>(result.deref_object()).value(),
            c"42 == Cast<Smi>(*result).value()"
        );
        // Calling {consumer} with any other object (e.g. the Smi we just got as
        // {result}) should trap.
        {
            let mut args: [DirectHandle<Object, Handle<Object>>; 1] = [result];
            maybe_result = tester.call_exported_function(c"consumer".p(), vector_of_2(args.p()).to_vector());
        }
        check!(maybe_result.is_null(), c"maybe_result.is_null()");
        check!(try_catch.has_caught(), c"try_catch.HasCaught()");
        try_catch.reset();
        isolate.clear_exception();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffJsAccessTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmLiftoffJsAccessTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmLiftoffJsAccessTest {
    pub unsafe fn test_body(&self) { run_wasm_js_access(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_JS_ACCESS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_js_access_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_JS_ACCESS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_JsAccess".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2086)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 2086), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 2086), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmLiftoffJsAccessTest>(TestFactoryImpl::<WasmGCTestRunWasmLiftoffJsAccessTest>::new_wasm_gc_test_run_wasm_liftoff_js_access_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanJsAccessTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmTurbofanJsAccessTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmTurbofanJsAccessTest {
    pub unsafe fn test_body(&self) { run_wasm_js_access(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_JS_ACCESS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_js_access_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_JS_ACCESS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_JsAccess".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2086)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 2086), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 2086), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmTurbofanJsAccessTest>(TestFactoryImpl::<WasmGCTestRunWasmTurbofanJsAccessTest>::new_wasm_gc_test_run_wasm_turbofan_js_access_test())).0).release().cast())
    };
}

impl WasmGCTestRunWasmLiftoffJsAccessTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_LIFTOFF_JS_ACCESS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl WasmGCTestRunWasmTurbofanJsAccessTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_TURBOFAN_JS_ACCESS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmLiftoffJsAccessTestVtable {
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmTurbofanJsAccessTestVtable {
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

pub unsafe fn run_wasm_wasm_any_convert_extern(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let null = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::new(),
        initializer_list::of(&[
            EXPR_REF_NULL as u8,
            to_byte_value_type_code(NO_EXTERN_CODE),
            GC_PREFIX as u8,
            EXPR_ANY_CONVERT_EXTERN as u8,
            EXPR_REF_IS_NULL as u8,
            EXPR_END as u8,
        ]),
    );
    tester.compile_module();
    tester.check_result(null as u32, 1);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffWasmAnyConvertExternTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmLiftoffWasmAnyConvertExternTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmLiftoffWasmAnyConvertExternTest {
    pub unsafe fn test_body(&self) { run_wasm_wasm_any_convert_extern(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_ANY_CONVERT_EXTERN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_wasm_any_convert_extern_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_ANY_CONVERT_EXTERN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_WasmAnyConvertExtern".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2148)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 2148), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 2148), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmLiftoffWasmAnyConvertExternTest>(TestFactoryImpl::<WasmGCTestRunWasmLiftoffWasmAnyConvertExternTest>::new_wasm_gc_test_run_wasm_liftoff_wasm_any_convert_extern_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanWasmAnyConvertExternTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmTurbofanWasmAnyConvertExternTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmTurbofanWasmAnyConvertExternTest {
    pub unsafe fn test_body(&self) { run_wasm_wasm_any_convert_extern(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_ANY_CONVERT_EXTERN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_wasm_any_convert_extern_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_ANY_CONVERT_EXTERN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_WasmAnyConvertExtern".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2148)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 2148), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 2148), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmTurbofanWasmAnyConvertExternTest>(TestFactoryImpl::<WasmGCTestRunWasmTurbofanWasmAnyConvertExternTest>::new_wasm_gc_test_run_wasm_turbofan_wasm_any_convert_extern_test())).0).release().cast())
    };
}

impl WasmGCTestRunWasmLiftoffWasmAnyConvertExternTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_ANY_CONVERT_EXTERN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl WasmGCTestRunWasmTurbofanWasmAnyConvertExternTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_ANY_CONVERT_EXTERN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmLiftoffWasmAnyConvertExternTestVtable {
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmTurbofanWasmAnyConvertExternTestVtable {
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

pub unsafe fn run_wasm_wasm_extern_convert_any(execution_tier: TestExecutionTier) {
    rt::object!(tester = WasmGCTester::construct(execution_tier));
    let null = tester.define_function(
        TestSignatures::i_v(),
        initializer_list::new(),
        initializer_list::of(&[
            EXPR_REF_NULL as u8,
            to_byte_value_type_code(NONE_CODE),
            GC_PREFIX as u8,
            EXPR_EXTERN_CONVERT_ANY as u8,
            EXPR_REF_IS_NULL as u8,
            EXPR_END as u8,
        ]),
    );
    tester.compile_module();
    tester.check_result(null as u32, 1);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmLiftoffWasmExternConvertAnyTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmLiftoffWasmExternConvertAnyTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmLiftoffWasmExternConvertAnyTest {
    pub unsafe fn test_body(&self) { run_wasm_wasm_extern_convert_any(test_execution_tier::LIFTOFF); }
}

pub static WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_EXTERN_CONVERT_ANY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_liftoff_wasm_extern_convert_any_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_EXTERN_CONVERT_ANY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_WasmExternConvertAny".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2161)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 2161), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 2161), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmLiftoffWasmExternConvertAnyTest>(TestFactoryImpl::<WasmGCTestRunWasmLiftoffWasmExternConvertAnyTest>::new_wasm_gc_test_run_wasm_liftoff_wasm_extern_convert_any_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTestRunWasmTurbofanWasmExternConvertAnyTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmGCTestRunWasmTurbofanWasmExternConvertAnyTest, base: WasmExecutionTestBase);

impl WasmGCTestRunWasmTurbofanWasmExternConvertAnyTest {
    pub unsafe fn test_body(&self) { run_wasm_wasm_extern_convert_any(test_execution_tier::TURBOFAN); }
}

pub static WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_EXTERN_CONVERT_ANY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_gc_test_run_wasm_turbofan_wasm_extern_convert_any_test_test_info() {
    *WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_EXTERN_CONVERT_ANY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_WasmExternConvertAny".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2161)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 2161), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/gc-unittest.cc".p(), 2161), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmGCTestRunWasmTurbofanWasmExternConvertAnyTest>(TestFactoryImpl::<WasmGCTestRunWasmTurbofanWasmExternConvertAnyTest>::new_wasm_gc_test_run_wasm_turbofan_wasm_extern_convert_any_test())).0).release().cast())
    };
}

impl WasmGCTestRunWasmLiftoffWasmExternConvertAnyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_LIFTOFF_WASM_EXTERN_CONVERT_ANY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl WasmGCTestRunWasmTurbofanWasmExternConvertAnyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_GC_TEST_RUN_WASM_TURBOFAN_WASM_EXTERN_CONVERT_ANY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmLiftoffWasmExternConvertAnyTestVtable {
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
    type_info: ptr::null(),
    slots: WasmGCTestRunWasmTurbofanWasmExternConvertAnyTestVtable {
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
