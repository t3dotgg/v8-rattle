// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/test-accessor-assembler.cc

use crate::include::v8_internal::NULL_ADDRESS;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::ios::{dec, hex};
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::source_location::source_location;
use crate::lib::sstream::basic_stringstream;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::{VectorJSObjectHandleAllocator, VectorNameHandleAllocator, VectorObjectHandleAllocator};
use crate::src::base::logging::{check, check_eq_3, unreachable, v8_fatal};
use crate::src::base::macros::arraysize;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::builtins::copies::src::codegen::tnode::PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT;
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::tnode::{IntPtrT, IntegralT, TNode};
use crate::src::common::globals::{AllocationType, BranchHint, NewJSObjectType, js_parameter_count};
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerLabelType, TypedCodeAssemblerVariable,
};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, NULL_MAYBE_HANDLE};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::ic::accessor_assembler::AccessorAssembler;
use crate::src::ic::handler_configuration::LoadHandler;
use crate::src::ic::stub_cache::{StubCache, StubCacheTable};
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::data_handler::DataHandler;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{TaggedMaybeObject, TaggedObject, TaggedSmi, TaggedSmiUnionCell};
use crate::src::objects::union::{UnionHeapNumberBigInt, UnionHeapObject, UnionObject};
use crate::test_::cctest::cctest::CcTest;
use crate::test_::cctest::compiler::function_tester::FunctionTester;
use crate::test_::cctest::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_125_VALUE, SOURCE_LOCATION_IMPL_129_VALUE, SOURCE_LOCATION_IMPL_135_VALUE,
    SOURCE_LOCATION_IMPL_51_VALUE, SOURCE_LOCATION_IMPL_69_VALUE, SOURCE_LOCATION_IMPL_75_VALUE,
};
use crate::test_::cctest::copies::src::base::logging::cmp_eq_impl_stub_cache_table;
use crate::test_::common::code_assembler_tester::CodeAssemblerTester;
use crate::test_::shared::copies::src::base::logging::cmp_eq_impl_smi_smi;
use rt::offset_of;

pub unsafe fn test_stub_cache_offset_calculation(table: StubCacheTable) {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 2;
    rt::object!(
        data = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = AccessorAssembler::construct(CodeAssemblerTester::state(data)));
    let name = CodeAssembler::parameter_name(
        &raw mut (*m).base.base_code_assembler,
        1,
        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_129_VALUE.p() }),
    );
    let map = CodeAssembler::parameter_map(
        &raw mut (*m).base.base_code_assembler,
        2,
        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_75_VALUE.p() }),
    );
    let primary_offset = AccessorAssembler::stub_cache_primary_offset_for_testing(m, name, map);
    let result: TNode<IntPtrT> = if matches!(table, StubCacheTable::Primary) {
        primary_offset
    } else {
        let _cmp = cmp_eq_impl_stub_cache_table(StubCacheTable::Secondary, table);
        rt::check!(_cmp, v8_fatal, c"StubCache::kSecondary == table");
        AccessorAssembler::stub_cache_secondary_offset_for_testing(m, name, map)
    };
    CodeAssembler::return_(
        &raw mut (*m).base.base_code_assembler,
        TNode::<Object>::from_t_node_smi(CodeStubAssembler::smi_tag(m as *mut CodeStubAssembler, result)),
    );
    let code = DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(data));
    rt::object!(ft = FunctionTester::construct_with_code(code, num_params));
    let factory = Isolate::factory(isolate);
    let mut names: [Handle<Name>; 10] = [
        Handle::<Name>::from_handle::<Symbol>(Factory::new_symbol(factory, AllocationType::Old)),
        Handle::<Name>::from_handle::<String>(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> { __data: c"a".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        )),
        Handle::<Name>::from_handle::<String>(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> { __data: c"bb".as_ptr(), __size: 2, _of: std::marker::PhantomData },
        )),
        Handle::<Name>::from_handle::<String>(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> { __data: c"ccc".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        )),
        Handle::<Name>::from_handle::<Symbol>(Factory::new_private_symbol(factory, AllocationType::Old)),
        Handle::<Name>::from_handle::<String>(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"dddd".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::from_handle::<String>(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"eeeee".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::from_handle::<String>(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"name".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::from_handle::<Symbol>(Factory::new_symbol(factory, AllocationType::Old)),
        Handle::<Name>::from_handle::<Symbol>(Factory::new_private_symbol(factory, AllocationType::Old)),
    ];
    let mut maps: [Handle<Map>; 10] = [
        FactoryBase::<Factory>::cell_map::<Isolate>(factory as *mut FactoryBase<Factory>),
        Map::create(isolate, 0),
        FactoryBase::<Factory>::meta_map::<Isolate>(factory as *mut FactoryBase<Factory>),
        FactoryBase::<Factory>::instruction_stream_map::<Isolate>(factory as *mut FactoryBase<Factory>),
        Map::create(isolate, 0),
        FactoryBase::<Factory>::hash_table_map::<Isolate>(factory as *mut FactoryBase<Factory>),
        FactoryBase::<Factory>::symbol_map::<Isolate>(factory as *mut FactoryBase<Factory>),
        FactoryBase::<Factory>::seq_two_byte_string_map::<Isolate>(factory as *mut FactoryBase<Factory>),
        Map::create(isolate, 0),
        FactoryBase::<Factory>::sloppy_arguments_elements_map::<Isolate>(factory as *mut FactoryBase<Factory>),
    ];
    let mut name_index: usize = 0;
    while name_index < arraysize!(names) {
        let name = *(&raw mut names as *mut Handle<Name>).add(name_index);
        let mut map_index: usize = 0;
        while map_index < arraysize!(maps) {
            let map = *(&raw mut maps as *mut Handle<Map>).add(map_index);
            let primary_offset = StubCache::primary_offset_for_testing(name.deref(), map.deref());
            let expected_result: i32 = if matches!(table, StubCacheTable::Primary) {
                primary_offset
            } else {
                StubCache::secondary_offset_for_testing(name.deref(), map.deref())
            };
            let result = DirectHandle::<Object>::from_handle(
                FunctionTester::call_with_arg1_name(ft, name, map).to_handle_checked(),
            );
            let expected = Smi::from_int(expected_result & Smi::MAX_VALUE);
            let _cmp =
                cmp_eq_impl_smi_smi(expected, cast::<TaggedObject, TaggedSmi, Smi, Object>(result.deref_object()));
            rt::check!(_cmp, v8_fatal, c"expected == Cast<Smi>(*result)");
            map_index += 1;
        }
        name_index += 1;
    }
}

pub unsafe fn test_stub_cache_primary_offset() { test_stub_cache_offset_calculation(StubCacheTable::Primary); }

pub static REGISTER_TEST_STUB_CACHE_PRIMARY_OFFSET: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_stub_cache_primary_offset() {
    CcTest::construct(
        REGISTER_TEST_STUB_CACHE_PRIMARY_OFFSET.p(),
        Some(test_stub_cache_primary_offset),
        c"../../test/cctest/test-accessor-assembler.cc".as_ptr(),
        c"StubCachePrimaryOffset".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_STUB_CACHE_PRIMARY_OFFSET.p());
}

pub unsafe fn test_stub_cache_secondary_offset() { test_stub_cache_offset_calculation(StubCacheTable::Secondary); }

pub static REGISTER_TEST_STUB_CACHE_SECONDARY_OFFSET: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_stub_cache_secondary_offset() {
    CcTest::construct(
        REGISTER_TEST_STUB_CACHE_SECONDARY_OFFSET.p(),
        Some(test_stub_cache_secondary_offset),
        c"../../test/cctest/test-accessor-assembler.cc".as_ptr(),
        c"StubCacheSecondaryOffset".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_STUB_CACHE_SECONDARY_OFFSET.p());
}

/// Here we create a dummy handler object. With pointer compression, it is
/// important that this lives in the regular cage (not the code cage), as
/// we will store such objects to the StubCache which expects it to be so.
pub unsafe fn create_dummy_handler() -> Handle<DataHandler> {
    let isolate = CcTest::init_isolate_once();
    let result = Handle::<DataHandler>::from_handle::<LoadHandler>(Factory::new_load_handler(
        Isolate::factory(isolate),
        1,
        AllocationType::Old,
    ));
    DataHandler::set_smi_handler(result.arrow().arrow(), Smi::zero());
    DataHandler::set_validity_cell(
        result.arrow().arrow(),
        TaggedSmiUnionCell::from_tagged_smi(Smi::zero()),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    DataHandler::set_data1(
        result.arrow().arrow(),
        TaggedMaybeObject::from_tagged_smi(Smi::zero()),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    result
}

pub unsafe fn test_basic_stub_cache() {
    let isolate = CcTest::init_isolate_once();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(stub_cache = StubCache::construct(isolate));
    StubCache::clear(stub_cache);
    let name = DirectHandle::<Name>::from_handle_string(Factory::internalize_utf8_string(
        Isolate::factory(isolate),
        basic_string_view::<i8, CharTraitsI8> { __data: c"x".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    ));
    let map = DirectHandle::<Map>::from_handle(Map::create(isolate, 0));
    let handler = DirectHandle::<DataHandler>::from_handle(create_dummy_handler());
    // Ensure that GC does not happen because from now on we are going to fill our
    // own stub cache instance with raw values.
    StubCache::set(
        stub_cache,
        name.deref(),
        map.deref(),
        TaggedMaybeObject::from_tagged::<DataHandler>(handler.deref()),
    );
    let result = StubCache::get(stub_cache, name.deref(), map.deref());
    check_eq_3!(handler.deref().base.base.ptr(), result.base.ptr(), c"(*handler).ptr() == result.ptr()");
}

pub static REGISTER_TEST_BASIC_STUB_CACHE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_basic_stub_cache() {
    CcTest::construct(
        REGISTER_TEST_BASIC_STUB_CACHE.p(),
        Some(test_basic_stub_cache),
        c"../../test/cctest/test-accessor-assembler.cc".as_ptr(),
        c"BasicStubCache".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_BASIC_STUB_CACHE.p());
}

pub unsafe fn test_try_probe_stub_cache() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 3;
    rt::object!(
        data = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = AccessorAssembler::construct(CodeAssemblerTester::state(data)));
    rt::local!(stub_cache = StubCache::construct(isolate));
    StubCache::clear(stub_cache);
    {
        let receiver = CodeAssembler::parameter_js_object(
            &raw mut (*m).base.base_code_assembler,
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_135_VALUE.p() }),
        );
        let name = CodeAssembler::parameter_name(
            &raw mut (*m).base.base_code_assembler,
            2,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_51_VALUE.p() }),
        );
        let expected_handler =
            CodeAssembler::unchecked_parameter::<UnionHeapObject>(&raw mut (*m).base.base_code_assembler, 3);
        rt::object!(
            passed = CodeAssemblerLabel::construct(
                &raw mut (*m).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            failed = CodeAssemblerLabel::construct(
                &raw mut (*m).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<UnionHeapObject>,
            var_handler = TypedCodeAssemblerVariable::<UnionHeapObject>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT as u8 },
            >(&raw mut (*m).base.base_code_assembler)
        );
        rt::object!(
            if_handler = CodeAssemblerLabel::construct(
                &raw mut (*m).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_miss = CodeAssemblerLabel::construct(
                &raw mut (*m).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let receiver_map = CodeStubAssembler::load_map(
            m as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_object(receiver),
        );
        AccessorAssembler::try_probe_stub_cache(
            m,
            stub_cache,
            TNode::<UnionHeapNumberBigInt>::from_t_node_js_object(receiver),
            receiver_map,
            name,
            if_handler,
            var_handler,
            if_miss,
        );
        CodeStubAssembler::bind(m as *mut CodeStubAssembler, if_handler);
        CodeAssembler::branch_integral_t(
            &raw mut (*m).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                m as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_maybe_object(expected_handler),
                TNode::<UnionObject>::from_t_node_maybe_object(TypedCodeAssemblerVariable::<UnionHeapObject>::value(
                    var_handler,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_69_VALUE.p() }),
            )),
            passed,
            failed,
            BranchHint::None,
        );
        CodeStubAssembler::bind(m as *mut CodeStubAssembler, if_miss);
        CodeAssembler::branch_integral_t(
            &raw mut (*m).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                m as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_maybe_object(expected_handler),
                TNode::<UnionObject>::from_t_node_smi(CodeAssembler::smi_constant_i32(
                    &raw mut (*m).base.base_code_assembler,
                    0,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_125_VALUE.p() }),
            )),
            passed,
            failed,
            BranchHint::None,
        );
        CodeStubAssembler::bind(m as *mut CodeStubAssembler, passed);
        CodeAssembler::return_(
            &raw mut (*m).base.base_code_assembler,
            TNode::<Object>::from_t_node_boolean(CodeAssembler::boolean_constant(
                &raw mut (*m).base.base_code_assembler,
                true,
            )),
        );
        CodeStubAssembler::bind(m as *mut CodeStubAssembler, failed);
        CodeAssembler::return_(
            &raw mut (*m).base.base_code_assembler,
            TNode::<Object>::from_t_node_boolean(CodeAssembler::boolean_constant(
                &raw mut (*m).base.base_code_assembler,
                false,
            )),
        );
    }
    let code = DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(data));
    rt::object!(ft = FunctionTester::construct_with_code(code, num_params));
    rt::scoped!(VectorNameHandleAllocator, names = VectorNameHandleAllocator::new());
    rt::scoped!(VectorJSObjectHandleAllocator, receivers = VectorJSObjectHandleAllocator::new());
    rt::scoped!(VectorObjectHandleAllocator, handlers = VectorObjectHandleAllocator::new());
    rt::local!(rand_gen = RandomNumberGenerator::construct_with_seed((*V8_FLAGS.p()).random_seed.to_i32() as isize));
    let factory = Isolate::factory(isolate);
    // Generate some number of names.
    for _ in 0..StubCache::PRIMARY_TABLE_SIZE / 7 {
        let name: Handle<Name> = match RandomNumberGenerator::next_int_with_max(rand_gen, 3) {
            0 => {
                // Generate string.
                rt::object!(ss = basic_stringstream::construct());
                basic_ostream::shl_2(
                    basic_ostream::shl_i32(
                        basic_ostream::shl_2(
                            print_str(
                                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                                c"s".as_ptr(),
                            ),
                            Some(hex),
                        ),
                        RandomNumberGenerator::next_int_with_max(rand_gen, Smi::MAX_VALUE)
                            % StubCache::PRIMARY_TABLE_SIZE,
                    ),
                    Some(dec),
                );
                {
                    rt::temp!(t, basic_string<i8>);
                    basic_stringstream::str(t.p(), ss);
                    Handle::<Name>::from_handle::<String>(Factory::internalize_utf8_string(
                        factory,
                        basic_string_view::<i8, CharTraitsI8>::from_s(<basic_string<i8>>::c_str(t.live())),
                    ))
                }
            }
            1 => {
                // Generate number string.
                rt::object!(ss = basic_stringstream::construct());
                basic_ostream::shl_i32(
                    (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    RandomNumberGenerator::next_int_with_max(rand_gen, Smi::MAX_VALUE) % StubCache::PRIMARY_TABLE_SIZE,
                );
                {
                    rt::temp!(t, basic_string<i8>);
                    basic_stringstream::str(t.p(), ss);
                    Handle::<Name>::from_handle::<String>(Factory::internalize_utf8_string(
                        factory,
                        basic_string_view::<i8, CharTraitsI8>::from_s(<basic_string<i8>>::c_str(t.live())),
                    ))
                }
            }
            2 => {
                // Generate symbol.
                Handle::<Name>::from_handle::<Symbol>(Factory::new_symbol(factory, AllocationType::Old))
            }
            _ => unreachable!(),
        };
        VectorNameHandleAllocator::push_back(&raw mut names, name);
    }
    // Generate some number of receiver maps and receivers.
    for _ in 0..StubCache::SECONDARY_TABLE_SIZE / 2 {
        let map = DirectHandle::<Map>::from_handle(Map::create(isolate, 0));
        VectorJSObjectHandleAllocator::push_back_move_move(
            &raw mut receivers,
            Factory::new_js_object_from_map(
                factory,
                map,
                AllocationType::Young,
                MaybeDirectHandle::<AllocationSite>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            ),
        );
    }
    // Generate some number of handlers.
    for _ in 0..30i32 {
        VectorObjectHandleAllocator::push_back_move_move(
            &raw mut handlers,
            Handle::<Object>::from_handle::<DataHandler>(create_dummy_handler()),
        );
    }
    // Ensure that GC does not happen because from now on we are going to fill our
    // own stub cache instance with raw values.
    // Populate {stub_cache}.
    let n = StubCache::PRIMARY_TABLE_SIZE + StubCache::SECONDARY_TABLE_SIZE;
    for _ in 0..n {
        let index = RandomNumberGenerator::next_int(rand_gen);
        let name = DirectHandle::<Name>::from_handle(*VectorNameHandleAllocator::index(
            &raw mut names,
            rt::rem(index as usize, VectorNameHandleAllocator::size(&raw const names)),
        ));
        let receiver = DirectHandle::<JSObject>::from_handle(*VectorJSObjectHandleAllocator::index(
            &raw mut receivers,
            rt::rem(index as usize, VectorJSObjectHandleAllocator::size(&raw const receivers)),
        ));
        let handler = DirectHandle::<Object>::from_handle(*VectorObjectHandleAllocator::index(
            &raw mut handlers,
            rt::rem(index as usize, VectorObjectHandleAllocator::size(&raw const handlers)),
        ));
        StubCache::set(
            stub_cache,
            name.deref(),
            HeapObject::map(receiver.arrow().arrow().arrow() as *const HeapObject),
            TaggedMaybeObject::from_tagged_object(handler.deref_object()),
        );
    }
    // Perform some queries.
    let mut queried_existing = false;
    let mut queried_non_existing = false;
    for _ in 0..n {
        let index = RandomNumberGenerator::next_int(rand_gen);
        let name = *VectorNameHandleAllocator::index(
            &raw mut names,
            rt::rem(index as usize, VectorNameHandleAllocator::size(&raw const names)),
        );
        let receiver = *VectorJSObjectHandleAllocator::index(
            &raw mut receivers,
            rt::rem(index as usize, VectorJSObjectHandleAllocator::size(&raw const receivers)),
        );
        let handler =
            StubCache::get(stub_cache, name.deref(), HeapObject::map(receiver.arrow().arrow() as *const HeapObject));
        if handler.base.ptr() == NULL_ADDRESS {
            queried_non_existing = true;
        } else {
            queried_existing = true;
        }
        let expected_handler = Handle::<Object>::with_object_object(handler.base.get_heap_object_or_smi(), isolate);
        FunctionTester::check_true_with_c(
            ft,
            Handle::<Object>::from_handle::<JSObject>(receiver),
            Handle::<Object>::from_handle::<Name>(name),
            expected_handler,
        );
    }
    for _ in 0..n {
        let index1 = RandomNumberGenerator::next_int(rand_gen);
        let index2 = RandomNumberGenerator::next_int(rand_gen);
        let name = *VectorNameHandleAllocator::index(
            &raw mut names,
            rt::rem(index1 as usize, VectorNameHandleAllocator::size(&raw const names)),
        );
        let receiver = *VectorJSObjectHandleAllocator::index(
            &raw mut receivers,
            rt::rem(index2 as usize, VectorJSObjectHandleAllocator::size(&raw const receivers)),
        );
        let handler =
            StubCache::get(stub_cache, name.deref(), HeapObject::map(receiver.arrow().arrow() as *const HeapObject));
        if handler.base.ptr() == NULL_ADDRESS {
            queried_non_existing = true;
        } else {
            queried_existing = true;
        }
        let expected_handler = Handle::<Object>::with_object_object(handler.base.get_heap_object_or_smi(), isolate);
        FunctionTester::check_true_with_c(
            ft,
            Handle::<Object>::from_handle::<JSObject>(receiver),
            Handle::<Object>::from_handle::<Name>(name),
            expected_handler,
        );
    }
    // Ensure we performed both kind of queries.
    check!(queried_existing && queried_non_existing, c"queried_existing && queried_non_existing");
}

pub static REGISTER_TEST_TRY_PROBE_STUB_CACHE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_try_probe_stub_cache() {
    CcTest::construct(
        REGISTER_TEST_TRY_PROBE_STUB_CACHE.p(),
        Some(test_try_probe_stub_cache),
        c"../../test/cctest/test-accessor-assembler.cc".as_ptr(),
        c"TryProbeStubCache".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TRY_PROBE_STUB_CACHE.p());
}
