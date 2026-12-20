// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/swiss-name-dictionary-csa-unittest.cc

use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__vector::vector::vector_string;
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::src::base::logging::V8_Fatal;
use crate::src::builtins::builtins::Builtins;
use crate::src::builtins::copies::src::compiler::code_assembler::{
    TypedCodeAssemblerVariable_IntPtrT, TypedCodeAssemblerVariable_SwissNameDictionary,
};
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::cpu_features::{AVX, CpuFeatures, SSSE3};
use crate::src::codegen::tnode::{TNode_FixedArray, TNode_IntPtrT, TNode_Object, TNode_Word32T};
use crate::src::common::globals::{JSParameterCount, allocation_type};
use crate::src::compiler::code_assembler::{CodeAssembler, CodeAssemblerLabel, check_bounds};
use crate::src::copies::base::logging::CmpGTImpl_u32_u32;
use crate::src::copies::lib::__optional::optional::optional_u32;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    DirectHandle_Code, DirectHandle_FixedArray, DirectHandle_Name, DirectHandle_Object,
    DirectHandle_SwissNameDictionary, Handle_Smi, handle_Smi,
};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::objects::UPDATE_WRITE_BARRIER;
use crate::src::objects::property_details::PropertyDetails;
use crate::src::objects::smi::Smi;
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::tagged::Tagged_Smi;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::test_::common::code_assembler_tester::CodeAssemblerTester;
use crate::test_::shared::copies::src::base::logging::CmpEQImpl_Tagged_Smi_ref_Tagged_Object_ref;
use crate::test_::unittests::compiler::function_tester::FunctionTester;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_43fc_712_f43fc, __Cr_make_unique_ad2a_712_dad2a, __Cr_make_unique_e1d8_712_fe1d8,
    __Cr_make_unique_f76b_712_ff76b, __Cr_unique_ptr_c3cd_8c3cd, make_unique_0300, make_unique_12bc, make_unique_13ed,
    make_unique_1697, make_unique_1d77, make_unique_2815, make_unique_45c7, make_unique_4972, make_unique_5062,
    make_unique_5554, make_unique_5da6, make_unique_6647, make_unique_78d9, make_unique_899e, make_unique_91e9,
    make_unique_a132, make_unique_bab4, make_unique_cfb1, unique_ptr_12e4, unique_ptr_26b7, unique_ptr_2764,
    unique_ptr_3850, unique_ptr_4167, unique_ptr_4b01, unique_ptr_4b78, unique_ptr_4f63, unique_ptr_50d1,
    unique_ptr_5b22, unique_ptr_8733, unique_ptr_9068, unique_ptr_9189, unique_ptr_9e5d, unique_ptr_a67b,
    unique_ptr_b337, unique_ptr_c4e6, unique_ptr_cb99, unique_ptr_cea0, unique_ptr_e01c, unique_ptr_f91d,
};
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
use crate::test_::unittests::copies::lib::unordered_map::KeyCache;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_TestWithNativeContext, SuiteApiResolver_TestWithNativeContext,
};
use crate::test_::unittests::objects::swiss_name_dictionary_shared_tests::SharedSwissTableTests_CSATestRunner;
use crate::test_::unittests::test_utils::{TestWithNativeContext, v8_TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

// Executes tests by executing CSA/Torque versions of dictionary operations.
// See RuntimeTestRunner for description of public functions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CSATestRunner {
    pub table: DirectHandle_SwissNameDictionary,
    pub isolate_: *mut Isolate,
    // Used to mirror all operations using C++ versions of all operations,
    // yielding a reference to compare against.
    pub reference_: DirectHandle_SwissNameDictionary,
    // CSA functions execute the corresponding dictionary operation.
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
    // TODO(v8:11330): Remove once CSA implementation has a fallback for
    // non-SSSE3/AVX configurations.
    #[inline]
    pub unsafe fn IsEnabled() -> bool {
        CpuFeatures::SupportedFeatures();
        CpuFeatures::IsSupported(AVX) || CpuFeatures::IsSupported(SSSE3)
    }

    // Number of parameters of each of the tester functions above.
    pub const kFindEntryParams: i32 = 2;

    pub const kGetDataParams: i32 = 2;

    pub const kPutParams: i32 = 4;

    pub const kDeleteParams: i32 = 2;

    pub const kAddParams: i32 = 4;

    pub const kAllocateParams: i32 = 1;

    pub const kGetCountsParams: i32 = 1;

    pub const kCopyParams: i32 = 1;

    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, initial_capacity: u32, keys: *mut KeyCache) {
        (*this).table = DirectHandle_SwissNameDictionary::new();
        (*this).isolate_ = isolate;
        (*this).reference_ = DirectHandle_SwissNameDictionary::new_SwissNameDictionary(
            FactoryBase_Factory::NewSwissNameDictionaryWithCapacity(
                Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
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

    pub unsafe fn Add(this: *mut Self, key: DirectHandle_Name, value: DirectHandle_Object, details: PropertyDetails) {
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
        if success.op_deref().base.base.op_eq_1_usize(roots.false_value().base.base.base) {
            // |add_ft_| does not resize and indicates the need to do so by returning
            // false.
            let capacity = SwissNameDictionary::Capacity((*this).table.op_arrow().op_arrow().op_arrow());
            let used_capacity = SwissNameDictionary::UsedCapacity((*this).table.op_arrow().op_arrow().op_arrow());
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

    pub unsafe fn Allocate(this: *mut Self, capacity: Handle_Smi) {
        // We must handle |capacity| == 0 specially, because
        // AllocateSwissNameDictionary (just like AllocateNameDictionary) always
        // returns a non-zero sized table.
        if capacity.op_deref().value() == 0 {
            (*this).table = DirectHandle_SwissNameDictionary::new_SwissNameDictionary(
                FactoryBase_Factory::empty_swiss_property_dictionary(
                    Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory
                ),
            );
        } else {
            (*this).table =
                FunctionTester::CallChecked_SwissNameDictionary_Handle_Smi(&raw mut (*this).allocate_ft_, capacity);
        }
        Self::CheckAgainstReference(this);
    }

    pub unsafe fn FindEntry(this: *mut Self, key: DirectHandle_Name) -> InternalIndex {
        let index: Tagged_Smi =
            FunctionTester::CallChecked_Smi_f92b(&raw mut (*this).find_entry_ft_, (*this).table, key).op_deref();
        if index.value() == SwissNameDictionary::kNotFoundSentinel {
            InternalIndex::NotFound()
        } else {
            InternalIndex::new(index.value() as usize)
        }
    }

    pub unsafe fn GetData(this: *mut Self, entry: InternalIndex) -> DirectHandle_FixedArray {
        FunctionTester::CallChecked_FixedArray_7049(
            &raw mut (*this).get_data_ft_,
            (*this).table,
            handle_Smi(Smi::FromInt(entry.as_int()), (*this).isolate_),
        )
    }

    pub unsafe fn CheckCounts(
        this: *mut Self,
        mut capacity: optional_u32,
        mut elements: optional_u32,
        mut deleted: optional_u32,
    ) {
        let counts = FunctionTester::CallChecked_FixedArray_9405(&raw mut (*this).get_counts_ft_, (*this).table);
        if capacity.base.base.base.base.base.has_value() {
            let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Object_ref(
                Smi::FromInt(*optional_u32::value(&raw mut capacity) as i32),
                TaggedArrayBase_FixedArray_Object::get(
                    counts.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    0,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"Smi::FromInt(capacity.value()) == counts->get(0)");
        }
        if elements.base.base.base.base.base.has_value() {
            let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Object_ref(
                Smi::FromInt(*optional_u32::value(&raw mut elements) as i32),
                TaggedArrayBase_FixedArray_Object::get(
                    counts.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    1,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"Smi::FromInt(elements.value()) == counts->get(1)");
        }
        if deleted.base.base.base.base.base.has_value() {
            let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Object_ref(
                Smi::FromInt(*optional_u32::value(&raw mut deleted) as i32),
                TaggedArrayBase_FixedArray_Object::get(
                    counts.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    2,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"Smi::FromInt(deleted.value()) == counts->get(2)");
        }
        Self::CheckAgainstReference(this);
    }

    pub unsafe fn CheckEnumerationOrder(this: *mut Self, expected_keys: *const vector_string) {}

    pub unsafe fn Put(
        this: *mut Self,
        entry: InternalIndex,
        new_value: DirectHandle_Object,
        new_details: PropertyDetails,
    ) {
        SwissNameDictionary::ValueAtPut_InternalIndex(
            (*this).reference_.op_arrow().op_arrow().op_arrow(),
            entry,
            new_value.op_deref(),
        );
        SwissNameDictionary::DetailsAtPut_InternalIndex(
            (*this).reference_.op_arrow().op_arrow().op_arrow(),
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
        (*this).table = FunctionTester::CallChecked_c7f0(&raw mut (*this).delete_ft_, (*this).table, entry_smi);
        Self::CheckAgainstReference(this);
    }

    pub unsafe fn RehashInplace(this: *mut Self) { rt::fatal!(V8_Fatal, c"unreachable code") }

    pub unsafe fn Shrink(this: *mut Self) { rt::fatal!(V8_Fatal, c"unreachable code") }

    pub unsafe fn CheckCopy(this: *mut Self) {
        let copy = FunctionTester::CallChecked_6e2b(&raw mut (*this).copy_ft_, (*this).table);
        rt::check!(
            SwissNameDictionary::EqualsForTesting((*this).table.op_arrow().op_arrow().op_arrow(), copy.op_deref()),
            V8_Fatal,
            c"table->EqualsForTesting(*copy)"
        );
    }

    pub unsafe fn VerifyHeap(this: *mut Self) {}

    pub unsafe fn PrintTable(this: *mut Self) {}

    pub unsafe fn create_find_entry(isolate: *mut Isolate) -> DirectHandle_Code {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !Self::IsEnabled() {
            return DirectHandle_Code::new_Code(Builtins::code_handle(Isolate::builtins(isolate), builtin::Illegal));
        }
        let mut asm_tester = rt::room!(CodeAssemblerTester);
        CodeAssemblerTester::ctor_i32(
            &raw mut asm_tester,
            isolate,
            JSParameterCount(Self::kFindEntryParams),
            c"test".as_ptr(),
        );
        let _asm_tester = rt::guard(&raw mut asm_tester);
        let mut m = rt::room!(CodeStubAssembler);
        CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
        let _m = rt::guard(&raw mut m);
        {
            let table = CodeAssembler::Parameter_SwissNameDictionary(
                &raw mut m.base_CodeAssembler,
                1,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7e6ed.p() }),
            );
            let key = CodeAssembler::Parameter_Name(
                &raw mut m.base_CodeAssembler,
                2,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3bd40.p() }),
            );
            let mut done = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(&raw mut done, &raw mut m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
            let _done = rt::guard(&raw mut done);
            let mut entry_var = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
            TypedCodeAssemblerVariable_IntPtrT::ctor_TNode_IntPtrT(
                &raw mut entry_var,
                CodeAssembler::IntPtrConstant(
                    &raw mut m.base_CodeAssembler,
                    SwissNameDictionary::kNotFoundSentinel as isize,
                ),
                &raw mut m as *mut CodeAssembler,
            );
            let _entry_var = rt::guard(&raw mut entry_var);
            // |entry_var| defaults to |kNotFoundSentinel| meaning that  one label
            // suffices.
            CodeStubAssembler::SwissNameDictionaryFindEntry(
                &raw mut m,
                table,
                key,
                &raw mut done,
                &raw mut entry_var,
                &raw mut done,
            );
            CodeStubAssembler::Bind(&raw mut m, &raw mut done);
            CodeAssembler::Return_TNode_Object(
                &raw mut m.base_CodeAssembler,
                TNode_Object::new_Smi(CodeStubAssembler::SmiFromIntPtr(
                    &raw mut m,
                    TypedCodeAssemblerVariable_IntPtrT::value(&raw const entry_var),
                )),
            );
        }
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCodeCloseAndEscape(&raw mut asm_tester))
    }

    pub unsafe fn create_get_data(isolate: *mut Isolate) -> DirectHandle_Code {
        let mut asm_tester = rt::room!(CodeAssemblerTester);
        CodeAssemblerTester::ctor_i32(
            &raw mut asm_tester,
            isolate,
            JSParameterCount(Self::kGetDataParams),
            c"test".as_ptr(),
        );
        let _asm_tester = rt::guard(&raw mut asm_tester);
        let mut m = rt::room!(CodeStubAssembler);
        CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
        let _m = rt::guard(&raw mut m);
        let table = CodeAssembler::Parameter_SwissNameDictionary(
            &raw mut m.base_CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7b3c1.p() }),
        );
        let entry = CodeStubAssembler::SmiToIntPtr(
            &raw mut m,
            CodeAssembler::Parameter_Smi(
                &raw mut m.base_CodeAssembler,
                2,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8413b.p() }),
            ),
        );
        let data = CodeStubAssembler::AllocateZeroedFixedArray(
            &raw mut m,
            CodeAssembler::IntPtrConstant(&raw mut m.base_CodeAssembler, 3),
        );
        let key = TNode_Object::new_Name(CodeStubAssembler::LoadSwissNameDictionaryKey(&raw mut m, table, entry));
        let value = CodeStubAssembler::LoadValueByKeyIndex_SwissNameDictionary(&raw mut m, table, entry);
        let details = CodeStubAssembler::SmiFromUint32(
            &raw mut m,
            CodeStubAssembler::LoadDetailsByKeyIndex_SwissNameDictionary(&raw mut m, table, entry),
        );
        CodeStubAssembler::StoreFixedArrayElement_TNode_Object(
            &raw mut m,
            data,
            0,
            key,
            UPDATE_WRITE_BARRIER,
            check_bounds::kAlways,
        );
        CodeStubAssembler::StoreFixedArrayElement_TNode_Object(
            &raw mut m,
            data,
            1,
            value,
            UPDATE_WRITE_BARRIER,
            check_bounds::kAlways,
        );
        CodeStubAssembler::StoreFixedArrayElement(&raw mut m, data, 2, details, check_bounds::kAlways);
        CodeAssembler::Return_TNode_Object(&raw mut m.base_CodeAssembler, TNode_Object::new_FixedArray(data));
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCodeCloseAndEscape(&raw mut asm_tester))
    }

    pub unsafe fn create_put(isolate: *mut Isolate) -> DirectHandle_Code {
        let mut asm_tester = rt::room!(CodeAssemblerTester);
        CodeAssemblerTester::ctor_i32(
            &raw mut asm_tester,
            isolate,
            JSParameterCount(Self::kPutParams),
            c"test".as_ptr(),
        );
        let _asm_tester = rt::guard(&raw mut asm_tester);
        let mut m = rt::room!(CodeStubAssembler);
        CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
        let _m = rt::guard(&raw mut m);
        let table = CodeAssembler::Parameter_SwissNameDictionary(
            &raw mut m.base_CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1df21.p() }),
        );
        let entry = CodeAssembler::Parameter_Smi(
            &raw mut m.base_CodeAssembler,
            2,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8818f.p() }),
        );
        let value = CodeAssembler::Parameter_Object(
            &raw mut m.base_CodeAssembler,
            3,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1093a.p() }),
        );
        let details = CodeAssembler::Parameter_Smi(
            &raw mut m.base_CodeAssembler,
            4,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f835e.p() }),
        );
        let entry_intptr = CodeStubAssembler::SmiToIntPtr(&raw mut m, entry);
        CodeStubAssembler::StoreValueByKeyIndex_SwissNameDictionary(
            &raw mut m,
            table,
            entry_intptr,
            value,
            UPDATE_WRITE_BARRIER,
        );
        CodeStubAssembler::StoreDetailsByKeyIndex_SwissNameDictionary(&raw mut m, table, entry_intptr, details);
        CodeAssembler::Return_TNode_Object(
            &raw mut m.base_CodeAssembler,
            TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(&raw mut m)),
        );
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCodeCloseAndEscape(&raw mut asm_tester))
    }

    pub unsafe fn create_delete(isolate: *mut Isolate) -> DirectHandle_Code {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !Self::IsEnabled() {
            return DirectHandle_Code::new_Code(Builtins::code_handle(Isolate::builtins(isolate), builtin::Illegal));
        }
        let mut asm_tester = rt::room!(CodeAssemblerTester);
        CodeAssemblerTester::ctor_i32(
            &raw mut asm_tester,
            isolate,
            JSParameterCount(Self::kDeleteParams),
            c"test".as_ptr(),
        );
        let _asm_tester = rt::guard(&raw mut asm_tester);
        let mut m = rt::room!(CodeStubAssembler);
        CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
        let _m = rt::guard(&raw mut m);
        {
            let table = CodeAssembler::Parameter_SwissNameDictionary(
                &raw mut m.base_CodeAssembler,
                1,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c7a39.p() }),
            );
            let entry = CodeStubAssembler::SmiToIntPtr(
                &raw mut m,
                CodeAssembler::Parameter_Smi(
                    &raw mut m.base_CodeAssembler,
                    2,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2bfc4.p() }),
                ),
            );
            let mut shrunk_table_var = rt::room!(TypedCodeAssemblerVariable_SwissNameDictionary);
            TypedCodeAssemblerVariable_SwissNameDictionary::ctor(
                &raw mut shrunk_table_var,
                table,
                &raw mut m as *mut CodeAssembler,
            );
            let _shrunk_table_var = rt::guard(&raw mut shrunk_table_var);
            let mut done = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(&raw mut done, &raw mut m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
            let _done = rt::guard(&raw mut done);
            TorqueGeneratedExportedMacrosAssembler::SwissNameDictionaryDelete(
                &raw mut m.base_TorqueGeneratedExportedMacrosAssembler,
                table,
                entry,
                &raw mut done,
                &raw mut shrunk_table_var,
            );
            CodeAssembler::Goto(&raw mut m.base_CodeAssembler, &raw mut done);
            CodeStubAssembler::Bind(&raw mut m, &raw mut done);
            CodeAssembler::Return_TNode_Object(
                &raw mut m.base_CodeAssembler,
                TNode_Object::new_SwissNameDictionary(TypedCodeAssemblerVariable_SwissNameDictionary::value(
                    &raw const shrunk_table_var,
                )),
            );
        }
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCodeCloseAndEscape(&raw mut asm_tester))
    }

    pub unsafe fn create_add(isolate: *mut Isolate) -> DirectHandle_Code {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !Self::IsEnabled() {
            return DirectHandle_Code::new_Code(Builtins::code_handle(Isolate::builtins(isolate), builtin::Illegal));
        }
        let mut asm_tester = rt::room!(CodeAssemblerTester);
        CodeAssemblerTester::ctor_i32(
            &raw mut asm_tester,
            isolate,
            JSParameterCount(Self::kAddParams),
            c"test".as_ptr(),
        );
        let _asm_tester = rt::guard(&raw mut asm_tester);
        let mut m = rt::room!(CodeStubAssembler);
        CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
        let _m = rt::guard(&raw mut m);
        {
            let table = CodeAssembler::Parameter_SwissNameDictionary(
                &raw mut m.base_CodeAssembler,
                1,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_cdab7.p() }),
            );
            let key = CodeAssembler::Parameter_Name(
                &raw mut m.base_CodeAssembler,
                2,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_462e9.p() }),
            );
            let value = CodeAssembler::Parameter_Object(
                &raw mut m.base_CodeAssembler,
                3,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8347d.p() }),
            );
            let details = CodeAssembler::Parameter_Smi(
                &raw mut m.base_CodeAssembler,
                4,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d87fa.p() }),
            );
            let mut needs_resize = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut needs_resize,
                &raw mut m as *mut CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _needs_resize = rt::guard(&raw mut needs_resize);
            let d32 = CodeStubAssembler::SmiToInt32(&raw mut m, details);
            let d = CodeAssembler::UncheckedCast_Uint8T_Int32T(&raw mut m.base_CodeAssembler, d32);
            CodeStubAssembler::SwissNameDictionaryAdd(&raw mut m, table, key, value, d, &raw mut needs_resize);
            CodeAssembler::Return_TNode_Object(
                &raw mut m.base_CodeAssembler,
                TNode_Object::new_ReadOnly_True(CodeStubAssembler::TrueConstant(&raw mut m)),
            );
            CodeStubAssembler::Bind(&raw mut m, &raw mut needs_resize);
            CodeAssembler::Return_TNode_Object(
                &raw mut m.base_CodeAssembler,
                TNode_Object::new_ReadOnly_False(CodeStubAssembler::FalseConstant(&raw mut m)),
            );
        }
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCodeCloseAndEscape(&raw mut asm_tester))
    }

    pub unsafe fn create_allocate(isolate: *mut Isolate) -> DirectHandle_Code {
        let mut asm_tester = rt::room!(CodeAssemblerTester);
        CodeAssemblerTester::ctor_i32(
            &raw mut asm_tester,
            isolate,
            JSParameterCount(Self::kAllocateParams),
            c"test".as_ptr(),
        );
        let _asm_tester = rt::guard(&raw mut asm_tester);
        let mut m = rt::room!(CodeStubAssembler);
        CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
        let _m = rt::guard(&raw mut m);
        let capacity = CodeStubAssembler::SmiToIntPtr(
            &raw mut m,
            CodeAssembler::Parameter_Smi(
                &raw mut m.base_CodeAssembler,
                1,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_953d6.p() }),
            ),
        );
        let table = CodeStubAssembler::AllocateSwissNameDictionaryWithCapacity(&raw mut m, capacity);
        CodeAssembler::Return_TNode_Object(&raw mut m.base_CodeAssembler, TNode_Object::new_SwissNameDictionary(table));
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCodeCloseAndEscape(&raw mut asm_tester))
    }

    pub unsafe fn create_get_counts(isolate: *mut Isolate) -> DirectHandle_Code {
        let mut asm_tester = rt::room!(CodeAssemblerTester);
        CodeAssemblerTester::ctor_i32(
            &raw mut asm_tester,
            isolate,
            JSParameterCount(Self::kGetCountsParams),
            c"test".as_ptr(),
        );
        let _asm_tester = rt::guard(&raw mut asm_tester);
        let mut m = rt::room!(CodeStubAssembler);
        CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
        let _m = rt::guard(&raw mut m);
        let table = CodeAssembler::Parameter_SwissNameDictionary(
            &raw mut m.base_CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0f93e.p() }),
        );
        let capacity = CodeAssembler::ChangeInt32ToIntPtr(
            &raw mut m.base_CodeAssembler,
            TNode_Word32T::new_Uint32T(TorqueGeneratedExportedMacrosAssembler::LoadSwissNameDictionaryCapacity(
                &raw mut m.base_TorqueGeneratedExportedMacrosAssembler,
                table,
            )),
        );
        let elements = CodeStubAssembler::LoadSwissNameDictionaryNumberOfElements(&raw mut m, table, capacity);
        let deleted = CodeStubAssembler::LoadSwissNameDictionaryNumberOfDeletedElements(&raw mut m, table, capacity);
        let mut results = CodeStubAssembler::AllocateZeroedFixedArray(
            &raw mut m,
            CodeAssembler::IntPtrConstant(&raw mut m.base_CodeAssembler, 3),
        );
        let check_and_add = CSATestRunner_create_get_counts_Lambda { m: &raw mut m, results: &raw mut results };
        CSATestRunner_create_get_counts_Lambda::call(&raw const check_and_add, capacity, 0);
        CSATestRunner_create_get_counts_Lambda::call(&raw const check_and_add, elements, 1);
        CSATestRunner_create_get_counts_Lambda::call(&raw const check_and_add, deleted, 2);
        CodeAssembler::Return_TNode_Object(&raw mut m.base_CodeAssembler, TNode_Object::new_FixedArray(results));
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCodeCloseAndEscape(&raw mut asm_tester))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CSATestRunner_create_get_counts_Lambda {
    pub m: *mut CodeStubAssembler,
    pub results: *mut TNode_FixedArray,
}

impl CSATestRunner_create_get_counts_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, value: TNode_IntPtrT, array_index: i32) {
        let smi = CodeStubAssembler::SmiFromIntPtr((*this).m, value);
        CodeStubAssembler::StoreFixedArrayElement((*this).m, *(*this).results, array_index, smi, check_bounds::kAlways);
    }
}

impl CSATestRunner {
    pub unsafe fn create_copy(isolate: *mut Isolate) -> DirectHandle_Code {
        let mut asm_tester = rt::room!(CodeAssemblerTester);
        CodeAssemblerTester::ctor_i32(
            &raw mut asm_tester,
            isolate,
            JSParameterCount(Self::kCopyParams),
            c"test".as_ptr(),
        );
        let _asm_tester = rt::guard(&raw mut asm_tester);
        let mut m = rt::room!(CodeStubAssembler);
        CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
        let _m = rt::guard(&raw mut m);
        let table = CodeAssembler::Parameter_SwissNameDictionary(
            &raw mut m.base_CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c1424.p() }),
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut m.base_CodeAssembler,
            TNode_Object::new_SwissNameDictionary(CodeStubAssembler::CopySwissNameDictionary(&raw mut m, table)),
        );
        DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCodeCloseAndEscape(&raw mut asm_tester))
    }

    pub unsafe fn CheckAgainstReference(this: *mut Self) {
        rt::check!(
            SwissNameDictionary::EqualsForTesting(
                (*this).table.op_arrow().op_arrow().op_arrow(),
                (*this).reference_.op_deref()
            ),
            V8_Fatal,
            c"table->EqualsForTesting(*reference_)"
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_AddAtBoundaries_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryCSATest_AddAtBoundaries_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        SharedSwissTableTests_CSATestRunner::TestAddAtBoundaries(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        ));
    }
}

pub static SwissNameDictionaryCSATest_AddAtBoundaries_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryCSATest_AddAtBoundaries_Test_test_info_() {
    *SwissNameDictionaryCSATest_AddAtBoundaries_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4167);
        string::ctor_0(t_1.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AddAtBoundaries".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    481,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            unique_ptr_4167::release({
                *t_4.p() = make_unique_2815();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryCSATest_AddAtBoundaries_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_Allocation_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryCSATest_Allocation_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        SharedSwissTableTests_CSATestRunner::TestAllocation(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        ));
    }
}

pub static SwissNameDictionaryCSATest_Allocation_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryCSATest_Allocation_Test_test_info_() {
    *SwissNameDictionaryCSATest_Allocation_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cea0);
        string::ctor_0(t_1.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Allocation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    481,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            unique_ptr_cea0::release({
                *t_4.p() = __Cr_make_unique_e1d8_712_fe1d8();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryCSATest_Allocation_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_AtFullCapacity_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryCSATest_AtFullCapacity_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        SharedSwissTableTests_CSATestRunner::TestAtFullCapacity(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        ));
    }
}

pub static SwissNameDictionaryCSATest_AtFullCapacity_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryCSATest_AtFullCapacity_Test_test_info_() {
    *SwissNameDictionaryCSATest_AtFullCapacity_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a67b);
        string::ctor_0(t_1.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AtFullCapacity".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    481,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            unique_ptr_a67b::release({
                *t_4.p() = make_unique_6647();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryCSATest_AtFullCapacity_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_BeyondInitialGroup_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryCSATest_BeyondInitialGroup_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        SharedSwissTableTests_CSATestRunner::TestBeyondInitialGroup(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        ));
    }
}

pub static SwissNameDictionaryCSATest_BeyondInitialGroup_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryCSATest_BeyondInitialGroup_Test_test_info_() {
    *SwissNameDictionaryCSATest_BeyondInitialGroup_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cb99);
        string::ctor_0(t_1.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BeyondInitialGroup".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    481,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            unique_ptr_cb99::release({
                *t_4.p() = __Cr_make_unique_f76b_712_ff76b();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryCSATest_BeyondInitialGroup_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_Copy_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryCSATest_Copy_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        SharedSwissTableTests_CSATestRunner::TestCopy(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate));
    }
}

pub static SwissNameDictionaryCSATest_Copy_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryCSATest_Copy_Test_test_info_() {
    *SwissNameDictionaryCSATest_Copy_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9e5d);
        string::ctor_0(t_1.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Copy".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    481,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            unique_ptr_9e5d::release({
                *t_4.p() = make_unique_91e9();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryCSATest_Copy_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_DeleteAtBoundaries_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryCSATest_DeleteAtBoundaries_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        SharedSwissTableTests_CSATestRunner::TestDeleteAtBoundaries(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        ));
    }
}

pub static SwissNameDictionaryCSATest_DeleteAtBoundaries_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryCSATest_DeleteAtBoundaries_Test_test_info_() {
    *SwissNameDictionaryCSATest_DeleteAtBoundaries_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_c3cd_8c3cd);
        string::ctor_0(t_1.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeleteAtBoundaries".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    481,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            __Cr_unique_ptr_c3cd_8c3cd::release({
                *t_4.p() = __Cr_make_unique_ad2a_712_dad2a();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryCSATest_DeleteAtBoundaries_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_Empty_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryCSATest_Empty_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        SharedSwissTableTests_CSATestRunner::TestEmpty(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        ));
    }
}

pub static SwissNameDictionaryCSATest_Empty_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryCSATest_Empty_Test_test_info_() {
    *SwissNameDictionaryCSATest_Empty_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8733);
        string::ctor_0(t_1.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Empty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    481,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            unique_ptr_8733::release({
                *t_4.p() = make_unique_0300();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryCSATest_Empty_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_EnumerationOrder_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryCSATest_EnumerationOrder_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        SharedSwissTableTests_CSATestRunner::TestEnumerationOrder(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        ));
    }
}

pub static SwissNameDictionaryCSATest_EnumerationOrder_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryCSATest_EnumerationOrder_Test_test_info_() {
    *SwissNameDictionaryCSATest_EnumerationOrder_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e01c);
        string::ctor_0(t_1.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EnumerationOrder".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    481,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            unique_ptr_e01c::release({
                *t_4.p() = make_unique_5062();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryCSATest_EnumerationOrder_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_OverwritePresentAtBoundaries_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryCSATest_OverwritePresentAtBoundaries_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        SharedSwissTableTests_CSATestRunner::TestOverwritePresentAtBoundaries(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        ));
    }
}

pub static SwissNameDictionaryCSATest_OverwritePresentAtBoundaries_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryCSATest_OverwritePresentAtBoundaries_Test_test_info_() {
    *SwissNameDictionaryCSATest_OverwritePresentAtBoundaries_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4b01);
        string::ctor_0(t_1.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OverwritePresentAtBoundaries".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    481,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            unique_ptr_4b01::release({
                *t_4.p() = make_unique_1d77();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryCSATest_OverwritePresentAtBoundaries_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_ReAddSameKey_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryCSATest_ReAddSameKey_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        SharedSwissTableTests_CSATestRunner::TestReAddSameKey(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        ));
    }
}

pub static SwissNameDictionaryCSATest_ReAddSameKey_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryCSATest_ReAddSameKey_Test_test_info_() {
    *SwissNameDictionaryCSATest_ReAddSameKey_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9189);
        string::ctor_0(t_1.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReAddSameKey".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    481,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            unique_ptr_9189::release({
                *t_4.p() = make_unique_12bc();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryCSATest_ReAddSameKey_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_RehashInplace_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryCSATest_RehashInplace_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        SharedSwissTableTests_CSATestRunner::TestRehashInplace(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        ));
    }
}

pub static SwissNameDictionaryCSATest_RehashInplace_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryCSATest_RehashInplace_Test_test_info_() {
    *SwissNameDictionaryCSATest_RehashInplace_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3850);
        string::ctor_0(t_1.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RehashInplace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    481,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            unique_ptr_3850::release({
                *t_4.p() = make_unique_bab4();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryCSATest_RehashInplace_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_Resize1_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryCSATest_Resize1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        SharedSwissTableTests_CSATestRunner::TestResize1(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        ));
    }
}

pub static SwissNameDictionaryCSATest_Resize1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryCSATest_Resize1_Test_test_info_() {
    *SwissNameDictionaryCSATest_Resize1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f91d);
        string::ctor_0(t_1.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Resize1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    481,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            unique_ptr_f91d::release({
                *t_4.p() = make_unique_5554();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryCSATest_Resize1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_Resize2_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryCSATest_Resize2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        SharedSwissTableTests_CSATestRunner::TestResize2(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        ));
    }
}

pub static SwissNameDictionaryCSATest_Resize2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryCSATest_Resize2_Test_test_info_() {
    *SwissNameDictionaryCSATest_Resize2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c4e6);
        string::ctor_0(t_1.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Resize2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    481,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            unique_ptr_c4e6::release({
                *t_4.p() = make_unique_1697();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryCSATest_Resize2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_SameH2_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryCSATest_SameH2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        SharedSwissTableTests_CSATestRunner::TestSameH2(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        ));
    }
}

pub static SwissNameDictionaryCSATest_SameH2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryCSATest_SameH2_Test_test_info_() {
    *SwissNameDictionaryCSATest_SameH2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_12e4);
        string::ctor_0(t_1.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SameH2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    481,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            unique_ptr_12e4::release({
                *t_4.p() = make_unique_5da6();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryCSATest_SameH2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_ShrinkOnDelete_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryCSATest_ShrinkOnDelete_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        SharedSwissTableTests_CSATestRunner::TestShrinkOnDelete(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        ));
    }
}

pub static SwissNameDictionaryCSATest_ShrinkOnDelete_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryCSATest_ShrinkOnDelete_Test_test_info_() {
    *SwissNameDictionaryCSATest_ShrinkOnDelete_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b337);
        string::ctor_0(t_1.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ShrinkOnDelete".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    481,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            unique_ptr_b337::release({
                *t_4.p() = __Cr_make_unique_43fc_712_f43fc();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryCSATest_ShrinkOnDelete_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_ShrinkToInitial_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryCSATest_ShrinkToInitial_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        SharedSwissTableTests_CSATestRunner::TestShrinkToInitial(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        ));
    }
}

pub static SwissNameDictionaryCSATest_ShrinkToInitial_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryCSATest_ShrinkToInitial_Test_test_info_() {
    *SwissNameDictionaryCSATest_ShrinkToInitial_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2764);
        string::ctor_0(t_1.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ShrinkToInitial".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    481,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            unique_ptr_2764::release({
                *t_4.p() = make_unique_78d9();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryCSATest_ShrinkToInitial_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_Shrink_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryCSATest_Shrink_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        SharedSwissTableTests_CSATestRunner::TestShrink(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        ));
    }
}

pub static SwissNameDictionaryCSATest_Shrink_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryCSATest_Shrink_Test_test_info_() {
    *SwissNameDictionaryCSATest_Shrink_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5b22);
        string::ctor_0(t_1.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Shrink".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    481,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            unique_ptr_5b22::release({
                *t_4.p() = make_unique_4972();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryCSATest_Shrink_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_SimpleAdd_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryCSATest_SimpleAdd_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        SharedSwissTableTests_CSATestRunner::TestSimpleAdd(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        ));
    }
}

pub static SwissNameDictionaryCSATest_SimpleAdd_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryCSATest_SimpleAdd_Test_test_info_() {
    *SwissNameDictionaryCSATest_SimpleAdd_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9068);
        string::ctor_0(t_1.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimpleAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    481,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            unique_ptr_9068::release({
                *t_4.p() = make_unique_899e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryCSATest_SimpleAdd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_SimpleDelete_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryCSATest_SimpleDelete_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        SharedSwissTableTests_CSATestRunner::TestSimpleDelete(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        ));
    }
}

pub static SwissNameDictionaryCSATest_SimpleDelete_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryCSATest_SimpleDelete_Test_test_info_() {
    *SwissNameDictionaryCSATest_SimpleDelete_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_26b7);
        string::ctor_0(t_1.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimpleDelete".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    481,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            unique_ptr_26b7::release({
                *t_4.p() = make_unique_cfb1();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryCSATest_SimpleDelete_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_SimpleUpdate_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryCSATest_SimpleUpdate_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        SharedSwissTableTests_CSATestRunner::TestSimpleUpdate(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        ));
    }
}

pub static SwissNameDictionaryCSATest_SimpleUpdate_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryCSATest_SimpleUpdate_Test_test_info_() {
    *SwissNameDictionaryCSATest_SimpleUpdate_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4f63);
        string::ctor_0(t_1.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimpleUpdate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    481,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            unique_ptr_4f63::release({
                *t_4.p() = make_unique_45c7();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryCSATest_SimpleUpdate_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_UpdateAtBoundaries_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryCSATest_UpdateAtBoundaries_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        SharedSwissTableTests_CSATestRunner::TestUpdateAtBoundaries(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        ));
    }
}

pub static SwissNameDictionaryCSATest_UpdateAtBoundaries_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryCSATest_UpdateAtBoundaries_Test_test_info_() {
    *SwissNameDictionaryCSATest_UpdateAtBoundaries_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_50d1);
        string::ctor_0(t_1.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UpdateAtBoundaries".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    481,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            unique_ptr_50d1::release({
                *t_4.p() = make_unique_a132();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryCSATest_UpdateAtBoundaries_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATest_WrapAround_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryCSATest_WrapAround_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        SharedSwissTableTests_CSATestRunner::TestWrapAround(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        ));
    }
}

pub static SwissNameDictionaryCSATest_WrapAround_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryCSATest_WrapAround_Test_test_info_() {
    *SwissNameDictionaryCSATest_WrapAround_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4b78);
        string::ctor_0(t_1.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WrapAround".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    481,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            unique_ptr_4b78::release({
                *t_4.p() = make_unique_13ed();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryCSATest_WrapAround_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}
