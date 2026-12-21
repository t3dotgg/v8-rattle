// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/descriptor-array-unittest.cc

use std::ptr;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{
    UniquePtrDescriptorArrayTestDescriptorArrayHashCollisionMassiveTest,
    UniquePtrDescriptorArrayTestDescriptorArrayHashCollisionTest,
    UniquePtrDescriptorArrayTestTransitionArrayHashCollisionMassiveTest,
    UniquePtrDescriptorArrayTestTransitionArrayHashCollisionTest, allocator, make_unique,
};
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::lib::vector::{VectorMapHandle, VectorNameHandle};
use crate::src::base::bit_field::{BIT_FIELD_SIZE_2, BitField};
use crate::src::base::logging::{check, check_eq, check_eq_5, cmp_eq_impl_tagged_object, v8_fatal};
use crate::src::base::vector::{Vector, one_byte_vector};
use crate::src::builtins::copies::src::codegen::tnode::PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T;
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::tnode::{IntPtrT, MachineTypeOfUnion, TNode};
use crate::src::common::globals::{TAGGED_SIZE, js_parameter_count};
use crate::src::compiler::code_assembler::{CodeAssemblerLabel, CodeAssemblerLabelType, TypedCodeAssemblerVariable};
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2};
use crate::src::handles::maybe_handles::MaybeHandle;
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
use crate::src::objects::tagged::Tagged;
use crate::src::objects::transitions::{TransitionArray, TransitionsAccessor};
use crate::src::objects::union::MaybeObject;
use crate::test_::common::code_assembler_tester::CodeAssemblerTester;
use crate::test_::unittests::compiler::function_tester::FunctionTester;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_238_VALUE, SOURCE_LOCATION_IMPL_270_VALUE, SOURCE_LOCATION_IMPL_349_VALUE,
    SOURCE_LOCATION_IMPL_68_VALUE,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_native_context;
use crate::test_::unittests::test_utils::{TestTransitionsAccessor, TestWithIsolate, TestWithNativeContext};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn new_name_with_hash(isolate: Ptr<Isolate>, str_: Ptr<i8>, hash: u32, is_integer: bool) -> Handle_2<Name> {
    let hash_field =
        Name::create_hash_field_value(hash, if is_integer { HashFieldType::IntegerIndex } else { HashFieldType::Hash });
    let name = Handle_2::<Name>::from_handle(
        isolate.factory().new_one_byte_internalized_string(one_byte_vector(str_), hash_field),
    );
    name.set_raw_hash_field(hash_field);
    check!(is_unique_name_name(name.deref()), c"IsUniqueName(*name)");
    name
}

pub unsafe fn call_map(
    isolate: Ptr<Isolate>,
    function: DirectHandle<JSFunction>,
    args: Handle_2<Map>,
    args_2: Handle_2<Name>,
) -> MaybeHandle<Object> {
    let nof_args: i32 = 2;
    let mut call_args: [DirectHandle<Object, Handle<Object>>; 2] = [
        DirectHandle::<Object, Handle<Object>>::from_handle_map(args),
        DirectHandle::<Object, Handle<Object>>::from_handle_name(args_2),
    ];
    let receiver = DirectHandle::<Object, Handle<Object>>::from_handle_undefined(isolate.factory().undefined_value());
    Execution::call(
        isolate,
        DirectHandle::from_direct_handle_js_function(function),
        receiver,
        Vector::with_data(call_args.p().cast(), nof_args as usize),
    )
}

pub unsafe fn call_transition_array(
    isolate: Ptr<Isolate>,
    function: DirectHandle<JSFunction>,
    args: Handle_2<TransitionArray>,
    args_2: Handle_2<Name>,
) -> MaybeHandle<Object> {
    let nof_args: i32 = 2;
    let mut call_args: [DirectHandle<Object, Handle<Object>>; 2] = [
        DirectHandle::<Object, Handle<Object>>::from_handle_transition_array(args),
        DirectHandle::<Object, Handle<Object>>::from_handle_name(args_2),
    ];
    let receiver = DirectHandle::<Object, Handle<Object>>::from_handle_undefined(isolate.factory().undefined_value());
    Execution::call(
        isolate,
        DirectHandle::from_direct_handle_js_function(function),
        receiver,
        Vector::with_data(call_args.p().cast(), nof_args as usize),
    )
}

pub unsafe fn check_descriptor_array_lookups(
    isolate: Ptr<Isolate>,
    map: Handle_2<Map>,
    names: Ptr<VectorNameHandle>,
    csa_lookup: DirectHandle<JSFunction>,
) {
    // Test C++ implementation.
    let descriptors = map.instance_descriptors();
    // DCHECK(descriptors->IsSortedNoDuplicates());
    let nof_descriptors = descriptors.number_of_descriptors() as i32;
    let mut i: usize = 0;
    while i < names.size() {
        let name = (*names.index_mut(i)).deref();
        let index = descriptors.search(name, nof_descriptors, false);
        check!(index.is_found(), c"index.is_found()");
        let _cmp = i == index.as_uint32() as usize;
        rt::check!(_cmp, v8_fatal, c"i == index.as_uint32()");
        i += 1;
    }
    // Test CSA implementation.
    if !V8_FLAGS.jitless.to_value() {
        let mut i: usize = 0;
        while i < names.size() {
            let name_index = DirectHandle::<Object, Handle<Object>>::from_handle(
                call_map(isolate, csa_lookup, map, *names.index_mut(i)).to_handle_checked_2(),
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
    isolate: Ptr<Isolate>,
    transitions: Handle_2<TransitionArray>,
    maps: Ptr<VectorMapHandle>,
    csa_lookup: DirectHandle<JSFunction>,
) {
    // Test C++ implementation.
    // DCHECK(transitions->IsSortedNoDuplicates());
    let mut i: usize = 0;
    while i < maps.size() {
        let expected_map = (*maps.index_mut(i)).deref();
        let name = expected_map.instance_descriptors().get_key(expected_map.last_added());
        let map = transitions.search_and_get_target_for_testing(PropertyKind::Data, name, NONE);
        check!(!map.base.is_null(), c"!map.is_null()");
        check_eq_5!(expected_map, map, c"expected_map == map");
        i += 1;
    }
    // Test CSA implementation.
    if !V8_FLAGS.jitless.to_value() {
        let mut i: usize = 0;
        while i < maps.size() {
            let expected_map = <DirectHandle<Map>>::from_handle(*maps.index_mut(i));
            let name =
                Handle_2::with_object(expected_map.instance_descriptors().get_key(expected_map.last_added()), isolate);
            let transition_map = DirectHandle::<Object, Handle<Object>>::from_handle(
                call_transition_array(isolate, csa_lookup, transitions, name).to_handle_checked_2(),
            );
            check!(is_map(transition_map.deref_object()), c"IsMap(*transition_map)");
            let _cmp = cmp_eq_impl_tagged_object(expected_map.deref(), transition_map.deref_object());
            rt::check!(_cmp, v8_fatal, c"*expected_map == *transition_map");
            i += 1;
        }
    }
}

/// Creates function with (Map, Name) arguments. Returns Smi with the index of
/// the name value of the found descriptor (DescriptorArray::ToKeyIndex())
/// or null otherwise.
pub unsafe fn create_csa_descriptor_array_lookup(isolate: Ptr<Isolate>) -> DirectHandle<JSFunction> {
    // We are not allowed to generate code in jitless mode.
    if V8_FLAGS.jitless.to_value() {
        return DirectHandle::new();
    }
    // Preallocate handle for the result in the current handle scope.
    let result_function = Handle_2::with_object(<Tagged<JSFunction>>::new(), isolate);
    let num_params: i32 = 2;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    {
        rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
        let map = m.parameter::<Map>(
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_349_VALUE.p() }),
        );
        let unique_name = m.parameter::<Name>(
            2,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_270_VALUE.p() }),
        );
        rt::object!(passed = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(failed = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(if_found = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(if_not_found = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_name_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(m.cast())
        );
        let bit_field3 = m.load_map_bit_field3(map);
        let descriptors = m.load_map_descriptors(map);
        m.descriptor_lookup(unique_name, descriptors, bit_field3, if_found, var_name_index, if_not_found);
        m.bind(if_found);
        m.return_(TNode::from_t_node_smi(m.smi_tag(var_name_index.value())));
        m.bind(if_not_found);
        m.return_(TNode::from_t_node_null_read_only(m.null_constant()));
    }
    {
        rt::local!(
            ft = FunctionTester::construct_with_code(
                isolate,
                DirectHandle::from_handle(asm_tester.generate_code()),
                num_params
            )
        );
        // Copy function value to a handle created in the outer handle scope.
        result_function.patch_value(ft.function.deref());
    }
    DirectHandle::from_handle(result_function)
}

/// Creates function with (TransitionArray, Name) arguments. Returns transition
/// map if transition is found or null otherwise.
pub unsafe fn create_csa_transition_array_lookup(isolate: Ptr<Isolate>) -> DirectHandle<JSFunction> {
    // We are not allowed to generate code in jitless mode.
    if V8_FLAGS.jitless.to_value() {
        return DirectHandle::new();
    }
    // Preallocate handle for the result in the current handle scope.
    let result_function = Handle_2::with_object(<Tagged<JSFunction>>::new(), isolate);
    let num_params: i32 = 2;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    {
        rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
        let transitions = m.parameter::<TransitionArray>(
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_68_VALUE.p() }),
        );
        let unique_name = m.parameter::<Name>(
            2,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_238_VALUE.p() }),
        );
        rt::object!(passed = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(failed = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(if_found = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(if_not_found = CodeAssemblerLabel::construct(m.cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_name_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(m.cast())
        );
        m.transition_lookup(unique_name, transitions, if_found, var_name_index, if_not_found);
        m.bind(if_found);
        const { assert!(PropertyKind::Data as i32 == 0) };
        const { assert!(NONE as i32 == 0) };
        let key_to_target_offset =
            (TransitionArray::ENTRY_TARGET_INDEX - TransitionArray::ENTRY_KEY_INDEX) * TAGGED_SIZE;
        let transition_map = Ptr::to(&mut (*m).cast_t_node::<HeapObject>(
            m.get_heap_object_assume_weak(
                m.load_array_element_i32::<_, _, MaybeObject, MachineTypeOfUnion<MaybeObject>>(
                    transitions,
                    WeakFixedArray::offset_of_data_start_weak_fixed_array(),
                    var_name_index.value(),
                    key_to_target_offset,
                ),
            ),
            Ptr::new(rt::EMPTY.as_ptr()),
        ))
        .to_t_node::<Map>();
        m.return_(TNode::from_t_node_map(transition_map));
        m.bind(if_not_found);
        m.return_(TNode::from_t_node_null_read_only(m.null_constant()));
    }
    {
        rt::local!(
            ft = FunctionTester::construct_with_code(
                isolate,
                DirectHandle::from_handle(asm_tester.generate_code()),
                num_params
            )
        );
        // Copy function value to a handle created in the outer handle scope.
        result_function.patch_value(ft.function.deref());
    }
    DirectHandle::from_handle(result_function)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorArrayTestDescriptorArrayHashCollisionMassiveTest {
    pub base: TestWithNativeContext,
}

rt::derives!(DescriptorArrayTestDescriptorArrayHashCollisionMassiveTest, base: TestWithNativeContext);

impl DescriptorArrayTestDescriptorArrayHashCollisionMassiveTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        const {
            assert!(
                BIT_FIELD_SIZE_2 == 2,
                "This test might require updating if more HashFieldType values are introduced"
            )
        };
        rt::scoped!(VectorNameHandle, names = VectorNameHandle::new());
        // Use the same hash value for all names.
        let hash = isolate.generate_identity_hash(BitField::<u32, 2, 30, u32>::MAX) as u32;
        for i in 0..MAX_NUMBER_OF_DESCRIPTORS / 2 {
            // Add pairs of names having the same base hash value but having different
            // values of is_integer bit.
            let first_is_integer = (i & 1) != 0;
            let second_is_integer = (i & 2) != 0;
            names.push_back_move(new_name_with_hash(isolate, c"a".p(), hash, first_is_integer));
            names.push_back_move(new_name_with_hash(isolate, c"b".p(), hash, second_is_integer));
        }
        // Create descriptor array with the created names by appending fields to some
        // map. DescriptorArray marking relies on the fact that it's attached to an
        // owning map.
        let mut map = Map::create(isolate, 0);
        let any_type = FieldType::any_with_isolate(isolate);
        let mut i: usize = 0;
        while i < names.size() {
            map = Map::copy_with_field(
                isolate,
                DirectHandle::from_handle(map),
                DirectHandle::from_handle(*names.index_mut(i)),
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
        check_descriptor_array_lookups(isolate, map, names.p(), csa_lookup);
        // Sort descriptor array and check it again.
        map.instance_descriptors().sort();
        check_descriptor_array_lookups(isolate, map, names.p(), csa_lookup);
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DescriptorArrayTest".p(), rt::zeroed!(allocator<i8>))).0), c"DescriptorArrayHashCollisionMassive".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/descriptor-array-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 229)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/descriptor-array-unittest.cc".p(), 229), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/descriptor-array-unittest.cc".p(), 229), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDescriptorArrayTestDescriptorArrayHashCollisionMassiveTest>(TestFactoryImpl::<DescriptorArrayTestDescriptorArrayHashCollisionMassiveTest>::new_descriptor_array_test_descriptor_array_hash_collision_massive_test())).0).release().cast())
    };
}

impl DescriptorArrayTestDescriptorArrayHashCollisionMassiveTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DESCRIPTOR_ARRAY_TEST_DESCRIPTOR_ARRAY_HASH_COLLISION_MASSIVE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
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
    type_info: ptr::null(),
    slots: DescriptorArrayTestDescriptorArrayHashCollisionMassiveTestVtable {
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
pub struct DescriptorArrayTestDescriptorArrayHashCollisionTest {
    pub base: TestWithNativeContext,
}

rt::derives!(DescriptorArrayTestDescriptorArrayHashCollisionTest, base: TestWithNativeContext);

impl DescriptorArrayTestDescriptorArrayHashCollisionTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        const {
            assert!(
                BIT_FIELD_SIZE_2 == 2,
                "This test might require updating if more HashFieldType values are introduced"
            )
        };
        rt::scoped!(VectorNameHandle, names = VectorNameHandle::new());
        let mut hash: u32 = 0;
        for i in 0..MAX_NUMBER_OF_DESCRIPTORS / 2 {
            if i % 2 == 0 {
                // Change hash value for every pair of names.
                hash = isolate.generate_identity_hash(BitField::<u32, 2, 30, u32>::MAX) as u32;
            }
            // Add pairs of names having the same base hash value but having different
            // values of is_integer bit.
            let first_is_integer = (i & 1) != 0;
            let second_is_integer = (i & 2) != 0;
            names.push_back_move(new_name_with_hash(isolate, c"a".p(), hash, first_is_integer));
            names.push_back_move(new_name_with_hash(isolate, c"b".p(), hash, second_is_integer));
        }
        // Create descriptor array with the created names by appending fields to some
        // map. DescriptorArray marking relies on the fact that it's attached to an
        // owning map.
        let mut map = Map::create(isolate, 0);
        let any_type = FieldType::any_with_isolate(isolate);
        let mut i: usize = 0;
        while i < names.size() {
            map = Map::copy_with_field(
                isolate,
                DirectHandle::from_handle(map),
                DirectHandle::from_handle(*names.index_mut(i)),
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
        check_descriptor_array_lookups(isolate, map, names.p(), csa_lookup);
        // Sort descriptor array and check it again.
        map.instance_descriptors().sort();
        check_descriptor_array_lookups(isolate, map, names.p(), csa_lookup);
    }
}

pub static DESCRIPTOR_ARRAY_TEST_DESCRIPTOR_ARRAY_HASH_COLLISION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_descriptor_array_test_descriptor_array_hash_collision_test_test_info() {
    *DESCRIPTOR_ARRAY_TEST_DESCRIPTOR_ARRAY_HASH_COLLISION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DescriptorArrayTest".p(), rt::zeroed!(allocator<i8>))).0), c"DescriptorArrayHashCollision".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/descriptor-array-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 276)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/descriptor-array-unittest.cc".p(), 276), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/descriptor-array-unittest.cc".p(), 276), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDescriptorArrayTestDescriptorArrayHashCollisionTest>(TestFactoryImpl::<DescriptorArrayTestDescriptorArrayHashCollisionTest>::new_descriptor_array_test_descriptor_array_hash_collision_test())).0).release().cast())
    };
}

impl DescriptorArrayTestDescriptorArrayHashCollisionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DESCRIPTOR_ARRAY_TEST_DESCRIPTOR_ARRAY_HASH_COLLISION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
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
    type_info: ptr::null(),
    slots: DescriptorArrayTestDescriptorArrayHashCollisionTestVtable {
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
pub struct DescriptorArrayTestTransitionArrayHashCollisionMassiveTest {
    pub base: TestWithNativeContext,
}

rt::derives!(DescriptorArrayTestTransitionArrayHashCollisionMassiveTest, base: TestWithNativeContext);

impl DescriptorArrayTestTransitionArrayHashCollisionMassiveTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        const {
            assert!(
                BIT_FIELD_SIZE_2 == 2,
                "This test might require updating if more HashFieldType values are introduced"
            )
        };
        rt::scoped!(VectorNameHandle, names = VectorNameHandle::new());
        // Use the same hash value for all names.
        let hash = isolate.generate_identity_hash(BitField::<u32, 2, 30, u32>::MAX) as u32;
        for i in 0..TransitionsAccessor::MAX_NUMBER_OF_TRANSITIONS / 2 {
            // Add pairs of names having the same base hash value but having different
            // values of is_integer bit.
            let first_is_integer = (i & 1) != 0;
            let second_is_integer = (i & 2) != 0;
            names.push_back_move(new_name_with_hash(isolate, c"a".p(), hash, first_is_integer));
            names.push_back_move(new_name_with_hash(isolate, c"b".p(), hash, second_is_integer));
        }
        // Create transitions for each name.
        let root_map = <DirectHandle<Map>>::from_handle(Map::create(isolate, 0));
        rt::scoped!(VectorMapHandle, maps = VectorMapHandle::new());
        let any_type = FieldType::any_with_isolate(isolate);
        let mut i: usize = 0;
        while i < names.size() {
            let map = Map::copy_with_field(
                isolate,
                root_map,
                DirectHandle::from_handle(*names.index_mut(i)),
                any_type,
                NONE,
                PropertyConstness::Mutable,
                Representation::tagged(),
                TransitionFlag::INSERT_TRANSITION,
            )
            .to_handle_checked();
            maps.push_back_copy(map);
            i += 1;
        }
        let csa_lookup = create_csa_transition_array_lookup(isolate);
        let transition_array =
            Handle_2::with_object(Ptr::to(&mut TestTransitionsAccessor::new(isolate, root_map)).transitions(), isolate);
        check_transition_array_lookups(isolate, transition_array, maps.p(), csa_lookup);
        // Sort transition array and check it again.
        transition_array.sort(false);
        check_transition_array_lookups(isolate, transition_array, maps.p(), csa_lookup);
    }
}

pub static DESCRIPTOR_ARRAY_TEST_TRANSITION_ARRAY_HASH_COLLISION_MASSIVE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_descriptor_array_test_transition_array_hash_collision_massive_test_test_info() {
    *DESCRIPTOR_ARRAY_TEST_TRANSITION_ARRAY_HASH_COLLISION_MASSIVE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DescriptorArrayTest".p(), rt::zeroed!(allocator<i8>))).0), c"TransitionArrayHashCollisionMassive".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/descriptor-array-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 326)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/descriptor-array-unittest.cc".p(), 326), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/descriptor-array-unittest.cc".p(), 326), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDescriptorArrayTestTransitionArrayHashCollisionMassiveTest>(TestFactoryImpl::<DescriptorArrayTestTransitionArrayHashCollisionMassiveTest>::new_descriptor_array_test_transition_array_hash_collision_massive_test())).0).release().cast())
    };
}

impl DescriptorArrayTestTransitionArrayHashCollisionMassiveTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DESCRIPTOR_ARRAY_TEST_TRANSITION_ARRAY_HASH_COLLISION_MASSIVE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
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
    type_info: ptr::null(),
    slots: DescriptorArrayTestTransitionArrayHashCollisionMassiveTestVtable {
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
pub struct DescriptorArrayTestTransitionArrayHashCollisionTest {
    pub base: TestWithNativeContext,
}

rt::derives!(DescriptorArrayTestTransitionArrayHashCollisionTest, base: TestWithNativeContext);

impl DescriptorArrayTestTransitionArrayHashCollisionTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        const {
            assert!(
                BIT_FIELD_SIZE_2 == 2,
                "This test might require updating if more HashFieldType values are introduced"
            )
        };
        rt::scoped!(VectorNameHandle, names = VectorNameHandle::new());
        // Use the same hash value for all names.
        let mut hash = isolate.generate_identity_hash(BitField::<u32, 2, 30, u32>::MAX) as u32;
        for i in 0..TransitionsAccessor::MAX_NUMBER_OF_TRANSITIONS / 2 {
            if i % 2 == 0 {
                // Change hash value for every pair of names.
                hash = isolate.generate_identity_hash(BitField::<u32, 2, 30, u32>::MAX) as u32;
            }
            // Add pairs of names having the same base hash value but having different
            // values of is_integer bit.
            let first_is_integer = (i & 1) != 0;
            let second_is_integer = (i & 2) != 0;
            names.push_back_move(new_name_with_hash(isolate, c"a".p(), hash, first_is_integer));
            names.push_back_move(new_name_with_hash(isolate, c"b".p(), hash, second_is_integer));
        }
        // Create transitions for each name.
        let root_map = <DirectHandle<Map>>::from_handle(Map::create(isolate, 0));
        rt::scoped!(VectorMapHandle, maps = VectorMapHandle::new());
        let any_type = FieldType::any_with_isolate(isolate);
        let mut i: usize = 0;
        while i < names.size() {
            let map = Map::copy_with_field(
                isolate,
                root_map,
                DirectHandle::from_handle(*names.index_mut(i)),
                any_type,
                NONE,
                PropertyConstness::Mutable,
                Representation::tagged(),
                TransitionFlag::INSERT_TRANSITION,
            )
            .to_handle_checked();
            maps.push_back_copy(map);
            i += 1;
        }
        let csa_lookup = create_csa_transition_array_lookup(isolate);
        let transition_array =
            Handle_2::with_object(Ptr::to(&mut TestTransitionsAccessor::new(isolate, root_map)).transitions(), isolate);
        check_transition_array_lookups(isolate, transition_array, maps.p(), csa_lookup);
        // Sort transition array and check it again.
        transition_array.sort(false);
        check_transition_array_lookups(isolate, transition_array, maps.p(), csa_lookup);
    }
}

pub static DESCRIPTOR_ARRAY_TEST_TRANSITION_ARRAY_HASH_COLLISION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_descriptor_array_test_transition_array_hash_collision_test_test_info() {
    *DESCRIPTOR_ARRAY_TEST_TRANSITION_ARRAY_HASH_COLLISION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DescriptorArrayTest".p(), rt::zeroed!(allocator<i8>))).0), c"TransitionArrayHashCollision".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/descriptor-array-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 378)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/descriptor-array-unittest.cc".p(), 378), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/descriptor-array-unittest.cc".p(), 378), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDescriptorArrayTestTransitionArrayHashCollisionTest>(TestFactoryImpl::<DescriptorArrayTestTransitionArrayHashCollisionTest>::new_descriptor_array_test_transition_array_hash_collision_test())).0).release().cast())
    };
}

impl DescriptorArrayTestTransitionArrayHashCollisionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DESCRIPTOR_ARRAY_TEST_TRANSITION_ARRAY_HASH_COLLISION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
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
    type_info: ptr::null(),
    slots: DescriptorArrayTestTransitionArrayHashCollisionTestVtable {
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
