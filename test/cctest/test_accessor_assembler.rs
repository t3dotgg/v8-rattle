// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/test-accessor-assembler.cc

use crate::include::v8_internal::NULL_ADDRESS;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::ios::{dec_plain, hex_plain};
use crate::lib::ostream::{ostream, print_str};
use crate::lib::source_location::source_location;
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::{VectorJSObjectHandle, VectorNameHandle, VectorObjectHandle};
use crate::src::base::logging::{check, check_eq, unreachable, v8_fatal};
use crate::src::base::macros::arraysize;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::builtins::copies::src::codegen::tnode::PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT;
use crate::src::codegen::tnode::{IntPtrT, TNode};
use crate::src::common::globals::{AllocationType, BranchHint, NewJSObjectType, js_parameter_count};
use crate::src::compiler::code_assembler::{CodeAssemblerLabel, CodeAssemblerLabelType, TypedCodeAssemblerVariable};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, NULL_MAYBE_HANDLE};
use crate::src::ic::accessor_assembler::AccessorAssembler;
use crate::src::ic::stub_cache::{StubCache, StubCacheTable};
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::data_handler::DataHandler;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{TaggedSmi, TaggedUnion};
use crate::src::objects::union::MaybeObject;
use crate::test_::cctest::cctest::CcTest;
use crate::test_::cctest::compiler::function_tester::FunctionTester;
use crate::test_::cctest::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_117_VALUE, SOURCE_LOCATION_IMPL_139_VALUE, SOURCE_LOCATION_IMPL_147_VALUE,
    SOURCE_LOCATION_IMPL_160_VALUE, SOURCE_LOCATION_IMPL_41_VALUE, SOURCE_LOCATION_IMPL_78_VALUE,
};
use crate::test_::common::code_assembler_tester::CodeAssemblerTester;
use crate::test_::shared::copies::src::base::logging::cmp_eq_impl_smi_smi;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn test_stub_cache_offset_calculation(table: StubCacheTable) {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 2;
    rt::object!(
        data =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = AccessorAssembler::construct(data.state()));
    let name =
        m.parameter::<Name>(1, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_78_VALUE.p() }));
    let map =
        m.parameter::<Map>(2, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_160_VALUE.p() }));
    let primary_offset = m.stub_cache_primary_offset_for_testing(name, map);
    let result: TNode<IntPtrT> = if matches!(table, StubCacheTable::Primary) {
        primary_offset
    } else {
        let _cmp = matches!(table, StubCacheTable::Secondary);
        rt::check!(_cmp, v8_fatal, c"StubCache::kSecondary == table");
        m.stub_cache_secondary_offset_for_testing(name, map)
    };
    m.return_(TNode::from_t_node_smi(m.smi_tag(result)));
    let code = <DirectHandle<Code>>::from_handle(data.generate_code());
    rt::object!(ft = FunctionTester::construct_with_code(code, num_params));
    let factory = isolate.factory();
    let mut names: [Handle_2<Name>; 10] = [
        Handle_2::<Name>::from_handle(factory.new_symbol(AllocationType::Old)),
        Handle_2::<Name>::from_handle(factory.internalize_utf8_string(string_view::of(c"a"))),
        Handle_2::<Name>::from_handle(factory.internalize_utf8_string(string_view::of(c"bb"))),
        Handle_2::<Name>::from_handle(factory.internalize_utf8_string(string_view::of(c"ccc"))),
        Handle_2::<Name>::from_handle(factory.new_private_symbol(AllocationType::Old)),
        Handle_2::<Name>::from_handle(factory.internalize_utf8_string(string_view::of(c"dddd"))),
        Handle_2::<Name>::from_handle(factory.internalize_utf8_string(string_view::of(c"eeeee"))),
        Handle_2::<Name>::from_handle(factory.internalize_utf8_string(string_view::of(c"name"))),
        Handle_2::<Name>::from_handle(factory.new_symbol(AllocationType::Old)),
        Handle_2::<Name>::from_handle(factory.new_private_symbol(AllocationType::Old)),
    ];
    let mut maps: [Handle_2<Map>; 10] = [
        factory.cell_map(),
        Map::create(isolate, 0),
        factory.meta_map(),
        factory.instruction_stream_map(),
        Map::create(isolate, 0),
        factory.hash_table_map(),
        factory.symbol_map(),
        factory.seq_two_byte_string_map(),
        Map::create(isolate, 0),
        factory.sloppy_arguments_elements_map(),
    ];
    let mut name_index: usize = 0;
    while name_index < arraysize!(names) {
        let name = *names.p().cast::<Handle_2<Name>>().add(name_index);
        let mut map_index: usize = 0;
        while map_index < arraysize!(maps) {
            let map = *maps.p().cast::<Handle_2<Map>>().add(map_index);
            let primary_offset = StubCache::primary_offset_for_testing(name.deref(), map.deref());
            let expected_result: i32 = if matches!(table, StubCacheTable::Primary) {
                primary_offset
            } else {
                StubCache::secondary_offset_for_testing(name.deref(), map.deref())
            };
            let result = DirectHandle::<Object, Handle<Object>>::from_handle(
                ft.call_with_arg1_name(name, map).to_handle_checked_2(),
            );
            let expected = Smi::from_int(expected_result & Smi::MAX_VALUE);
            let _cmp = cmp_eq_impl_smi_smi(expected, cast::<Smi, Object, _, TaggedSmi>(result.deref_object()));
            rt::check!(_cmp, v8_fatal, c"expected == Cast<Smi>(*result)");
            map_index += 1;
        }
        name_index += 1;
    }
}

pub unsafe fn test_stub_cache_primary_offset() { test_stub_cache_offset_calculation(StubCacheTable::Primary); }

pub static REGISTER_TEST_STUB_CACHE_PRIMARY_OFFSET: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_stub_cache_primary_offset() {
    REGISTER_TEST_STUB_CACHE_PRIMARY_OFFSET.p().construct(
        Some(test_stub_cache_primary_offset),
        c"../../test/cctest/test-accessor-assembler.cc".p(),
        c"StubCachePrimaryOffset".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_STUB_CACHE_PRIMARY_OFFSET.p());
}

pub unsafe fn test_stub_cache_secondary_offset() { test_stub_cache_offset_calculation(StubCacheTable::Secondary); }

pub static REGISTER_TEST_STUB_CACHE_SECONDARY_OFFSET: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_stub_cache_secondary_offset() {
    REGISTER_TEST_STUB_CACHE_SECONDARY_OFFSET.p().construct(
        Some(test_stub_cache_secondary_offset),
        c"../../test/cctest/test-accessor-assembler.cc".p(),
        c"StubCacheSecondaryOffset".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_STUB_CACHE_SECONDARY_OFFSET.p());
}

/// Here we create a dummy handler object. With pointer compression, it is
/// important that this lives in the regular cage (not the code cage), as
/// we will store such objects to the StubCache which expects it to be so.
pub unsafe fn create_dummy_handler() -> Handle_2<DataHandler> {
    let isolate = CcTest::init_isolate_once();
    let result = Handle_2::<DataHandler>::from_handle(isolate.factory().new_load_handler(1, AllocationType::Old));
    result.set_smi_handler(Smi::zero());
    result.set_validity_cell(TaggedUnion::from_tagged_smi(Smi::zero()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    result.set_data1(TaggedUnion::from_tagged_smi(Smi::zero()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    result
}

pub unsafe fn test_basic_stub_cache() {
    let isolate = CcTest::init_isolate_once();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(stub_cache = StubCache::construct(isolate));
    stub_cache.clear();
    let name =
        <DirectHandle<Name>>::from_handle_string(isolate.factory().internalize_utf8_string(string_view::of(c"x")));
    let map = <DirectHandle<Map>>::from_handle(Map::create(isolate, 0));
    let handler = <DirectHandle<DataHandler>>::from_handle(create_dummy_handler());
    // Ensure that GC does not happen because from now on we are going to fill our
    // own stub cache instance with raw values.
    stub_cache.set(name.deref(), map.deref(), TaggedUnion::from_tagged(handler.deref()));
    let result = stub_cache.get(name.deref(), map.deref());
    check_eq!(handler.deref().base.base.ptr(), result.ptr(), c"(*handler).ptr() == result.ptr()");
}

pub static REGISTER_TEST_BASIC_STUB_CACHE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_basic_stub_cache() {
    REGISTER_TEST_BASIC_STUB_CACHE.p().construct(
        Some(test_basic_stub_cache),
        c"../../test/cctest/test-accessor-assembler.cc".p(),
        c"BasicStubCache".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_BASIC_STUB_CACHE.p());
}

pub unsafe fn test_try_probe_stub_cache() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 3;
    rt::object!(
        data =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = AccessorAssembler::construct(data.state()));
    rt::object!(stub_cache = StubCache::construct(isolate));
    stub_cache.clear();
    {
        let receiver = m.parameter::<JSObject>(
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_117_VALUE.p() }),
        );
        let name = m.parameter::<Name>(
            2,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_41_VALUE.p() }),
        );
        let expected_handler = m.unchecked_parameter::<MaybeObject>(3);
        rt::object!(
            passed = CodeAssemblerLabel::construct(m.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            failed = CodeAssemblerLabel::construct(m.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            TypedCodeAssemblerVariable<MaybeObject>,
            var_handler = TypedCodeAssemblerVariable::<MaybeObject>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT as u8 },
            >(m.base_code_assembler.p())
        );
        rt::object!(
            if_handler = CodeAssemblerLabel::construct(m.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_miss = CodeAssemblerLabel::construct(m.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let receiver_map = m.load_map(TNode::from_t_node_js_object(receiver));
        m.try_probe_stub_cache(
            stub_cache,
            TNode::from_t_node_js_object(receiver),
            receiver_map,
            name,
            if_handler,
            var_handler,
            if_miss,
        );
        m.bind(if_handler);
        m.branch_integral_t(
            TNode::from_t_node(m.tagged_equal(
                TNode::from_t_node_maybe_object(expected_handler),
                TNode::from_t_node_maybe_object(var_handler.value()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_147_VALUE.p() }),
            )),
            passed,
            failed,
            BranchHint::None,
        );
        m.bind(if_miss);
        m.branch_integral_t(
            TNode::from_t_node(m.tagged_equal(
                TNode::from_t_node_maybe_object(expected_handler),
                TNode::from_t_node_smi(m.smi_constant_i32(0)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_139_VALUE.p() }),
            )),
            passed,
            failed,
            BranchHint::None,
        );
        m.bind(passed);
        m.return_(TNode::from_t_node_boolean(m.boolean_constant(true)));
        m.bind(failed);
        m.return_(TNode::from_t_node_boolean(m.boolean_constant(false)));
    }
    let code = <DirectHandle<Code>>::from_handle(data.generate_code());
    rt::object!(ft = FunctionTester::construct_with_code(code, num_params));
    rt::scoped!(VectorNameHandle, names = VectorNameHandle::new());
    rt::scoped!(VectorJSObjectHandle, receivers = VectorJSObjectHandle::new());
    rt::scoped!(VectorObjectHandle, handlers = VectorObjectHandle::new());
    rt::local!(rand_gen = RandomNumberGenerator::construct_with_seed(V8_FLAGS.random_seed.to_value() as isize));
    let factory = isolate.factory();
    // Generate some number of names.
    for _ in 0..StubCache::PRIMARY_TABLE_SIZE / 7 {
        let name: Handle_2<Name> = match rand_gen.next_int_with_max(3) {
            0 => {
                // Generate string.
                rt::object!(ss = stringstream::construct());
                print_str(ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"s".p())
                    .shl_2(Some(hex_plain))
                    .shl_i32(rand_gen.next_int_with_max(Smi::MAX_VALUE) % StubCache::PRIMARY_TABLE_SIZE)
                    .shl_2(Some(dec_plain));
                rt::object!(string, t = ss.str());
                Handle_2::<Name>::from_handle(factory.internalize_utf8_string(string_view::from_value(t.c_str())))
            }
            1 => {
                // Generate number string.
                rt::object!(ss = stringstream::construct());
                ss.cast::<u8>()
                    .add(offset_of!(stringstream, vptr_16))
                    .cast::<ostream>()
                    .shl_i32(rand_gen.next_int_with_max(Smi::MAX_VALUE) % StubCache::PRIMARY_TABLE_SIZE);
                rt::object!(string, t = ss.str());
                Handle_2::<Name>::from_handle(factory.internalize_utf8_string(string_view::from_value(t.c_str())))
            }
            2 => {
                // Generate symbol.
                Handle_2::<Name>::from_handle(factory.new_symbol(AllocationType::Old))
            }
            _ => unreachable!(),
        };
        names.push_back_copy(name);
    }
    // Generate some number of receiver maps and receivers.
    for _ in 0..StubCache::SECONDARY_TABLE_SIZE / 2 {
        let map = <DirectHandle<Map>>::from_handle(Map::create(isolate, 0));
        receivers.push_back_move(factory.new_js_object_from_map(
            map,
            AllocationType::Young,
            MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
    }
    // Generate some number of handlers.
    for _ in 0..30i32 {
        handlers.push_back_move(Handle::<Object>::from_handle(create_dummy_handler()));
    }
    // Ensure that GC does not happen because from now on we are going to fill our
    // own stub cache instance with raw values.
    // Populate {stub_cache}.
    let n = StubCache::PRIMARY_TABLE_SIZE + StubCache::SECONDARY_TABLE_SIZE;
    for _ in 0..n {
        let index = rand_gen.next_int();
        let name = <DirectHandle<Name>>::from_handle(*names.index_mut(rt::rem(index as usize, names.size())));
        let receiver =
            <DirectHandle<JSObject>>::from_handle(*receivers.index_mut(rt::rem(index as usize, receivers.size())));
        let handler = DirectHandle::<Object, Handle<Object>>::from_handle(
            *handlers.index_mut(rt::rem(index as usize, handlers.size())),
        );
        stub_cache.set(name.deref(), receiver.map(), TaggedUnion::from_tagged_object(handler.deref_object()));
    }
    // Perform some queries.
    let mut queried_existing = false;
    let mut queried_non_existing = false;
    for _ in 0..n {
        let index = rand_gen.next_int();
        let name = *names.index_mut(rt::rem(index as usize, names.size()));
        let receiver = *receivers.index_mut(rt::rem(index as usize, receivers.size()));
        let handler = stub_cache.get(name.deref(), receiver.map());
        if handler.ptr() == NULL_ADDRESS {
            queried_non_existing = true;
        } else {
            queried_existing = true;
        }
        let expected_handler = Handle::<Object>::with_object_object(handler.get_heap_object_or_smi(), isolate);
        ft.check_true_with_object(Handle::from_handle(receiver), Handle::from_handle(name), expected_handler);
    }
    for _ in 0..n {
        let index1 = rand_gen.next_int();
        let index2 = rand_gen.next_int();
        let name = *names.index_mut(rt::rem(index1 as usize, names.size()));
        let receiver = *receivers.index_mut(rt::rem(index2 as usize, receivers.size()));
        let handler = stub_cache.get(name.deref(), receiver.map());
        if handler.ptr() == NULL_ADDRESS {
            queried_non_existing = true;
        } else {
            queried_existing = true;
        }
        let expected_handler = Handle::<Object>::with_object_object(handler.get_heap_object_or_smi(), isolate);
        ft.check_true_with_object(Handle::from_handle(receiver), Handle::from_handle(name), expected_handler);
    }
    // Ensure we performed both kind of queries.
    check!(queried_existing && queried_non_existing, c"queried_existing && queried_non_existing");
}

pub static REGISTER_TEST_TRY_PROBE_STUB_CACHE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_try_probe_stub_cache() {
    REGISTER_TEST_TRY_PROBE_STUB_CACHE.p().construct(
        Some(test_try_probe_stub_cache),
        c"../../test/cctest/test-accessor-assembler.cc".p(),
        c"TryProbeStubCache".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TRY_PROBE_STUB_CACHE.p());
}
