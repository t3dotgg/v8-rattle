// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/descriptor-array-unittest.cc

use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{
    UniquePtrDescriptorArrayTestDescriptorArrayHashCollisionMassiveTest,
    UniquePtrDescriptorArrayTestDescriptorArrayHashCollisionTest,
    UniquePtrDescriptorArrayTestTransitionArrayHashCollisionMassiveTest,
    UniquePtrDescriptorArrayTestTransitionArrayHashCollisionTest, allocator, make_unique,
};
use crate::lib::source_location::source_location;
use crate::lib::string::basic_string;
use crate::lib::vector::{VectorMapHandleAllocator, VectorNameHandleAllocator};
use crate::src::base::bit_field::BitFieldU32_2_30;
use crate::src::base::logging::{check, check_eq, cmp_eq_impl_tagged_object_2, cmp_eq_impl_tagged_tagged, v8_fatal};
use crate::src::base::vector::{ConstVector, one_byte_vector};
use crate::src::builtins::copies::src::codegen::tnode::PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T;
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::tnode::{IntPtrT, TNode};
use crate::src::common::globals::{TAGGED_SIZE, js_parameter_count};
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerCheckedNode, CodeAssemblerLabel, CodeAssemblerLabelType, TypedCodeAssemblerVariable,
};
use crate::src::copies::base::logging::cmp_eq_impl_u32;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::code::Code;
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::field_type::FieldType;
use crate::src::objects::fixed_array::WeakFixedArray;
use crate::src::objects::heap_object::{HeapObject, is_map};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::map::Map;
use crate::src::objects::name::{HashFieldType, Name, is_unique_name_name};
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::{Object, TransitionFlag};
use crate::src::objects::property_details::{
    MAX_NUMBER_OF_DESCRIPTORS, NONE, PropertyConstness, PropertyKind, Representation,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::InternalizedString;
use crate::src::objects::tagged::Tagged;
use crate::src::objects::transitions::{TransitionArray, TransitionsAccessor};
use crate::test_::common::code_assembler_tester::CodeAssemblerTester;
use crate::test_::unittests::compiler::function_tester::FunctionTester;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_231_VALUE, SOURCE_LOCATION_IMPL_388_VALUE, SOURCE_LOCATION_IMPL_427_VALUE,
    SOURCE_LOCATION_IMPL_42_VALUE,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_native_context;
use crate::test_::unittests::test_utils::{
    TestTransitionsAccessor, WithInternalIsolateMixinTestWithContext,
    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters, WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

pub unsafe fn new_name_with_hash(isolate: *mut Isolate, str_: *const i8, hash: u32, is_integer: bool) -> Handle<Name> {
    let hash_field =
        Name::create_hash_field_value(hash, if is_integer { HashFieldType::IntegerIndex } else { HashFieldType::Hash });
    let name =
        Handle::<Name>::from_handle::<InternalizedString>(FactoryBase::<Factory>::new_one_byte_internalized_string::<
            Isolate,
        >(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            one_byte_vector(str_),
            hash_field,
        ));
    Name::set_raw_hash_field(name.arrow().arrow(), hash_field);
    check!(is_unique_name_name(name.deref()), c"IsUniqueName(*name)");
    name
}

pub unsafe fn call_map(
    isolate: *mut Isolate,
    function: DirectHandle<JSFunction>,
    args: Handle<Map>,
    args_4: Handle<Name>,
) -> MaybeHandle<Object> {
    let nof_args: i32 = 2;
    let mut call_args: [DirectHandle<Object>; 2] =
        [DirectHandle::<Object>::from_handle_map(args), DirectHandle::<Object>::from_handle_name(args_4)];
    let receiver = DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
    ));
    Execution::call(
        isolate,
        DirectHandle::<Object>::from_direct_handle_js_function(function),
        receiver,
        ConstVector::<DirectHandle<Object>>::with_data(
            &raw mut call_args as *const DirectHandle<Object>,
            nof_args as usize,
        ),
    )
}

pub unsafe fn call_transition_array(
    isolate: *mut Isolate,
    function: DirectHandle<JSFunction>,
    args: Handle<TransitionArray>,
    args_4: Handle<Name>,
) -> MaybeHandle<Object> {
    let nof_args: i32 = 2;
    let mut call_args: [DirectHandle<Object>; 2] =
        [DirectHandle::<Object>::from_handle_transition_array(args), DirectHandle::<Object>::from_handle_name(args_4)];
    let receiver = DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
    ));
    Execution::call(
        isolate,
        DirectHandle::<Object>::from_direct_handle_js_function(function),
        receiver,
        ConstVector::<DirectHandle<Object>>::with_data(
            &raw mut call_args as *const DirectHandle<Object>,
            nof_args as usize,
        ),
    )
}

pub unsafe fn check_descriptor_array_lookups(
    isolate: *mut Isolate,
    map: Handle<Map>,
    names: *mut VectorNameHandleAllocator,
    csa_lookup: DirectHandle<JSFunction>,
) {
    // Test C++ implementation.
    let descriptors = Map::instance_descriptors(map.arrow().arrow());
    let nof_descriptors = DescriptorArray::number_of_descriptors(descriptors.arrow()) as i32;
    let mut i: usize = 0;
    while i < VectorNameHandleAllocator::size(names) {
        let name = (*VectorNameHandleAllocator::index(names, i)).deref();
        let index = DescriptorArray::search(descriptors.arrow(), name, nof_descriptors, false);
        check!(index.is_found(), c"index.is_found()");
        let _cmp = cmp_eq_impl_u32(i, index.as_uint32());
        rt::check!(_cmp, v8_fatal, c"i == index.as_uint32()");
        i += 1;
    }
    // Test CSA implementation.
    if !(*V8_FLAGS.p()).jitless.to_bool() {
        let mut i: usize = 0;
        while i < VectorNameHandleAllocator::size(names) {
            let name_index = DirectHandle::<Object>::from_handle(
                call_map(isolate, csa_lookup, map, *VectorNameHandleAllocator::index(names, i)).to_handle_checked(),
            );
            check!(is_smi_object(name_index.deref_object()), c"IsSmi(*name_index)");
            check_eq!(
                DescriptorArray::to_key_index(i as i32),
                Smi::to_int(name_index.deref_object()),
                c"DescriptorArray::ToKeyIndex(static_cast<int>(i)) == Smi::ToInt(*name_index)"
            );
            i += 1;
        }
    }
}

pub unsafe fn check_transition_array_lookups(
    isolate: *mut Isolate,
    transitions: Handle<TransitionArray>,
    maps: *mut VectorMapHandleAllocator,
    csa_lookup: DirectHandle<JSFunction>,
) {
    // Test C++ implementation.
    let mut i: usize = 0;
    while i < VectorMapHandleAllocator::size(maps) {
        let expected_map = (*VectorMapHandleAllocator::index(maps, i)).deref();
        let name = DescriptorArray::get_key(
            Map::instance_descriptors(expected_map.arrow()).arrow(),
            Map::last_added(expected_map.arrow()),
        );
        let map = TransitionArray::search_and_get_target_for_testing(
            transitions.arrow().arrow(),
            PropertyKind::Data,
            name,
            NONE,
        );
        check!(!map.base.is_null(), c"!map.is_null()");
        let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(expected_map, map);
        rt::check!(_cmp, v8_fatal, c"expected_map == map");
        i += 1;
    }
    // Test CSA implementation.
    if !(*V8_FLAGS.p()).jitless.to_bool() {
        let mut i: usize = 0;
        while i < VectorMapHandleAllocator::size(maps) {
            let expected_map = DirectHandle::<Map>::from_handle(*VectorMapHandleAllocator::index(maps, i));
            let name = Handle::<Name>::with_object(
                DescriptorArray::get_key(
                    Map::instance_descriptors(expected_map.arrow().arrow().arrow()).arrow(),
                    Map::last_added(expected_map.arrow().arrow().arrow()),
                ),
                isolate,
            );
            let transition_map = DirectHandle::<Object>::from_handle(
                call_transition_array(isolate, csa_lookup, transitions, name).to_handle_checked(),
            );
            check!(is_map(transition_map.deref_object()), c"IsMap(*transition_map)");
            let _cmp = cmp_eq_impl_tagged_object_2::<Map>(expected_map.deref(), transition_map.deref_object());
            rt::check!(_cmp, v8_fatal, c"*expected_map == *transition_map");
            i += 1;
        }
    }
}

/// Creates function with (Map, Name) arguments. Returns Smi with the index of
/// the name value of the found descriptor (DescriptorArray::ToKeyIndex())
/// or null otherwise.
pub unsafe fn create_csa_descriptor_array_lookup(isolate: *mut Isolate) -> DirectHandle<JSFunction> {
    // We are not allowed to generate code in jitless mode.
    if (*V8_FLAGS.p()).jitless.to_bool() {
        return DirectHandle::new();
    }
    // Preallocate handle for the result in the current handle scope.
    let mut result_function = Handle::<JSFunction>::with_object(<Tagged<JSFunction>>::new(), isolate);
    let num_params: i32 = 2;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    {
        rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
        let map = CodeAssembler::parameter_map(
            m as *mut CodeAssembler,
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_231_VALUE.p() }),
        );
        let unique_name = CodeAssembler::parameter_name(
            m as *mut CodeAssembler,
            2,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_427_VALUE.p() }),
        );
        rt::object!(
            passed = CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            failed = CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_found = CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_not_found = CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_name_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(m as *mut CodeAssembler)
        );
        let bit_field3 = CodeStubAssembler::load_map_bit_field3(m, map);
        let descriptors = CodeStubAssembler::load_map_descriptors(m, map);
        CodeStubAssembler::descriptor_lookup(
            m,
            unique_name,
            descriptors,
            bit_field3,
            if_found,
            var_name_index,
            if_not_found,
        );
        CodeStubAssembler::bind(m, if_found);
        CodeAssembler::return_(
            m as *mut CodeAssembler,
            TNode::<Object>::from_t_node_smi(CodeStubAssembler::smi_tag(
                m,
                TypedCodeAssemblerVariable::<IntPtrT>::value(var_name_index),
            )),
        );
        CodeStubAssembler::bind(m, if_not_found);
        CodeAssembler::return_(
            m as *mut CodeAssembler,
            TNode::<Object>::from_t_node_null_read_only(CodeStubAssembler::null_constant(m)),
        );
    }
    {
        rt::local!(
            ft = FunctionTester::construct_with_code(
                isolate,
                DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
                num_params
            )
        );
        // Copy function value to a handle created in the outer handle scope.
        Handle::<JSFunction>::patch_value(&raw mut result_function, (*ft).function.deref());
    }
    DirectHandle::from_handle(result_function)
}

/// Creates function with (TransitionArray, Name) arguments. Returns transition
/// map if transition is found or null otherwise.
pub unsafe fn create_csa_transition_array_lookup(isolate: *mut Isolate) -> DirectHandle<JSFunction> {
    // We are not allowed to generate code in jitless mode.
    if (*V8_FLAGS.p()).jitless.to_bool() {
        return DirectHandle::new();
    }
    // Preallocate handle for the result in the current handle scope.
    let mut result_function = Handle::<JSFunction>::with_object(<Tagged<JSFunction>>::new(), isolate);
    let num_params: i32 = 2;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    {
        rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
        let transitions = CodeAssembler::parameter_transition_array(
            m as *mut CodeAssembler,
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_388_VALUE.p() }),
        );
        let unique_name = CodeAssembler::parameter_name(
            m as *mut CodeAssembler,
            2,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_42_VALUE.p() }),
        );
        rt::object!(
            passed = CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            failed = CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_found = CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_not_found = CodeAssemblerLabel::construct(m as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_name_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(m as *mut CodeAssembler)
        );
        CodeStubAssembler::transition_lookup(m, unique_name, transitions, if_found, var_name_index, if_not_found);
        CodeStubAssembler::bind(m, if_found);
        const { assert!(PropertyKind::Data as i32 == 0) };
        const { assert!(NONE as i32 == 0) };
        let key_to_target_offset =
            (TransitionArray::ENTRY_TARGET_INDEX - TransitionArray::ENTRY_KEY_INDEX) * TAGGED_SIZE;
        let transition_map =
            <CodeAssemblerCheckedNode<HeapObject, true>>::to_map_t_node(&mut CodeAssembler::cast_t_node::<HeapObject>(
                m as *mut CodeAssembler,
                CodeStubAssembler::get_heap_object_assume_weak(
                    m,
                    CodeStubAssembler::load_array_element_i32::<TransitionArray, IntPtrT>(
                        m,
                        transitions,
                        WeakFixedArray::offset_of_data_start_weak_fixed_array(),
                        TypedCodeAssemblerVariable::<IntPtrT>::value(var_name_index),
                        key_to_target_offset,
                    ),
                ),
                rt::EMPTY.as_ptr(),
            ));
        CodeAssembler::return_(m as *mut CodeAssembler, TNode::<Object>::from_t_node_map(transition_map));
        CodeStubAssembler::bind(m, if_not_found);
        CodeAssembler::return_(
            m as *mut CodeAssembler,
            TNode::<Object>::from_t_node_null_read_only(CodeStubAssembler::null_constant(m)),
        );
    }
    {
        rt::local!(
            ft = FunctionTester::construct_with_code(
                isolate,
                DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
                num_params
            )
        );
        // Copy function value to a handle created in the outer handle scope.
        Handle::<JSFunction>::patch_value(&raw mut result_function, (*ft).function.deref());
    }
    DirectHandle::from_handle(result_function)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorArrayTestDescriptorArrayHashCollisionMassiveTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl DescriptorArrayTestDescriptorArrayHashCollisionMassiveTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(VectorNameHandleAllocator, names = VectorNameHandleAllocator::new());
        // Use the same hash value for all names.
        let hash = Isolate::generate_identity_hash(isolate, BitFieldU32_2_30::MAX) as u32;
        for i in 0..MAX_NUMBER_OF_DESCRIPTORS / 2 {
            // Add pairs of names having the same base hash value but having different
            // values of is_integer bit.
            let first_is_integer = (i & 1) != 0;
            let second_is_integer = (i & 2) != 0;
            VectorNameHandleAllocator::push_back_move_move(
                &raw mut names,
                new_name_with_hash(isolate, c"a".as_ptr(), hash, first_is_integer),
            );
            VectorNameHandleAllocator::push_back_move_move(
                &raw mut names,
                new_name_with_hash(isolate, c"b".as_ptr(), hash, second_is_integer),
            );
        }
        // Create descriptor array with the created names by appending fields to some
        // map. DescriptorArray marking relies on the fact that it's attached to an
        // owning map.
        let mut map = Map::create(isolate, 0);
        let any_type = FieldType::any_with_isolate(isolate);
        let mut i: usize = 0;
        while i < VectorNameHandleAllocator::size(&raw const names) {
            map = Map::copy_with_field(
                isolate,
                DirectHandle::<Map>::from_handle(map),
                DirectHandle::<Name>::from_handle(*VectorNameHandleAllocator::index(&raw mut names, i)),
                any_type,
                NONE,
                PropertyConstness::Mutable,
                Representation::tagged(),
                TransitionFlag::OMIT_TRANSITION,
            )
            .to_handle_checked();
            i += 1;
        }
        let csa_lookup = create_csa_descriptor_array_lookup(isolate);
        check_descriptor_array_lookups(isolate, map, &raw mut names, csa_lookup);
        // Sort descriptor array and check it again.
        DescriptorArray::sort(Map::instance_descriptors(map.arrow().arrow()).arrow());
        check_descriptor_array_lookups(isolate, map, &raw mut names, csa_lookup);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDescriptorArrayTestDescriptorArrayHashCollisionMassiveTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DescriptorArrayTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DescriptorArrayHashCollisionMassive".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/descriptor-array-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    229,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/descriptor-array-unittest.cc".as_ptr(),
                229,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/descriptor-array-unittest.cc".as_ptr(),
                229,
            ),
            UniquePtrDescriptorArrayTestDescriptorArrayHashCollisionMassiveTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<DescriptorArrayTestDescriptorArrayHashCollisionMassiveTest>,
                >(TestFactoryImplVtable::<
                    DescriptorArrayTestDescriptorArrayHashCollisionMassiveTest,
                >::new_descriptor_array_test_descriptor_array_hash_collision_massive_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DescriptorArrayTestDescriptorArrayHashCollisionMassiveTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const DESCRIPTOR_ARRAY_TEST_DESCRIPTOR_ARRAY_HASH_COLLISION_MASSIVE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorArrayTestDescriptorArrayHashCollisionMassiveTestVtable {
    pub destroy: unsafe fn(*mut DescriptorArrayTestDescriptorArrayHashCollisionMassiveTest),
    pub delete: unsafe fn(*mut DescriptorArrayTestDescriptorArrayHashCollisionMassiveTest),
    pub set_up: unsafe fn(*mut DescriptorArrayTestDescriptorArrayHashCollisionMassiveTest),
    pub tear_down: unsafe fn(*mut DescriptorArrayTestDescriptorArrayHashCollisionMassiveTest),
    pub test_body: unsafe fn(*mut DescriptorArrayTestDescriptorArrayHashCollisionMassiveTest),
    pub setup: unsafe fn(
        *mut DescriptorArrayTestDescriptorArrayHashCollisionMassiveTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DESCRIPTOR_ARRAY_TEST_DESCRIPTOR_ARRAY_HASH_COLLISION_MASSIVE_TEST_VTABLE: rt::Const<(
    rt::VTable<DescriptorArrayTestDescriptorArrayHashCollisionMassiveTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DescriptorArrayTestDescriptorArrayHashCollisionMassiveTestVtable {
        destroy: DescriptorArrayTestDescriptorArrayHashCollisionMassiveTest::destroy,
        delete: |p0| unsafe {
            DescriptorArrayTestDescriptorArrayHashCollisionMassiveTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DescriptorArrayTestDescriptorArrayHashCollisionMassiveTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorArrayTestDescriptorArrayHashCollisionTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl DescriptorArrayTestDescriptorArrayHashCollisionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(VectorNameHandleAllocator, names = VectorNameHandleAllocator::new());
        let mut hash: u32 = 0;
        for i in 0..MAX_NUMBER_OF_DESCRIPTORS / 2 {
            if i % 2 == 0 {
                // Change hash value for every pair of names.
                hash = Isolate::generate_identity_hash(isolate, BitFieldU32_2_30::MAX) as u32;
            }
            // Add pairs of names having the same base hash value but having different
            // values of is_integer bit.
            let first_is_integer = (i & 1) != 0;
            let second_is_integer = (i & 2) != 0;
            VectorNameHandleAllocator::push_back_move_move(
                &raw mut names,
                new_name_with_hash(isolate, c"a".as_ptr(), hash, first_is_integer),
            );
            VectorNameHandleAllocator::push_back_move_move(
                &raw mut names,
                new_name_with_hash(isolate, c"b".as_ptr(), hash, second_is_integer),
            );
        }
        // Create descriptor array with the created names by appending fields to some
        // map. DescriptorArray marking relies on the fact that it's attached to an
        // owning map.
        let mut map = Map::create(isolate, 0);
        let any_type = FieldType::any_with_isolate(isolate);
        let mut i: usize = 0;
        while i < VectorNameHandleAllocator::size(&raw const names) {
            map = Map::copy_with_field(
                isolate,
                DirectHandle::<Map>::from_handle(map),
                DirectHandle::<Name>::from_handle(*VectorNameHandleAllocator::index(&raw mut names, i)),
                any_type,
                NONE,
                PropertyConstness::Mutable,
                Representation::tagged(),
                TransitionFlag::OMIT_TRANSITION,
            )
            .to_handle_checked();
            i += 1;
        }
        let csa_lookup = create_csa_descriptor_array_lookup(isolate);
        check_descriptor_array_lookups(isolate, map, &raw mut names, csa_lookup);
        // Sort descriptor array and check it again.
        DescriptorArray::sort(Map::instance_descriptors(map.arrow().arrow()).arrow());
        check_descriptor_array_lookups(isolate, map, &raw mut names, csa_lookup);
    }
}

pub static DESCRIPTOR_ARRAY_TEST_DESCRIPTOR_ARRAY_HASH_COLLISION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_descriptor_array_test_descriptor_array_hash_collision_test_test_info() {
    *DESCRIPTOR_ARRAY_TEST_DESCRIPTOR_ARRAY_HASH_COLLISION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDescriptorArrayTestDescriptorArrayHashCollisionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DescriptorArrayTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DescriptorArrayHashCollision".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/descriptor-array-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    276,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/descriptor-array-unittest.cc".as_ptr(),
                276,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/descriptor-array-unittest.cc".as_ptr(),
                276,
            ),
            UniquePtrDescriptorArrayTestDescriptorArrayHashCollisionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DescriptorArrayTestDescriptorArrayHashCollisionTest>>(TestFactoryImplVtable::<DescriptorArrayTestDescriptorArrayHashCollisionTest>::new_descriptor_array_test_descriptor_array_hash_collision_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DescriptorArrayTestDescriptorArrayHashCollisionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const DESCRIPTOR_ARRAY_TEST_DESCRIPTOR_ARRAY_HASH_COLLISION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorArrayTestDescriptorArrayHashCollisionTestVtable {
    pub destroy: unsafe fn(*mut DescriptorArrayTestDescriptorArrayHashCollisionTest),
    pub delete: unsafe fn(*mut DescriptorArrayTestDescriptorArrayHashCollisionTest),
    pub set_up: unsafe fn(*mut DescriptorArrayTestDescriptorArrayHashCollisionTest),
    pub tear_down: unsafe fn(*mut DescriptorArrayTestDescriptorArrayHashCollisionTest),
    pub test_body: unsafe fn(*mut DescriptorArrayTestDescriptorArrayHashCollisionTest),
    pub setup:
        unsafe fn(*mut DescriptorArrayTestDescriptorArrayHashCollisionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DESCRIPTOR_ARRAY_TEST_DESCRIPTOR_ARRAY_HASH_COLLISION_TEST_VTABLE: rt::Const<(
    rt::VTable<DescriptorArrayTestDescriptorArrayHashCollisionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DescriptorArrayTestDescriptorArrayHashCollisionTestVtable {
        destroy: DescriptorArrayTestDescriptorArrayHashCollisionTest::destroy,
        delete: |p0| unsafe {
            DescriptorArrayTestDescriptorArrayHashCollisionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DescriptorArrayTestDescriptorArrayHashCollisionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorArrayTestTransitionArrayHashCollisionMassiveTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl DescriptorArrayTestTransitionArrayHashCollisionMassiveTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(VectorNameHandleAllocator, names = VectorNameHandleAllocator::new());
        // Use the same hash value for all names.
        let hash = Isolate::generate_identity_hash(isolate, BitFieldU32_2_30::MAX) as u32;
        for i in 0..TransitionsAccessor::MAX_NUMBER_OF_TRANSITIONS / 2 {
            // Add pairs of names having the same base hash value but having different
            // values of is_integer bit.
            let first_is_integer = (i & 1) != 0;
            let second_is_integer = (i & 2) != 0;
            VectorNameHandleAllocator::push_back_move_move(
                &raw mut names,
                new_name_with_hash(isolate, c"a".as_ptr(), hash, first_is_integer),
            );
            VectorNameHandleAllocator::push_back_move_move(
                &raw mut names,
                new_name_with_hash(isolate, c"b".as_ptr(), hash, second_is_integer),
            );
        }
        // Create transitions for each name.
        let root_map = DirectHandle::<Map>::from_handle(Map::create(isolate, 0));
        rt::scoped!(VectorMapHandleAllocator, maps = VectorMapHandleAllocator::new());
        let any_type = FieldType::any_with_isolate(isolate);
        let mut i: usize = 0;
        while i < VectorNameHandleAllocator::size(&raw const names) {
            let map = Map::copy_with_field(
                isolate,
                root_map,
                DirectHandle::<Name>::from_handle(*VectorNameHandleAllocator::index(&raw mut names, i)),
                any_type,
                NONE,
                PropertyConstness::Mutable,
                Representation::tagged(),
                TransitionFlag::INSERT_TRANSITION,
            )
            .to_handle_checked();
            VectorMapHandleAllocator::push_back(&raw mut maps, map);
            i += 1;
        }
        let csa_lookup = create_csa_transition_array_lookup(isolate);
        let transition_array = Handle::<TransitionArray>::with_object(
            TestTransitionsAccessor::transitions(&mut TestTransitionsAccessor::new(isolate, root_map)),
            isolate,
        );
        check_transition_array_lookups(isolate, transition_array, &raw mut maps, csa_lookup);
        // Sort transition array and check it again.
        TransitionArray::sort(transition_array.arrow().arrow(), false);
        check_transition_array_lookups(isolate, transition_array, &raw mut maps, csa_lookup);
    }
}

pub static DESCRIPTOR_ARRAY_TEST_TRANSITION_ARRAY_HASH_COLLISION_MASSIVE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_descriptor_array_test_transition_array_hash_collision_massive_test_test_info() {
    *DESCRIPTOR_ARRAY_TEST_TRANSITION_ARRAY_HASH_COLLISION_MASSIVE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDescriptorArrayTestTransitionArrayHashCollisionMassiveTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DescriptorArrayTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TransitionArrayHashCollisionMassive".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/descriptor-array-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    326,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/descriptor-array-unittest.cc".as_ptr(),
                326,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/descriptor-array-unittest.cc".as_ptr(),
                326,
            ),
            UniquePtrDescriptorArrayTestTransitionArrayHashCollisionMassiveTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<DescriptorArrayTestTransitionArrayHashCollisionMassiveTest>,
                >(TestFactoryImplVtable::<
                    DescriptorArrayTestTransitionArrayHashCollisionMassiveTest,
                >::new_descriptor_array_test_transition_array_hash_collision_massive_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DescriptorArrayTestTransitionArrayHashCollisionMassiveTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const DESCRIPTOR_ARRAY_TEST_TRANSITION_ARRAY_HASH_COLLISION_MASSIVE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorArrayTestTransitionArrayHashCollisionMassiveTestVtable {
    pub destroy: unsafe fn(*mut DescriptorArrayTestTransitionArrayHashCollisionMassiveTest),
    pub delete: unsafe fn(*mut DescriptorArrayTestTransitionArrayHashCollisionMassiveTest),
    pub set_up: unsafe fn(*mut DescriptorArrayTestTransitionArrayHashCollisionMassiveTest),
    pub tear_down: unsafe fn(*mut DescriptorArrayTestTransitionArrayHashCollisionMassiveTest),
    pub test_body: unsafe fn(*mut DescriptorArrayTestTransitionArrayHashCollisionMassiveTest),
    pub setup: unsafe fn(
        *mut DescriptorArrayTestTransitionArrayHashCollisionMassiveTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DESCRIPTOR_ARRAY_TEST_TRANSITION_ARRAY_HASH_COLLISION_MASSIVE_TEST_VTABLE: rt::Const<(
    rt::VTable<DescriptorArrayTestTransitionArrayHashCollisionMassiveTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DescriptorArrayTestTransitionArrayHashCollisionMassiveTestVtable {
        destroy: DescriptorArrayTestTransitionArrayHashCollisionMassiveTest::destroy,
        delete: |p0| unsafe {
            DescriptorArrayTestTransitionArrayHashCollisionMassiveTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DescriptorArrayTestTransitionArrayHashCollisionMassiveTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorArrayTestTransitionArrayHashCollisionTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl DescriptorArrayTestTransitionArrayHashCollisionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(VectorNameHandleAllocator, names = VectorNameHandleAllocator::new());
        // Use the same hash value for all names.
        let mut hash = Isolate::generate_identity_hash(isolate, BitFieldU32_2_30::MAX) as u32;
        for i in 0..TransitionsAccessor::MAX_NUMBER_OF_TRANSITIONS / 2 {
            if i % 2 == 0 {
                // Change hash value for every pair of names.
                hash = Isolate::generate_identity_hash(isolate, BitFieldU32_2_30::MAX) as u32;
            }
            // Add pairs of names having the same base hash value but having different
            // values of is_integer bit.
            let first_is_integer = (i & 1) != 0;
            let second_is_integer = (i & 2) != 0;
            VectorNameHandleAllocator::push_back_move_move(
                &raw mut names,
                new_name_with_hash(isolate, c"a".as_ptr(), hash, first_is_integer),
            );
            VectorNameHandleAllocator::push_back_move_move(
                &raw mut names,
                new_name_with_hash(isolate, c"b".as_ptr(), hash, second_is_integer),
            );
        }
        // Create transitions for each name.
        let root_map = DirectHandle::<Map>::from_handle(Map::create(isolate, 0));
        rt::scoped!(VectorMapHandleAllocator, maps = VectorMapHandleAllocator::new());
        let any_type = FieldType::any_with_isolate(isolate);
        let mut i: usize = 0;
        while i < VectorNameHandleAllocator::size(&raw const names) {
            let map = Map::copy_with_field(
                isolate,
                root_map,
                DirectHandle::<Name>::from_handle(*VectorNameHandleAllocator::index(&raw mut names, i)),
                any_type,
                NONE,
                PropertyConstness::Mutable,
                Representation::tagged(),
                TransitionFlag::INSERT_TRANSITION,
            )
            .to_handle_checked();
            VectorMapHandleAllocator::push_back(&raw mut maps, map);
            i += 1;
        }
        let csa_lookup = create_csa_transition_array_lookup(isolate);
        let transition_array = Handle::<TransitionArray>::with_object(
            TestTransitionsAccessor::transitions(&mut TestTransitionsAccessor::new(isolate, root_map)),
            isolate,
        );
        check_transition_array_lookups(isolate, transition_array, &raw mut maps, csa_lookup);
        // Sort transition array and check it again.
        TransitionArray::sort(transition_array.arrow().arrow(), false);
        check_transition_array_lookups(isolate, transition_array, &raw mut maps, csa_lookup);
    }
}

pub static DESCRIPTOR_ARRAY_TEST_TRANSITION_ARRAY_HASH_COLLISION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_descriptor_array_test_transition_array_hash_collision_test_test_info() {
    *DESCRIPTOR_ARRAY_TEST_TRANSITION_ARRAY_HASH_COLLISION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDescriptorArrayTestTransitionArrayHashCollisionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DescriptorArrayTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TransitionArrayHashCollision".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/descriptor-array-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    378,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/descriptor-array-unittest.cc".as_ptr(),
                378,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/descriptor-array-unittest.cc".as_ptr(),
                378,
            ),
            UniquePtrDescriptorArrayTestTransitionArrayHashCollisionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DescriptorArrayTestTransitionArrayHashCollisionTest>>(TestFactoryImplVtable::<DescriptorArrayTestTransitionArrayHashCollisionTest>::new_descriptor_array_test_transition_array_hash_collision_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DescriptorArrayTestTransitionArrayHashCollisionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const DESCRIPTOR_ARRAY_TEST_TRANSITION_ARRAY_HASH_COLLISION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorArrayTestTransitionArrayHashCollisionTestVtable {
    pub destroy: unsafe fn(*mut DescriptorArrayTestTransitionArrayHashCollisionTest),
    pub delete: unsafe fn(*mut DescriptorArrayTestTransitionArrayHashCollisionTest),
    pub set_up: unsafe fn(*mut DescriptorArrayTestTransitionArrayHashCollisionTest),
    pub tear_down: unsafe fn(*mut DescriptorArrayTestTransitionArrayHashCollisionTest),
    pub test_body: unsafe fn(*mut DescriptorArrayTestTransitionArrayHashCollisionTest),
    pub setup:
        unsafe fn(*mut DescriptorArrayTestTransitionArrayHashCollisionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DESCRIPTOR_ARRAY_TEST_TRANSITION_ARRAY_HASH_COLLISION_TEST_VTABLE: rt::Const<(
    rt::VTable<DescriptorArrayTestTransitionArrayHashCollisionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DescriptorArrayTestTransitionArrayHashCollisionTestVtable {
        destroy: DescriptorArrayTestTransitionArrayHashCollisionTest::destroy,
        delete: |p0| unsafe {
            DescriptorArrayTestTransitionArrayHashCollisionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DescriptorArrayTestTransitionArrayHashCollisionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
