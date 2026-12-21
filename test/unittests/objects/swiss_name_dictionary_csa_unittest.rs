// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/swiss-name-dictionary-csa-unittest.cc

use std::ptr;
use crate::builtin_definitions::builtin;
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
use crate::lib::optional::optional_2;
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::lib::unordered_map::KeyCache;
use crate::lib::vector::vector;
use crate::src::base::logging::{check, check_gt, unreachable, v8_fatal};
use crate::src::builtins::copies::src::codegen::tnode::PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T;
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::cpu_features::{CpuFeature, CpuFeatures};
use crate::src::codegen::tnode::{Int32T, IntPtrT, TNode, Uint8T};
use crate::src::common::globals::{AllocationType, js_parameter_count};
use crate::src::compiler::code_assembler::{
    CheckBounds, CodeAssemblerLabel, CodeAssemblerLabelType, TypedCodeAssemblerVariable,
};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2, handle};
use crate::src::objects::code::Code;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::property_details::PropertyDetails;
use crate::src::objects::smi::Smi;
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::test_::common::code_assembler_tester::CodeAssemblerTester;
use crate::test_::shared::copies::src::base::logging::cmp_eq_impl_smi_object;
use crate::test_::unittests::compiler::function_tester::FunctionTester;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_162_VALUE, SOURCE_LOCATION_IMPL_170_VALUE, SOURCE_LOCATION_IMPL_172_VALUE,
    SOURCE_LOCATION_IMPL_264_VALUE, SOURCE_LOCATION_IMPL_319_VALUE, SOURCE_LOCATION_IMPL_381_VALUE,
    SOURCE_LOCATION_IMPL_453_VALUE, SOURCE_LOCATION_IMPL_470_VALUE, SOURCE_LOCATION_IMPL_4_VALUE,
    SOURCE_LOCATION_IMPL_504_VALUE, SOURCE_LOCATION_IMPL_507_VALUE, SOURCE_LOCATION_IMPL_522_VALUE,
    SOURCE_LOCATION_IMPL_534_VALUE, SOURCE_LOCATION_IMPL_53_VALUE, SOURCE_LOCATION_IMPL_577_VALUE,
    SOURCE_LOCATION_IMPL_582_VALUE, SOURCE_LOCATION_IMPL_593_VALUE,
};
use crate::test_::unittests::copies::src::codegen::tnode::PHI_MACHINE_REPRESENTATION_OF;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_native_context;
use crate::test_::unittests::objects::swiss_name_dictionary_shared_tests::SharedSwissTableTests;
use crate::test_::unittests::test_utils::{TestWithIsolate, TestWithNativeContext};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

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
    pub isolate: Ptr<Isolate>,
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

    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, initial_capacity: u32, keys: Ptr<KeyCache>) {
        self.m().table = <DirectHandle<SwissNameDictionary>>::new();
        self.m().isolate = isolate;
        self.m().reference = <DirectHandle<SwissNameDictionary>>::from_handle(
            self.isolate
                .factory()
                .new_swiss_name_dictionary_with_capacity::<Isolate>(initial_capacity, AllocationType::Young),
        );
        self.find_entry_ft.construct_with_code(isolate, Self::create_find_entry(isolate), Self::FIND_ENTRY_PARAMS);
        self.get_data_ft.construct_with_code(isolate, Self::create_get_data(isolate), Self::GET_DATA_PARAMS);
        self.put_ft.construct_with_code(isolate, Self::create_put(isolate), Self::PUT_PARAMS);
        self.delete_ft.construct_with_code(isolate, Self::create_delete(isolate), Self::DELETE_PARAMS);
        self.add_ft.construct_with_code(isolate, Self::create_add(isolate), Self::ADD_PARAMS);
        self.allocate_ft.construct_with_code(isolate, Self::create_allocate(isolate), Self::ALLOCATE_PARAMS);
        self.get_counts_ft.construct_with_code(isolate, Self::create_get_counts(isolate), Self::GET_COUNTS_PARAMS);
        self.copy_ft.construct_with_code(isolate, Self::create_copy(isolate), Self::COPY_PARAMS);
        self.allocate(handle(Smi::from_int(initial_capacity as i32), isolate));
    }

    pub unsafe fn add(
        &self,
        key: DirectHandle<Name>,
        value: DirectHandle<Object, Handle<Object>>,
        details: PropertyDetails,
    ) {
        let roots = ReadOnlyRoots::from_isolate(self.isolate);
        self.m().reference =
            SwissNameDictionary::add_direct_handle(self.isolate, self.reference, key, value, details, Ptr::null());
        let details_smi = handle::<_, Handle<Smi>>(details.as_smi(), self.isolate);
        let success = self.add_ft.call_checked_name(self.table, key, value, details_smi);
        if success.deref().base.base.eq(roots.false_value().base.base.base) {
            // |add_ft| does not resize and indicates the need to do so by returning
            // false.
            let capacity = self.table.capacity();
            let used_capacity = self.table.used_capacity();
            check_gt!(
                used_capacity.wrapping_add(1),
                SwissNameDictionary::max_usable_capacity(capacity),
                c"used_capacity + 1 > SwissNameDictionary::MaxUsableCapacity(capacity)"
            );
            self.m().table =
                SwissNameDictionary::add_direct_handle(self.isolate, self.table, key, value, details, Ptr::null());
        }
        self.check_against_reference();
    }

    pub unsafe fn allocate(&self, capacity: Handle<Smi>) {
        // We must handle |capacity| == 0 specially, because
        // allocate_swiss_name_dictionary (just like AllocateNameDictionary) always
        // returns a non-zero sized table.
        if capacity.deref_smi().value() == 0 {
            self.m().table = <DirectHandle<SwissNameDictionary>>::from_handle(
                self.isolate.factory().empty_swiss_property_dictionary(),
            );
        } else {
            self.m().table =
                self.allocate_ft.call_checked_3::<SwissNameDictionary, _, Handle_2<SwissNameDictionary>>(capacity);
        }
        self.check_against_reference();
    }

    pub unsafe fn find_entry(&self, key: DirectHandle<Name>) -> InternalIndex {
        let index = self.find_entry_ft.call_checked_2::<Smi, _, _, Handle<Smi>>(self.table, key).deref_smi();
        if index.value() == SwissNameDictionary::NOT_FOUND_SENTINEL {
            InternalIndex::not_found()
        } else {
            InternalIndex::new(index.value() as usize)
        }
    }

    // DCHECK(entry.is_found());
    pub unsafe fn get_data(&self, entry: InternalIndex) -> DirectHandle<FixedArray> {
        self.get_data_ft.call_checked_2::<FixedArray, _, _, Handle_2<FixedArray>>(
            self.table,
            handle::<_, Handle<Smi>>(Smi::from_int(entry.as_int()), self.isolate),
        )
    }

    pub unsafe fn check_counts(&self, capacity: optional_2<u32>, elements: optional_2<u32>, deleted: optional_2<u32>) {
        let counts = self.get_counts_ft.call_checked_3::<FixedArray, _, Handle_2<FixedArray>>(self.table);
        if capacity.has_value() {
            let _cmp = cmp_eq_impl_smi_object(Smi::from_int(*capacity.value_mut() as i32), counts.get(0));
            rt::check!(_cmp, v8_fatal, c"Smi::FromInt(capacity.value()) == counts->get(0)");
        }
        if elements.has_value() {
            let _cmp = cmp_eq_impl_smi_object(Smi::from_int(*elements.value_mut() as i32), counts.get(1));
            rt::check!(_cmp, v8_fatal, c"Smi::FromInt(elements.value()) == counts->get(1)");
        }
        if deleted.has_value() {
            let _cmp = cmp_eq_impl_smi_object(Smi::from_int(*deleted.value_mut() as i32), counts.get(2));
            rt::check!(_cmp, v8_fatal, c"Smi::FromInt(deleted.value()) == counts->get(2)");
        }
        self.check_against_reference();
    }

    pub unsafe fn check_enumeration_order(&self, expected_keys: Ptr<vector<string, allocator<string>>>) {
        // Not implemented in CSA. Making this a no-op (rather than forbidding
        // executing CSA tests with this operation) because CheckEnumerationOrder is
        // also used by some tests whose main goal is not to test the enumeration
        // order.
    }

    pub unsafe fn put(
        &self,
        entry: InternalIndex,
        new_value: DirectHandle<Object, Handle<Object>>,
        new_details: PropertyDetails,
    ) {
        rt::dcheck!(entry.is_found());
        self.reference.value_at_put_internal_index(entry, new_value.deref_object());
        self.reference.details_at_put_internal_index(entry, new_details);
        let entry_smi = handle::<_, Handle<Smi>>(Smi::from_int(entry.as_int()), self.isolate);
        let details_smi = handle::<_, Handle<Smi>>(new_details.as_smi(), self.isolate);
        self.put_ft.call_with_arg1_smi_handle_object(self.table, entry_smi, new_value, details_smi);
        self.check_against_reference();
    }

    pub unsafe fn delete(&self, entry: InternalIndex) {
        rt::dcheck!(entry.is_found());
        self.m().reference = SwissNameDictionary::delete_entry_direct_handle(self.isolate, self.reference, entry);
        let entry_smi = handle::<_, Handle<Smi>>(Smi::from_int(entry.as_int()), self.isolate);
        self.m().table = self
            .delete_ft
            .call_checked_2::<SwissNameDictionary, _, _, Handle_2<SwissNameDictionary>>(self.table, entry_smi);
        self.check_against_reference();
    }

    pub unsafe fn rehash_inplace(&self) {
        // There's no CSA version of this. Use is_runtime_test to ensure that we only
        // run a test using this if it's a runtime test.
        unreachable!()
    }

    pub unsafe fn shrink(&self) {
        // There's no CSA version of this. Use is_runtime_test to ensure that we only
        // run a test using this if it's a runtime test.
        unreachable!()
    }

    pub unsafe fn check_copy(&self) {
        let copy = self.copy_ft.call_checked_3::<SwissNameDictionary, _, Handle_2<SwissNameDictionary>>(self.table);
        check!(self.table.equals_for_testing(copy.deref()), c"table->EqualsForTesting(*copy)");
    }

    pub unsafe fn verify_heap(&self) {}

    pub unsafe fn print_table(&self) {}

    pub unsafe fn create_find_entry(isolate: Ptr<Isolate>) -> DirectHandle<Code> {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !Self::is_enabled() {
            return DirectHandle::from_handle(isolate.builtins().code_handle(builtin::Illegal));
        }
        // (table, key)
        const { assert!(Self::FIND_ENTRY_PARAMS == 2) };
        rt::object!(
            asm_tester = CodeAssemblerTester::construct_with_parameter_count(
                isolate,
                js_parameter_count(Self::FIND_ENTRY_PARAMS),
                c"test".p()
            )
        );
        rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
        {
            let table = m.parameter::<SwissNameDictionary>(
                1,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_172_VALUE.p() }),
            );
            let key = m.parameter::<Name>(
                2,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_264_VALUE.p() }),
            );
            rt::object!(done = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                entry_var = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(
                    m.int_ptr_constant(SwissNameDictionary::NOT_FOUND_SENTINEL as isize), m.cast()
                )
            );
            // |entry_var| defaults to |NOT_FOUND_SENTINEL| meaning that  one label
            // suffices.
            m.swiss_name_dictionary_find_entry(table, key, done, entry_var, done);
            m.bind(done);
            m.return_(TNode::from_t_node_smi(m.smi_from_int_ptr(entry_var.value())));
        }
        DirectHandle::from_handle(asm_tester.generate_code_close_and_escape())
    }

    /// Used to create the FunctionTesters above.
    pub unsafe fn create_get_data(isolate: Ptr<Isolate>) -> DirectHandle<Code> {
        // (table, entry)
        const { assert!(Self::GET_DATA_PARAMS == 2) };
        rt::object!(
            asm_tester = CodeAssemblerTester::construct_with_parameter_count(
                isolate,
                js_parameter_count(Self::GET_DATA_PARAMS),
                c"test".p()
            )
        );
        rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
        let table = m.parameter::<SwissNameDictionary>(
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_53_VALUE.p() }),
        );
        let entry = m.smi_to_int_ptr(m.parameter_2::<Smi>(
            2,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_453_VALUE.p() }),
        ));
        let data = m.allocate_zeroed_fixed_array(m.int_ptr_constant(3));
        let key = TNode::<Object>::from_t_node_name(m.load_swiss_name_dictionary_key(table, entry));
        let value = m.load_value_by_key_index_swiss_name_dictionary(table, entry);
        let details = m.smi_from_uint32(m.load_details_by_key_index_swiss_name_dictionary(table, entry));
        m.store_fixed_array_element_object(data, 0, key, WriteBarrierMode::UPDATE_WRITE_BARRIER, CheckBounds::Always);
        m.store_fixed_array_element_object(data, 1, value, WriteBarrierMode::UPDATE_WRITE_BARRIER, CheckBounds::Always);
        m.store_fixed_array_element(data, 2, details, CheckBounds::Always);
        m.return_(TNode::from_t_node_fixed_array(data));
        DirectHandle::from_handle(asm_tester.generate_code_close_and_escape())
    }

    pub unsafe fn create_put(isolate: Ptr<Isolate>) -> DirectHandle<Code> {
        // (table, entry, value, details)
        const { assert!(Self::PUT_PARAMS == 4) };
        rt::object!(
            asm_tester = CodeAssemblerTester::construct_with_parameter_count(
                isolate,
                js_parameter_count(Self::PUT_PARAMS),
                c"test".p()
            )
        );
        rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
        let table = m.parameter::<SwissNameDictionary>(
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_170_VALUE.p() }),
        );
        let entry = m.parameter_2::<Smi>(
            2,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_577_VALUE.p() }),
        );
        let value = m.parameter::<Object>(
            3,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_593_VALUE.p() }),
        );
        let details = m.parameter_2::<Smi>(
            4,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_319_VALUE.p() }),
        );
        let entry_intptr = m.smi_to_int_ptr(entry);
        m.store_value_by_key_index_swiss_name_dictionary(
            table,
            entry_intptr,
            value,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        m.store_details_by_key_index_swiss_name_dictionary(table, entry_intptr, details);
        m.return_(TNode::from_t_node_undefined_read_only(m.undefined_constant()));
        DirectHandle::from_handle(asm_tester.generate_code_close_and_escape())
    }

    pub unsafe fn create_delete(isolate: Ptr<Isolate>) -> DirectHandle<Code> {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !Self::is_enabled() {
            return DirectHandle::from_handle(isolate.builtins().code_handle(builtin::Illegal));
        }
        // (table, entry)
        const { assert!(Self::DELETE_PARAMS == 2) };
        rt::object!(
            asm_tester = CodeAssemblerTester::construct_with_parameter_count(
                isolate,
                js_parameter_count(Self::DELETE_PARAMS),
                c"test".p()
            )
        );
        rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
        {
            let table = m.parameter::<SwissNameDictionary>(
                1,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_470_VALUE.p() }),
            );
            let entry = m.smi_to_int_ptr(m.parameter_2::<Smi>(
                2,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_522_VALUE.p() }),
            ));
            rt::object!(
                TypedCodeAssemblerVariable<SwissNameDictionary>,
                shrunk_table_var = TypedCodeAssemblerVariable::<SwissNameDictionary>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF as u8 },
                >(table, m.cast())
            );
            rt::object!(done = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
            m.base_torque_generated_exported_macros_assembler.SwissNameDictionaryDelete(
                table,
                entry,
                done,
                shrunk_table_var,
            );
            m.goto(done);
            m.bind(done);
            m.return_(TNode::from_t_node_swiss_name_dictionary(shrunk_table_var.value()));
        }
        DirectHandle::from_handle(asm_tester.generate_code_close_and_escape())
    }

    pub unsafe fn create_add(isolate: Ptr<Isolate>) -> DirectHandle<Code> {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !Self::is_enabled() {
            return DirectHandle::from_handle(isolate.builtins().code_handle(builtin::Illegal));
        }
        // (table, key, value, details)
        const { assert!(Self::ADD_PARAMS == 4) };
        rt::object!(
            asm_tester = CodeAssemblerTester::construct_with_parameter_count(
                isolate,
                js_parameter_count(Self::ADD_PARAMS),
                c"test".p()
            )
        );
        rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
        {
            let table = m.parameter::<SwissNameDictionary>(
                1,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_4_VALUE.p() }),
            );
            let key = m.parameter::<Name>(
                2,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_582_VALUE.p() }),
            );
            let value = m.parameter::<Object>(
                3,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_504_VALUE.p() }),
            );
            let details = m.parameter_2::<Smi>(
                4,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_507_VALUE.p() }),
            );
            rt::object!(needs_resize = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
            let d32 = m.smi_to_int32(details);
            let d = m.unchecked_cast_t_node::<Uint8T, Int32T>(d32);
            m.swiss_name_dictionary_add(table, key, value, d, needs_resize);
            m.return_(TNode::from_t_node_true_read_only(m.true_constant()));
            m.bind(needs_resize);
            m.return_(TNode::from_t_node_false_read_only(m.false_constant()));
        }
        DirectHandle::from_handle(asm_tester.generate_code_close_and_escape())
    }

    pub unsafe fn create_allocate(isolate: Ptr<Isolate>) -> DirectHandle<Code> {
        // (capacity)
        const { assert!(Self::ALLOCATE_PARAMS == 1) };
        rt::object!(
            asm_tester = CodeAssemblerTester::construct_with_parameter_count(
                isolate,
                js_parameter_count(Self::ALLOCATE_PARAMS),
                c"test".p()
            )
        );
        rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
        let capacity = m.smi_to_int_ptr(m.parameter_2::<Smi>(
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_534_VALUE.p() }),
        ));
        let table = m.allocate_swiss_name_dictionary_with_capacity(capacity);
        m.return_(TNode::from_t_node_swiss_name_dictionary(table));
        DirectHandle::from_handle(asm_tester.generate_code_close_and_escape())
    }

    pub unsafe fn create_get_counts(isolate: Ptr<Isolate>) -> DirectHandle<Code> {
        // (table)
        const { assert!(Self::GET_COUNTS_PARAMS == 1) };
        rt::object!(
            asm_tester = CodeAssemblerTester::construct_with_parameter_count(
                isolate,
                js_parameter_count(Self::GET_COUNTS_PARAMS),
                c"test".p()
            )
        );
        rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
        {
            let table = m.parameter::<SwissNameDictionary>(
                1,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_381_VALUE.p() }),
            );
            let capacity = m.change_int32_to_int_ptr(TNode::from_t_node_uint32_t(
                m.base_torque_generated_exported_macros_assembler.LoadSwissNameDictionaryCapacity(table),
            ));
            let elements = m.load_swiss_name_dictionary_number_of_elements(table, capacity);
            let deleted = m.load_swiss_name_dictionary_number_of_deleted_elements(table, capacity);
            let results = m.allocate_zeroed_fixed_array(m.int_ptr_constant(3));
            let check_and_add = {
                let results = results.p();
                move |value: TNode<IntPtrT>, array_index: i32| {
                    let smi = m.smi_from_int_ptr(value);
                    m.store_fixed_array_element(*results, array_index, smi, CheckBounds::Always);
                }
            };
            check_and_add(capacity, 0);
            check_and_add(elements, 1);
            check_and_add(deleted, 2);
            m.return_(TNode::from_t_node_fixed_array(results));
        }
        DirectHandle::from_handle(asm_tester.generate_code_close_and_escape())
    }

    pub unsafe fn create_copy(isolate: Ptr<Isolate>) -> DirectHandle<Code> {
        // (table)
        const { assert!(Self::COPY_PARAMS == 1) };
        rt::object!(
            asm_tester = CodeAssemblerTester::construct_with_parameter_count(
                isolate,
                js_parameter_count(Self::COPY_PARAMS),
                c"test".p()
            )
        );
        rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
        let table = m.parameter::<SwissNameDictionary>(
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_162_VALUE.p() }),
        );
        m.return_(TNode::from_t_node_swiss_name_dictionary(m.copy_swiss_name_dictionary(table)));
        DirectHandle::from_handle(asm_tester.generate_code_close_and_escape())
    }

    pub unsafe fn check_against_reference(&self) {
        check!(self.table.equals_for_testing(self.reference.deref()), c"table->EqualsForTesting(*reference_)");
    }
}

/// Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
/// they were defined in this file, using the CSATestRunner. See comments in
/// swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
/// for details.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestAddAtBoundariesTest {
    pub base: TestWithNativeContext,
}

rt::derives!(SwissNameDictionaryCSATestAddAtBoundariesTest, base: TestWithNativeContext);

impl SwissNameDictionaryCSATestAddAtBoundariesTest {
    pub unsafe fn test_body(&self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_add_at_boundaries(TestWithIsolate::i_isolate(self));
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SwissNameDictionaryCSATest".p(), rt::zeroed!(allocator<i8>))).0), c"AddAtBoundaries".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 481)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), 481), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), 481), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSwissNameDictionaryCSATestAddAtBoundariesTest>(TestFactoryImpl::<SwissNameDictionaryCSATestAddAtBoundariesTest>::new_swiss_name_dictionary_csa_test_add_at_boundaries_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestAllocationTest {
    pub base: TestWithNativeContext,
}

rt::derives!(SwissNameDictionaryCSATestAllocationTest, base: TestWithNativeContext);

impl SwissNameDictionaryCSATestAllocationTest {
    pub unsafe fn test_body(&self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_allocation(TestWithIsolate::i_isolate(self));
    }
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_ALLOCATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_csa_test_allocation_test_test_info() {
    *SWISS_NAME_DICTIONARY_CSA_TEST_ALLOCATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SwissNameDictionaryCSATest".p(), rt::zeroed!(allocator<i8>))).0), c"Allocation".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 481)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), 481), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), 481), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSwissNameDictionaryCSATestAllocationTest>(TestFactoryImpl::<SwissNameDictionaryCSATestAllocationTest>::new_swiss_name_dictionary_csa_test_allocation_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestAtFullCapacityTest {
    pub base: TestWithNativeContext,
}

rt::derives!(SwissNameDictionaryCSATestAtFullCapacityTest, base: TestWithNativeContext);

impl SwissNameDictionaryCSATestAtFullCapacityTest {
    pub unsafe fn test_body(&self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_at_full_capacity(TestWithIsolate::i_isolate(self));
    }
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_AT_FULL_CAPACITY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_csa_test_at_full_capacity_test_test_info() {
    *SWISS_NAME_DICTIONARY_CSA_TEST_AT_FULL_CAPACITY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SwissNameDictionaryCSATest".p(), rt::zeroed!(allocator<i8>))).0), c"AtFullCapacity".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 481)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), 481), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), 481), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSwissNameDictionaryCSATestAtFullCapacityTest>(TestFactoryImpl::<SwissNameDictionaryCSATestAtFullCapacityTest>::new_swiss_name_dictionary_csa_test_at_full_capacity_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestBeyondInitialGroupTest {
    pub base: TestWithNativeContext,
}

rt::derives!(SwissNameDictionaryCSATestBeyondInitialGroupTest, base: TestWithNativeContext);

impl SwissNameDictionaryCSATestBeyondInitialGroupTest {
    pub unsafe fn test_body(&self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_beyond_initial_group(TestWithIsolate::i_isolate(self));
    }
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_BEYOND_INITIAL_GROUP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_csa_test_beyond_initial_group_test_test_info() {
    *SWISS_NAME_DICTIONARY_CSA_TEST_BEYOND_INITIAL_GROUP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SwissNameDictionaryCSATest".p(), rt::zeroed!(allocator<i8>))).0), c"BeyondInitialGroup".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 481)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), 481), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), 481), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSwissNameDictionaryCSATestBeyondInitialGroupTest>(TestFactoryImpl::<SwissNameDictionaryCSATestBeyondInitialGroupTest>::new_swiss_name_dictionary_csa_test_beyond_initial_group_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestCopyTest {
    pub base: TestWithNativeContext,
}

rt::derives!(SwissNameDictionaryCSATestCopyTest, base: TestWithNativeContext);

impl SwissNameDictionaryCSATestCopyTest {
    pub unsafe fn test_body(&self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_copy(TestWithIsolate::i_isolate(self));
    }
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_COPY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_csa_test_copy_test_test_info() {
    *SWISS_NAME_DICTIONARY_CSA_TEST_COPY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(
                &mut rt::scoped(string::with_value(c"SwissNameDictionaryCSATest".p(), rt::zeroed!(allocator<i8>))).0,
            ),
            c"Copy".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    481,
                ))
                .0,
            ),
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(),
                481,
            ),
            SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(),
                481,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSwissNameDictionaryCSATestCopyTest>(
                    TestFactoryImpl::<SwissNameDictionaryCSATestCopyTest>::new_swiss_name_dictionary_csa_test_copy_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestDeleteAtBoundariesTest {
    pub base: TestWithNativeContext,
}

rt::derives!(SwissNameDictionaryCSATestDeleteAtBoundariesTest, base: TestWithNativeContext);

impl SwissNameDictionaryCSATestDeleteAtBoundariesTest {
    pub unsafe fn test_body(&self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_delete_at_boundaries(TestWithIsolate::i_isolate(self));
    }
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_DELETE_AT_BOUNDARIES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_csa_test_delete_at_boundaries_test_test_info() {
    *SWISS_NAME_DICTIONARY_CSA_TEST_DELETE_AT_BOUNDARIES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SwissNameDictionaryCSATest".p(), rt::zeroed!(allocator<i8>))).0), c"DeleteAtBoundaries".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 481)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), 481), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), 481), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSwissNameDictionaryCSATestDeleteAtBoundariesTest>(TestFactoryImpl::<SwissNameDictionaryCSATestDeleteAtBoundariesTest>::new_swiss_name_dictionary_csa_test_delete_at_boundaries_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestEmptyTest {
    pub base: TestWithNativeContext,
}

rt::derives!(SwissNameDictionaryCSATestEmptyTest, base: TestWithNativeContext);

impl SwissNameDictionaryCSATestEmptyTest {
    pub unsafe fn test_body(&self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_empty(TestWithIsolate::i_isolate(self));
    }
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_EMPTY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_csa_test_empty_test_test_info() {
    *SWISS_NAME_DICTIONARY_CSA_TEST_EMPTY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SwissNameDictionaryCSATest".p(), rt::zeroed!(allocator<i8>))).0), c"Empty".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 481)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), 481), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), 481), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSwissNameDictionaryCSATestEmptyTest>(TestFactoryImpl::<SwissNameDictionaryCSATestEmptyTest>::new_swiss_name_dictionary_csa_test_empty_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestEnumerationOrderTest {
    pub base: TestWithNativeContext,
}

rt::derives!(SwissNameDictionaryCSATestEnumerationOrderTest, base: TestWithNativeContext);

impl SwissNameDictionaryCSATestEnumerationOrderTest {
    pub unsafe fn test_body(&self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_enumeration_order(TestWithIsolate::i_isolate(self));
    }
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_ENUMERATION_ORDER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_csa_test_enumeration_order_test_test_info() {
    *SWISS_NAME_DICTIONARY_CSA_TEST_ENUMERATION_ORDER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SwissNameDictionaryCSATest".p(), rt::zeroed!(allocator<i8>))).0), c"EnumerationOrder".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 481)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), 481), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), 481), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSwissNameDictionaryCSATestEnumerationOrderTest>(TestFactoryImpl::<SwissNameDictionaryCSATestEnumerationOrderTest>::new_swiss_name_dictionary_csa_test_enumeration_order_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestOverwritePresentAtBoundariesTest {
    pub base: TestWithNativeContext,
}

rt::derives!(SwissNameDictionaryCSATestOverwritePresentAtBoundariesTest, base: TestWithNativeContext);

impl SwissNameDictionaryCSATestOverwritePresentAtBoundariesTest {
    pub unsafe fn test_body(&self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_overwrite_present_at_boundaries(TestWithIsolate::i_isolate(self));
    }
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_OVERWRITE_PRESENT_AT_BOUNDARIES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_csa_test_overwrite_present_at_boundaries_test_test_info() {
    *SWISS_NAME_DICTIONARY_CSA_TEST_OVERWRITE_PRESENT_AT_BOUNDARIES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SwissNameDictionaryCSATest".p(), rt::zeroed!(allocator<i8>))).0), c"OverwritePresentAtBoundaries".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 481)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), 481), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), 481), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSwissNameDictionaryCSATestOverwritePresentAtBoundariesTest>(TestFactoryImpl::<SwissNameDictionaryCSATestOverwritePresentAtBoundariesTest>::new_swiss_name_dictionary_csa_test_overwrite_present_at_boundaries_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestReAddSameKeyTest {
    pub base: TestWithNativeContext,
}

rt::derives!(SwissNameDictionaryCSATestReAddSameKeyTest, base: TestWithNativeContext);

impl SwissNameDictionaryCSATestReAddSameKeyTest {
    pub unsafe fn test_body(&self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_re_add_same_key(TestWithIsolate::i_isolate(self));
    }
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_RE_ADD_SAME_KEY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_csa_test_re_add_same_key_test_test_info() {
    *SWISS_NAME_DICTIONARY_CSA_TEST_RE_ADD_SAME_KEY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SwissNameDictionaryCSATest".p(), rt::zeroed!(allocator<i8>))).0), c"ReAddSameKey".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 481)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), 481), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), 481), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSwissNameDictionaryCSATestReAddSameKeyTest>(TestFactoryImpl::<SwissNameDictionaryCSATestReAddSameKeyTest>::new_swiss_name_dictionary_csa_test_re_add_same_key_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestRehashInplaceTest {
    pub base: TestWithNativeContext,
}

rt::derives!(SwissNameDictionaryCSATestRehashInplaceTest, base: TestWithNativeContext);

impl SwissNameDictionaryCSATestRehashInplaceTest {
    pub unsafe fn test_body(&self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_rehash_inplace(TestWithIsolate::i_isolate(self));
    }
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_REHASH_INPLACE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_csa_test_rehash_inplace_test_test_info() {
    *SWISS_NAME_DICTIONARY_CSA_TEST_REHASH_INPLACE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SwissNameDictionaryCSATest".p(), rt::zeroed!(allocator<i8>))).0), c"RehashInplace".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 481)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), 481), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), 481), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSwissNameDictionaryCSATestRehashInplaceTest>(TestFactoryImpl::<SwissNameDictionaryCSATestRehashInplaceTest>::new_swiss_name_dictionary_csa_test_rehash_inplace_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestResize1Test {
    pub base: TestWithNativeContext,
}

rt::derives!(SwissNameDictionaryCSATestResize1Test, base: TestWithNativeContext);

impl SwissNameDictionaryCSATestResize1Test {
    pub unsafe fn test_body(&self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_resize1(TestWithIsolate::i_isolate(self));
    }
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_RESIZE1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_csa_test_resize1_test_test_info() {
    *SWISS_NAME_DICTIONARY_CSA_TEST_RESIZE1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SwissNameDictionaryCSATest".p(), rt::zeroed!(allocator<i8>))).0), c"Resize1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 481)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), 481), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), 481), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSwissNameDictionaryCSATestResize1Test>(TestFactoryImpl::<SwissNameDictionaryCSATestResize1Test>::new_swiss_name_dictionary_csa_test_resize1_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestResize2Test {
    pub base: TestWithNativeContext,
}

rt::derives!(SwissNameDictionaryCSATestResize2Test, base: TestWithNativeContext);

impl SwissNameDictionaryCSATestResize2Test {
    pub unsafe fn test_body(&self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_resize2(TestWithIsolate::i_isolate(self));
    }
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_RESIZE2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_csa_test_resize2_test_test_info() {
    *SWISS_NAME_DICTIONARY_CSA_TEST_RESIZE2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SwissNameDictionaryCSATest".p(), rt::zeroed!(allocator<i8>))).0), c"Resize2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 481)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), 481), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), 481), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSwissNameDictionaryCSATestResize2Test>(TestFactoryImpl::<SwissNameDictionaryCSATestResize2Test>::new_swiss_name_dictionary_csa_test_resize2_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestSameH2Test {
    pub base: TestWithNativeContext,
}

rt::derives!(SwissNameDictionaryCSATestSameH2Test, base: TestWithNativeContext);

impl SwissNameDictionaryCSATestSameH2Test {
    pub unsafe fn test_body(&self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_same_h2(TestWithIsolate::i_isolate(self));
    }
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_SAME_H2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_csa_test_same_h2_test_test_info() {
    *SWISS_NAME_DICTIONARY_CSA_TEST_SAME_H2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SwissNameDictionaryCSATest".p(), rt::zeroed!(allocator<i8>))).0), c"SameH2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 481)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), 481), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), 481), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSwissNameDictionaryCSATestSameH2Test>(TestFactoryImpl::<SwissNameDictionaryCSATestSameH2Test>::new_swiss_name_dictionary_csa_test_same_h2_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestShrinkOnDeleteTest {
    pub base: TestWithNativeContext,
}

rt::derives!(SwissNameDictionaryCSATestShrinkOnDeleteTest, base: TestWithNativeContext);

impl SwissNameDictionaryCSATestShrinkOnDeleteTest {
    pub unsafe fn test_body(&self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_shrink_on_delete(TestWithIsolate::i_isolate(self));
    }
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_SHRINK_ON_DELETE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_csa_test_shrink_on_delete_test_test_info() {
    *SWISS_NAME_DICTIONARY_CSA_TEST_SHRINK_ON_DELETE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SwissNameDictionaryCSATest".p(), rt::zeroed!(allocator<i8>))).0), c"ShrinkOnDelete".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 481)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), 481), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), 481), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSwissNameDictionaryCSATestShrinkOnDeleteTest>(TestFactoryImpl::<SwissNameDictionaryCSATestShrinkOnDeleteTest>::new_swiss_name_dictionary_csa_test_shrink_on_delete_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestShrinkToInitialTest {
    pub base: TestWithNativeContext,
}

rt::derives!(SwissNameDictionaryCSATestShrinkToInitialTest, base: TestWithNativeContext);

impl SwissNameDictionaryCSATestShrinkToInitialTest {
    pub unsafe fn test_body(&self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_shrink_to_initial(TestWithIsolate::i_isolate(self));
    }
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_SHRINK_TO_INITIAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_csa_test_shrink_to_initial_test_test_info() {
    *SWISS_NAME_DICTIONARY_CSA_TEST_SHRINK_TO_INITIAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SwissNameDictionaryCSATest".p(), rt::zeroed!(allocator<i8>))).0), c"ShrinkToInitial".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 481)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), 481), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), 481), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSwissNameDictionaryCSATestShrinkToInitialTest>(TestFactoryImpl::<SwissNameDictionaryCSATestShrinkToInitialTest>::new_swiss_name_dictionary_csa_test_shrink_to_initial_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestShrinkTest {
    pub base: TestWithNativeContext,
}

rt::derives!(SwissNameDictionaryCSATestShrinkTest, base: TestWithNativeContext);

impl SwissNameDictionaryCSATestShrinkTest {
    pub unsafe fn test_body(&self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_shrink(TestWithIsolate::i_isolate(self));
    }
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_SHRINK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_csa_test_shrink_test_test_info() {
    *SWISS_NAME_DICTIONARY_CSA_TEST_SHRINK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SwissNameDictionaryCSATest".p(), rt::zeroed!(allocator<i8>))).0), c"Shrink".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 481)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), 481), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), 481), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSwissNameDictionaryCSATestShrinkTest>(TestFactoryImpl::<SwissNameDictionaryCSATestShrinkTest>::new_swiss_name_dictionary_csa_test_shrink_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestSimpleAddTest {
    pub base: TestWithNativeContext,
}

rt::derives!(SwissNameDictionaryCSATestSimpleAddTest, base: TestWithNativeContext);

impl SwissNameDictionaryCSATestSimpleAddTest {
    pub unsafe fn test_body(&self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_simple_add(TestWithIsolate::i_isolate(self));
    }
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_SIMPLE_ADD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_csa_test_simple_add_test_test_info() {
    *SWISS_NAME_DICTIONARY_CSA_TEST_SIMPLE_ADD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SwissNameDictionaryCSATest".p(), rt::zeroed!(allocator<i8>))).0), c"SimpleAdd".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 481)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), 481), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), 481), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSwissNameDictionaryCSATestSimpleAddTest>(TestFactoryImpl::<SwissNameDictionaryCSATestSimpleAddTest>::new_swiss_name_dictionary_csa_test_simple_add_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestSimpleDeleteTest {
    pub base: TestWithNativeContext,
}

rt::derives!(SwissNameDictionaryCSATestSimpleDeleteTest, base: TestWithNativeContext);

impl SwissNameDictionaryCSATestSimpleDeleteTest {
    pub unsafe fn test_body(&self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_simple_delete(TestWithIsolate::i_isolate(self));
    }
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_SIMPLE_DELETE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_csa_test_simple_delete_test_test_info() {
    *SWISS_NAME_DICTIONARY_CSA_TEST_SIMPLE_DELETE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SwissNameDictionaryCSATest".p(), rt::zeroed!(allocator<i8>))).0), c"SimpleDelete".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 481)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), 481), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), 481), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSwissNameDictionaryCSATestSimpleDeleteTest>(TestFactoryImpl::<SwissNameDictionaryCSATestSimpleDeleteTest>::new_swiss_name_dictionary_csa_test_simple_delete_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestSimpleUpdateTest {
    pub base: TestWithNativeContext,
}

rt::derives!(SwissNameDictionaryCSATestSimpleUpdateTest, base: TestWithNativeContext);

impl SwissNameDictionaryCSATestSimpleUpdateTest {
    pub unsafe fn test_body(&self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_simple_update(TestWithIsolate::i_isolate(self));
    }
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_SIMPLE_UPDATE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_csa_test_simple_update_test_test_info() {
    *SWISS_NAME_DICTIONARY_CSA_TEST_SIMPLE_UPDATE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SwissNameDictionaryCSATest".p(), rt::zeroed!(allocator<i8>))).0), c"SimpleUpdate".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 481)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), 481), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), 481), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSwissNameDictionaryCSATestSimpleUpdateTest>(TestFactoryImpl::<SwissNameDictionaryCSATestSimpleUpdateTest>::new_swiss_name_dictionary_csa_test_simple_update_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestUpdateAtBoundariesTest {
    pub base: TestWithNativeContext,
}

rt::derives!(SwissNameDictionaryCSATestUpdateAtBoundariesTest, base: TestWithNativeContext);

impl SwissNameDictionaryCSATestUpdateAtBoundariesTest {
    pub unsafe fn test_body(&self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_update_at_boundaries(TestWithIsolate::i_isolate(self));
    }
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_UPDATE_AT_BOUNDARIES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_csa_test_update_at_boundaries_test_test_info() {
    *SWISS_NAME_DICTIONARY_CSA_TEST_UPDATE_AT_BOUNDARIES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SwissNameDictionaryCSATest".p(), rt::zeroed!(allocator<i8>))).0), c"UpdateAtBoundaries".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 481)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), 481), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), 481), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSwissNameDictionaryCSATestUpdateAtBoundariesTest>(TestFactoryImpl::<SwissNameDictionaryCSATestUpdateAtBoundariesTest>::new_swiss_name_dictionary_csa_test_update_at_boundaries_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryCSATestWrapAroundTest {
    pub base: TestWithNativeContext,
}

rt::derives!(SwissNameDictionaryCSATestWrapAroundTest, base: TestWithNativeContext);

impl SwissNameDictionaryCSATestWrapAroundTest {
    pub unsafe fn test_body(&self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<CSATestRunner>::test_wrap_around(TestWithIsolate::i_isolate(self));
    }
}

pub static SWISS_NAME_DICTIONARY_CSA_TEST_WRAP_AROUND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_csa_test_wrap_around_test_test_info() {
    *SWISS_NAME_DICTIONARY_CSA_TEST_WRAP_AROUND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SwissNameDictionaryCSATest".p(), rt::zeroed!(allocator<i8>))).0), c"WrapAround".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 481)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), 481), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-csa-unittest.cc".p(), 481), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSwissNameDictionaryCSATestWrapAroundTest>(TestFactoryImpl::<SwissNameDictionaryCSATestWrapAroundTest>::new_swiss_name_dictionary_csa_test_wrap_around_test())).0).release().cast())
    };
}

impl SwissNameDictionaryCSATestAddAtBoundariesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SWISS_NAME_DICTIONARY_CSA_TEST_ADD_AT_BOUNDARIES_TEST_VTABLE));
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

impl SwissNameDictionaryCSATestAllocationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SWISS_NAME_DICTIONARY_CSA_TEST_ALLOCATION_TEST_VTABLE));
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

impl SwissNameDictionaryCSATestAtFullCapacityTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SWISS_NAME_DICTIONARY_CSA_TEST_AT_FULL_CAPACITY_TEST_VTABLE));
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

impl SwissNameDictionaryCSATestBeyondInitialGroupTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SWISS_NAME_DICTIONARY_CSA_TEST_BEYOND_INITIAL_GROUP_TEST_VTABLE));
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

impl SwissNameDictionaryCSATestCopyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SWISS_NAME_DICTIONARY_CSA_TEST_COPY_TEST_VTABLE));
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

impl SwissNameDictionaryCSATestDeleteAtBoundariesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SWISS_NAME_DICTIONARY_CSA_TEST_DELETE_AT_BOUNDARIES_TEST_VTABLE));
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

impl SwissNameDictionaryCSATestEmptyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SWISS_NAME_DICTIONARY_CSA_TEST_EMPTY_TEST_VTABLE));
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

impl SwissNameDictionaryCSATestEnumerationOrderTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SWISS_NAME_DICTIONARY_CSA_TEST_ENUMERATION_ORDER_TEST_VTABLE));
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

impl SwissNameDictionaryCSATestOverwritePresentAtBoundariesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SWISS_NAME_DICTIONARY_CSA_TEST_OVERWRITE_PRESENT_AT_BOUNDARIES_TEST_VTABLE));
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

impl SwissNameDictionaryCSATestReAddSameKeyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SWISS_NAME_DICTIONARY_CSA_TEST_RE_ADD_SAME_KEY_TEST_VTABLE));
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

impl SwissNameDictionaryCSATestRehashInplaceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SWISS_NAME_DICTIONARY_CSA_TEST_REHASH_INPLACE_TEST_VTABLE));
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

impl SwissNameDictionaryCSATestResize1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SWISS_NAME_DICTIONARY_CSA_TEST_RESIZE1_TEST_VTABLE));
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

impl SwissNameDictionaryCSATestResize2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SWISS_NAME_DICTIONARY_CSA_TEST_RESIZE2_TEST_VTABLE));
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

impl SwissNameDictionaryCSATestSameH2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SWISS_NAME_DICTIONARY_CSA_TEST_SAME_H2_TEST_VTABLE));
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

impl SwissNameDictionaryCSATestShrinkOnDeleteTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SWISS_NAME_DICTIONARY_CSA_TEST_SHRINK_ON_DELETE_TEST_VTABLE));
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

impl SwissNameDictionaryCSATestShrinkToInitialTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SWISS_NAME_DICTIONARY_CSA_TEST_SHRINK_TO_INITIAL_TEST_VTABLE));
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

impl SwissNameDictionaryCSATestShrinkTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SWISS_NAME_DICTIONARY_CSA_TEST_SHRINK_TEST_VTABLE));
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

impl SwissNameDictionaryCSATestSimpleAddTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SWISS_NAME_DICTIONARY_CSA_TEST_SIMPLE_ADD_TEST_VTABLE));
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

impl SwissNameDictionaryCSATestSimpleDeleteTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SWISS_NAME_DICTIONARY_CSA_TEST_SIMPLE_DELETE_TEST_VTABLE));
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

impl SwissNameDictionaryCSATestSimpleUpdateTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SWISS_NAME_DICTIONARY_CSA_TEST_SIMPLE_UPDATE_TEST_VTABLE));
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

impl SwissNameDictionaryCSATestUpdateAtBoundariesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SWISS_NAME_DICTIONARY_CSA_TEST_UPDATE_AT_BOUNDARIES_TEST_VTABLE));
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

impl SwissNameDictionaryCSATestWrapAroundTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SWISS_NAME_DICTIONARY_CSA_TEST_WRAP_AROUND_TEST_VTABLE));
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the CSATestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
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
    type_info: ptr::null(),
    slots: SwissNameDictionaryCSATestAddAtBoundariesTestVtable {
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
    type_info: ptr::null(),
    slots: SwissNameDictionaryCSATestAllocationTestVtable {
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
    type_info: ptr::null(),
    slots: SwissNameDictionaryCSATestAtFullCapacityTestVtable {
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
    type_info: ptr::null(),
    slots: SwissNameDictionaryCSATestBeyondInitialGroupTestVtable {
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
    type_info: ptr::null(),
    slots: SwissNameDictionaryCSATestCopyTestVtable {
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
    type_info: ptr::null(),
    slots: SwissNameDictionaryCSATestDeleteAtBoundariesTestVtable {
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
    type_info: ptr::null(),
    slots: SwissNameDictionaryCSATestEmptyTestVtable {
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
    type_info: ptr::null(),
    slots: SwissNameDictionaryCSATestEnumerationOrderTestVtable {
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
    type_info: ptr::null(),
    slots: SwissNameDictionaryCSATestOverwritePresentAtBoundariesTestVtable {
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
    type_info: ptr::null(),
    slots: SwissNameDictionaryCSATestReAddSameKeyTestVtable {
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
    type_info: ptr::null(),
    slots: SwissNameDictionaryCSATestRehashInplaceTestVtable {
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
    type_info: ptr::null(),
    slots: SwissNameDictionaryCSATestResize1TestVtable {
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
    type_info: ptr::null(),
    slots: SwissNameDictionaryCSATestResize2TestVtable {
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
    type_info: ptr::null(),
    slots: SwissNameDictionaryCSATestSameH2TestVtable {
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
    type_info: ptr::null(),
    slots: SwissNameDictionaryCSATestShrinkOnDeleteTestVtable {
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
    type_info: ptr::null(),
    slots: SwissNameDictionaryCSATestShrinkToInitialTestVtable {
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
    type_info: ptr::null(),
    slots: SwissNameDictionaryCSATestShrinkTestVtable {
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
    type_info: ptr::null(),
    slots: SwissNameDictionaryCSATestSimpleAddTestVtable {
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
    type_info: ptr::null(),
    slots: SwissNameDictionaryCSATestSimpleDeleteTestVtable {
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
    type_info: ptr::null(),
    slots: SwissNameDictionaryCSATestSimpleUpdateTestVtable {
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
    type_info: ptr::null(),
    slots: SwissNameDictionaryCSATestUpdateAtBoundariesTestVtable {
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
    type_info: ptr::null(),
    slots: SwissNameDictionaryCSATestWrapAroundTestVtable {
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
