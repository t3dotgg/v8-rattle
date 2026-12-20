// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/swiss-name-dictionary-csa-unittest.cc

use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{
    UniquePtrSwissNameDictionaryCSATestAddAtBoundariesTest, UniquePtrSwissNameDictionaryCSATestAllocationTest,
    UniquePtrSwissNameDictionaryCSATestAtFullCapacityTest, UniquePtrSwissNameDictionaryCSATestBeyondInitialGroupTest,
    UniquePtrSwissNameDictionaryCSATestCopyTest, UniquePtrSwissNameDictionaryCSATestDeleteAtBoundariesTest,
    UniquePtrSwissNameDictionaryCSATestEmptyTest, UniquePtrSwissNameDictionaryCSATestEnumerationOrderTest,
    UniquePtrSwissNameDictionaryCSATestOverwritePresentAtBoundariesTest,
    UniquePtrSwissNameDictionaryCSATestReAddSameKeyTest, UniquePtrSwissNameDictionaryCSATestRehashInplaceTest,
    UniquePtrSwissNameDictionaryCSATestResize1Test, UniquePtrSwissNameDictionaryCSATestResize2Test,
    UniquePtrSwissNameDictionaryCSATestSameH2Test, UniquePtrSwissNameDictionaryCSATestShrinkOnDeleteTest,
    UniquePtrSwissNameDictionaryCSATestShrinkTest, UniquePtrSwissNameDictionaryCSATestShrinkToInitialTest,
    UniquePtrSwissNameDictionaryCSATestSimpleAddTest, UniquePtrSwissNameDictionaryCSATestSimpleDeleteTest,
    UniquePtrSwissNameDictionaryCSATestSimpleUpdateTest, UniquePtrSwissNameDictionaryCSATestUpdateAtBoundariesTest,
    UniquePtrSwissNameDictionaryCSATestWrapAroundTest, allocator, make_unique,
};
use crate::lib::optional::optional;
use crate::lib::source_location::source_location;
use crate::lib::string::basic_string;
use crate::lib::unordered_map::UnorderedMapCachedKey;
use crate::lib::vector::VectorStringAllocator;
use crate::src::base::logging::{check, unreachable, v8_fatal};
use crate::src::builtins::builtins::Builtins;
use crate::src::builtins::copies::src::codegen::tnode::PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T;
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::cpu_features::{CpuFeature, CpuFeatures};
use crate::src::codegen::tnode::{Int32T, IntPtrT, TNode, Uint8T, Word32T};
use crate::src::common::globals::{AllocationType, js_parameter_count};
use crate::src::compiler::code_assembler::{
    CheckBounds, CodeAssembler, CodeAssemblerLabel, CodeAssemblerLabelType, TypedCodeAssemblerVariable,
};
use crate::src::copies::base::logging::cmp_gt_impl_lhs_u32;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, handle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::code::Code;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::property_details::PropertyDetails;
use crate::src::objects::smi::Smi;
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::tagged::TaggedSmi;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::test_::common::code_assembler_tester::CodeAssemblerTester;
use crate::test_::shared::copies::src::base::logging::cmp_eq_impl_smi_object;
use crate::test_::unittests::compiler::function_tester::FunctionTester;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_118_VALUE, SOURCE_LOCATION_IMPL_123_VALUE, SOURCE_LOCATION_IMPL_126_VALUE,
    SOURCE_LOCATION_IMPL_148_VALUE, SOURCE_LOCATION_IMPL_252_VALUE, SOURCE_LOCATION_IMPL_323_VALUE,
    SOURCE_LOCATION_IMPL_36_VALUE, SOURCE_LOCATION_IMPL_391_VALUE, SOURCE_LOCATION_IMPL_434_VALUE,
    SOURCE_LOCATION_IMPL_466_VALUE, SOURCE_LOCATION_IMPL_484_VALUE, SOURCE_LOCATION_IMPL_504_VALUE,
    SOURCE_LOCATION_IMPL_510_VALUE, SOURCE_LOCATION_IMPL_546_VALUE, SOURCE_LOCATION_IMPL_590_VALUE,
    SOURCE_LOCATION_IMPL_602_VALUE, SOURCE_LOCATION_IMPL_80_VALUE,
};
use crate::test_::unittests::copies::src::codegen::tnode::PHI_MACHINE_REPRESENTATION_OF;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_native_context;
use crate::test_::unittests::objects::swiss_name_dictionary_shared_tests::SharedSwissTableTests;
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixinTestWithContext, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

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
    pub isolate: *mut Isolate,
    /// Used to mirror all operations using C++ versions of all operations,
    /// yielding a reference to compare against.
    pub reference: DirectHandle<SwissNameDictionary>,
    /// CSA functions execute the corresponding dictionary operation.
    pub find_entry_ft: FunctionTester,
    pub get_data_ft: FunctionTester,
    pub put_ft: FunctionTester,
    pub delete_ft: FunctionTester,
    pub add_ft: FunctionTester,
    pub allocate_ft: FunctionTester,
    pub get_counts_ft: FunctionTester,
    pub copy_ft: FunctionTester,
}

impl CSATestRunner {
    /// TODO(v8:11330): Remove once CSA implementation has a fallback for
    /// non-SSSE3/AVX configurations.
    #[inline]
    pub unsafe fn is_enabled() -> bool {
        CpuFeatures::supported_features();
        CpuFeatures::is_supported(CpuFeature::AVX) || CpuFeatures::is_supported(CpuFeature::SSSE3)
    }

    /// Number of parameters of each of the tester functions above.
    /// (table, key)
    pub const FIND_ENTRY_PARAMS: i32 = 2;

    /// (table, entry)
    pub const GET_DATA_PARAMS: i32 = 2;

    /// (table, entry, value,  details)
    pub const PUT_PARAMS: i32 = 4;

    /// (table, entry)
    pub const DELETE_PARAMS: i32 = 2;

    /// (table, key, value, details)
    pub const ADD_PARAMS: i32 = 4;

    /// (capacity)
    pub const ALLOCATE_PARAMS: i32 = 1;

    /// (table)
    pub const GET_COUNTS_PARAMS: i32 = 1;

    /// (table)
    pub const COPY_PARAMS: i32 = 1;

    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        initial_capacity: u32,
        keys: *mut UnorderedMapCachedKey,
    ) {
        (*this).table = DirectHandle::<SwissNameDictionary>::new();
        (*this).isolate = isolate;
        (*this).reference = DirectHandle::<SwissNameDictionary>::from_handle(
            FactoryBase::<Factory>::new_swiss_name_dictionary_with_capacity::<Isolate>(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                initial_capacity,
                AllocationType::Young,
            ),
        );
        FunctionTester::construct_with_code(
            &raw mut (*this).find_entry_ft,
            isolate,
            Self::create_find_entry(isolate),
            Self::FIND_ENTRY_PARAMS,
        );
        FunctionTester::construct_with_code(
            &raw mut (*this).get_data_ft,
            isolate,
            Self::create_get_data(isolate),
            Self::GET_DATA_PARAMS,
        );
        FunctionTester::construct_with_code(
            &raw mut (*this).put_ft,
            isolate,
            Self::create_put(isolate),
            Self::PUT_PARAMS,
        );
        FunctionTester::construct_with_code(
            &raw mut (*this).delete_ft,
            isolate,
            Self::create_delete(isolate),
            Self::DELETE_PARAMS,
        );
        FunctionTester::construct_with_code(
            &raw mut (*this).add_ft,
            isolate,
            Self::create_add(isolate),
            Self::ADD_PARAMS,
        );
        FunctionTester::construct_with_code(
            &raw mut (*this).allocate_ft,
            isolate,
            Self::create_allocate(isolate),
            Self::ALLOCATE_PARAMS,
        );
        FunctionTester::construct_with_code(
            &raw mut (*this).get_counts_ft,
            isolate,
            Self::create_get_counts(isolate),
            Self::GET_COUNTS_PARAMS,
        );
        FunctionTester::construct_with_code(
            &raw mut (*this).copy_ft,
            isolate,
            Self::create_copy(isolate),
            Self::COPY_PARAMS,
        );
        Self::allocate(this, handle::<TaggedSmi, Smi>(Smi::from_int(initial_capacity as i32), isolate));
    }
}

pub trait Add: Sized {
    unsafe fn add(this: *mut Self, key: DirectHandle<Name>, value: DirectHandle<Object>, details: PropertyDetails);
}

impl CSATestRunner {
    pub unsafe fn add(this: *mut Self, key: DirectHandle<Name>, value: DirectHandle<Object>, details: PropertyDetails) {
        let roots = ReadOnlyRoots::from_isolate((*this).isolate);
        (*this).reference = SwissNameDictionary::add_direct_handle(
            (*this).isolate,
            (*this).reference,
            key,
            value,
            details,
            std::ptr::null_mut::<InternalIndex>(),
        );
        let details_smi = handle::<TaggedSmi, Smi>(details.as_smi(), (*this).isolate);
        let success = FunctionTester::call_checked_swiss_name_dictionary(
            &raw mut (*this).add_ft,
            (*this).table,
            key,
            value,
            details_smi,
        );
        if success.deref().base.base.eq(roots.false_value().base.base.base) {
            // |add_ft| does not resize and indicates the need to do so by returning
            // false.
            let capacity = SwissNameDictionary::capacity((*this).table.arrow().arrow().arrow());
            let used_capacity = SwissNameDictionary::used_capacity((*this).table.arrow().arrow().arrow());
            let _cmp =
                cmp_gt_impl_lhs_u32(used_capacity.wrapping_add(1), SwissNameDictionary::max_usable_capacity(capacity));
            rt::check!(_cmp, v8_fatal, c"used_capacity + 1 > SwissNameDictionary::MaxUsableCapacity(capacity)");
            (*this).table = SwissNameDictionary::add_direct_handle(
                (*this).isolate,
                (*this).table,
                key,
                value,
                details,
                std::ptr::null_mut::<InternalIndex>(),
            );
        }
        Self::check_against_reference(this);
    }
}

impl Add for CSATestRunner {
    #[inline(always)]
    unsafe fn add(this: *mut Self, key: DirectHandle<Name>, value: DirectHandle<Object>, details: PropertyDetails) {
        CSATestRunner::add(this, key, value, details)
    }
}

impl CSATestRunner {
    pub unsafe fn allocate(this: *mut Self, capacity: Handle<Smi>) {
        // We must handle |capacity| == 0 specially, because
        // allocate_swiss_name_dictionary (just like AllocateNameDictionary) always
        // returns a non-zero sized table.
        if capacity.deref_smi().value() == 0 {
            (*this).table = DirectHandle::<SwissNameDictionary>::from_handle(
                FactoryBase::<Factory>::empty_swiss_property_dictionary::<Isolate>(
                    Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>
                ),
            );
        } else {
            (*this).table = FunctionTester::call_checked_smi(&raw mut (*this).allocate_ft, capacity);
        }
        Self::check_against_reference(this);
    }
}

pub trait FindEntry: Sized {
    unsafe fn find_entry(this: *mut Self, key: DirectHandle<Name>) -> InternalIndex;
}

impl CSATestRunner {
    pub unsafe fn find_entry(this: *mut Self, key: DirectHandle<Name>) -> InternalIndex {
        let index = FunctionTester::call_checked_2::<DirectHandle<SwissNameDictionary>, DirectHandle<Name>, Smi>(
            &raw mut (*this).find_entry_ft,
            (*this).table,
            key,
        )
        .deref_smi();
        if index.value() == SwissNameDictionary::NOT_FOUND_SENTINEL {
            InternalIndex::not_found()
        } else {
            InternalIndex::new(index.value() as usize)
        }
    }
}

impl FindEntry for CSATestRunner {
    #[inline(always)]
    unsafe fn find_entry(this: *mut Self, key: DirectHandle<Name>) -> InternalIndex {
        CSATestRunner::find_entry(this, key)
    }
}

pub trait GetData: Sized {
    unsafe fn get_data(this: *mut Self, entry: InternalIndex) -> DirectHandle<FixedArray>;
}

impl CSATestRunner {
    pub unsafe fn get_data(this: *mut Self, entry: InternalIndex) -> DirectHandle<FixedArray> {
        FunctionTester::call_checked_2::<DirectHandle<SwissNameDictionary>, Handle<Smi>, FixedArray>(
            &raw mut (*this).get_data_ft,
            (*this).table,
            handle::<TaggedSmi, Smi>(Smi::from_int(entry.as_int()), (*this).isolate),
        )
    }
}

impl GetData for CSATestRunner {
    #[inline(always)]
    unsafe fn get_data(this: *mut Self, entry: InternalIndex) -> DirectHandle<FixedArray> {
        CSATestRunner::get_data(this, entry)
    }
}

pub trait CheckCounts: Sized {
    unsafe fn check_counts(this: *mut Self, capacity: optional<u32>, elements: optional<u32>, deleted: optional<u32>);
}

impl CSATestRunner {
    pub unsafe fn check_counts(
        this: *mut Self,
        mut capacity: optional<u32>,
        mut elements: optional<u32>,
        mut deleted: optional<u32>,
    ) {
        let counts = FunctionTester::call_checked_direct_handle::<SwissNameDictionary, FixedArray>(
            &raw mut (*this).get_counts_ft,
            (*this).table,
        );
        if capacity.base.base.base.base.base.has_value() {
            let _cmp = cmp_eq_impl_smi_object(
                Smi::from_int(*optional::<u32>::value_mut(&raw mut capacity) as i32),
                <TaggedArrayBase<FixedArray, Object>>::get(
                    counts.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    0,
                ),
            );
            rt::check!(_cmp, v8_fatal, c"Smi::FromInt(capacity.value()) == counts->get(0)");
        }
        if elements.base.base.base.base.base.has_value() {
            let _cmp = cmp_eq_impl_smi_object(
                Smi::from_int(*optional::<u32>::value_mut(&raw mut elements) as i32),
                <TaggedArrayBase<FixedArray, Object>>::get(
                    counts.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    1,
                ),
            );
            rt::check!(_cmp, v8_fatal, c"Smi::FromInt(elements.value()) == counts->get(1)");
        }
        if deleted.base.base.base.base.base.has_value() {
            let _cmp = cmp_eq_impl_smi_object(
                Smi::from_int(*optional::<u32>::value_mut(&raw mut deleted) as i32),
                <TaggedArrayBase<FixedArray, Object>>::get(
                    counts.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    2,
                ),
            );
            rt::check!(_cmp, v8_fatal, c"Smi::FromInt(deleted.value()) == counts->get(2)");
        }
        Self::check_against_reference(this);
    }
}

impl CheckCounts for CSATestRunner {
    #[inline(always)]
    unsafe fn check_counts(this: *mut Self, capacity: optional<u32>, elements: optional<u32>, deleted: optional<u32>) {
        CSATestRunner::check_counts(this, capacity, elements, deleted)
    }
}

pub trait CheckEnumerationOrder: Sized {
    unsafe fn check_enumeration_order(this: *mut Self, expected_keys: *const VectorStringAllocator);
}

impl CSATestRunner {
    pub unsafe fn check_enumeration_order(this: *mut Self, expected_keys: *const VectorStringAllocator) {
        // Not implemented in CSA. Making this a no-op (rather than forbidding
        // executing CSA tests with this operation) because CheckEnumerationOrder is
        // also used by some tests whose main goal is not to test the enumeration
        // order.
    }
}

impl CheckEnumerationOrder for CSATestRunner {
    #[inline(always)]
    unsafe fn check_enumeration_order(this: *mut Self, expected_keys: *const VectorStringAllocator) {
        CSATestRunner::check_enumeration_order(this, expected_keys)
    }
}

pub trait Put: Sized {
    unsafe fn put(this: *mut Self, entry: InternalIndex, new_value: DirectHandle<Object>, new_details: PropertyDetails);
}

impl CSATestRunner {
    pub unsafe fn put(
        this: *mut Self,
        entry: InternalIndex,
        new_value: DirectHandle<Object>,
        new_details: PropertyDetails,
    ) {
        SwissNameDictionary::value_at_put_internal_index(
            (*this).reference.arrow().arrow().arrow(),
            entry,
            new_value.deref_object(),
        );
        SwissNameDictionary::details_at_put_internal_index(
            (*this).reference.arrow().arrow().arrow(),
            entry,
            new_details,
        );
        let entry_smi = handle::<TaggedSmi, Smi>(Smi::from_int(entry.as_int()), (*this).isolate);
        let details_smi = handle::<TaggedSmi, Smi>(new_details.as_smi(), (*this).isolate);
        FunctionTester::call_with_arg1_smi_object(
            &raw mut (*this).put_ft,
            (*this).table,
            entry_smi,
            new_value,
            details_smi,
        );
        Self::check_against_reference(this);
    }
}

impl Put for CSATestRunner {
    #[inline(always)]
    unsafe fn put(
        this: *mut Self,
        entry: InternalIndex,
        new_value: DirectHandle<Object>,
        new_details: PropertyDetails,
    ) {
        CSATestRunner::put(this, entry, new_value, new_details)
    }
}

pub trait Delete: Sized {
    unsafe fn delete(this: *mut Self, entry: InternalIndex);
}

impl CSATestRunner {
    pub unsafe fn delete(this: *mut Self, entry: InternalIndex) {
        (*this).reference = SwissNameDictionary::delete_entry_direct_handle((*this).isolate, (*this).reference, entry);
        let entry_smi = handle::<TaggedSmi, Smi>(Smi::from_int(entry.as_int()), (*this).isolate);
        (*this).table = FunctionTester::call_checked_2::<
            DirectHandle<SwissNameDictionary>,
            Handle<Smi>,
            SwissNameDictionary,
        >(&raw mut (*this).delete_ft, (*this).table, entry_smi);
        Self::check_against_reference(this);
    }
}

impl Delete for CSATestRunner {
    #[inline(always)]
    unsafe fn delete(this: *mut Self, entry: InternalIndex) { CSATestRunner::delete(this, entry) }
}

pub trait RehashInplace: Sized {
    unsafe fn rehash_inplace(this: *mut Self);
}

impl CSATestRunner {
    pub unsafe fn rehash_inplace(this: *mut Self) {
        // There's no CSA version of this. Use is_runtime_test to ensure that we only
        // run a test using this if it's a runtime test.
        unreachable!()
    }
}

impl RehashInplace for CSATestRunner {
    #[inline(always)]
    unsafe fn rehash_inplace(this: *mut Self) { CSATestRunner::rehash_inplace(this) }
}

pub trait Shrink: Sized {
    unsafe fn shrink(this: *mut Self);
}

impl CSATestRunner {
    pub unsafe fn shrink(this: *mut Self) {
        // There's no CSA version of this. Use is_runtime_test to ensure that we only
        // run a test using this if it's a runtime test.
        unreachable!()
    }
}

impl Shrink for CSATestRunner {
    #[inline(always)]
    unsafe fn shrink(this: *mut Self) { CSATestRunner::shrink(this) }
}

impl CSATestRunner {
    pub unsafe fn check_copy(this: *mut Self) {
        let copy = FunctionTester::call_checked_direct_handle::<SwissNameDictionary, SwissNameDictionary>(
            &raw mut (*this).copy_ft,
            (*this).table,
        );
        check!(
            SwissNameDictionary::equals_for_testing((*this).table.arrow().arrow().arrow(), copy.deref()),
            c"table->EqualsForTesting(*copy)"
        );
    }
}

pub trait VerifyHeap: Sized {
    unsafe fn verify_heap(this: *mut Self);
}

impl CSATestRunner {
    pub unsafe fn verify_heap(this: *mut Self) {}
}

impl VerifyHeap for CSATestRunner {
    #[inline(always)]
    unsafe fn verify_heap(this: *mut Self) { CSATestRunner::verify_heap(this) }
}

impl CSATestRunner {
    pub unsafe fn print_table(this: *mut Self) {}

    pub unsafe fn create_find_entry(isolate: *mut Isolate) -> DirectHandle<Code> {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !Self::is_enabled() {
            return DirectHandle::from_handle(Builtins::code_handle(Isolate::builtins(isolate), builtin::Illegal));
        }
        // (table, key)
        const { assert!(Self::FIND_ENTRY_PARAMS == 2) };
        rt::object!(
            asm_tester = CodeAssemblerTester::construct_with_parameter_count(
                isolate,
                js_parameter_count(Self::FIND_ENTRY_PARAMS),
                c"test".as_ptr()
            )
        );
        rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
        {
            let table = CodeAssembler::parameter_swiss_name_dictionary(
                m as *mut CodeAssembler,
                1,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_80_VALUE.p() }),
            );
            let key = CodeAssembler::parameter_name(
                m as *mut CodeAssembler,
                2,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_602_VALUE.p() }),
            );
            rt::object!(
                done = CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                entry_var = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(
                    CodeAssembler::int_ptr_constant(
                        m as *mut CodeAssembler,
                        SwissNameDictionary::NOT_FOUND_SENTINEL as isize
                    ),
                    m as *mut CodeAssembler
                )
            );
            // |entry_var| defaults to |NOT_FOUND_SENTINEL| meaning that  one label
            // suffices.
            CodeStubAssembler::swiss_name_dictionary_find_entry(m, table, key, done, entry_var, done);
            CodeStubAssembler::bind(m, done);
            CodeAssembler::return_(
                m as *mut CodeAssembler,
                TNode::<Object>::from_t_node_smi(CodeStubAssembler::smi_from_int_ptr(
                    m,
                    TypedCodeAssemblerVariable::<IntPtrT>::value(entry_var),
                )),
            );
        }
        DirectHandle::from_handle(CodeAssemblerTester::generate_code_close_and_escape(asm_tester))
    }

    /// Used to create the FunctionTesters above.
    pub unsafe fn create_get_data(isolate: *mut Isolate) -> DirectHandle<Code> {
        // (table, entry)
        const { assert!(Self::GET_DATA_PARAMS == 2) };
        rt::object!(
            asm_tester = CodeAssemblerTester::construct_with_parameter_count(
                isolate,
                js_parameter_count(Self::GET_DATA_PARAMS),
                c"test".as_ptr()
            )
        );
        rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
        let table = CodeAssembler::parameter_swiss_name_dictionary(
            m as *mut CodeAssembler,
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_484_VALUE.p() }),
        );
        let entry = CodeStubAssembler::smi_to_int_ptr(
            m,
            CodeAssembler::parameter::<Smi>(
                m as *mut CodeAssembler,
                2,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_546_VALUE.p() }),
            ),
        );
        let data = CodeStubAssembler::allocate_zeroed_fixed_array(
            m,
            CodeAssembler::int_ptr_constant(m as *mut CodeAssembler, 3),
        );
        let key = TNode::<Object>::from_t_node_name(CodeStubAssembler::load_swiss_name_dictionary_key(m, table, entry));
        let value = CodeStubAssembler::load_value_by_key_index_swiss_name_dictionary(m, table, entry);
        let details = CodeStubAssembler::smi_from_uint32(
            m,
            CodeStubAssembler::load_details_by_key_index_swiss_name_dictionary(m, table, entry),
        );
        CodeStubAssembler::store_fixed_array_element_object(
            m,
            data,
            0,
            key,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            CheckBounds::Always,
        );
        CodeStubAssembler::store_fixed_array_element_object(
            m,
            data,
            1,
            value,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            CheckBounds::Always,
        );
        CodeStubAssembler::store_fixed_array_element(m, data, 2, details, CheckBounds::Always);
        CodeAssembler::return_(m as *mut CodeAssembler, TNode::<Object>::from_t_node_fixed_array(data));
        DirectHandle::from_handle(CodeAssemblerTester::generate_code_close_and_escape(asm_tester))
    }

    pub unsafe fn create_put(isolate: *mut Isolate) -> DirectHandle<Code> {
        // (table, entry, value, details)
        const { assert!(Self::PUT_PARAMS == 4) };
        rt::object!(
            asm_tester = CodeAssemblerTester::construct_with_parameter_count(
                isolate,
                js_parameter_count(Self::PUT_PARAMS),
                c"test".as_ptr()
            )
        );
        rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
        let table = CodeAssembler::parameter_swiss_name_dictionary(
            m as *mut CodeAssembler,
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_391_VALUE.p() }),
        );
        let entry = CodeAssembler::parameter::<Smi>(
            m as *mut CodeAssembler,
            2,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_510_VALUE.p() }),
        );
        let value = CodeAssembler::parameter_object(
            m as *mut CodeAssembler,
            3,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_126_VALUE.p() }),
        );
        let details = CodeAssembler::parameter::<Smi>(
            m as *mut CodeAssembler,
            4,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_323_VALUE.p() }),
        );
        let entry_intptr = CodeStubAssembler::smi_to_int_ptr(m, entry);
        CodeStubAssembler::store_value_by_key_index_swiss_name_dictionary(
            m,
            table,
            entry_intptr,
            value,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        CodeStubAssembler::store_details_by_key_index_swiss_name_dictionary(m, table, entry_intptr, details);
        CodeAssembler::return_(
            m as *mut CodeAssembler,
            TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(m)),
        );
        DirectHandle::from_handle(CodeAssemblerTester::generate_code_close_and_escape(asm_tester))
    }

    pub unsafe fn create_delete(isolate: *mut Isolate) -> DirectHandle<Code> {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !Self::is_enabled() {
            return DirectHandle::from_handle(Builtins::code_handle(Isolate::builtins(isolate), builtin::Illegal));
        }
        // (table, entry)
        const { assert!(Self::DELETE_PARAMS == 2) };
        rt::object!(
            asm_tester = CodeAssemblerTester::construct_with_parameter_count(
                isolate,
                js_parameter_count(Self::DELETE_PARAMS),
                c"test".as_ptr()
            )
        );
        rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
        {
            let table = CodeAssembler::parameter_swiss_name_dictionary(
                m as *mut CodeAssembler,
                1,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_466_VALUE.p() }),
            );
            let entry = CodeStubAssembler::smi_to_int_ptr(
                m,
                CodeAssembler::parameter::<Smi>(
                    m as *mut CodeAssembler,
                    2,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_36_VALUE.p() }),
                ),
            );
            rt::object!(
                TypedCodeAssemblerVariable<SwissNameDictionary>,
                shrunk_table_var = TypedCodeAssemblerVariable::<SwissNameDictionary>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF as u8 },
                >(table, m as *mut CodeAssembler)
            );
            rt::object!(
                done = CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
            );
            TorqueGeneratedExportedMacrosAssembler::SwissNameDictionaryDelete(
                &raw mut (*m).base_torque_generated_exported_macros_assembler,
                table,
                entry,
                done,
                shrunk_table_var,
            );
            CodeAssembler::goto(m as *mut CodeAssembler, done);
            CodeStubAssembler::bind(m, done);
            CodeAssembler::return_(
                m as *mut CodeAssembler,
                TNode::<Object>::from_t_node_swiss_name_dictionary(
                    TypedCodeAssemblerVariable::<SwissNameDictionary>::value(shrunk_table_var),
                ),
            );
        }
        DirectHandle::from_handle(CodeAssemblerTester::generate_code_close_and_escape(asm_tester))
    }

    pub unsafe fn create_add(isolate: *mut Isolate) -> DirectHandle<Code> {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !Self::is_enabled() {
            return DirectHandle::from_handle(Builtins::code_handle(Isolate::builtins(isolate), builtin::Illegal));
        }
        // (table, key, value, details)
        const { assert!(Self::ADD_PARAMS == 4) };
        rt::object!(
            asm_tester = CodeAssemblerTester::construct_with_parameter_count(
                isolate,
                js_parameter_count(Self::ADD_PARAMS),
                c"test".as_ptr()
            )
        );
        rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
        {
            let table = CodeAssembler::parameter_swiss_name_dictionary(
                m as *mut CodeAssembler,
                1,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_590_VALUE.p() }),
            );
            let key = CodeAssembler::parameter_name(
                m as *mut CodeAssembler,
                2,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_434_VALUE.p() }),
            );
            let value = CodeAssembler::parameter_object(
                m as *mut CodeAssembler,
                3,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_123_VALUE.p() }),
            );
            let details = CodeAssembler::parameter::<Smi>(
                m as *mut CodeAssembler,
                4,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_252_VALUE.p() }),
            );
            rt::object!(
                needs_resize =
                    CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
            );
            let d32 = CodeStubAssembler::smi_to_int32(m, details);
            let d = CodeAssembler::unchecked_cast_t_node::<Int32T, Uint8T>(m as *mut CodeAssembler, d32);
            CodeStubAssembler::swiss_name_dictionary_add(m, table, key, value, d, needs_resize);
            CodeAssembler::return_(
                m as *mut CodeAssembler,
                TNode::<Object>::from_t_node_true_read_only(CodeStubAssembler::true_constant(m)),
            );
            CodeStubAssembler::bind(m, needs_resize);
            CodeAssembler::return_(
                m as *mut CodeAssembler,
                TNode::<Object>::from_t_node_false_read_only(CodeStubAssembler::false_constant(m)),
            );
        }
        DirectHandle::from_handle(CodeAssemblerTester::generate_code_close_and_escape(asm_tester))
    }

    pub unsafe fn create_allocate(isolate: *mut Isolate) -> DirectHandle<Code> {
        // (capacity)
        const { assert!(Self::ALLOCATE_PARAMS == 1) };
        rt::object!(
            asm_tester = CodeAssemblerTester::construct_with_parameter_count(
                isolate,
                js_parameter_count(Self::ALLOCATE_PARAMS),
                c"test".as_ptr()
            )
        );
        rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
        let capacity = CodeStubAssembler::smi_to_int_ptr(
            m,
            CodeAssembler::parameter::<Smi>(
                m as *mut CodeAssembler,
                1,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_148_VALUE.p() }),
            ),
        );
        let table = CodeStubAssembler::allocate_swiss_name_dictionary_with_capacity(m, capacity);
        CodeAssembler::return_(m as *mut CodeAssembler, TNode::<Object>::from_t_node_swiss_name_dictionary(table));
        DirectHandle::from_handle(CodeAssemblerTester::generate_code_close_and_escape(asm_tester))
    }

    pub unsafe fn create_get_counts(isolate: *mut Isolate) -> DirectHandle<Code> {
        // (table)
        const { assert!(Self::GET_COUNTS_PARAMS == 1) };
        rt::object!(
            asm_tester = CodeAssemblerTester::construct_with_parameter_count(
                isolate,
                js_parameter_count(Self::GET_COUNTS_PARAMS),
                c"test".as_ptr()
            )
        );
        rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
        let table = CodeAssembler::parameter_swiss_name_dictionary(
            m as *mut CodeAssembler,
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_118_VALUE.p() }),
        );
        let capacity = CodeAssembler::change_int32_to_int_ptr(
            m as *mut CodeAssembler,
            TNode::<Word32T>::from_t_node_uint32_t(
                TorqueGeneratedExportedMacrosAssembler::LoadSwissNameDictionaryCapacity(
                    &raw mut (*m).base_torque_generated_exported_macros_assembler,
                    table,
                ),
            ),
        );
        let elements = CodeStubAssembler::load_swiss_name_dictionary_number_of_elements(m, table, capacity);
        let deleted = CodeStubAssembler::load_swiss_name_dictionary_number_of_deleted_elements(m, table, capacity);
        let mut results = CodeStubAssembler::allocate_zeroed_fixed_array(
            m,
            CodeAssembler::int_ptr_constant(m as *mut CodeAssembler, 3),
        );
        let check_and_add = CreateGetCountsClosure { m, results: &raw mut results };
        CreateGetCountsClosure::call(&raw const check_and_add, capacity, 0);
        CreateGetCountsClosure::call(&raw const check_and_add, elements, 1);
        CreateGetCountsClosure::call(&raw const check_and_add, deleted, 2);
        CodeAssembler::return_(m as *mut CodeAssembler, TNode::<Object>::from_t_node_fixed_array(results));
        DirectHandle::from_handle(CodeAssemblerTester::generate_code_close_and_escape(asm_tester))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateGetCountsClosure {
    pub m: *mut CodeStubAssembler,
    pub results: *mut TNode<FixedArray>,
}

impl CreateGetCountsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, value: TNode<IntPtrT>, array_index: i32) {
        let smi = CodeStubAssembler::smi_from_int_ptr((*this).m, value);
        CodeStubAssembler::store_fixed_array_element(
            (*this).m,
            *(*this).results,
            array_index,
            smi,
            CheckBounds::Always,
        );
    }
}

impl CSATestRunner {
    pub unsafe fn create_copy(isolate: *mut Isolate) -> DirectHandle<Code> {
        // (table)
        const { assert!(Self::COPY_PARAMS == 1) };
        rt::object!(
            asm_tester = CodeAssemblerTester::construct_with_parameter_count(
                isolate,
                js_parameter_count(Self::COPY_PARAMS),
                c"test".as_ptr()
            )
        );
        rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
        let table = CodeAssembler::parameter_swiss_name_dictionary(
            m as *mut CodeAssembler,
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_504_VALUE.p() }),
        );
        CodeAssembler::return_(
            m as *mut CodeAssembler,
            TNode::<Object>::from_t_node_swiss_name_dictionary(CodeStubAssembler::copy_swiss_name_dictionary(m, table)),
        );
        DirectHandle::from_handle(CodeAssemblerTester::generate_code_close_and_escape(asm_tester))
    }

    pub unsafe fn check_against_reference(this: *mut Self) {
        check!(
            SwissNameDictionary::equals_for_testing((*this).table.arrow().arrow().arrow(), (*this).reference.deref()),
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
pub struct SwissNameDictionaryCSATestAddAtBoundariesTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl SwissNameDictionaryCSATestAddAtBoundariesTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_add_at_boundaries(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSwissNameDictionaryCSATestAddAtBoundariesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AddAtBoundaries".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            UniquePtrSwissNameDictionaryCSATestAddAtBoundariesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SwissNameDictionaryCSATestAddAtBoundariesTest>>(TestFactoryImplVtable::<SwissNameDictionaryCSATestAddAtBoundariesTest>::new_swiss_name_dictionary_csa_test_add_at_boundaries_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestAllocationTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl SwissNameDictionaryCSATestAllocationTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_allocation(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_ALLOCATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_csa_test_allocation_test_test_info() {
    *SWISS_NAME_DICTIONARY_CSA_TEST_ALLOCATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSwissNameDictionaryCSATestAllocationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Allocation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            UniquePtrSwissNameDictionaryCSATestAllocationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SwissNameDictionaryCSATestAllocationTest>>(TestFactoryImplVtable::<SwissNameDictionaryCSATestAllocationTest>::new_swiss_name_dictionary_csa_test_allocation_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestAtFullCapacityTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl SwissNameDictionaryCSATestAtFullCapacityTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_at_full_capacity(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_AT_FULL_CAPACITY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_csa_test_at_full_capacity_test_test_info() {
    *SWISS_NAME_DICTIONARY_CSA_TEST_AT_FULL_CAPACITY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSwissNameDictionaryCSATestAtFullCapacityTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AtFullCapacity".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            UniquePtrSwissNameDictionaryCSATestAtFullCapacityTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SwissNameDictionaryCSATestAtFullCapacityTest>>(TestFactoryImplVtable::<SwissNameDictionaryCSATestAtFullCapacityTest>::new_swiss_name_dictionary_csa_test_at_full_capacity_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestBeyondInitialGroupTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl SwissNameDictionaryCSATestBeyondInitialGroupTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_beyond_initial_group(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_BEYOND_INITIAL_GROUP_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_csa_test_beyond_initial_group_test_test_info() {
    *SWISS_NAME_DICTIONARY_CSA_TEST_BEYOND_INITIAL_GROUP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSwissNameDictionaryCSATestBeyondInitialGroupTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BeyondInitialGroup".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            UniquePtrSwissNameDictionaryCSATestBeyondInitialGroupTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SwissNameDictionaryCSATestBeyondInitialGroupTest>>(TestFactoryImplVtable::<SwissNameDictionaryCSATestBeyondInitialGroupTest>::new_swiss_name_dictionary_csa_test_beyond_initial_group_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestCopyTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl SwissNameDictionaryCSATestCopyTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_copy(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_COPY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_csa_test_copy_test_test_info() {
    *SWISS_NAME_DICTIONARY_CSA_TEST_COPY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSwissNameDictionaryCSATestCopyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Copy".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            UniquePtrSwissNameDictionaryCSATestCopyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SwissNameDictionaryCSATestCopyTest>>(TestFactoryImplVtable::<SwissNameDictionaryCSATestCopyTest>::new_swiss_name_dictionary_csa_test_copy_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestDeleteAtBoundariesTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl SwissNameDictionaryCSATestDeleteAtBoundariesTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_delete_at_boundaries(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_DELETE_AT_BOUNDARIES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_csa_test_delete_at_boundaries_test_test_info() {
    *SWISS_NAME_DICTIONARY_CSA_TEST_DELETE_AT_BOUNDARIES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSwissNameDictionaryCSATestDeleteAtBoundariesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DeleteAtBoundaries".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            UniquePtrSwissNameDictionaryCSATestDeleteAtBoundariesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SwissNameDictionaryCSATestDeleteAtBoundariesTest>>(TestFactoryImplVtable::<SwissNameDictionaryCSATestDeleteAtBoundariesTest>::new_swiss_name_dictionary_csa_test_delete_at_boundaries_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestEmptyTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl SwissNameDictionaryCSATestEmptyTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_empty(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_EMPTY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_csa_test_empty_test_test_info() {
    *SWISS_NAME_DICTIONARY_CSA_TEST_EMPTY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSwissNameDictionaryCSATestEmptyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Empty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            UniquePtrSwissNameDictionaryCSATestEmptyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SwissNameDictionaryCSATestEmptyTest>>(TestFactoryImplVtable::<SwissNameDictionaryCSATestEmptyTest>::new_swiss_name_dictionary_csa_test_empty_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestEnumerationOrderTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl SwissNameDictionaryCSATestEnumerationOrderTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_enumeration_order(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_ENUMERATION_ORDER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_csa_test_enumeration_order_test_test_info() {
    *SWISS_NAME_DICTIONARY_CSA_TEST_ENUMERATION_ORDER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSwissNameDictionaryCSATestEnumerationOrderTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EnumerationOrder".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            UniquePtrSwissNameDictionaryCSATestEnumerationOrderTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SwissNameDictionaryCSATestEnumerationOrderTest>>(TestFactoryImplVtable::<SwissNameDictionaryCSATestEnumerationOrderTest>::new_swiss_name_dictionary_csa_test_enumeration_order_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestOverwritePresentAtBoundariesTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl SwissNameDictionaryCSATestOverwritePresentAtBoundariesTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_overwrite_present_at_boundaries(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_OVERWRITE_PRESENT_AT_BOUNDARIES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_csa_test_overwrite_present_at_boundaries_test_test_info() {
    *SWISS_NAME_DICTIONARY_CSA_TEST_OVERWRITE_PRESENT_AT_BOUNDARIES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSwissNameDictionaryCSATestOverwritePresentAtBoundariesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OverwritePresentAtBoundaries".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            UniquePtrSwissNameDictionaryCSATestOverwritePresentAtBoundariesTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<SwissNameDictionaryCSATestOverwritePresentAtBoundariesTest>,
                >(TestFactoryImplVtable::<
                    SwissNameDictionaryCSATestOverwritePresentAtBoundariesTest,
                >::new_swiss_name_dictionary_csa_test_overwrite_present_at_boundaries_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestReAddSameKeyTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl SwissNameDictionaryCSATestReAddSameKeyTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_re_add_same_key(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_RE_ADD_SAME_KEY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_csa_test_re_add_same_key_test_test_info() {
    *SWISS_NAME_DICTIONARY_CSA_TEST_RE_ADD_SAME_KEY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSwissNameDictionaryCSATestReAddSameKeyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReAddSameKey".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            UniquePtrSwissNameDictionaryCSATestReAddSameKeyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SwissNameDictionaryCSATestReAddSameKeyTest>>(TestFactoryImplVtable::<SwissNameDictionaryCSATestReAddSameKeyTest>::new_swiss_name_dictionary_csa_test_re_add_same_key_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestRehashInplaceTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl SwissNameDictionaryCSATestRehashInplaceTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_rehash_inplace(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_REHASH_INPLACE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_csa_test_rehash_inplace_test_test_info() {
    *SWISS_NAME_DICTIONARY_CSA_TEST_REHASH_INPLACE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSwissNameDictionaryCSATestRehashInplaceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RehashInplace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            UniquePtrSwissNameDictionaryCSATestRehashInplaceTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SwissNameDictionaryCSATestRehashInplaceTest>>(TestFactoryImplVtable::<SwissNameDictionaryCSATestRehashInplaceTest>::new_swiss_name_dictionary_csa_test_rehash_inplace_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestResize1Test {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl SwissNameDictionaryCSATestResize1Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_resize1(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_RESIZE1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_csa_test_resize1_test_test_info() {
    *SWISS_NAME_DICTIONARY_CSA_TEST_RESIZE1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSwissNameDictionaryCSATestResize1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Resize1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            UniquePtrSwissNameDictionaryCSATestResize1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SwissNameDictionaryCSATestResize1Test>>(TestFactoryImplVtable::<SwissNameDictionaryCSATestResize1Test>::new_swiss_name_dictionary_csa_test_resize1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestResize2Test {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl SwissNameDictionaryCSATestResize2Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_resize2(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_RESIZE2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_csa_test_resize2_test_test_info() {
    *SWISS_NAME_DICTIONARY_CSA_TEST_RESIZE2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSwissNameDictionaryCSATestResize2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Resize2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            UniquePtrSwissNameDictionaryCSATestResize2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SwissNameDictionaryCSATestResize2Test>>(TestFactoryImplVtable::<SwissNameDictionaryCSATestResize2Test>::new_swiss_name_dictionary_csa_test_resize2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestSameH2Test {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl SwissNameDictionaryCSATestSameH2Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_same_h2(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_SAME_H2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_csa_test_same_h2_test_test_info() {
    *SWISS_NAME_DICTIONARY_CSA_TEST_SAME_H2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSwissNameDictionaryCSATestSameH2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SameH2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            UniquePtrSwissNameDictionaryCSATestSameH2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SwissNameDictionaryCSATestSameH2Test>>(TestFactoryImplVtable::<SwissNameDictionaryCSATestSameH2Test>::new_swiss_name_dictionary_csa_test_same_h2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestShrinkOnDeleteTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl SwissNameDictionaryCSATestShrinkOnDeleteTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_shrink_on_delete(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_SHRINK_ON_DELETE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_csa_test_shrink_on_delete_test_test_info() {
    *SWISS_NAME_DICTIONARY_CSA_TEST_SHRINK_ON_DELETE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSwissNameDictionaryCSATestShrinkOnDeleteTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ShrinkOnDelete".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            UniquePtrSwissNameDictionaryCSATestShrinkOnDeleteTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SwissNameDictionaryCSATestShrinkOnDeleteTest>>(TestFactoryImplVtable::<SwissNameDictionaryCSATestShrinkOnDeleteTest>::new_swiss_name_dictionary_csa_test_shrink_on_delete_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestShrinkToInitialTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl SwissNameDictionaryCSATestShrinkToInitialTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_shrink_to_initial(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_SHRINK_TO_INITIAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_csa_test_shrink_to_initial_test_test_info() {
    *SWISS_NAME_DICTIONARY_CSA_TEST_SHRINK_TO_INITIAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSwissNameDictionaryCSATestShrinkToInitialTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ShrinkToInitial".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            UniquePtrSwissNameDictionaryCSATestShrinkToInitialTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SwissNameDictionaryCSATestShrinkToInitialTest>>(TestFactoryImplVtable::<SwissNameDictionaryCSATestShrinkToInitialTest>::new_swiss_name_dictionary_csa_test_shrink_to_initial_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestShrinkTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl SwissNameDictionaryCSATestShrinkTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_shrink(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_SHRINK_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_csa_test_shrink_test_test_info() {
    *SWISS_NAME_DICTIONARY_CSA_TEST_SHRINK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSwissNameDictionaryCSATestShrinkTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Shrink".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            UniquePtrSwissNameDictionaryCSATestShrinkTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SwissNameDictionaryCSATestShrinkTest>>(TestFactoryImplVtable::<SwissNameDictionaryCSATestShrinkTest>::new_swiss_name_dictionary_csa_test_shrink_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestSimpleAddTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl SwissNameDictionaryCSATestSimpleAddTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_simple_add(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_SIMPLE_ADD_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_csa_test_simple_add_test_test_info() {
    *SWISS_NAME_DICTIONARY_CSA_TEST_SIMPLE_ADD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSwissNameDictionaryCSATestSimpleAddTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SimpleAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            UniquePtrSwissNameDictionaryCSATestSimpleAddTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SwissNameDictionaryCSATestSimpleAddTest>>(TestFactoryImplVtable::<SwissNameDictionaryCSATestSimpleAddTest>::new_swiss_name_dictionary_csa_test_simple_add_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestSimpleDeleteTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl SwissNameDictionaryCSATestSimpleDeleteTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_simple_delete(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_SIMPLE_DELETE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_csa_test_simple_delete_test_test_info() {
    *SWISS_NAME_DICTIONARY_CSA_TEST_SIMPLE_DELETE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSwissNameDictionaryCSATestSimpleDeleteTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SimpleDelete".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            UniquePtrSwissNameDictionaryCSATestSimpleDeleteTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SwissNameDictionaryCSATestSimpleDeleteTest>>(TestFactoryImplVtable::<SwissNameDictionaryCSATestSimpleDeleteTest>::new_swiss_name_dictionary_csa_test_simple_delete_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestSimpleUpdateTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl SwissNameDictionaryCSATestSimpleUpdateTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_simple_update(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_SIMPLE_UPDATE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_csa_test_simple_update_test_test_info() {
    *SWISS_NAME_DICTIONARY_CSA_TEST_SIMPLE_UPDATE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSwissNameDictionaryCSATestSimpleUpdateTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SimpleUpdate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            UniquePtrSwissNameDictionaryCSATestSimpleUpdateTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SwissNameDictionaryCSATestSimpleUpdateTest>>(TestFactoryImplVtable::<SwissNameDictionaryCSATestSimpleUpdateTest>::new_swiss_name_dictionary_csa_test_simple_update_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestUpdateAtBoundariesTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl SwissNameDictionaryCSATestUpdateAtBoundariesTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_update_at_boundaries(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_UPDATE_AT_BOUNDARIES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_csa_test_update_at_boundaries_test_test_info() {
    *SWISS_NAME_DICTIONARY_CSA_TEST_UPDATE_AT_BOUNDARIES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSwissNameDictionaryCSATestUpdateAtBoundariesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"UpdateAtBoundaries".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            UniquePtrSwissNameDictionaryCSATestUpdateAtBoundariesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SwissNameDictionaryCSATestUpdateAtBoundariesTest>>(TestFactoryImplVtable::<SwissNameDictionaryCSATestUpdateAtBoundariesTest>::new_swiss_name_dictionary_csa_test_update_at_boundaries_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestWrapAroundTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl SwissNameDictionaryCSATestWrapAroundTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_wrap_around(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_WRAP_AROUND_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_csa_test_wrap_around_test_test_info() {
    *SWISS_NAME_DICTIONARY_CSA_TEST_WRAP_AROUND_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSwissNameDictionaryCSATestWrapAroundTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SwissNameDictionaryCSATest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WrapAround".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".as_ptr(),
                481,
            ),
            UniquePtrSwissNameDictionaryCSATestWrapAroundTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SwissNameDictionaryCSATestWrapAroundTest>>(TestFactoryImplVtable::<SwissNameDictionaryCSATestWrapAroundTest>::new_swiss_name_dictionary_csa_test_wrap_around_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryCSATestAddAtBoundariesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const SWISS_NAME_DICTIONARY_CSA_TEST_ADD_AT_BOUNDARIES_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

impl SwissNameDictionaryCSATestAllocationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const SWISS_NAME_DICTIONARY_CSA_TEST_ALLOCATION_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

impl SwissNameDictionaryCSATestAtFullCapacityTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const SWISS_NAME_DICTIONARY_CSA_TEST_AT_FULL_CAPACITY_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

impl SwissNameDictionaryCSATestBeyondInitialGroupTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const SWISS_NAME_DICTIONARY_CSA_TEST_BEYOND_INITIAL_GROUP_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

impl SwissNameDictionaryCSATestCopyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const SWISS_NAME_DICTIONARY_CSA_TEST_COPY_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

impl SwissNameDictionaryCSATestDeleteAtBoundariesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const SWISS_NAME_DICTIONARY_CSA_TEST_DELETE_AT_BOUNDARIES_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

impl SwissNameDictionaryCSATestEmptyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const SWISS_NAME_DICTIONARY_CSA_TEST_EMPTY_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

impl SwissNameDictionaryCSATestEnumerationOrderTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const SWISS_NAME_DICTIONARY_CSA_TEST_ENUMERATION_ORDER_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

impl SwissNameDictionaryCSATestOverwritePresentAtBoundariesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const SWISS_NAME_DICTIONARY_CSA_TEST_OVERWRITE_PRESENT_AT_BOUNDARIES_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

impl SwissNameDictionaryCSATestReAddSameKeyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const SWISS_NAME_DICTIONARY_CSA_TEST_RE_ADD_SAME_KEY_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

impl SwissNameDictionaryCSATestRehashInplaceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const SWISS_NAME_DICTIONARY_CSA_TEST_REHASH_INPLACE_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

impl SwissNameDictionaryCSATestResize1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const SWISS_NAME_DICTIONARY_CSA_TEST_RESIZE1_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

impl SwissNameDictionaryCSATestResize2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const SWISS_NAME_DICTIONARY_CSA_TEST_RESIZE2_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

impl SwissNameDictionaryCSATestSameH2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const SWISS_NAME_DICTIONARY_CSA_TEST_SAME_H2_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

impl SwissNameDictionaryCSATestShrinkOnDeleteTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const SWISS_NAME_DICTIONARY_CSA_TEST_SHRINK_ON_DELETE_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

impl SwissNameDictionaryCSATestShrinkToInitialTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const SWISS_NAME_DICTIONARY_CSA_TEST_SHRINK_TO_INITIAL_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

impl SwissNameDictionaryCSATestShrinkTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const SWISS_NAME_DICTIONARY_CSA_TEST_SHRINK_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

impl SwissNameDictionaryCSATestSimpleAddTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const SWISS_NAME_DICTIONARY_CSA_TEST_SIMPLE_ADD_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

impl SwissNameDictionaryCSATestSimpleDeleteTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const SWISS_NAME_DICTIONARY_CSA_TEST_SIMPLE_DELETE_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

impl SwissNameDictionaryCSATestSimpleUpdateTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const SWISS_NAME_DICTIONARY_CSA_TEST_SIMPLE_UPDATE_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

impl SwissNameDictionaryCSATestUpdateAtBoundariesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const SWISS_NAME_DICTIONARY_CSA_TEST_UPDATE_AT_BOUNDARIES_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

impl SwissNameDictionaryCSATestWrapAroundTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const SWISS_NAME_DICTIONARY_CSA_TEST_WRAP_AROUND_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestAddAtBoundariesTestVtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryCSATestAddAtBoundariesTest),
    pub delete: unsafe fn(*mut SwissNameDictionaryCSATestAddAtBoundariesTest),
    pub set_up: unsafe fn(*mut SwissNameDictionaryCSATestAddAtBoundariesTest),
    pub tear_down: unsafe fn(*mut SwissNameDictionaryCSATestAddAtBoundariesTest),
    pub test_body: unsafe fn(*mut SwissNameDictionaryCSATestAddAtBoundariesTest),
    pub setup: unsafe fn(*mut SwissNameDictionaryCSATestAddAtBoundariesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_ADD_AT_BOUNDARIES_TEST_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryCSATestAddAtBoundariesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryCSATestAddAtBoundariesTestVtable {
        destroy: SwissNameDictionaryCSATestAddAtBoundariesTest::destroy,
        delete: |p0| unsafe {
            SwissNameDictionaryCSATestAddAtBoundariesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissNameDictionaryCSATestAddAtBoundariesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestAllocationTestVtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryCSATestAllocationTest),
    pub delete: unsafe fn(*mut SwissNameDictionaryCSATestAllocationTest),
    pub set_up: unsafe fn(*mut SwissNameDictionaryCSATestAllocationTest),
    pub tear_down: unsafe fn(*mut SwissNameDictionaryCSATestAllocationTest),
    pub test_body: unsafe fn(*mut SwissNameDictionaryCSATestAllocationTest),
    pub setup: unsafe fn(*mut SwissNameDictionaryCSATestAllocationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_ALLOCATION_TEST_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryCSATestAllocationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryCSATestAllocationTestVtable {
        destroy: SwissNameDictionaryCSATestAllocationTest::destroy,
        delete: |p0| unsafe {
            SwissNameDictionaryCSATestAllocationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissNameDictionaryCSATestAllocationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestAtFullCapacityTestVtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryCSATestAtFullCapacityTest),
    pub delete: unsafe fn(*mut SwissNameDictionaryCSATestAtFullCapacityTest),
    pub set_up: unsafe fn(*mut SwissNameDictionaryCSATestAtFullCapacityTest),
    pub tear_down: unsafe fn(*mut SwissNameDictionaryCSATestAtFullCapacityTest),
    pub test_body: unsafe fn(*mut SwissNameDictionaryCSATestAtFullCapacityTest),
    pub setup: unsafe fn(*mut SwissNameDictionaryCSATestAtFullCapacityTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_AT_FULL_CAPACITY_TEST_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryCSATestAtFullCapacityTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryCSATestAtFullCapacityTestVtable {
        destroy: SwissNameDictionaryCSATestAtFullCapacityTest::destroy,
        delete: |p0| unsafe {
            SwissNameDictionaryCSATestAtFullCapacityTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissNameDictionaryCSATestAtFullCapacityTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestBeyondInitialGroupTestVtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryCSATestBeyondInitialGroupTest),
    pub delete: unsafe fn(*mut SwissNameDictionaryCSATestBeyondInitialGroupTest),
    pub set_up: unsafe fn(*mut SwissNameDictionaryCSATestBeyondInitialGroupTest),
    pub tear_down: unsafe fn(*mut SwissNameDictionaryCSATestBeyondInitialGroupTest),
    pub test_body: unsafe fn(*mut SwissNameDictionaryCSATestBeyondInitialGroupTest),
    pub setup: unsafe fn(*mut SwissNameDictionaryCSATestBeyondInitialGroupTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_BEYOND_INITIAL_GROUP_TEST_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryCSATestBeyondInitialGroupTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryCSATestBeyondInitialGroupTestVtable {
        destroy: SwissNameDictionaryCSATestBeyondInitialGroupTest::destroy,
        delete: |p0| unsafe {
            SwissNameDictionaryCSATestBeyondInitialGroupTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissNameDictionaryCSATestBeyondInitialGroupTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestCopyTestVtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryCSATestCopyTest),
    pub delete: unsafe fn(*mut SwissNameDictionaryCSATestCopyTest),
    pub set_up: unsafe fn(*mut SwissNameDictionaryCSATestCopyTest),
    pub tear_down: unsafe fn(*mut SwissNameDictionaryCSATestCopyTest),
    pub test_body: unsafe fn(*mut SwissNameDictionaryCSATestCopyTest),
    pub setup: unsafe fn(*mut SwissNameDictionaryCSATestCopyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_COPY_TEST_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryCSATestCopyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryCSATestCopyTestVtable {
        destroy: SwissNameDictionaryCSATestCopyTest::destroy,
        delete: |p0| unsafe {
            SwissNameDictionaryCSATestCopyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissNameDictionaryCSATestCopyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestDeleteAtBoundariesTestVtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryCSATestDeleteAtBoundariesTest),
    pub delete: unsafe fn(*mut SwissNameDictionaryCSATestDeleteAtBoundariesTest),
    pub set_up: unsafe fn(*mut SwissNameDictionaryCSATestDeleteAtBoundariesTest),
    pub tear_down: unsafe fn(*mut SwissNameDictionaryCSATestDeleteAtBoundariesTest),
    pub test_body: unsafe fn(*mut SwissNameDictionaryCSATestDeleteAtBoundariesTest),
    pub setup: unsafe fn(*mut SwissNameDictionaryCSATestDeleteAtBoundariesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_DELETE_AT_BOUNDARIES_TEST_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryCSATestDeleteAtBoundariesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryCSATestDeleteAtBoundariesTestVtable {
        destroy: SwissNameDictionaryCSATestDeleteAtBoundariesTest::destroy,
        delete: |p0| unsafe {
            SwissNameDictionaryCSATestDeleteAtBoundariesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissNameDictionaryCSATestDeleteAtBoundariesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestEmptyTestVtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryCSATestEmptyTest),
    pub delete: unsafe fn(*mut SwissNameDictionaryCSATestEmptyTest),
    pub set_up: unsafe fn(*mut SwissNameDictionaryCSATestEmptyTest),
    pub tear_down: unsafe fn(*mut SwissNameDictionaryCSATestEmptyTest),
    pub test_body: unsafe fn(*mut SwissNameDictionaryCSATestEmptyTest),
    pub setup: unsafe fn(*mut SwissNameDictionaryCSATestEmptyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_EMPTY_TEST_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryCSATestEmptyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryCSATestEmptyTestVtable {
        destroy: SwissNameDictionaryCSATestEmptyTest::destroy,
        delete: |p0| unsafe {
            SwissNameDictionaryCSATestEmptyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissNameDictionaryCSATestEmptyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestEnumerationOrderTestVtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryCSATestEnumerationOrderTest),
    pub delete: unsafe fn(*mut SwissNameDictionaryCSATestEnumerationOrderTest),
    pub set_up: unsafe fn(*mut SwissNameDictionaryCSATestEnumerationOrderTest),
    pub tear_down: unsafe fn(*mut SwissNameDictionaryCSATestEnumerationOrderTest),
    pub test_body: unsafe fn(*mut SwissNameDictionaryCSATestEnumerationOrderTest),
    pub setup: unsafe fn(*mut SwissNameDictionaryCSATestEnumerationOrderTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_ENUMERATION_ORDER_TEST_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryCSATestEnumerationOrderTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryCSATestEnumerationOrderTestVtable {
        destroy: SwissNameDictionaryCSATestEnumerationOrderTest::destroy,
        delete: |p0| unsafe {
            SwissNameDictionaryCSATestEnumerationOrderTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissNameDictionaryCSATestEnumerationOrderTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestOverwritePresentAtBoundariesTestVtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryCSATestOverwritePresentAtBoundariesTest),
    pub delete: unsafe fn(*mut SwissNameDictionaryCSATestOverwritePresentAtBoundariesTest),
    pub set_up: unsafe fn(*mut SwissNameDictionaryCSATestOverwritePresentAtBoundariesTest),
    pub tear_down: unsafe fn(*mut SwissNameDictionaryCSATestOverwritePresentAtBoundariesTest),
    pub test_body: unsafe fn(*mut SwissNameDictionaryCSATestOverwritePresentAtBoundariesTest),
    pub setup: unsafe fn(
        *mut SwissNameDictionaryCSATestOverwritePresentAtBoundariesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_OVERWRITE_PRESENT_AT_BOUNDARIES_TEST_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryCSATestOverwritePresentAtBoundariesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryCSATestOverwritePresentAtBoundariesTestVtable {
        destroy: SwissNameDictionaryCSATestOverwritePresentAtBoundariesTest::destroy,
        delete: |p0| unsafe {
            SwissNameDictionaryCSATestOverwritePresentAtBoundariesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissNameDictionaryCSATestOverwritePresentAtBoundariesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestReAddSameKeyTestVtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryCSATestReAddSameKeyTest),
    pub delete: unsafe fn(*mut SwissNameDictionaryCSATestReAddSameKeyTest),
    pub set_up: unsafe fn(*mut SwissNameDictionaryCSATestReAddSameKeyTest),
    pub tear_down: unsafe fn(*mut SwissNameDictionaryCSATestReAddSameKeyTest),
    pub test_body: unsafe fn(*mut SwissNameDictionaryCSATestReAddSameKeyTest),
    pub setup: unsafe fn(*mut SwissNameDictionaryCSATestReAddSameKeyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_RE_ADD_SAME_KEY_TEST_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryCSATestReAddSameKeyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryCSATestReAddSameKeyTestVtable {
        destroy: SwissNameDictionaryCSATestReAddSameKeyTest::destroy,
        delete: |p0| unsafe {
            SwissNameDictionaryCSATestReAddSameKeyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissNameDictionaryCSATestReAddSameKeyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestRehashInplaceTestVtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryCSATestRehashInplaceTest),
    pub delete: unsafe fn(*mut SwissNameDictionaryCSATestRehashInplaceTest),
    pub set_up: unsafe fn(*mut SwissNameDictionaryCSATestRehashInplaceTest),
    pub tear_down: unsafe fn(*mut SwissNameDictionaryCSATestRehashInplaceTest),
    pub test_body: unsafe fn(*mut SwissNameDictionaryCSATestRehashInplaceTest),
    pub setup: unsafe fn(*mut SwissNameDictionaryCSATestRehashInplaceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_REHASH_INPLACE_TEST_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryCSATestRehashInplaceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryCSATestRehashInplaceTestVtable {
        destroy: SwissNameDictionaryCSATestRehashInplaceTest::destroy,
        delete: |p0| unsafe {
            SwissNameDictionaryCSATestRehashInplaceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissNameDictionaryCSATestRehashInplaceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestResize1TestVtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryCSATestResize1Test),
    pub delete: unsafe fn(*mut SwissNameDictionaryCSATestResize1Test),
    pub set_up: unsafe fn(*mut SwissNameDictionaryCSATestResize1Test),
    pub tear_down: unsafe fn(*mut SwissNameDictionaryCSATestResize1Test),
    pub test_body: unsafe fn(*mut SwissNameDictionaryCSATestResize1Test),
    pub setup: unsafe fn(*mut SwissNameDictionaryCSATestResize1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_RESIZE1_TEST_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryCSATestResize1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryCSATestResize1TestVtable {
        destroy: SwissNameDictionaryCSATestResize1Test::destroy,
        delete: |p0| unsafe {
            SwissNameDictionaryCSATestResize1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissNameDictionaryCSATestResize1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestResize2TestVtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryCSATestResize2Test),
    pub delete: unsafe fn(*mut SwissNameDictionaryCSATestResize2Test),
    pub set_up: unsafe fn(*mut SwissNameDictionaryCSATestResize2Test),
    pub tear_down: unsafe fn(*mut SwissNameDictionaryCSATestResize2Test),
    pub test_body: unsafe fn(*mut SwissNameDictionaryCSATestResize2Test),
    pub setup: unsafe fn(*mut SwissNameDictionaryCSATestResize2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_RESIZE2_TEST_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryCSATestResize2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryCSATestResize2TestVtable {
        destroy: SwissNameDictionaryCSATestResize2Test::destroy,
        delete: |p0| unsafe {
            SwissNameDictionaryCSATestResize2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissNameDictionaryCSATestResize2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestSameH2TestVtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryCSATestSameH2Test),
    pub delete: unsafe fn(*mut SwissNameDictionaryCSATestSameH2Test),
    pub set_up: unsafe fn(*mut SwissNameDictionaryCSATestSameH2Test),
    pub tear_down: unsafe fn(*mut SwissNameDictionaryCSATestSameH2Test),
    pub test_body: unsafe fn(*mut SwissNameDictionaryCSATestSameH2Test),
    pub setup: unsafe fn(*mut SwissNameDictionaryCSATestSameH2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_SAME_H2_TEST_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryCSATestSameH2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryCSATestSameH2TestVtable {
        destroy: SwissNameDictionaryCSATestSameH2Test::destroy,
        delete: |p0| unsafe {
            SwissNameDictionaryCSATestSameH2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissNameDictionaryCSATestSameH2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestShrinkOnDeleteTestVtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryCSATestShrinkOnDeleteTest),
    pub delete: unsafe fn(*mut SwissNameDictionaryCSATestShrinkOnDeleteTest),
    pub set_up: unsafe fn(*mut SwissNameDictionaryCSATestShrinkOnDeleteTest),
    pub tear_down: unsafe fn(*mut SwissNameDictionaryCSATestShrinkOnDeleteTest),
    pub test_body: unsafe fn(*mut SwissNameDictionaryCSATestShrinkOnDeleteTest),
    pub setup: unsafe fn(*mut SwissNameDictionaryCSATestShrinkOnDeleteTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_SHRINK_ON_DELETE_TEST_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryCSATestShrinkOnDeleteTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryCSATestShrinkOnDeleteTestVtable {
        destroy: SwissNameDictionaryCSATestShrinkOnDeleteTest::destroy,
        delete: |p0| unsafe {
            SwissNameDictionaryCSATestShrinkOnDeleteTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissNameDictionaryCSATestShrinkOnDeleteTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestShrinkToInitialTestVtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryCSATestShrinkToInitialTest),
    pub delete: unsafe fn(*mut SwissNameDictionaryCSATestShrinkToInitialTest),
    pub set_up: unsafe fn(*mut SwissNameDictionaryCSATestShrinkToInitialTest),
    pub tear_down: unsafe fn(*mut SwissNameDictionaryCSATestShrinkToInitialTest),
    pub test_body: unsafe fn(*mut SwissNameDictionaryCSATestShrinkToInitialTest),
    pub setup: unsafe fn(*mut SwissNameDictionaryCSATestShrinkToInitialTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_SHRINK_TO_INITIAL_TEST_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryCSATestShrinkToInitialTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryCSATestShrinkToInitialTestVtable {
        destroy: SwissNameDictionaryCSATestShrinkToInitialTest::destroy,
        delete: |p0| unsafe {
            SwissNameDictionaryCSATestShrinkToInitialTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissNameDictionaryCSATestShrinkToInitialTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestShrinkTestVtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryCSATestShrinkTest),
    pub delete: unsafe fn(*mut SwissNameDictionaryCSATestShrinkTest),
    pub set_up: unsafe fn(*mut SwissNameDictionaryCSATestShrinkTest),
    pub tear_down: unsafe fn(*mut SwissNameDictionaryCSATestShrinkTest),
    pub test_body: unsafe fn(*mut SwissNameDictionaryCSATestShrinkTest),
    pub setup: unsafe fn(*mut SwissNameDictionaryCSATestShrinkTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_SHRINK_TEST_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryCSATestShrinkTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryCSATestShrinkTestVtable {
        destroy: SwissNameDictionaryCSATestShrinkTest::destroy,
        delete: |p0| unsafe {
            SwissNameDictionaryCSATestShrinkTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissNameDictionaryCSATestShrinkTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestSimpleAddTestVtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryCSATestSimpleAddTest),
    pub delete: unsafe fn(*mut SwissNameDictionaryCSATestSimpleAddTest),
    pub set_up: unsafe fn(*mut SwissNameDictionaryCSATestSimpleAddTest),
    pub tear_down: unsafe fn(*mut SwissNameDictionaryCSATestSimpleAddTest),
    pub test_body: unsafe fn(*mut SwissNameDictionaryCSATestSimpleAddTest),
    pub setup: unsafe fn(*mut SwissNameDictionaryCSATestSimpleAddTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_SIMPLE_ADD_TEST_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryCSATestSimpleAddTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryCSATestSimpleAddTestVtable {
        destroy: SwissNameDictionaryCSATestSimpleAddTest::destroy,
        delete: |p0| unsafe {
            SwissNameDictionaryCSATestSimpleAddTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissNameDictionaryCSATestSimpleAddTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestSimpleDeleteTestVtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryCSATestSimpleDeleteTest),
    pub delete: unsafe fn(*mut SwissNameDictionaryCSATestSimpleDeleteTest),
    pub set_up: unsafe fn(*mut SwissNameDictionaryCSATestSimpleDeleteTest),
    pub tear_down: unsafe fn(*mut SwissNameDictionaryCSATestSimpleDeleteTest),
    pub test_body: unsafe fn(*mut SwissNameDictionaryCSATestSimpleDeleteTest),
    pub setup: unsafe fn(*mut SwissNameDictionaryCSATestSimpleDeleteTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_SIMPLE_DELETE_TEST_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryCSATestSimpleDeleteTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryCSATestSimpleDeleteTestVtable {
        destroy: SwissNameDictionaryCSATestSimpleDeleteTest::destroy,
        delete: |p0| unsafe {
            SwissNameDictionaryCSATestSimpleDeleteTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissNameDictionaryCSATestSimpleDeleteTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestSimpleUpdateTestVtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryCSATestSimpleUpdateTest),
    pub delete: unsafe fn(*mut SwissNameDictionaryCSATestSimpleUpdateTest),
    pub set_up: unsafe fn(*mut SwissNameDictionaryCSATestSimpleUpdateTest),
    pub tear_down: unsafe fn(*mut SwissNameDictionaryCSATestSimpleUpdateTest),
    pub test_body: unsafe fn(*mut SwissNameDictionaryCSATestSimpleUpdateTest),
    pub setup: unsafe fn(*mut SwissNameDictionaryCSATestSimpleUpdateTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_SIMPLE_UPDATE_TEST_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryCSATestSimpleUpdateTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryCSATestSimpleUpdateTestVtable {
        destroy: SwissNameDictionaryCSATestSimpleUpdateTest::destroy,
        delete: |p0| unsafe {
            SwissNameDictionaryCSATestSimpleUpdateTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissNameDictionaryCSATestSimpleUpdateTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestUpdateAtBoundariesTestVtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryCSATestUpdateAtBoundariesTest),
    pub delete: unsafe fn(*mut SwissNameDictionaryCSATestUpdateAtBoundariesTest),
    pub set_up: unsafe fn(*mut SwissNameDictionaryCSATestUpdateAtBoundariesTest),
    pub tear_down: unsafe fn(*mut SwissNameDictionaryCSATestUpdateAtBoundariesTest),
    pub test_body: unsafe fn(*mut SwissNameDictionaryCSATestUpdateAtBoundariesTest),
    pub setup: unsafe fn(*mut SwissNameDictionaryCSATestUpdateAtBoundariesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_UPDATE_AT_BOUNDARIES_TEST_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryCSATestUpdateAtBoundariesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryCSATestUpdateAtBoundariesTestVtable {
        destroy: SwissNameDictionaryCSATestUpdateAtBoundariesTest::destroy,
        delete: |p0| unsafe {
            SwissNameDictionaryCSATestUpdateAtBoundariesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissNameDictionaryCSATestUpdateAtBoundariesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestWrapAroundTestVtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryCSATestWrapAroundTest),
    pub delete: unsafe fn(*mut SwissNameDictionaryCSATestWrapAroundTest),
    pub set_up: unsafe fn(*mut SwissNameDictionaryCSATestWrapAroundTest),
    pub tear_down: unsafe fn(*mut SwissNameDictionaryCSATestWrapAroundTest),
    pub test_body: unsafe fn(*mut SwissNameDictionaryCSATestWrapAroundTest),
    pub setup: unsafe fn(*mut SwissNameDictionaryCSATestWrapAroundTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_WRAP_AROUND_TEST_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryCSATestWrapAroundTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryCSATestWrapAroundTestVtable {
        destroy: SwissNameDictionaryCSATestWrapAroundTest::destroy,
        delete: |p0| unsafe {
            SwissNameDictionaryCSATestWrapAroundTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissNameDictionaryCSATestWrapAroundTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
