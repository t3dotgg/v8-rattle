// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/swiss-name-dictionary-csa-unittest.cc

use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_c3cd_8c3cd, make_unique_T_712, unique_ptr_12e4, unique_ptr_26b7, unique_ptr_2764, unique_ptr_3850,
    unique_ptr_4167, unique_ptr_4b01, unique_ptr_4b78, unique_ptr_4f63, unique_ptr_50d1, unique_ptr_5b22,
    unique_ptr_8733, unique_ptr_9068, unique_ptr_9189, unique_ptr_9e5d, unique_ptr_a67b, unique_ptr_b337,
    unique_ptr_c4e6, unique_ptr_cb99, unique_ptr_cea0, unique_ptr_e01c, unique_ptr_f91d,
};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__vector::vector::vector_string;
use crate::lib::source_location::source_location;
use crate::lib::string::basic_string;
use crate::lib::unordered_map::KeyCache;
use crate::src::base::logging::V8_Fatal;
use crate::src::builtins::builtins::Builtins;
use crate::src::builtins::copies::src::codegen::tnode::PhiMachineRepresentationOf_IntPtrT;
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::cpu_features::{AVX, CpuFeatures, SSSE3};
use crate::src::codegen::tnode::{Int32T, IntPtrT, TNode, Uint32T, Uint8T, Word32T};
use crate::src::common::globals::{JSParameterCount, allocation_type};
use crate::src::compiler::code_assembler::{CodeAssembler, CodeAssemblerLabel, TypedCodeAssemblerVariable, check_bounds};
use crate::src::copies::base::logging::CmpGTImpl_u32_u32;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, handle_Smi};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::code::Code;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball::{False, True, Undefined};
use crate::src::objects::property_details::PropertyDetails;
use crate::src::objects::smi::Smi;
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::tagged::ReadOnly;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::test_::common::code_assembler_tester::CodeAssemblerTester;
use crate::test_::shared::copies::src::base::logging::CmpEQImpl_Tagged_Smi_ref_Tagged_Object_ref;
use crate::test_::unittests::compiler::function_tester::FunctionTester;
use crate::test_::unittests::copies::lib::source_location::{
    __Cr_source_location___impl_value_0f93e, __Cr_source_location___impl_value_1093a,
    __Cr_source_location___impl_value_1df21, __Cr_source_location___impl_value_2bfc4,
    __Cr_source_location___impl_value_3bd40, __Cr_source_location___impl_value_462e9,
    __Cr_source_location___impl_value_7b3c1, __Cr_source_location___impl_value_7e6ed,
    __Cr_source_location___impl_value_8347d, __Cr_source_location___impl_value_8413b,
    __Cr_source_location___impl_value_8818f, __Cr_source_location___impl_value_953d6,
    __Cr_source_location___impl_value_c1424, __Cr_source_location___impl_value_c7a39,
    __Cr_source_location___impl_value_cdab7, __Cr_source_location___impl_value_d87fa,
    __Cr_source_location___impl_value_f835e,
};
use crate::test_::unittests::copies::src::codegen::tnode::PhiMachineRepresentationOf_SwissNameDictionary;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithNativeContext;
use crate::test_::unittests::objects::swiss_name_dictionary_shared_tests::SharedSwissTableTests;
use crate::test_::unittests::test_utils::{TestWithIsolate, WithContextMixin, WithInternalIsolateMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_TestWithNativeContext, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

// The non-SIMD SwissNameDictionary implementation requires 64 bit integer
// operations, which CSA/Torque don't offer on 32 bit platforms. Therefore, we
// cannot run the CSA version of the tests on 32 bit platforms. The only
// exception is IA32, where we can use SSE and don't need 64 bit integers.
// TODO(v8:11330) The Torque SIMD implementation is not specific to SSE (like
// the C++ one), but works on other platforms. It should be possible to create a
// workaround where on 32 bit, non-IA32 platforms we use the "portable", non-SSE
// implementation on the C++ side (which uses a group size of 8) and create a
// special version of the SIMD Torque implementation that works for group size 8
// instead of 16.

/// Executes tests by executing CSA/Torque versions of dictionary operations.
/// See RuntimeTestRunner for description of public functions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CSATestRunner {
    pub table: DirectHandle<SwissNameDictionary>,
    pub isolate_: *mut Isolate,
    /// Used to mirror all operations using C++ versions of all operations,
    /// yielding a reference to compare against.
    pub reference_: DirectHandle<SwissNameDictionary>,
    /// CSA functions execute the corresponding dictionary operation.
    pub find_entry_ft_: FunctionTester,
    pub get_data_ft_: FunctionTester,
    pub put_ft_: FunctionTester,
    pub delete_ft_: FunctionTester,
    pub add_ft_: FunctionTester,
    pub allocate_ft_: FunctionTester,
    pub get_counts_ft_: FunctionTester,
    pub copy_ft_: FunctionTester,
}

impl CSATestRunner {
    /// TODO(v8:11330): Remove once CSA implementation has a fallback for
    /// non-SSSE3/AVX configurations.
    #[inline]
    pub unsafe fn IsEnabled() -> bool {
        CpuFeatures::SupportedFeatures();
        CpuFeatures::IsSupported(AVX) || CpuFeatures::IsSupported(SSSE3)
    }

    /// Number of parameters of each of the tester functions above.
    /// (table, key)
    pub const kFindEntryParams: i32 = 2;

    /// (table, entry)
    pub const kGetDataParams: i32 = 2;

    /// (table, entry, value,  details)
    pub const kPutParams: i32 = 4;

    /// (table, entry)
    pub const kDeleteParams: i32 = 2;

    /// (table, key, value, details)
    pub const kAddParams: i32 = 4;

    /// (capacity)
    pub const kAllocateParams: i32 = 1;

    /// (table)
    pub const kGetCountsParams: i32 = 1;

    /// (table)
    pub const kCopyParams: i32 = 1;

    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, initial_capacity: u32, keys: *mut KeyCache) {
        (*this).table = DirectHandle::<SwissNameDictionary>::new();
        (*this).isolate_ = isolate;
        (*this).reference_ = DirectHandle::<SwissNameDictionary>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewSwissNameDictionaryWithCapacity_u32_AllocationType_54199(
                Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>,
                initial_capacity,
                allocation_type::kYoung,
            ),
        );
        FunctionTester::ctor_DirectHandle_Code(
            &raw mut (*this).find_entry_ft_,
            isolate,
            Self::create_find_entry(isolate),
            Self::kFindEntryParams,
        );
        FunctionTester::ctor_DirectHandle_Code(
            &raw mut (*this).get_data_ft_,
            isolate,
            Self::create_get_data(isolate),
            Self::kGetDataParams,
        );
        FunctionTester::ctor_DirectHandle_Code(
            &raw mut (*this).put_ft_,
            isolate,
            Self::create_put(isolate),
            Self::kPutParams,
        );
        FunctionTester::ctor_DirectHandle_Code(
            &raw mut (*this).delete_ft_,
            isolate,
            Self::create_delete(isolate),
            Self::kDeleteParams,
        );
        FunctionTester::ctor_DirectHandle_Code(
            &raw mut (*this).add_ft_,
            isolate,
            Self::create_add(isolate),
            Self::kAddParams,
        );
        FunctionTester::ctor_DirectHandle_Code(
            &raw mut (*this).allocate_ft_,
            isolate,
            Self::create_allocate(isolate),
            Self::kAllocateParams,
        );
        FunctionTester::ctor_DirectHandle_Code(
            &raw mut (*this).get_counts_ft_,
            isolate,
            Self::create_get_counts(isolate),
            Self::kGetCountsParams,
        );
        FunctionTester::ctor_DirectHandle_Code(
            &raw mut (*this).copy_ft_,
            isolate,
            Self::create_copy(isolate),
            Self::kCopyParams,
        );
        Self::Allocate(this, handle_Smi(Smi::FromInt(initial_capacity as i32), isolate));
    }

    pub unsafe fn Add(this: *mut Self, key: DirectHandle<Name>, value: DirectHandle<Object>, details: PropertyDetails) {
        let roots = ReadOnlyRoots::new_Isolate_ptr((*this).isolate_);
        (*this).reference_ = SwissNameDictionary::Add_Isolate_DirectHandle(
            (*this).isolate_,
            (*this).reference_,
            key,
            value,
            details,
            std::ptr::null_mut::<InternalIndex>(),
        );
        let details_smi = handle_Smi(details.AsSmi(), (*this).isolate_);
        let success =
            FunctionTester::CallChecked_Boolean_81e3(&raw mut (*this).add_ft_, (*this).table, key, value, details_smi);
        if success.internal_op_deref_const_6bcd5().base.base.op_eq::<1>(roots.false_value().base.base.base) {
            // |add_ft_| does not resize and indicates the need to do so by returning
            // false.
            let capacity =
                SwissNameDictionary::Capacity((*this).table.op_arrow().internal_op_arrow_const_e867b().op_arrow());
            let used_capacity =
                SwissNameDictionary::UsedCapacity((*this).table.op_arrow().internal_op_arrow_const_e867b().op_arrow());
            let _cmp =
                CmpGTImpl_u32_u32(used_capacity.wrapping_add(1), SwissNameDictionary::MaxUsableCapacity(capacity));
            rt::check!(_cmp, V8_Fatal, c"used_capacity + 1 > SwissNameDictionary::MaxUsableCapacity(capacity)");
            (*this).table = SwissNameDictionary::Add_Isolate_DirectHandle(
                (*this).isolate_,
                (*this).table,
                key,
                value,
                details,
                std::ptr::null_mut::<InternalIndex>(),
            );
        }
        Self::CheckAgainstReference(this);
    }

    pub unsafe fn Allocate(this: *mut Self, capacity: Handle<Smi>) {
        // We must handle |capacity| == 0 specially, because
        // AllocateSwissNameDictionary (just like AllocateNameDictionary) always
        // returns a non-zero sized table.
        if capacity.internal_op_deref_const_dc0a4().value() == 0 {
            (*this).table = DirectHandle::<SwissNameDictionary>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_empty_swiss_property_dictionary_71390(Isolate::factory(
                    (*this).isolate_,
                )
                    as *mut FactoryBase<Factory>),
            );
        } else {
            (*this).table = FunctionTester::compiler_CallChecked_T_51_7b0ed::<Smi, SwissNameDictionary>(
                &raw mut (*this).allocate_ft_,
                capacity,
            );
        }
        Self::CheckAgainstReference(this);
    }

    pub unsafe fn FindEntry(this: *mut Self, key: DirectHandle<Name>) -> InternalIndex {
        let index = FunctionTester::CallChecked_Smi_f92b(&raw mut (*this).find_entry_ft_, (*this).table, key)
            .internal_op_deref_const_d0b72();
        if index.value() == SwissNameDictionary::kNotFoundSentinel {
            InternalIndex::NotFound()
        } else {
            InternalIndex::new(index.value() as usize)
        }
    }

    pub unsafe fn GetData(this: *mut Self, entry: InternalIndex) -> DirectHandle<FixedArray> {
        FunctionTester::CallChecked_DirectHandle_SwissNameDictionary::<FixedArray>(
            &raw mut (*this).get_data_ft_,
            (*this).table,
            handle_Smi(Smi::FromInt(entry.as_int()), (*this).isolate_),
        )
    }

    pub unsafe fn CheckCounts(
        this: *mut Self,
        mut capacity: __Cr_optional_15d95<u32>,
        mut elements: __Cr_optional_15d95<u32>,
        mut deleted: __Cr_optional_15d95<u32>,
    ) {
        let counts = FunctionTester::compiler_CallChecked_T_51_141d3::<SwissNameDictionary, FixedArray>(
            &raw mut (*this).get_counts_ft_,
            (*this).table,
        );
        if capacity.base.base.base.base.base.__Cr_has_value_const_bef97() {
            let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Object_ref(
                Smi::FromInt(*__Cr_optional_15d95::<u32>::__Cr_value_f7c19(&raw mut capacity) as i32),
                <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                    counts.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase<FixedArray, Object>,
                    0,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"Smi::FromInt(capacity.value()) == counts->get(0)");
        }
        if elements.base.base.base.base.base.__Cr_has_value_const_bef97() {
            let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Object_ref(
                Smi::FromInt(*__Cr_optional_15d95::<u32>::__Cr_value_f7c19(&raw mut elements) as i32),
                <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                    counts.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase<FixedArray, Object>,
                    1,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"Smi::FromInt(elements.value()) == counts->get(1)");
        }
        if deleted.base.base.base.base.base.__Cr_has_value_const_bef97() {
            let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Object_ref(
                Smi::FromInt(*__Cr_optional_15d95::<u32>::__Cr_value_f7c19(&raw mut deleted) as i32),
                <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                    counts.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase<FixedArray, Object>,
                    2,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"Smi::FromInt(deleted.value()) == counts->get(2)");
        }
        Self::CheckAgainstReference(this);
    }

    pub unsafe fn CheckEnumerationOrder(this: *mut Self, expected_keys: *const vector_string) {
        // Not implemented in CSA. Making this a no-op (rather than forbidding
        // executing CSA tests with this operation) because CheckEnumerationOrder is
        // also used by some tests whose main goal is not to test the enumeration
        // order.
    }

    pub unsafe fn Put(
        this: *mut Self,
        entry: InternalIndex,
        new_value: DirectHandle<Object>,
        new_details: PropertyDetails,
    ) {
        SwissNameDictionary::ValueAtPut_InternalIndex(
            (*this).reference_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            entry,
            new_value.internal_op_deref_const_1a7e3(),
        );
        SwissNameDictionary::DetailsAtPut_InternalIndex(
            (*this).reference_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            entry,
            new_details,
        );
        let entry_smi = handle_Smi(Smi::FromInt(entry.as_int()), (*this).isolate_);
        let details_smi = handle_Smi(new_details.AsSmi(), (*this).isolate_);
        FunctionTester::Call_90ba(&raw mut (*this).put_ft_, (*this).table, entry_smi, new_value, details_smi);
        Self::CheckAgainstReference(this);
    }

    pub unsafe fn Delete(this: *mut Self, entry: InternalIndex) {
        (*this).reference_ = SwissNameDictionary::DeleteEntry_DirectHandle((*this).isolate_, (*this).reference_, entry);
        let entry_smi = handle_Smi(Smi::FromInt(entry.as_int()), (*this).isolate_);
        (*this).table = FunctionTester::CallChecked_DirectHandle_SwissNameDictionary::<SwissNameDictionary>(
            &raw mut (*this).delete_ft_,
            (*this).table,
            entry_smi,
        );
        Self::CheckAgainstReference(this);
    }

    pub unsafe fn RehashInplace(this: *mut Self) {
        // There's no CSA version of this. Use IsRuntimeTest to ensure that we only
        // run a test using this if it's a runtime test.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn Shrink(this: *mut Self) {
        // There's no CSA version of this. Use IsRuntimeTest to ensure that we only
        // run a test using this if it's a runtime test.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn CheckCopy(this: *mut Self) {
        let copy = FunctionTester::compiler_CallChecked_T_51_141d3::<SwissNameDictionary, SwissNameDictionary>(
            &raw mut (*this).copy_ft_,
            (*this).table,
        );
        rt::check!(
            SwissNameDictionary::EqualsForTesting(
                (*this).table.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                copy.internal_op_deref_const_6bcd5()
            ),
            V8_Fatal,
            c"table->EqualsForTesting(*copy)"
        );
    }

    pub unsafe fn VerifyHeap(this: *mut Self) {}

    pub unsafe fn PrintTable(this: *mut Self) {}

    pub unsafe fn create_find_entry(isolate: *mut Isolate) -> DirectHandle<Code> {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !Self::IsEnabled() {
            return DirectHandle::<Code>::internal_new_T_674_f08ef(Builtins::code_handle(
                Isolate::builtins(isolate),
                builtin::Illegal,
            ));
        }
        // (table, key)
        const { assert!(Self::kFindEntryParams == 2) };
        rt::local!(asm_tester, CodeAssemblerTester);
        CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(Self::kFindEntryParams), c"test".as_ptr());
        let _asm_tester = rt::guard(asm_tester);
        rt::local!(m, CodeStubAssembler);
        CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
        let _m = rt::guard(m);
        {
            let table = CodeAssembler::Parameter_SwissNameDictionary(
                m as *mut CodeAssembler,
                1,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7e6ed.p() }),
            );
            let key = CodeAssembler::Parameter_Name(
                m as *mut CodeAssembler,
                2,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3bd40.p() }),
            );
            rt::local!(done, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(done, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
            let _done = rt::guard(done);
            rt::local!(entry_var, TypedCodeAssemblerVariable<IntPtrT>);
            TypedCodeAssemblerVariable::<IntPtrT>::ctor_T::<{ PhiMachineRepresentationOf_IntPtrT }>(
                entry_var,
                CodeAssembler::IntPtrConstant(m as *mut CodeAssembler, SwissNameDictionary::kNotFoundSentinel as isize),
                m as *mut CodeAssembler,
            );
            let _entry_var = rt::guard(entry_var);
            // |entry_var| defaults to |kNotFoundSentinel| meaning that  one label
            // suffices.
            CodeStubAssembler::SwissNameDictionaryFindEntry(m, table, key, done, entry_var, done);
            CodeStubAssembler::Bind(m, done);
            CodeAssembler::Return_TNode_Object(
                m as *mut CodeAssembler,
                TNode::<Object>::new_T::<Smi>(CodeStubAssembler::SmiFromIntPtr(
                    m,
                    TypedCodeAssemblerVariable::<IntPtrT>::value(entry_var),
                )),
            );
        }
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCodeCloseAndEscape(asm_tester))
    }

    /// Used to create the FunctionTesters above.
    pub unsafe fn create_get_data(isolate: *mut Isolate) -> DirectHandle<Code> {
        // (table, entry)
        const { assert!(Self::kGetDataParams == 2) };
        rt::local!(asm_tester, CodeAssemblerTester);
        CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(Self::kGetDataParams), c"test".as_ptr());
        let _asm_tester = rt::guard(asm_tester);
        rt::local!(m, CodeStubAssembler);
        CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
        let _m = rt::guard(m);
        let table = CodeAssembler::Parameter_SwissNameDictionary(
            m as *mut CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7b3c1.p() }),
        );
        let entry = CodeStubAssembler::SmiToIntPtr(
            m,
            CodeAssembler::Parameter_Smi(
                m as *mut CodeAssembler,
                2,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8413b.p() }),
            ),
        );
        let data =
            CodeStubAssembler::AllocateZeroedFixedArray(m, CodeAssembler::IntPtrConstant(m as *mut CodeAssembler, 3));
        let key = TNode::<Object>::new_T::<Name>(CodeStubAssembler::LoadSwissNameDictionaryKey(m, table, entry));
        let value = CodeStubAssembler::LoadValueByKeyIndex_SwissNameDictionary(m, table, entry);
        let details = CodeStubAssembler::SmiFromUint32(
            m,
            CodeStubAssembler::LoadDetailsByKeyIndex_SwissNameDictionary(m, table, entry),
        );
        CodeStubAssembler::StoreFixedArrayElement_TNode_Object(
            m,
            data,
            0,
            key,
            UPDATE_WRITE_BARRIER,
            check_bounds::kAlways,
        );
        CodeStubAssembler::StoreFixedArrayElement_TNode_Object(
            m,
            data,
            1,
            value,
            UPDATE_WRITE_BARRIER,
            check_bounds::kAlways,
        );
        CodeStubAssembler::StoreFixedArrayElement(m, data, 2, details, check_bounds::kAlways);
        CodeAssembler::Return_TNode_Object(m as *mut CodeAssembler, TNode::<Object>::new_T::<FixedArray>(data));
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCodeCloseAndEscape(asm_tester))
    }

    pub unsafe fn create_put(isolate: *mut Isolate) -> DirectHandle<Code> {
        // (table, entry, value, details)
        const { assert!(Self::kPutParams == 4) };
        rt::local!(asm_tester, CodeAssemblerTester);
        CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(Self::kPutParams), c"test".as_ptr());
        let _asm_tester = rt::guard(asm_tester);
        rt::local!(m, CodeStubAssembler);
        CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
        let _m = rt::guard(m);
        let table = CodeAssembler::Parameter_SwissNameDictionary(
            m as *mut CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1df21.p() }),
        );
        let entry = CodeAssembler::Parameter_Smi(
            m as *mut CodeAssembler,
            2,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8818f.p() }),
        );
        let value = CodeAssembler::Parameter_Object(
            m as *mut CodeAssembler,
            3,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1093a.p() }),
        );
        let details = CodeAssembler::Parameter_Smi(
            m as *mut CodeAssembler,
            4,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f835e.p() }),
        );
        let entry_intptr = CodeStubAssembler::SmiToIntPtr(m, entry);
        CodeStubAssembler::StoreValueByKeyIndex_SwissNameDictionary(
            m,
            table,
            entry_intptr,
            value,
            UPDATE_WRITE_BARRIER,
        );
        CodeStubAssembler::StoreDetailsByKeyIndex_SwissNameDictionary(m, table, entry_intptr, details);
        CodeAssembler::Return_TNode_Object(
            m as *mut CodeAssembler,
            TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(m)),
        );
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCodeCloseAndEscape(asm_tester))
    }

    pub unsafe fn create_delete(isolate: *mut Isolate) -> DirectHandle<Code> {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !Self::IsEnabled() {
            return DirectHandle::<Code>::internal_new_T_674_f08ef(Builtins::code_handle(
                Isolate::builtins(isolate),
                builtin::Illegal,
            ));
        }
        // (table, entry)
        const { assert!(Self::kDeleteParams == 2) };
        rt::local!(asm_tester, CodeAssemblerTester);
        CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(Self::kDeleteParams), c"test".as_ptr());
        let _asm_tester = rt::guard(asm_tester);
        rt::local!(m, CodeStubAssembler);
        CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
        let _m = rt::guard(m);
        {
            let table = CodeAssembler::Parameter_SwissNameDictionary(
                m as *mut CodeAssembler,
                1,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c7a39.p() }),
            );
            let entry = CodeStubAssembler::SmiToIntPtr(
                m,
                CodeAssembler::Parameter_Smi(
                    m as *mut CodeAssembler,
                    2,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2bfc4.p() }),
                ),
            );
            rt::local!(shrunk_table_var, TypedCodeAssemblerVariable<SwissNameDictionary>);
            TypedCodeAssemblerVariable::<SwissNameDictionary>::ctor_T::<
                { PhiMachineRepresentationOf_SwissNameDictionary },
            >(shrunk_table_var, table, m as *mut CodeAssembler);
            let _shrunk_table_var = rt::guard(shrunk_table_var);
            rt::local!(done, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(done, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
            let _done = rt::guard(done);
            TorqueGeneratedExportedMacrosAssembler::SwissNameDictionaryDelete(
                &raw mut (*m).base_TorqueGeneratedExportedMacrosAssembler,
                table,
                entry,
                done,
                shrunk_table_var,
            );
            CodeAssembler::Goto(m as *mut CodeAssembler, done);
            CodeStubAssembler::Bind(m, done);
            CodeAssembler::Return_TNode_Object(
                m as *mut CodeAssembler,
                TNode::<Object>::new_T::<SwissNameDictionary>(
                    TypedCodeAssemblerVariable::<SwissNameDictionary>::value(shrunk_table_var),
                ),
            );
        }
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCodeCloseAndEscape(asm_tester))
    }

    pub unsafe fn create_add(isolate: *mut Isolate) -> DirectHandle<Code> {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !Self::IsEnabled() {
            return DirectHandle::<Code>::internal_new_T_674_f08ef(Builtins::code_handle(
                Isolate::builtins(isolate),
                builtin::Illegal,
            ));
        }
        // (table, key, value, details)
        const { assert!(Self::kAddParams == 4) };
        rt::local!(asm_tester, CodeAssemblerTester);
        CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(Self::kAddParams), c"test".as_ptr());
        let _asm_tester = rt::guard(asm_tester);
        rt::local!(m, CodeStubAssembler);
        CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
        let _m = rt::guard(m);
        {
            let table = CodeAssembler::Parameter_SwissNameDictionary(
                m as *mut CodeAssembler,
                1,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_cdab7.p() }),
            );
            let key = CodeAssembler::Parameter_Name(
                m as *mut CodeAssembler,
                2,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_462e9.p() }),
            );
            let value = CodeAssembler::Parameter_Object(
                m as *mut CodeAssembler,
                3,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8347d.p() }),
            );
            let details = CodeAssembler::Parameter_Smi(
                m as *mut CodeAssembler,
                4,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d87fa.p() }),
            );
            rt::local!(needs_resize, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(needs_resize, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
            let _needs_resize = rt::guard(needs_resize);
            let d32 = CodeStubAssembler::SmiToInt32(m, details);
            let d = CodeAssembler::UncheckedCast::<Int32T, Uint8T>(m as *mut CodeAssembler, d32);
            CodeStubAssembler::SwissNameDictionaryAdd(m, table, key, value, d, needs_resize);
            CodeAssembler::Return_TNode_Object(
                m as *mut CodeAssembler,
                TNode::<Object>::new_T::<ReadOnly<True>>(CodeStubAssembler::TrueConstant(m)),
            );
            CodeStubAssembler::Bind(m, needs_resize);
            CodeAssembler::Return_TNode_Object(
                m as *mut CodeAssembler,
                TNode::<Object>::new_T::<ReadOnly<False>>(CodeStubAssembler::FalseConstant(m)),
            );
        }
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCodeCloseAndEscape(asm_tester))
    }

    pub unsafe fn create_allocate(isolate: *mut Isolate) -> DirectHandle<Code> {
        // (capacity)
        const { assert!(Self::kAllocateParams == 1) };
        rt::local!(asm_tester, CodeAssemblerTester);
        CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(Self::kAllocateParams), c"test".as_ptr());
        let _asm_tester = rt::guard(asm_tester);
        rt::local!(m, CodeStubAssembler);
        CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
        let _m = rt::guard(m);
        let capacity = CodeStubAssembler::SmiToIntPtr(
            m,
            CodeAssembler::Parameter_Smi(
                m as *mut CodeAssembler,
                1,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_953d6.p() }),
            ),
        );
        let table = CodeStubAssembler::AllocateSwissNameDictionaryWithCapacity(m, capacity);
        CodeAssembler::Return_TNode_Object(
            m as *mut CodeAssembler,
            TNode::<Object>::new_T::<SwissNameDictionary>(table),
        );
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCodeCloseAndEscape(asm_tester))
    }

    pub unsafe fn create_get_counts(isolate: *mut Isolate) -> DirectHandle<Code> {
        // (table)
        const { assert!(Self::kGetCountsParams == 1) };
        rt::local!(asm_tester, CodeAssemblerTester);
        CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(Self::kGetCountsParams), c"test".as_ptr());
        let _asm_tester = rt::guard(asm_tester);
        rt::local!(m, CodeStubAssembler);
        CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
        let _m = rt::guard(m);
        let table = CodeAssembler::Parameter_SwissNameDictionary(
            m as *mut CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0f93e.p() }),
        );
        let capacity = CodeAssembler::ChangeInt32ToIntPtr(
            m as *mut CodeAssembler,
            TNode::<Word32T>::new_T::<Uint32T>(
                TorqueGeneratedExportedMacrosAssembler::LoadSwissNameDictionaryCapacity(
                    &raw mut (*m).base_TorqueGeneratedExportedMacrosAssembler,
                    table,
                ),
            ),
        );
        let elements = CodeStubAssembler::LoadSwissNameDictionaryNumberOfElements(m, table, capacity);
        let deleted = CodeStubAssembler::LoadSwissNameDictionaryNumberOfDeletedElements(m, table, capacity);
        let mut results =
            CodeStubAssembler::AllocateZeroedFixedArray(m, CodeAssembler::IntPtrConstant(m as *mut CodeAssembler, 3));
        let check_and_add = CSATestRunner_create_get_counts_Lambda { m, results: &raw mut results };
        CSATestRunner_create_get_counts_Lambda::call(&raw const check_and_add, capacity, 0);
        CSATestRunner_create_get_counts_Lambda::call(&raw const check_and_add, elements, 1);
        CSATestRunner_create_get_counts_Lambda::call(&raw const check_and_add, deleted, 2);
        CodeAssembler::Return_TNode_Object(m as *mut CodeAssembler, TNode::<Object>::new_T::<FixedArray>(results));
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCodeCloseAndEscape(asm_tester))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CSATestRunner_create_get_counts_Lambda {
    pub m: *mut CodeStubAssembler,
    pub results: *mut TNode<FixedArray>,
}

impl CSATestRunner_create_get_counts_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, value: TNode<IntPtrT>, array_index: i32) {
        let smi = CodeStubAssembler::SmiFromIntPtr((*this).m, value);
        CodeStubAssembler::StoreFixedArrayElement((*this).m, *(*this).results, array_index, smi, check_bounds::kAlways);
    }
}

impl CSATestRunner {
    pub unsafe fn create_copy(isolate: *mut Isolate) -> DirectHandle<Code> {
        // (table)
        const { assert!(Self::kCopyParams == 1) };
        rt::local!(asm_tester, CodeAssemblerTester);
        CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(Self::kCopyParams), c"test".as_ptr());
        let _asm_tester = rt::guard(asm_tester);
        rt::local!(m, CodeStubAssembler);
        CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
        let _m = rt::guard(m);
        let table = CodeAssembler::Parameter_SwissNameDictionary(
            m as *mut CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c1424.p() }),
        );
        CodeAssembler::Return_TNode_Object(
            m as *mut CodeAssembler,
            TNode::<Object>::new_T::<SwissNameDictionary>(CodeStubAssembler::CopySwissNameDictionary(m, table)),
        );
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCodeCloseAndEscape(asm_tester))
    }

    pub unsafe fn CheckAgainstReference(this: *mut Self) {
        rt::check!(
            SwissNameDictionary::EqualsForTesting(
                (*this).table.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                (*this).reference_.internal_op_deref_const_6bcd5()
            ),
            V8_Fatal,
            c"table->EqualsForTesting(*reference_)"
        );
    }
}

/// Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
/// they were defined in this file, using the CSATestRunner. See comments in
/// swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
/// for details.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_AddAtBoundaries_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_AddAtBoundaries_Test_vtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryCSATest_AddAtBoundaries_Test),
    pub delete: unsafe fn(*mut SwissNameDictionaryCSATest_AddAtBoundaries_Test),
    pub SetUp: unsafe fn(*mut SwissNameDictionaryCSATest_AddAtBoundaries_Test),
    pub TearDown: unsafe fn(*mut SwissNameDictionaryCSATest_AddAtBoundaries_Test),
    pub TestBody: unsafe fn(*mut SwissNameDictionaryCSATest_AddAtBoundaries_Test),
    pub Setup:
        unsafe fn(*mut SwissNameDictionaryCSATest_AddAtBoundaries_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissNameDictionaryCSATest_AddAtBoundaries_Test_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryCSATest_AddAtBoundaries_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryCSATest_AddAtBoundaries_Test_vtable {
        destroy: SwissNameDictionaryCSATest_AddAtBoundaries_Test::dtor,
        delete: |p0| unsafe {
            SwissNameDictionaryCSATest_AddAtBoundaries_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SwissNameDictionaryCSATest_AddAtBoundaries_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissNameDictionaryCSATest_AddAtBoundaries_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryCSATest_AddAtBoundaries_Test_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_swiss_hash_table_TestAddAtBoundaries_Isolate_ptr_57319(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
    }
}

pub static SwissNameDictionaryCSATest_AddAtBoundaries_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryCSATest_AddAtBoundaries_Test_test_info_() {
    *SwissNameDictionaryCSATest_AddAtBoundaries_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4167);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AddAtBoundaries".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    481,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            unique_ptr_4167::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SwissNameDictionaryCSATest_AddAtBoundaries_Test>>(
                    TestFactoryImpl::<SwissNameDictionaryCSATest_AddAtBoundaries_Test>::internal_new_8b977(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryCSATest_AddAtBoundaries_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_Allocation_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_Allocation_Test_vtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryCSATest_Allocation_Test),
    pub delete: unsafe fn(*mut SwissNameDictionaryCSATest_Allocation_Test),
    pub SetUp: unsafe fn(*mut SwissNameDictionaryCSATest_Allocation_Test),
    pub TearDown: unsafe fn(*mut SwissNameDictionaryCSATest_Allocation_Test),
    pub TestBody: unsafe fn(*mut SwissNameDictionaryCSATest_Allocation_Test),
    pub Setup: unsafe fn(*mut SwissNameDictionaryCSATest_Allocation_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissNameDictionaryCSATest_Allocation_Test_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryCSATest_Allocation_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryCSATest_Allocation_Test_vtable {
        destroy: SwissNameDictionaryCSATest_Allocation_Test::dtor,
        delete: |p0| unsafe {
            SwissNameDictionaryCSATest_Allocation_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SwissNameDictionaryCSATest_Allocation_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissNameDictionaryCSATest_Allocation_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryCSATest_Allocation_Test_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_swiss_hash_table_TestAllocation_Isolate_ptr_0f5bd(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
    }
}

pub static SwissNameDictionaryCSATest_Allocation_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryCSATest_Allocation_Test_test_info_() {
    *SwissNameDictionaryCSATest_Allocation_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cea0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Allocation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    481,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            unique_ptr_cea0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SwissNameDictionaryCSATest_Allocation_Test>>(
                    TestFactoryImpl::<SwissNameDictionaryCSATest_Allocation_Test>::internal_new_a02e4(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryCSATest_Allocation_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_AtFullCapacity_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_AtFullCapacity_Test_vtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryCSATest_AtFullCapacity_Test),
    pub delete: unsafe fn(*mut SwissNameDictionaryCSATest_AtFullCapacity_Test),
    pub SetUp: unsafe fn(*mut SwissNameDictionaryCSATest_AtFullCapacity_Test),
    pub TearDown: unsafe fn(*mut SwissNameDictionaryCSATest_AtFullCapacity_Test),
    pub TestBody: unsafe fn(*mut SwissNameDictionaryCSATest_AtFullCapacity_Test),
    pub Setup:
        unsafe fn(*mut SwissNameDictionaryCSATest_AtFullCapacity_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissNameDictionaryCSATest_AtFullCapacity_Test_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryCSATest_AtFullCapacity_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryCSATest_AtFullCapacity_Test_vtable {
        destroy: SwissNameDictionaryCSATest_AtFullCapacity_Test::dtor,
        delete: |p0| unsafe {
            SwissNameDictionaryCSATest_AtFullCapacity_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SwissNameDictionaryCSATest_AtFullCapacity_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissNameDictionaryCSATest_AtFullCapacity_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryCSATest_AtFullCapacity_Test_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_swiss_hash_table_TestAtFullCapacity_Isolate_ptr_1185d(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
    }
}

pub static SwissNameDictionaryCSATest_AtFullCapacity_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryCSATest_AtFullCapacity_Test_test_info_() {
    *SwissNameDictionaryCSATest_AtFullCapacity_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a67b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AtFullCapacity".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    481,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            unique_ptr_a67b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SwissNameDictionaryCSATest_AtFullCapacity_Test>>(
                    TestFactoryImpl::<SwissNameDictionaryCSATest_AtFullCapacity_Test>::internal_new_2cd2f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryCSATest_AtFullCapacity_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_BeyondInitialGroup_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_BeyondInitialGroup_Test_vtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryCSATest_BeyondInitialGroup_Test),
    pub delete: unsafe fn(*mut SwissNameDictionaryCSATest_BeyondInitialGroup_Test),
    pub SetUp: unsafe fn(*mut SwissNameDictionaryCSATest_BeyondInitialGroup_Test),
    pub TearDown: unsafe fn(*mut SwissNameDictionaryCSATest_BeyondInitialGroup_Test),
    pub TestBody: unsafe fn(*mut SwissNameDictionaryCSATest_BeyondInitialGroup_Test),
    pub Setup:
        unsafe fn(*mut SwissNameDictionaryCSATest_BeyondInitialGroup_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissNameDictionaryCSATest_BeyondInitialGroup_Test_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryCSATest_BeyondInitialGroup_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryCSATest_BeyondInitialGroup_Test_vtable {
        destroy: SwissNameDictionaryCSATest_BeyondInitialGroup_Test::dtor,
        delete: |p0| unsafe {
            SwissNameDictionaryCSATest_BeyondInitialGroup_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SwissNameDictionaryCSATest_BeyondInitialGroup_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissNameDictionaryCSATest_BeyondInitialGroup_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryCSATest_BeyondInitialGroup_Test_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_swiss_hash_table_TestBeyondInitialGroup_Isolate_ptr_221ff(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
    }
}

pub static SwissNameDictionaryCSATest_BeyondInitialGroup_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryCSATest_BeyondInitialGroup_Test_test_info_() {
    *SwissNameDictionaryCSATest_BeyondInitialGroup_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cb99);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BeyondInitialGroup".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    481,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            unique_ptr_cb99::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SwissNameDictionaryCSATest_BeyondInitialGroup_Test>>(
                    TestFactoryImpl::<SwissNameDictionaryCSATest_BeyondInitialGroup_Test>::internal_new_34aee(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryCSATest_BeyondInitialGroup_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_Copy_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_Copy_Test_vtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryCSATest_Copy_Test),
    pub delete: unsafe fn(*mut SwissNameDictionaryCSATest_Copy_Test),
    pub SetUp: unsafe fn(*mut SwissNameDictionaryCSATest_Copy_Test),
    pub TearDown: unsafe fn(*mut SwissNameDictionaryCSATest_Copy_Test),
    pub TestBody: unsafe fn(*mut SwissNameDictionaryCSATest_Copy_Test),
    pub Setup: unsafe fn(*mut SwissNameDictionaryCSATest_Copy_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissNameDictionaryCSATest_Copy_Test_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryCSATest_Copy_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryCSATest_Copy_Test_vtable {
        destroy: SwissNameDictionaryCSATest_Copy_Test::dtor,
        delete: |p0| unsafe {
            SwissNameDictionaryCSATest_Copy_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SwissNameDictionaryCSATest_Copy_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissNameDictionaryCSATest_Copy_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryCSATest_Copy_Test_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_swiss_hash_table_TestCopy_Isolate_ptr_71beb(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
    }
}

pub static SwissNameDictionaryCSATest_Copy_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryCSATest_Copy_Test_test_info_() {
    *SwissNameDictionaryCSATest_Copy_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9e5d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Copy".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    481,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            unique_ptr_9e5d::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<SwissNameDictionaryCSATest_Copy_Test>>(TestFactoryImpl::<
                        SwissNameDictionaryCSATest_Copy_Test,
                    >::internal_new_7fca2(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryCSATest_Copy_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_DeleteAtBoundaries_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_DeleteAtBoundaries_Test_vtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryCSATest_DeleteAtBoundaries_Test),
    pub delete: unsafe fn(*mut SwissNameDictionaryCSATest_DeleteAtBoundaries_Test),
    pub SetUp: unsafe fn(*mut SwissNameDictionaryCSATest_DeleteAtBoundaries_Test),
    pub TearDown: unsafe fn(*mut SwissNameDictionaryCSATest_DeleteAtBoundaries_Test),
    pub TestBody: unsafe fn(*mut SwissNameDictionaryCSATest_DeleteAtBoundaries_Test),
    pub Setup:
        unsafe fn(*mut SwissNameDictionaryCSATest_DeleteAtBoundaries_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissNameDictionaryCSATest_DeleteAtBoundaries_Test_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryCSATest_DeleteAtBoundaries_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryCSATest_DeleteAtBoundaries_Test_vtable {
        destroy: SwissNameDictionaryCSATest_DeleteAtBoundaries_Test::dtor,
        delete: |p0| unsafe {
            SwissNameDictionaryCSATest_DeleteAtBoundaries_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SwissNameDictionaryCSATest_DeleteAtBoundaries_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissNameDictionaryCSATest_DeleteAtBoundaries_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryCSATest_DeleteAtBoundaries_Test_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_swiss_hash_table_TestDeleteAtBoundaries_Isolate_ptr_0693a(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
    }
}

pub static SwissNameDictionaryCSATest_DeleteAtBoundaries_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryCSATest_DeleteAtBoundaries_Test_test_info_() {
    *SwissNameDictionaryCSATest_DeleteAtBoundaries_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_c3cd_8c3cd);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeleteAtBoundaries".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    481,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            __Cr_unique_ptr_c3cd_8c3cd::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SwissNameDictionaryCSATest_DeleteAtBoundaries_Test>>(
                    TestFactoryImpl::<SwissNameDictionaryCSATest_DeleteAtBoundaries_Test>::internal_new_e7e25(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryCSATest_DeleteAtBoundaries_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_Empty_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_Empty_Test_vtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryCSATest_Empty_Test),
    pub delete: unsafe fn(*mut SwissNameDictionaryCSATest_Empty_Test),
    pub SetUp: unsafe fn(*mut SwissNameDictionaryCSATest_Empty_Test),
    pub TearDown: unsafe fn(*mut SwissNameDictionaryCSATest_Empty_Test),
    pub TestBody: unsafe fn(*mut SwissNameDictionaryCSATest_Empty_Test),
    pub Setup: unsafe fn(*mut SwissNameDictionaryCSATest_Empty_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissNameDictionaryCSATest_Empty_Test_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryCSATest_Empty_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryCSATest_Empty_Test_vtable {
        destroy: SwissNameDictionaryCSATest_Empty_Test::dtor,
        delete: |p0| unsafe {
            SwissNameDictionaryCSATest_Empty_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SwissNameDictionaryCSATest_Empty_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissNameDictionaryCSATest_Empty_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryCSATest_Empty_Test_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_swiss_hash_table_TestEmpty_Isolate_ptr_5dfb6(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
    }
}

pub static SwissNameDictionaryCSATest_Empty_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryCSATest_Empty_Test_test_info_() {
    *SwissNameDictionaryCSATest_Empty_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8733);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Empty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    481,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            unique_ptr_8733::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<SwissNameDictionaryCSATest_Empty_Test>>(TestFactoryImpl::<
                        SwissNameDictionaryCSATest_Empty_Test,
                    >::internal_new_855f5(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryCSATest_Empty_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_EnumerationOrder_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_EnumerationOrder_Test_vtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryCSATest_EnumerationOrder_Test),
    pub delete: unsafe fn(*mut SwissNameDictionaryCSATest_EnumerationOrder_Test),
    pub SetUp: unsafe fn(*mut SwissNameDictionaryCSATest_EnumerationOrder_Test),
    pub TearDown: unsafe fn(*mut SwissNameDictionaryCSATest_EnumerationOrder_Test),
    pub TestBody: unsafe fn(*mut SwissNameDictionaryCSATest_EnumerationOrder_Test),
    pub Setup:
        unsafe fn(*mut SwissNameDictionaryCSATest_EnumerationOrder_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissNameDictionaryCSATest_EnumerationOrder_Test_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryCSATest_EnumerationOrder_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryCSATest_EnumerationOrder_Test_vtable {
        destroy: SwissNameDictionaryCSATest_EnumerationOrder_Test::dtor,
        delete: |p0| unsafe {
            SwissNameDictionaryCSATest_EnumerationOrder_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SwissNameDictionaryCSATest_EnumerationOrder_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissNameDictionaryCSATest_EnumerationOrder_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryCSATest_EnumerationOrder_Test_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_swiss_hash_table_TestEnumerationOrder_Isolate_ptr_341a6(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
    }
}

pub static SwissNameDictionaryCSATest_EnumerationOrder_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryCSATest_EnumerationOrder_Test_test_info_() {
    *SwissNameDictionaryCSATest_EnumerationOrder_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e01c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EnumerationOrder".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    481,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            unique_ptr_e01c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SwissNameDictionaryCSATest_EnumerationOrder_Test>>(
                    TestFactoryImpl::<SwissNameDictionaryCSATest_EnumerationOrder_Test>::internal_new_edffa(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryCSATest_EnumerationOrder_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_OverwritePresentAtBoundaries_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_OverwritePresentAtBoundaries_Test_vtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryCSATest_OverwritePresentAtBoundaries_Test),
    pub delete: unsafe fn(*mut SwissNameDictionaryCSATest_OverwritePresentAtBoundaries_Test),
    pub SetUp: unsafe fn(*mut SwissNameDictionaryCSATest_OverwritePresentAtBoundaries_Test),
    pub TearDown: unsafe fn(*mut SwissNameDictionaryCSATest_OverwritePresentAtBoundaries_Test),
    pub TestBody: unsafe fn(*mut SwissNameDictionaryCSATest_OverwritePresentAtBoundaries_Test),
    pub Setup: unsafe fn(
        *mut SwissNameDictionaryCSATest_OverwritePresentAtBoundaries_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissNameDictionaryCSATest_OverwritePresentAtBoundaries_Test_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryCSATest_OverwritePresentAtBoundaries_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryCSATest_OverwritePresentAtBoundaries_Test_vtable {
        destroy: SwissNameDictionaryCSATest_OverwritePresentAtBoundaries_Test::dtor,
        delete: |p0| unsafe {
            SwissNameDictionaryCSATest_OverwritePresentAtBoundaries_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SwissNameDictionaryCSATest_OverwritePresentAtBoundaries_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissNameDictionaryCSATest_OverwritePresentAtBoundaries_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryCSATest_OverwritePresentAtBoundaries_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_swiss_hash_table_TestOverwritePresentAtBoundaries_Isolate_ptr_c61c3(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
    }
}

pub static SwissNameDictionaryCSATest_OverwritePresentAtBoundaries_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryCSATest_OverwritePresentAtBoundaries_Test_test_info_() {
    *SwissNameDictionaryCSATest_OverwritePresentAtBoundaries_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4b01);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OverwritePresentAtBoundaries".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    481,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            unique_ptr_4b01::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SwissNameDictionaryCSATest_OverwritePresentAtBoundaries_Test>,
                >(TestFactoryImpl::<
                    SwissNameDictionaryCSATest_OverwritePresentAtBoundaries_Test,
                >::internal_new_00c89());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryCSATest_OverwritePresentAtBoundaries_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_ReAddSameKey_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_ReAddSameKey_Test_vtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryCSATest_ReAddSameKey_Test),
    pub delete: unsafe fn(*mut SwissNameDictionaryCSATest_ReAddSameKey_Test),
    pub SetUp: unsafe fn(*mut SwissNameDictionaryCSATest_ReAddSameKey_Test),
    pub TearDown: unsafe fn(*mut SwissNameDictionaryCSATest_ReAddSameKey_Test),
    pub TestBody: unsafe fn(*mut SwissNameDictionaryCSATest_ReAddSameKey_Test),
    pub Setup: unsafe fn(*mut SwissNameDictionaryCSATest_ReAddSameKey_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissNameDictionaryCSATest_ReAddSameKey_Test_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryCSATest_ReAddSameKey_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryCSATest_ReAddSameKey_Test_vtable {
        destroy: SwissNameDictionaryCSATest_ReAddSameKey_Test::dtor,
        delete: |p0| unsafe {
            SwissNameDictionaryCSATest_ReAddSameKey_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SwissNameDictionaryCSATest_ReAddSameKey_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissNameDictionaryCSATest_ReAddSameKey_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryCSATest_ReAddSameKey_Test_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_swiss_hash_table_TestReAddSameKey_Isolate_ptr_db6e2(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
    }
}

pub static SwissNameDictionaryCSATest_ReAddSameKey_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryCSATest_ReAddSameKey_Test_test_info_() {
    *SwissNameDictionaryCSATest_ReAddSameKey_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9189);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReAddSameKey".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    481,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            unique_ptr_9189::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SwissNameDictionaryCSATest_ReAddSameKey_Test>>(
                    TestFactoryImpl::<SwissNameDictionaryCSATest_ReAddSameKey_Test>::internal_new_c12f3(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryCSATest_ReAddSameKey_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_RehashInplace_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_RehashInplace_Test_vtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryCSATest_RehashInplace_Test),
    pub delete: unsafe fn(*mut SwissNameDictionaryCSATest_RehashInplace_Test),
    pub SetUp: unsafe fn(*mut SwissNameDictionaryCSATest_RehashInplace_Test),
    pub TearDown: unsafe fn(*mut SwissNameDictionaryCSATest_RehashInplace_Test),
    pub TestBody: unsafe fn(*mut SwissNameDictionaryCSATest_RehashInplace_Test),
    pub Setup: unsafe fn(*mut SwissNameDictionaryCSATest_RehashInplace_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissNameDictionaryCSATest_RehashInplace_Test_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryCSATest_RehashInplace_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryCSATest_RehashInplace_Test_vtable {
        destroy: SwissNameDictionaryCSATest_RehashInplace_Test::dtor,
        delete: |p0| unsafe {
            SwissNameDictionaryCSATest_RehashInplace_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SwissNameDictionaryCSATest_RehashInplace_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissNameDictionaryCSATest_RehashInplace_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryCSATest_RehashInplace_Test_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_swiss_hash_table_TestRehashInplace_Isolate_ptr_0a4af(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
    }
}

pub static SwissNameDictionaryCSATest_RehashInplace_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryCSATest_RehashInplace_Test_test_info_() {
    *SwissNameDictionaryCSATest_RehashInplace_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3850);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RehashInplace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    481,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            unique_ptr_3850::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SwissNameDictionaryCSATest_RehashInplace_Test>>(
                    TestFactoryImpl::<SwissNameDictionaryCSATest_RehashInplace_Test>::internal_new_e65d2(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryCSATest_RehashInplace_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_Resize1_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_Resize1_Test_vtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryCSATest_Resize1_Test),
    pub delete: unsafe fn(*mut SwissNameDictionaryCSATest_Resize1_Test),
    pub SetUp: unsafe fn(*mut SwissNameDictionaryCSATest_Resize1_Test),
    pub TearDown: unsafe fn(*mut SwissNameDictionaryCSATest_Resize1_Test),
    pub TestBody: unsafe fn(*mut SwissNameDictionaryCSATest_Resize1_Test),
    pub Setup: unsafe fn(*mut SwissNameDictionaryCSATest_Resize1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissNameDictionaryCSATest_Resize1_Test_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryCSATest_Resize1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryCSATest_Resize1_Test_vtable {
        destroy: SwissNameDictionaryCSATest_Resize1_Test::dtor,
        delete: |p0| unsafe {
            SwissNameDictionaryCSATest_Resize1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SwissNameDictionaryCSATest_Resize1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissNameDictionaryCSATest_Resize1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryCSATest_Resize1_Test_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_swiss_hash_table_TestResize1_Isolate_ptr_a7682(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
    }
}

pub static SwissNameDictionaryCSATest_Resize1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryCSATest_Resize1_Test_test_info_() {
    *SwissNameDictionaryCSATest_Resize1_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_f91d);
            <basic_string<i8>>::ctor_0(t_1.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"Resize1".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        481,
                    );
                    t_2.live()
                },
                GetTypeId_TestWithNativeContext(),
                SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                    481,
                ),
                SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                    481,
                ),
                unique_ptr_f91d::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<SwissNameDictionaryCSATest_Resize1_Test>>(
                        TestFactoryImpl::<SwissNameDictionaryCSATest_Resize1_Test>::internal_new_ec8b7(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl SwissNameDictionaryCSATest_Resize1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_Resize2_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_Resize2_Test_vtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryCSATest_Resize2_Test),
    pub delete: unsafe fn(*mut SwissNameDictionaryCSATest_Resize2_Test),
    pub SetUp: unsafe fn(*mut SwissNameDictionaryCSATest_Resize2_Test),
    pub TearDown: unsafe fn(*mut SwissNameDictionaryCSATest_Resize2_Test),
    pub TestBody: unsafe fn(*mut SwissNameDictionaryCSATest_Resize2_Test),
    pub Setup: unsafe fn(*mut SwissNameDictionaryCSATest_Resize2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissNameDictionaryCSATest_Resize2_Test_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryCSATest_Resize2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryCSATest_Resize2_Test_vtable {
        destroy: SwissNameDictionaryCSATest_Resize2_Test::dtor,
        delete: |p0| unsafe {
            SwissNameDictionaryCSATest_Resize2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SwissNameDictionaryCSATest_Resize2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissNameDictionaryCSATest_Resize2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryCSATest_Resize2_Test_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_swiss_hash_table_TestResize2_Isolate_ptr_5572e(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
    }
}

pub static SwissNameDictionaryCSATest_Resize2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryCSATest_Resize2_Test_test_info_() {
    *SwissNameDictionaryCSATest_Resize2_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_c4e6);
            <basic_string<i8>>::ctor_0(t_1.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"Resize2".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        481,
                    );
                    t_2.live()
                },
                GetTypeId_TestWithNativeContext(),
                SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                    481,
                ),
                SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                    481,
                ),
                unique_ptr_c4e6::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<SwissNameDictionaryCSATest_Resize2_Test>>(
                        TestFactoryImpl::<SwissNameDictionaryCSATest_Resize2_Test>::internal_new_e6307(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl SwissNameDictionaryCSATest_Resize2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_SameH2_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_SameH2_Test_vtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryCSATest_SameH2_Test),
    pub delete: unsafe fn(*mut SwissNameDictionaryCSATest_SameH2_Test),
    pub SetUp: unsafe fn(*mut SwissNameDictionaryCSATest_SameH2_Test),
    pub TearDown: unsafe fn(*mut SwissNameDictionaryCSATest_SameH2_Test),
    pub TestBody: unsafe fn(*mut SwissNameDictionaryCSATest_SameH2_Test),
    pub Setup: unsafe fn(*mut SwissNameDictionaryCSATest_SameH2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissNameDictionaryCSATest_SameH2_Test_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryCSATest_SameH2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryCSATest_SameH2_Test_vtable {
        destroy: SwissNameDictionaryCSATest_SameH2_Test::dtor,
        delete: |p0| unsafe {
            SwissNameDictionaryCSATest_SameH2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SwissNameDictionaryCSATest_SameH2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissNameDictionaryCSATest_SameH2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryCSATest_SameH2_Test_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_swiss_hash_table_TestSameH2_Isolate_ptr_0e199(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
    }
}

pub static SwissNameDictionaryCSATest_SameH2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryCSATest_SameH2_Test_test_info_() {
    *SwissNameDictionaryCSATest_SameH2_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_12e4);
            <basic_string<i8>>::ctor_0(t_1.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"SameH2".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        481,
                    );
                    t_2.live()
                },
                GetTypeId_TestWithNativeContext(),
                SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                    481,
                ),
                SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                    481,
                ),
                unique_ptr_12e4::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<SwissNameDictionaryCSATest_SameH2_Test>>(
                        TestFactoryImpl::<SwissNameDictionaryCSATest_SameH2_Test>::internal_new_a7326(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl SwissNameDictionaryCSATest_SameH2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_ShrinkOnDelete_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_ShrinkOnDelete_Test_vtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryCSATest_ShrinkOnDelete_Test),
    pub delete: unsafe fn(*mut SwissNameDictionaryCSATest_ShrinkOnDelete_Test),
    pub SetUp: unsafe fn(*mut SwissNameDictionaryCSATest_ShrinkOnDelete_Test),
    pub TearDown: unsafe fn(*mut SwissNameDictionaryCSATest_ShrinkOnDelete_Test),
    pub TestBody: unsafe fn(*mut SwissNameDictionaryCSATest_ShrinkOnDelete_Test),
    pub Setup:
        unsafe fn(*mut SwissNameDictionaryCSATest_ShrinkOnDelete_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissNameDictionaryCSATest_ShrinkOnDelete_Test_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryCSATest_ShrinkOnDelete_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryCSATest_ShrinkOnDelete_Test_vtable {
        destroy: SwissNameDictionaryCSATest_ShrinkOnDelete_Test::dtor,
        delete: |p0| unsafe {
            SwissNameDictionaryCSATest_ShrinkOnDelete_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SwissNameDictionaryCSATest_ShrinkOnDelete_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissNameDictionaryCSATest_ShrinkOnDelete_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryCSATest_ShrinkOnDelete_Test_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_swiss_hash_table_TestShrinkOnDelete_Isolate_ptr_f8101(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
    }
}

pub static SwissNameDictionaryCSATest_ShrinkOnDelete_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryCSATest_ShrinkOnDelete_Test_test_info_() {
    *SwissNameDictionaryCSATest_ShrinkOnDelete_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b337);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ShrinkOnDelete".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    481,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            unique_ptr_b337::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SwissNameDictionaryCSATest_ShrinkOnDelete_Test>>(
                    TestFactoryImpl::<SwissNameDictionaryCSATest_ShrinkOnDelete_Test>::internal_new_8a41e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryCSATest_ShrinkOnDelete_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_ShrinkToInitial_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_ShrinkToInitial_Test_vtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryCSATest_ShrinkToInitial_Test),
    pub delete: unsafe fn(*mut SwissNameDictionaryCSATest_ShrinkToInitial_Test),
    pub SetUp: unsafe fn(*mut SwissNameDictionaryCSATest_ShrinkToInitial_Test),
    pub TearDown: unsafe fn(*mut SwissNameDictionaryCSATest_ShrinkToInitial_Test),
    pub TestBody: unsafe fn(*mut SwissNameDictionaryCSATest_ShrinkToInitial_Test),
    pub Setup:
        unsafe fn(*mut SwissNameDictionaryCSATest_ShrinkToInitial_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissNameDictionaryCSATest_ShrinkToInitial_Test_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryCSATest_ShrinkToInitial_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryCSATest_ShrinkToInitial_Test_vtable {
        destroy: SwissNameDictionaryCSATest_ShrinkToInitial_Test::dtor,
        delete: |p0| unsafe {
            SwissNameDictionaryCSATest_ShrinkToInitial_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SwissNameDictionaryCSATest_ShrinkToInitial_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissNameDictionaryCSATest_ShrinkToInitial_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryCSATest_ShrinkToInitial_Test_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_swiss_hash_table_TestShrinkToInitial_Isolate_ptr_41561(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
    }
}

pub static SwissNameDictionaryCSATest_ShrinkToInitial_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryCSATest_ShrinkToInitial_Test_test_info_() {
    *SwissNameDictionaryCSATest_ShrinkToInitial_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2764);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ShrinkToInitial".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    481,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            unique_ptr_2764::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SwissNameDictionaryCSATest_ShrinkToInitial_Test>>(
                    TestFactoryImpl::<SwissNameDictionaryCSATest_ShrinkToInitial_Test>::internal_new_91e31(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryCSATest_ShrinkToInitial_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_Shrink_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_Shrink_Test_vtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryCSATest_Shrink_Test),
    pub delete: unsafe fn(*mut SwissNameDictionaryCSATest_Shrink_Test),
    pub SetUp: unsafe fn(*mut SwissNameDictionaryCSATest_Shrink_Test),
    pub TearDown: unsafe fn(*mut SwissNameDictionaryCSATest_Shrink_Test),
    pub TestBody: unsafe fn(*mut SwissNameDictionaryCSATest_Shrink_Test),
    pub Setup: unsafe fn(*mut SwissNameDictionaryCSATest_Shrink_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissNameDictionaryCSATest_Shrink_Test_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryCSATest_Shrink_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryCSATest_Shrink_Test_vtable {
        destroy: SwissNameDictionaryCSATest_Shrink_Test::dtor,
        delete: |p0| unsafe {
            SwissNameDictionaryCSATest_Shrink_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SwissNameDictionaryCSATest_Shrink_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissNameDictionaryCSATest_Shrink_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryCSATest_Shrink_Test_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_swiss_hash_table_TestShrink_Isolate_ptr_477bc(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
    }
}

pub static SwissNameDictionaryCSATest_Shrink_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryCSATest_Shrink_Test_test_info_() {
    *SwissNameDictionaryCSATest_Shrink_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_5b22);
            <basic_string<i8>>::ctor_0(t_1.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"Shrink".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        481,
                    );
                    t_2.live()
                },
                GetTypeId_TestWithNativeContext(),
                SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                    481,
                ),
                SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                    481,
                ),
                unique_ptr_5b22::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<SwissNameDictionaryCSATest_Shrink_Test>>(
                        TestFactoryImpl::<SwissNameDictionaryCSATest_Shrink_Test>::internal_new_83f21(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl SwissNameDictionaryCSATest_Shrink_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_SimpleAdd_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_SimpleAdd_Test_vtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryCSATest_SimpleAdd_Test),
    pub delete: unsafe fn(*mut SwissNameDictionaryCSATest_SimpleAdd_Test),
    pub SetUp: unsafe fn(*mut SwissNameDictionaryCSATest_SimpleAdd_Test),
    pub TearDown: unsafe fn(*mut SwissNameDictionaryCSATest_SimpleAdd_Test),
    pub TestBody: unsafe fn(*mut SwissNameDictionaryCSATest_SimpleAdd_Test),
    pub Setup: unsafe fn(*mut SwissNameDictionaryCSATest_SimpleAdd_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissNameDictionaryCSATest_SimpleAdd_Test_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryCSATest_SimpleAdd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryCSATest_SimpleAdd_Test_vtable {
        destroy: SwissNameDictionaryCSATest_SimpleAdd_Test::dtor,
        delete: |p0| unsafe {
            SwissNameDictionaryCSATest_SimpleAdd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SwissNameDictionaryCSATest_SimpleAdd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissNameDictionaryCSATest_SimpleAdd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryCSATest_SimpleAdd_Test_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_swiss_hash_table_TestSimpleAdd_Isolate_ptr_f71d2(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
    }
}

pub static SwissNameDictionaryCSATest_SimpleAdd_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryCSATest_SimpleAdd_Test_test_info_() {
    *SwissNameDictionaryCSATest_SimpleAdd_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_9068);
            <basic_string<i8>>::ctor_0(t_1.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"SimpleAdd".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        481,
                    );
                    t_2.live()
                },
                GetTypeId_TestWithNativeContext(),
                SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                    481,
                ),
                SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                    481,
                ),
                unique_ptr_9068::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<SwissNameDictionaryCSATest_SimpleAdd_Test>>(
                        TestFactoryImpl::<SwissNameDictionaryCSATest_SimpleAdd_Test>::internal_new_d9c2c(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl SwissNameDictionaryCSATest_SimpleAdd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_SimpleDelete_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_SimpleDelete_Test_vtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryCSATest_SimpleDelete_Test),
    pub delete: unsafe fn(*mut SwissNameDictionaryCSATest_SimpleDelete_Test),
    pub SetUp: unsafe fn(*mut SwissNameDictionaryCSATest_SimpleDelete_Test),
    pub TearDown: unsafe fn(*mut SwissNameDictionaryCSATest_SimpleDelete_Test),
    pub TestBody: unsafe fn(*mut SwissNameDictionaryCSATest_SimpleDelete_Test),
    pub Setup: unsafe fn(*mut SwissNameDictionaryCSATest_SimpleDelete_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissNameDictionaryCSATest_SimpleDelete_Test_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryCSATest_SimpleDelete_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryCSATest_SimpleDelete_Test_vtable {
        destroy: SwissNameDictionaryCSATest_SimpleDelete_Test::dtor,
        delete: |p0| unsafe {
            SwissNameDictionaryCSATest_SimpleDelete_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SwissNameDictionaryCSATest_SimpleDelete_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissNameDictionaryCSATest_SimpleDelete_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryCSATest_SimpleDelete_Test_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_swiss_hash_table_TestSimpleDelete_Isolate_ptr_d2959(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
    }
}

pub static SwissNameDictionaryCSATest_SimpleDelete_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryCSATest_SimpleDelete_Test_test_info_() {
    *SwissNameDictionaryCSATest_SimpleDelete_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_26b7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimpleDelete".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    481,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            unique_ptr_26b7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SwissNameDictionaryCSATest_SimpleDelete_Test>>(
                    TestFactoryImpl::<SwissNameDictionaryCSATest_SimpleDelete_Test>::internal_new_1dba8(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryCSATest_SimpleDelete_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_SimpleUpdate_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_SimpleUpdate_Test_vtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryCSATest_SimpleUpdate_Test),
    pub delete: unsafe fn(*mut SwissNameDictionaryCSATest_SimpleUpdate_Test),
    pub SetUp: unsafe fn(*mut SwissNameDictionaryCSATest_SimpleUpdate_Test),
    pub TearDown: unsafe fn(*mut SwissNameDictionaryCSATest_SimpleUpdate_Test),
    pub TestBody: unsafe fn(*mut SwissNameDictionaryCSATest_SimpleUpdate_Test),
    pub Setup: unsafe fn(*mut SwissNameDictionaryCSATest_SimpleUpdate_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissNameDictionaryCSATest_SimpleUpdate_Test_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryCSATest_SimpleUpdate_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryCSATest_SimpleUpdate_Test_vtable {
        destroy: SwissNameDictionaryCSATest_SimpleUpdate_Test::dtor,
        delete: |p0| unsafe {
            SwissNameDictionaryCSATest_SimpleUpdate_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SwissNameDictionaryCSATest_SimpleUpdate_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissNameDictionaryCSATest_SimpleUpdate_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryCSATest_SimpleUpdate_Test_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_swiss_hash_table_TestSimpleUpdate_Isolate_ptr_3e75e(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
    }
}

pub static SwissNameDictionaryCSATest_SimpleUpdate_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryCSATest_SimpleUpdate_Test_test_info_() {
    *SwissNameDictionaryCSATest_SimpleUpdate_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4f63);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimpleUpdate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    481,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            unique_ptr_4f63::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SwissNameDictionaryCSATest_SimpleUpdate_Test>>(
                    TestFactoryImpl::<SwissNameDictionaryCSATest_SimpleUpdate_Test>::internal_new_a6b5f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryCSATest_SimpleUpdate_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_UpdateAtBoundaries_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_UpdateAtBoundaries_Test_vtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryCSATest_UpdateAtBoundaries_Test),
    pub delete: unsafe fn(*mut SwissNameDictionaryCSATest_UpdateAtBoundaries_Test),
    pub SetUp: unsafe fn(*mut SwissNameDictionaryCSATest_UpdateAtBoundaries_Test),
    pub TearDown: unsafe fn(*mut SwissNameDictionaryCSATest_UpdateAtBoundaries_Test),
    pub TestBody: unsafe fn(*mut SwissNameDictionaryCSATest_UpdateAtBoundaries_Test),
    pub Setup:
        unsafe fn(*mut SwissNameDictionaryCSATest_UpdateAtBoundaries_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissNameDictionaryCSATest_UpdateAtBoundaries_Test_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryCSATest_UpdateAtBoundaries_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryCSATest_UpdateAtBoundaries_Test_vtable {
        destroy: SwissNameDictionaryCSATest_UpdateAtBoundaries_Test::dtor,
        delete: |p0| unsafe {
            SwissNameDictionaryCSATest_UpdateAtBoundaries_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SwissNameDictionaryCSATest_UpdateAtBoundaries_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissNameDictionaryCSATest_UpdateAtBoundaries_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryCSATest_UpdateAtBoundaries_Test_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_swiss_hash_table_TestUpdateAtBoundaries_Isolate_ptr_05a96(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
    }
}

pub static SwissNameDictionaryCSATest_UpdateAtBoundaries_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryCSATest_UpdateAtBoundaries_Test_test_info_() {
    *SwissNameDictionaryCSATest_UpdateAtBoundaries_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_50d1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UpdateAtBoundaries".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    481,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            unique_ptr_50d1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SwissNameDictionaryCSATest_UpdateAtBoundaries_Test>>(
                    TestFactoryImpl::<SwissNameDictionaryCSATest_UpdateAtBoundaries_Test>::internal_new_e1872(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryCSATest_UpdateAtBoundaries_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_WrapAround_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_WrapAround_Test_vtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryCSATest_WrapAround_Test),
    pub delete: unsafe fn(*mut SwissNameDictionaryCSATest_WrapAround_Test),
    pub SetUp: unsafe fn(*mut SwissNameDictionaryCSATest_WrapAround_Test),
    pub TearDown: unsafe fn(*mut SwissNameDictionaryCSATest_WrapAround_Test),
    pub TestBody: unsafe fn(*mut SwissNameDictionaryCSATest_WrapAround_Test),
    pub Setup: unsafe fn(*mut SwissNameDictionaryCSATest_WrapAround_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissNameDictionaryCSATest_WrapAround_Test_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryCSATest_WrapAround_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryCSATest_WrapAround_Test_vtable {
        destroy: SwissNameDictionaryCSATest_WrapAround_Test::dtor,
        delete: |p0| unsafe {
            SwissNameDictionaryCSATest_WrapAround_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SwissNameDictionaryCSATest_WrapAround_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissNameDictionaryCSATest_WrapAround_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryCSATest_WrapAround_Test_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_swiss_hash_table_TestWrapAround_Isolate_ptr_e170e(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
    }
}

pub static SwissNameDictionaryCSATest_WrapAround_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryCSATest_WrapAround_Test_test_info_() {
    *SwissNameDictionaryCSATest_WrapAround_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4b78);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WrapAround".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    481,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            unique_ptr_4b78::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SwissNameDictionaryCSATest_WrapAround_Test>>(
                    TestFactoryImpl::<SwissNameDictionaryCSATest_WrapAround_Test>::internal_new_22717(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryCSATest_WrapAround_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}
