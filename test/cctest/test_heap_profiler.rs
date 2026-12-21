// Copyright 2011 the V8 project authors. All rights reserved.
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
//       notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
//       copyright notice, this list of conditions and the following
//       disclaimer in the documentation and/or other materials provided
//       with the distribution.
//     * Neither the name of Google Inc. nor the names of its
//       contributors may be used to endorse or promote products derived
//       from this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// Tests for heap profiler
//
// From test/cctest/test-heap-profiler.cc

use std::ptr;
use crate::imports::{stderr, strcmp};
use crate::include::v8_profiler;
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::v8_array_buffer::{ArrayBuffer, BackingStore, BackingStoreInitializationMode};
use crate::include::v8_container::{Array, Map};
use crate::include::v8_context::Context;
use crate::include::v8_data::FixedArray;
use crate::include::v8_function::Function;
use crate::include::v8_isolate::{DisallowJavascriptExecutionScope, Isolate, OnFailure};
use crate::include::v8_json::JSON;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_object::{Object, Private, SideEffectType};
use crate::include::v8_persistent_handle::{Global, Persistent, PersistentHandleVisitor};
use crate::include::v8_primitive::{
    ExternalOneByteStringResource, ExternalStringResource, ExternalStringResourceBase, Integer, NewStringType,
    SharedMemoryUsageRecorder, String, Symbol, Utf8Value,
};
use crate::include::v8_profiler::{
    ActivityControl, AllocationProfile, AllocationProfileNode, AllocationProfileSample, ControlOption, EmbedderGraph,
    EmbedderGraphNode, HeapGraphEdge, HeapGraphNode, HeapGraphNodeType, HeapProfiler, HeapProfilerContextNameResolver,
    HeapSnapshot, HeapSnapshotOptions, HeapSnapshotSerializationFormat, HeapStatsUpdate, OutputStream,
    QueryObjectPredicate, WriteResult,
};
use crate::include::v8_script::{Module, NoCacheReason, Script, ScriptCompiler, ScriptCompilerSource};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate};
use crate::include::v8_value::Value;
use crate::include::v8_weak_callback_info::{WeakCallbackInfo, WeakCallbackType};
use crate::lib::deque;
use crate::lib::algorithm::{__unwrap_iter_impl, sort};
use crate::lib::array::array;
use crate::lib::ctype::isalpha;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{
    DefaultDeleteArray, UniquePtrArray, allocator, default_delete, eq_value_ptrrtcvoid, make_shared,
    make_shared_with_arg, shared_ptr, unique_ptr,
};
use crate::lib::optional::{NULLOPT, OptionalEntrySourceLocation, OptionalScriptOrigin};
use crate::lib::ostream::print_str;
use crate::lib::span::span;
use crate::lib::sstream::{ostringstream, stringstream};
use crate::lib::string::{CharTraitsU16, add_str, add_string, add_string_string, eq, string, strstr};
use crate::lib::string_view::string_view;
use crate::lib::unordered_set::{UnorderedSetU32, UnorderedSetUsize};
use crate::lib::variant::{UnionZone, __traits_2, variant_3};
use crate::lib::vector::{VectorObjectGlobal, vector};
use crate::src::api::api::{Utils, to_api_handle};
use crate::src::base::hashmap::{
    DEFAULT_HASH_MAP_CAPACITY, DefaultAllocationPolicy, HashMap,
    TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy,
};
use crate::src::base::logging::{
    check, check_2, check_4, check_5, check_eq, check_eq_2, check_eq_3, check_ge, check_ge_2, check_gt, check_gt_2,
    check_le, check_lt, check_ne, check_not_null, check_null, cmp_eq_impl_local_2, cmp_le_impl, fatal, unreachable,
    v8_fatal,
};
use crate::src::base::macros::arraysize_2;
use crate::src::base::platform::platform::OS;
use crate::src::base::strings::snprintf;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::{Vector, array_vector, vector_of, vector_of_initializer_list};
use crate::src::codegen::assembler::{AssemblerOptions, BuiltinCallJumpMode};
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::x64::assembler_x64::Assembler;
use crate::src::common::globals::{AllocationHint, AllocationType, TAGGED_SIZE};
use crate::src::copies::base::logging::cmp_lt_impl_i32_u32;
use crate::src::execution::isolate;
use crate::src::flags::flags::{FlagList, FlagValues, V8_FLAGS};
use crate::src::handles::handles;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2, direct_handle_tagged};
use crate::src::heap::factory::CodeBuilder;
use crate::src::heap::heap::{DisableConservativeStackScanningScopeForTesting, Heap};
use crate::src::heap::normal_page::NormalPage;
use crate::src::numbers::conversions::int_to_string_view;
use crate::src::objects::{fixed_array, objects, script};
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::contexts::ContextField;
use crate::src::objects::feedback_vector::{ClosureFeedbackCellArray, FeedbackVector};
use crate::src::objects::fixed_array::TaggedArrayBase;
use crate::src::objects::heap_object::{HeapObject, is_code_heap_object};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSGlobalProxy, JSObject, JSReceiver};
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::{ExternalOneByteString, ExternalTwoByteString};
use crate::src::objects::tagged::{Tagged, TaggedUnion};
use crate::src::objects::union::JSPrototype;
use crate::src::profiler::{heap_profiler, heap_snapshot_generator, sampling_heap_profiler};
use crate::src::profiler::allocation_tracker::{AddressToTraceMap, AllocationTraceNode, AllocationTracker};
use crate::src::profiler::heap_snapshot_generator::{
    EmbedderGraphImpl, ExternalStringRecorder, HeapEntry, HeapGraphEdgeType, V8HeapExplorer,
};
use crate::src::utils::ostreams::print_collection;
use crate::src::wasm::wasm_module_builder::{WasmModuleBuilder, ZoneBuffer};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::cctest::cctest::{CC_TEST_ISOLATE, CcTest, LocalContext, compile_run_str, v8_num, v8_str};
use crate::test_::cctest::copies::src::base::logging::cmp_eq_impl_string_view;
use crate::test_::cctest::copies::src::utils::ostreams::{print_string, print_string_wrap_iter};
use crate::test_::cctest::heap::heap_utils::{
    ManualEvacuationCandidatesSelectionScope, ManualGCScope, force_evacuation_candidate, invoke_major_gc,
    invoke_memory_reducing_major_gcs, invoke_minor_gc,
};
use crate::test_::cctest::jsonstream_helper::{OneByteResource, TestJSONStream};
use crate::test_::shared::copies::src::base::logging::cmp_eq_impl_string_2;
use crate::third_party::libc__::src::src::string::to_string_u32;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamedEntriesDetector {
    pub has_a2: bool,
    pub has_b2: bool,
    pub has_c2: bool,
}

impl NamedEntriesDetector {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_a2: false, has_b2: false, has_c2: false } }

    #[inline]
    pub unsafe fn check_entry(&self, entry: Ptr<HeapEntry>) {
        if strcmp(entry.name().raw(), c"A2".as_ptr()) == 0 {
            self.m().has_a2 = true;
        }
        if strcmp(entry.name().raw(), c"B2".as_ptr()) == 0 {
            self.m().has_b2 = true;
        }
        if strcmp(entry.name().raw(), c"C2".as_ptr()) == 0 {
            self.m().has_c2 = true;
        }
    }

    #[inline]
    pub unsafe fn check_all_reachables(&self, root: Ptr<HeapEntry>) {
        rt::object!(visited = HashMap::construct(DEFAULT_HASH_MAP_CAPACITY, rt::zeroed!(DefaultAllocationPolicy)));
        rt::scoped!(
            vector<Ptr<HeapEntry>, allocator<Ptr<HeapEntry>>>,
            list = vector::<Ptr<HeapEntry>, allocator<Ptr<HeapEntry>>>::new()
        );
        list.push_back_copy(root);
        self.check_entry(root);
        while !list.empty() {
            let heap_entry = *list.back_mut();
            list.pop_back();
            let mut i: i32 = 0;
            while i < heap_entry.children_count() {
                'next: {
                    let edge = heap_entry.child_mut(i);
                    if matches!(edge.type_(), HeapGraphEdgeType::Shortcut) {
                        break 'next;
                    }
                    let child = edge.to();
                    let entry = TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy::lookup_or_insert_void(
                        &*visited,
                        Ptr::to(&mut child.cast()),
                        child.raw() as usize as u32,
                    );
                    if !entry.value.is_null() {
                        break 'next;
                    }
                    entry.m().value = Ptr::new(1usize as *mut rt::c_void);
                    list.push_back_copy(child);
                    self.check_entry(child);
                }
                i += 1;
            }
        }
    }
}

pub unsafe fn get_name(node: Ptr<HeapGraphNode>) -> Ptr<i8> { node.cast::<HeapEntry>().name() }

pub unsafe fn get_name_heap_graph_edge(edge: Ptr<HeapGraphEdge>) -> Ptr<i8> {
    edge.cast::<heap_snapshot_generator::HeapGraphEdge>().name()
}

pub unsafe fn get_size(node: Ptr<HeapGraphNode>) -> usize { node.cast::<HeapEntry>().self_size() }

pub unsafe fn get_child_by_name(node: Ptr<HeapGraphNode>, name: Ptr<i8>) -> Ptr<HeapGraphNode> {
    let mut i: i32 = 0;
    let count = node.get_children_count();
    while i < count {
        let child = node.get_child(i).get_to_node();
        if strcmp(name.raw(), get_name(child).raw()) == 0 {
            return child;
        }
        i += 1;
    }
    Ptr::null()
}

pub unsafe fn get_child_by_edge_name(node: Ptr<HeapGraphNode>, name: Ptr<i8>) -> Ptr<HeapGraphNode> {
    let mut i: i32 = 0;
    let count = node.get_children_count();
    while i < count {
        let edge = node.get_child(i);
        if strcmp(name.raw(), get_name_heap_graph_edge(edge).raw()) == 0 {
            return edge.get_to_node();
        }
        i += 1;
    }
    Ptr::null()
}

pub unsafe fn get_edge_by_child_name(node: Ptr<HeapGraphNode>, name: Ptr<i8>) -> Ptr<HeapGraphEdge> {
    let mut i: i32 = 0;
    let count = node.get_children_count();
    while i < count {
        let edge = node.get_child(i);
        let child = edge.get_to_node();
        if strcmp(name.raw(), get_name(child).raw()) == 0 {
            return edge;
        }
        i += 1;
    }
    Ptr::null()
}

pub unsafe fn get_root_child(snapshot: Ptr<HeapSnapshot>, name: Ptr<i8>) -> Ptr<HeapGraphNode> {
    get_child_by_name(snapshot.get_root(), name)
}

pub unsafe fn get_native_context(snapshot: Ptr<HeapSnapshot>) -> Ptr<HeapGraphNode> {
    let mut i: i32 = 0;
    while i < snapshot.get_nodes_count() {
        {
            let node = snapshot.get_node(i);
            rt::scoped!(
                string,
                expected_name_prefix = string::with_value(c"system / NativeContext".p(), rt::zeroed!(allocator<i8>))
            );
            rt::scoped!(string, node_name = string::with_value(get_name(node), rt::zeroed!(allocator<i8>)));
            if {
                rt::object!(string, t = node_name.substr(0, expected_name_prefix.length()));
                eq(t, expected_name_prefix.p())
            } {
                return node;
            }
        }
        i += 1;
    }
    check!(false, c"false");
    Ptr::null()
}

pub unsafe fn get_global_object(snapshot: Ptr<HeapSnapshot>, check_global_name: bool) -> Ptr<HeapGraphNode> {
    let native_context = get_native_context(snapshot);
    let global_obj = get_child_by_edge_name(native_context, c"global_object".p());
    check_not_null!(global_obj, c"(global_obj) != nullptr");
    if check_global_name {
        let _cmp: bool = {
            rt::scoped!(string, t = string::with_value(c"Object".p(), rt::zeroed!(allocator<i8>)));
            rt::scoped!(string, t_2 = string::with_value(get_name(global_obj), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_3 = t_2.substr(0, 6));
            cmp_eq_impl_string_2(t.p(), t_3)
        };
        rt::check!(_cmp, v8_fatal, c"std::string(\"Object\") == std::string(GetName(global_obj)).substr(0, 6)");
    }
    global_obj
}

pub unsafe fn get_location(s: Ptr<HeapSnapshot>, node: Ptr<HeapGraphNode>) -> OptionalEntrySourceLocation {
    let snapshot = s.cast::<heap_snapshot_generator::HeapSnapshot>();
    let locations = snapshot.locations();
    let entry = node.cast::<HeapEntry>();
    for loc in rt::each(locations.begin().__i, locations.end().__i) {
        if loc.entry_index == entry.index() {
            return OptionalEntrySourceLocation::from_value_2(loc);
        }
    }
    OptionalEntrySourceLocation::new()
}

pub unsafe fn get_property(
    isolate: Ptr<Isolate>,
    node: Ptr<HeapGraphNode>,
    type_: v8_profiler::HeapGraphEdgeType,
    name: Ptr<i8>,
) -> Ptr<HeapGraphNode> {
    let mut i: i32 = 0;
    let count = node.get_children_count();
    while i < count {
        {
            let prop = node.get_child(i);
            rt::object!(prop_name = Utf8Value::construct(isolate, prop.get_name()));
            if prop.get_type() == type_ && strcmp(name.raw(), (*prop_name).deref_mut().raw()) == 0 {
                return prop.get_to_node();
            }
        }
        i += 1;
    }
    Ptr::null()
}

pub unsafe fn find_ephemeron_edge(
    isolate: Ptr<Isolate>,
    table: Ptr<HeapGraphNode>,
    key: Ptr<HeapGraphNode>,
) -> Ptr<HeapGraphEdge> {
    rt::object!(key_name = Utf8Value::construct(isolate, Local::from_local(key.get_name())));
    let mut prefix = rt::room!(string);
    {
        rt::scoped!(string, t = string::with_value((*key_name).deref_mut(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_3 = add_str(c"part of key (".p(), t.p()));
        rt::object!(string, t_2 = add_string(t_3, c" @".p()));
        rt::temp!(t_4, string);
        rt::object!(
            string,
            t_5 = add_string_string(t_2, {
                to_string_u32(t_4.p().raw(), key.get_id());
                t_4.live()
            })
        );
        add_string(prefix.p(), t_5, c") -> value (".p());
    }
    let _prefix = rt::guard(prefix.p());
    let mut suffix = rt::room!(string);
    {
        rt::temp!(t, string);
        to_string_u32(t.p().raw(), table.get_id());
        rt::object!(string, t_2 = add_str(c") pair in WeakMap (table @".p(), t.live()));
        add_string(suffix.p(), t_2, c")".p());
    }
    let _suffix = rt::guard(suffix.p());
    let mut i: i32 = 0;
    let count = table.get_children_count();
    while i < count {
        'next: {
            let prop = table.get_child(i);
            if !matches!(prop.get_type(), v8_profiler::HeapGraphEdgeType::Internal) {
                break 'next;
            }
            rt::object!(name = Utf8Value::construct(isolate, prop.get_name()));
            rt::scoped!(string, name_str = string::with_value((*name).deref_mut(), rt::zeroed!(allocator<i8>)));
            if name_str.find(prefix.p(), 0) != usize::MAX && name_str.find(suffix.p(), 0) != usize::MAX {
                return prop;
            }
        }
        i += 1;
    }
    Ptr::null()
}

// The following functions are not Wasm-specific, but are only used in a
// Wasm-specific test. As long as this is the case we only define them if Wasm
// is enabled to avoid warnings about unused functions.

pub unsafe fn get_properties(
    ret: Ptr<vector<string, allocator<string>>>,
    isolate: Ptr<Isolate>,
    node: Ptr<HeapGraphNode>,
) {
    let num_children = node.get_children_count();
    *ret.m() = vector::<string, allocator<string>>::with_n(num_children as usize);
    let _properties = rt::guard(ret);
    for i in 0..num_children {
        let prop = node.get_child(i);
        rt::object!(prop_name = Utf8Value::construct(isolate, prop.get_name()));
        ret.index_mut(i as usize).assign_str_2((*prop_name).deref_mut());
    }
    sort::<_, Ptr<string>, _, __unwrap_iter_impl<__wrap_iter<Ptr<string>>>>(ret.begin_mut(), ret.end_mut());
    core::mem::forget(_properties);
}

pub unsafe fn check_properties(
    isolate: Ptr<Isolate>,
    node: Ptr<HeapGraphNode>,
    expected_properties: initializer_list<string>,
) {
    rt::object!(vector<string, allocator<string>>, properties = get_properties(isolate, node));
    if vector_of(properties).eq_as_string(vector_of_initializer_list(expected_properties)) {
        return;
    }
    rt::object!(full_error = ostringstream::construct());
    print_str(
        print_string(
            print_str(full_error.cast(), c"Expected properties: ".p()),
            Ptr::to(&mut print_collection(expected_properties)),
        ),
        c"\n".p(),
    );
    print_str(
        print_string_wrap_iter(
            print_str(full_error.cast(), c"Found properties:    ".p()),
            Ptr::to(&mut print_collection(properties)),
        ),
        c"\n".p(),
    );
    {
        rt::object!(string, t = full_error.str());
        OS::print_error(c"%s\n".p(), rt::va!(t.c_str()));
    }
    fatal!(c"Mismatch in properties")
}

pub unsafe fn has_string(isolate: Ptr<Isolate>, node: Ptr<HeapGraphNode>, contents: Ptr<i8>) -> bool {
    let mut i: i32 = 0;
    let count = node.get_children_count();
    while i < count {
        let prop = node.get_child(i);
        let dest_node = prop.get_to_node();
        if matches!(dest_node.get_type(), HeapGraphNodeType::String) {
            rt::object!(node_name = Utf8Value::construct(isolate, Local::from_local(dest_node.get_name())));
            if strcmp(contents.raw(), (*node_name).deref_mut().raw()) == 0 {
                return true;
            }
        }
        i += 1;
    }
    false
}

pub unsafe fn ensure_no_uninstrumented_internals(isolate: Ptr<Isolate>, node: Ptr<HeapGraphNode>) {
    for i in 0..20i32 {
        rt::local!(buffer, array<i8, 10>);
        let str_ = int_to_string_view(i, Vector::from_array(buffer));
        // GetProperty requires a null-terminated string.
        let internal = get_property(
            isolate,
            node,
            v8_profiler::HeapGraphEdgeType::Internal,
            rt::scoped(string::with_string_view(str_, rt::zeroed!(allocator<i8>))).0.c_str(),
        );
        check!(internal.is_null(), c"!internal");
    }
}

/// Check that snapshot has no unretained entries except root.
pub unsafe fn validate_snapshot(snapshot: Ptr<HeapSnapshot>, depth: i32) -> bool {
    let heap_snapshot = snapshot.cast::<heap_snapshot_generator::HeapSnapshot>();
    rt::object!(visited = HashMap::construct(DEFAULT_HASH_MAP_CAPACITY, rt::zeroed!(DefaultAllocationPolicy)));
    let edges = heap_snapshot.edges_mut();
    let mut i: usize = 0;
    while i < edges.size() {
        let entry = TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy::lookup_or_insert_void(
            &*visited,
            Ptr::to(&mut edges.index_mut::<21>(i).to().cast()),
            edges.index_mut::<21>(i).to().raw() as usize as u32,
        );
        let ref_count = entry.value.raw() as usize as u32;
        entry.m().value = Ptr::new(ref_count.wrapping_add(1) as usize as *mut rt::c_void);
        i += 1;
    }
    let mut unretained_entries_count: u32 = 0;
    let entries = heap_snapshot.entries_mut();
    let begin = entries.begin_mut::<12>();
    let end = entries.end_mut::<12>();
    while !deque::eq(begin, end) {
        let entry = begin.deref();
        let map_entry = TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy::lookup(
            &*visited,
            Ptr::to(&mut entry.cast()),
            entry.raw() as usize as u32,
        );
        if map_entry.is_null() && entry.id() != 1 {
            entry.print(c"entry with no retainer".p(), Ptr::new(rt::EMPTY.as_ptr()), depth, 0);
            unretained_entries_count = unretained_entries_count.wrapping_add(1);
        }
        begin.inc::<12>();
    }
    unretained_entries_count == 0
}

pub unsafe fn ends_with(a: Ptr<i8>, b: Ptr<i8>) -> bool {
    let length_a: usize = rt::strlen(a);
    let length_b: usize = rt::strlen(b);
    length_a >= length_b && strcmp(a.add(length_a).offset((length_b as isize).wrapping_neg()).raw(), b.raw()) == 0
}

pub unsafe fn test_heap_snapshot() {
    rt::object!(env2 = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env2.isolate()));
    let heap_profiler = env2.isolate().get_heap_profiler();
    compile_run_str(c"function A2() {}\nfunction B2(x) { return function() { return typeof x; }; }\nfunction C2(x) { this.x1 = x; this.x2 = x; this[1] = x; }\nvar a2 = new A2();\nvar b2_1 = new B2(a2), b2_2 = new B2(a2);\nvar c2 = new C2(a2);".p());
    let snapshot_env2 = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot_env2, 3), c"ValidateSnapshot(snapshot_env2)");
    let global_env2 = get_global_object(snapshot_env2, true);
    // Verify, that JS global object of env2 has '..2' properties.
    let a2_node = get_property(env2.isolate(), global_env2, v8_profiler::HeapGraphEdgeType::Property, c"a2".p());
    check_2!(a2_node, c"a2_node");
    check_2!(
        get_property(env2.isolate(), global_env2, v8_profiler::HeapGraphEdgeType::Property, c"b2_1".p()),
        c"GetProperty(env2.isolate(), global_env2, v8::HeapGraphEdge::kProperty, \"b2_1\")"
    );
    check_2!(
        get_property(env2.isolate(), global_env2, v8_profiler::HeapGraphEdgeType::Property, c"b2_2".p()),
        c"GetProperty(env2.isolate(), global_env2, v8::HeapGraphEdge::kProperty, \"b2_2\")"
    );
    check_2!(
        get_property(env2.isolate(), global_env2, v8_profiler::HeapGraphEdgeType::Property, c"c2".p()),
        c"GetProperty(env2.isolate(), global_env2, v8::HeapGraphEdge::kProperty, \"c2\")"
    );
    let det = NamedEntriesDetector::new();
    det.check_all_reachables(global_env2.cast());
    check!(det.has_a2, c"det.has_A2");
    check!(det.has_b2, c"det.has_B2");
    check!(det.has_c2, c"det.has_C2");
}

pub static REGISTER_TEST_HEAP_SNAPSHOT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot() {
    REGISTER_TEST_HEAP_SNAPSHOT.p().construct(
        Some(test_heap_snapshot),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"HeapSnapshot".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT.p());
}

pub unsafe fn test_heap_snapshot_locations() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let heap_profiler = env.isolate().get_heap_profiler();
    compile_run_str(c"function X(a) { return function() { return a; } }\nfunction* getid() { yield 1; }\nclass A {}\nvar x = X(1);\nvar g = getid();\nvar o = new A();".p());
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let x = get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Property, c"x".p());
    check_2!(x, c"x");
    let x_loc = get_location(snapshot, x);
    check_5!(x_loc, c"x_loc");
    check_eq!(0, x_loc.arrow_mut().line, c"0 == x_loc->line");
    check_eq!(31, x_loc.arrow_mut().col, c"31 == x_loc->col");
    let g = get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Property, c"g".p());
    check_2!(x, c"x");
    let g_loc = get_location(snapshot, g);
    check_5!(g_loc, c"g_loc");
    check_eq!(1, g_loc.arrow_mut().line, c"1 == g_loc->line");
    check_eq!(15, g_loc.arrow_mut().col, c"15 == g_loc->col");
    let o = get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Property, c"o".p());
    check_2!(x, c"x");
    let o_loc = get_location(snapshot, o);
    check_5!(o_loc, c"o_loc");
    check_eq!(2, o_loc.arrow_mut().line, c"2 == o_loc->line");
    check_eq!(0, o_loc.arrow_mut().col, c"0 == o_loc->col");
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_LOCATIONS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_locations() {
    REGISTER_TEST_HEAP_SNAPSHOT_LOCATIONS.p().construct(
        Some(test_heap_snapshot_locations),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"HeapSnapshotLocations".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_LOCATIONS.p());
}

pub unsafe fn test_heap_snapshot_object_sizes() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let heap_profiler = env.isolate().get_heap_profiler();
    //   -a-> X1 --a
    // x -b-> X2 <-|
    compile_run_str(c"function X(a, b) { this.a = a; this.b = b; }\nx = new X(new X(), new X());\ndummy = new X();\n(function() { x.a.a = x.b; })();".p());
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let x = get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Property, c"x".p());
    check_2!(x, c"x");
    let x1 = get_property(env.isolate(), x, v8_profiler::HeapGraphEdgeType::Property, c"a".p());
    check_2!(x1, c"x1");
    let x2 = get_property(env.isolate(), x, v8_profiler::HeapGraphEdgeType::Property, c"b".p());
    check_2!(x2, c"x2");
    // Test sizes.
    check_ne!(0, x.get_shallow_size() as i32, c"0 != static_cast<int>(x->GetShallowSize())");
    check_ne!(0, x1.get_shallow_size() as i32, c"0 != static_cast<int>(x1->GetShallowSize())");
    check_ne!(0, x2.get_shallow_size() as i32, c"0 != static_cast<int>(x2->GetShallowSize())");
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_OBJECT_SIZES: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_object_sizes() {
    REGISTER_TEST_HEAP_SNAPSHOT_OBJECT_SIZES.p().construct(
        Some(test_heap_snapshot_object_sizes),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"HeapSnapshotObjectSizes".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_OBJECT_SIZES.p());
}

pub unsafe fn test_bound_function_in_snapshot() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let heap_profiler = env.isolate().get_heap_profiler();
    compile_run_str(c"function myFunction(a, b) { this.a = a; this.b = b; }\nfunction AAAAA() {}\nboundFunction = myFunction.bind(new AAAAA(), 20, new Number(12)); \n".p());
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let f = get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Property, c"boundFunction".p());
    check_2!(f, c"f");
    check!(
        Ptr::to(&mut v8_str(c"native_bind".p()).equals(env.local(), Local::from_local(f.get_name()))).from_just_move(),
        c"v8_str(\"native_bind\")->Equals(env.local(), f->GetName()).FromJust()"
    );
    let bindings = get_property(env.isolate(), f, v8_profiler::HeapGraphEdgeType::Internal, c"bindings".p());
    check_2!(bindings, c"bindings");
    let _cmp = matches!(bindings.get_type(), HeapGraphNodeType::Array);
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphNode::kArray == bindings->GetType()");
    check_eq!(1, bindings.get_children_count(), c"1 == bindings->GetChildrenCount()");
    let bound_this = get_property(env.isolate(), f, v8_profiler::HeapGraphEdgeType::Internal, c"bound_this".p());
    check_2!(bound_this, c"bound_this");
    let _cmp = matches!(bound_this.get_type(), HeapGraphNodeType::Object);
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphNode::kObject == bound_this->GetType()");
    let bound_function =
        get_property(env.isolate(), f, v8_profiler::HeapGraphEdgeType::Internal, c"bound_function".p());
    check_2!(bound_function, c"bound_function");
    let _cmp = matches!(bound_function.get_type(), HeapGraphNodeType::Closure);
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphNode::kClosure == bound_function->GetType()");
    let bound_argument =
        get_property(env.isolate(), f, v8_profiler::HeapGraphEdgeType::Shortcut, c"bound_argument_1".p());
    check_2!(bound_argument, c"bound_argument");
    let _cmp = matches!(bound_argument.get_type(), HeapGraphNodeType::Object);
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphNode::kObject == bound_argument->GetType()");
}

pub static REGISTER_TEST_BOUND_FUNCTION_IN_SNAPSHOT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_bound_function_in_snapshot() {
    REGISTER_TEST_BOUND_FUNCTION_IN_SNAPSHOT.p().construct(
        Some(test_bound_function_in_snapshot),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"BoundFunctionInSnapshot".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_BOUND_FUNCTION_IN_SNAPSHOT.p());
}

pub unsafe fn test_heap_snapshot_entry_children() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let heap_profiler = env.isolate().get_heap_profiler();
    compile_run_str(c"function A() { }\na = new A;".p());
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let mut i: i32 = 0;
    let count = global.get_children_count();
    while i < count {
        let prop = global.get_child(i);
        check_eq!(global, prop.get_from_node(), c"global == prop->GetFromNode()");
        i += 1;
    }
    let a = get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Property, c"a".p());
    check_2!(a, c"a");
    let mut i: i32 = 0;
    let count = a.get_children_count();
    while i < count {
        let prop = a.get_child(i);
        check_eq!(a, prop.get_from_node(), c"a == prop->GetFromNode()");
        i += 1;
    }
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_ENTRY_CHILDREN: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_entry_children() {
    REGISTER_TEST_HEAP_SNAPSHOT_ENTRY_CHILDREN.p().construct(
        Some(test_heap_snapshot_entry_children),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"HeapSnapshotEntryChildren".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_ENTRY_CHILDREN.p());
}

pub unsafe fn test_heap_snapshot_code_objects() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let heap_profiler = env.isolate().get_heap_profiler();
    compile_run_str(c"function lazy(x) { return x - 1; }\nfunction compiled(x) { ()=>x; return x + 1; }\nvar anonymous = (function() { return function() { return 0; } })();\ncompiled(1)".p());
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let compiled = get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Property, c"compiled".p());
    check_2!(compiled, c"compiled");
    let _cmp = matches!(compiled.get_type(), HeapGraphNodeType::Closure);
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphNode::kClosure == compiled->GetType()");
    let lazy = get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Property, c"lazy".p());
    check_2!(lazy, c"lazy");
    let _cmp = matches!(lazy.get_type(), HeapGraphNodeType::Closure);
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphNode::kClosure == lazy->GetType()");
    let anonymous = get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Property, c"anonymous".p());
    check_2!(anonymous, c"anonymous");
    let _cmp = matches!(anonymous.get_type(), HeapGraphNodeType::Closure);
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphNode::kClosure == anonymous->GetType()");
    rt::object!(anonymous_name = Utf8Value::construct(env.isolate(), Local::from_local(anonymous.get_name())));
    check_eq!(
        0,
        strcmp(rt::EMPTY.as_ptr(), (*anonymous_name).deref_mut().raw()),
        c"0 == strcmp(\"\", *anonymous_name)"
    );
    // Find references to shared function info.
    let compiled_sfi = get_property(env.isolate(), compiled, v8_profiler::HeapGraphEdgeType::Internal, c"shared".p());
    check_2!(compiled_sfi, c"compiled_sfi");
    let lazy_sfi = get_property(env.isolate(), lazy, v8_profiler::HeapGraphEdgeType::Internal, c"shared".p());
    check_2!(lazy_sfi, c"lazy_sfi");
    // TODO(leszeks): Check that there's bytecode on the compiled function, but
    // not the lazy function.

    // Verify that non-compiled function doesn't contain references to "x"
    // literal, while compiled function does. The scope info is stored in
    // ScopeInfo objects attached to the SharedFunctionInfo.
    let mut compiled_references_x = false;
    let mut lazy_references_x = false;
    let mut i: i32 = 0;
    let count = compiled_sfi.get_children_count();
    while i < count {
        let prop = compiled_sfi.get_child(i);
        let node = prop.get_to_node();
        if matches!(node.get_type(), HeapGraphNodeType::Code)
            && strcmp(c"system / ScopeInfo".as_ptr(), get_name(node).raw()) == 0
        {
            if has_string(env.isolate(), node, c"x".p()) {
                compiled_references_x = true;
                break;
            }
        }
        i += 1;
    }
    let mut i: i32 = 0;
    let count = lazy_sfi.get_children_count();
    while i < count {
        let prop = lazy_sfi.get_child(i);
        let node = prop.get_to_node();
        if matches!(node.get_type(), HeapGraphNodeType::Code)
            && strcmp(c"system / ScopeInfo".as_ptr(), get_name(node).raw()) == 0
        {
            if has_string(env.isolate(), node, c"x".p()) {
                lazy_references_x = true;
                break;
            }
        }
        i += 1;
    }
    check!(compiled_references_x, c"compiled_references_x");
    if V8_FLAGS.lazy.to_value() {
        check!(!lazy_references_x, c"!lazy_references_x");
    }
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_CODE_OBJECTS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_code_objects() {
    REGISTER_TEST_HEAP_SNAPSHOT_CODE_OBJECTS.p().construct(
        Some(test_heap_snapshot_code_objects),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"HeapSnapshotCodeObjects".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_CODE_OBJECTS.p());
}

pub unsafe fn test_heap_snapshot_heap_numbers() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let heap_profiler = env.isolate().get_heap_profiler();
    compile_run_str(c"a = 1;    // a is Smi\nb = 2.5;  // b is HeapNumber".p());
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let a = get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Property, c"a".p());
    check_2!(a, c"a");
    check_eq!(1, a.get_children_count(), c"1 == a->GetChildrenCount()");
    rt::object!(
        value_a = Utf8Value::construct(CcTest::isolate(), Local::from_local(a.get_child(0).get_to_node().get_name()))
    );
    check_eq!(0, strcmp(c"1".as_ptr(), (*value_a).deref_mut().raw()), c"0 == strcmp(\"1\", *value_a)");
    let b = get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Property, c"b".p());
    check_2!(b, c"b");
    let _cmp = matches!(b.get_type(), HeapGraphNodeType::HeapNumber);
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphNode::kHeapNumber == b->GetType()");
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_HEAP_NUMBERS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_heap_numbers() {
    REGISTER_TEST_HEAP_SNAPSHOT_HEAP_NUMBERS.p().construct(
        Some(test_heap_snapshot_heap_numbers),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"HeapSnapshotHeapNumbers".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_HEAP_NUMBERS.p());
}

pub unsafe fn test_heap_snapshot_heap_numbers_capture_numeric_value() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let heap_profiler = env.isolate().get_heap_profiler();
    compile_run_str(c"a = 1;    // a is Smi\nb = 2.5;  // b is HeapNumber".p());
    let snapshot = heap_profiler.take_heap_snapshot_activity_control(Ptr::null(), Ptr::null(), true, true);
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let a = get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Property, c"a".p());
    check_2!(a, c"a");
    check_eq!(1, a.get_children_count(), c"1 == a->GetChildrenCount()");
    rt::object!(
        value_a = Utf8Value::construct(CcTest::isolate(), Local::from_local(a.get_child(0).get_to_node().get_name()))
    );
    check_eq!(0, strcmp(c"1".as_ptr(), (*value_a).deref_mut().raw()), c"0 == strcmp(\"1\", *value_a)");
    let b = get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Property, c"b".p());
    check_2!(b, c"b");
    check_eq!(2, b.get_children_count(), c"2 == b->GetChildrenCount()");
    rt::object!(
        value_b = Utf8Value::construct(CcTest::isolate(), Local::from_local(b.get_child(0).get_to_node().get_name()))
    );
    check_eq!(0, strcmp(c"2.5".as_ptr(), (*value_b).deref_mut().raw()), c"0 == strcmp(\"2.5\", *value_b)");
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_HEAP_NUMBERS_CAPTURE_NUMERIC_VALUE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_heap_numbers_capture_numeric_value() {
    REGISTER_TEST_HEAP_SNAPSHOT_HEAP_NUMBERS_CAPTURE_NUMERIC_VALUE.p().construct(
        Some(test_heap_snapshot_heap_numbers_capture_numeric_value),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"HeapSnapshotHeapNumbersCaptureNumericValue".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_HEAP_NUMBERS_CAPTURE_NUMERIC_VALUE.p());
}

pub unsafe fn test_heap_snapshot_heap_bigints() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let heap_profiler = env.isolate().get_heap_profiler();
    compile_run_str(c"a = 1n;b = Object(BigInt(2))".p());
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let a = get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Property, c"a".p());
    check_2!(a, c"a");
    let _cmp = matches!(a.get_type(), HeapGraphNodeType::BigInt);
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphNode::kBigInt == a->GetType()");
    let b = get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Property, c"b".p());
    check_2!(b, c"b");
    let _cmp = matches!(b.get_type(), HeapGraphNodeType::Object);
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphNode::kObject == b->GetType()");
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_HEAP_BIGINTS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_heap_bigints() {
    REGISTER_TEST_HEAP_SNAPSHOT_HEAP_BIGINTS.p().construct(
        Some(test_heap_snapshot_heap_bigints),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"HeapSnapshotHeapBigInts".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_HEAP_BIGINTS.p());
}

pub unsafe fn test_heap_snapshot_sliced_string() {
    if !FlagValues::STRING_SLICES.to_value() {
        return;
    }
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let heap_profiler = env.isolate().get_heap_profiler();
    compile_run_str(c"parent_string = \"123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.123456789.\";child_string = parent_string.slice(100);".p());
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let parent_string =
        get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Property, c"parent_string".p());
    check_2!(parent_string, c"parent_string");
    let child_string =
        get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Property, c"child_string".p());
    check_2!(child_string, c"child_string");
    let _cmp = matches!(child_string.get_type(), HeapGraphNodeType::SlicedString);
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphNode::kSlicedString == child_string->GetType()");
    let parent = get_property(env.isolate(), child_string, v8_profiler::HeapGraphEdgeType::Internal, c"parent".p());
    check_eq!(parent_string, parent, c"parent_string == parent");
    heap_profiler.delete_all_heap_snapshots();
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_SLICED_STRING: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_sliced_string() {
    REGISTER_TEST_HEAP_SNAPSHOT_SLICED_STRING.p().construct(
        Some(test_heap_snapshot_sliced_string),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"HeapSnapshotSlicedString".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_SLICED_STRING.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringResourceNotReportingSize {
    pub base: ExternalStringResource,
}

rt::derives!(StringResourceNotReportingSize, base: ExternalStringResource);

impl StringResourceNotReportingSize {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ExternalStringResource::new() };
        this.vptr = Ptr::new(rt::table!(STRING_RESOURCE_NOT_REPORTING_SIZE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { ExternalStringResource::destroy(self); }
}

pub static STRING_RESOURCE_NOT_REPORTING_SIZE_STRING: rt::Const<[u16; 35]> =
    rt::Const::new(rt::utf16("external string not reporting size"));

impl StringResourceNotReportingSize {
    #[inline]
    pub unsafe fn data(&self) -> Ptr<u16> { STRING_RESOURCE_NOT_REPORTING_SIZE_STRING.p().cast() }

    #[inline]
    pub unsafe fn length(&self) -> usize { CharTraitsU16::length(STRING_RESOURCE_NOT_REPORTING_SIZE_STRING.p().cast()) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringResourceNotReportingSizeVtable {
    pub destroy: unsafe fn(*mut StringResourceNotReportingSize),
    pub delete: unsafe fn(*mut StringResourceNotReportingSize),
    pub is_cacheable: unsafe fn(*const StringResourceNotReportingSize) -> bool,
    pub unaccount: unsafe fn(*mut StringResourceNotReportingSize, *mut Isolate),
    pub estimate_memory_usage: unsafe fn(*const StringResourceNotReportingSize) -> usize,
    pub estimate_shared_memory_usage: unsafe fn(*const StringResourceNotReportingSize, *mut SharedMemoryUsageRecorder),
    pub dispose: unsafe fn(*mut StringResourceNotReportingSize),
    pub lock: unsafe fn(*const StringResourceNotReportingSize),
    pub unlock: unsafe fn(*const StringResourceNotReportingSize),
    pub data: unsafe fn(*const StringResourceNotReportingSize) -> *const u16,
    pub length: unsafe fn(*const StringResourceNotReportingSize) -> usize,
}

pub static STRING_RESOURCE_NOT_REPORTING_SIZE_VTABLE: rt::Const<(rt::VTable<StringResourceNotReportingSizeVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: StringResourceNotReportingSizeVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            is_cacheable: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).is_cacheable() },
            unaccount: |p0, p1| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unaccount(Ptr::new(p1)) },
            estimate_memory_usage: |p0| unsafe {
                Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_memory_usage()
            },
            estimate_shared_memory_usage: |p0, p1| unsafe {
                Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_shared_memory_usage(Ptr::new(p1))
            },
            dispose: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).dispose() },
            lock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).lock() },
            unlock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unlock() },
            data: |p0| unsafe { (*p0).data().raw() as *const u16 },
            length: |p0| unsafe { (*p0).length() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringResourceReportingSize {
    pub base: ExternalOneByteStringResource,
}

rt::derives!(StringResourceReportingSize, base: ExternalOneByteStringResource);

impl StringResourceReportingSize {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ExternalOneByteStringResource::new() };
        this.vptr = Ptr::new(rt::table!(STRING_RESOURCE_REPORTING_SIZE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { ExternalOneByteStringResource::destroy(self); }
}

pub static STRING_RESOURCE_REPORTING_SIZE_STRING: rt::Const<[i8; 31]> =
    rt::Const::new(rt::chars(b"external string reporting size"));

impl StringResourceReportingSize {
    pub const MEMORY_USAGE: usize = 5;

    #[inline]
    pub unsafe fn data(&self) -> Ptr<i8> { STRING_RESOURCE_REPORTING_SIZE_STRING.p().cast() }

    #[inline]
    pub unsafe fn length(&self) -> usize { 30 }

    #[inline]
    pub unsafe fn estimate_memory_usage(&self) -> usize { Self::MEMORY_USAGE }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringResourceReportingSizeVtable {
    pub destroy: unsafe fn(*mut StringResourceReportingSize),
    pub delete: unsafe fn(*mut StringResourceReportingSize),
    pub is_cacheable: unsafe fn(*const StringResourceReportingSize) -> bool,
    pub unaccount: unsafe fn(*mut StringResourceReportingSize, *mut Isolate),
    pub estimate_memory_usage: unsafe fn(*const StringResourceReportingSize) -> usize,
    pub estimate_shared_memory_usage: unsafe fn(*const StringResourceReportingSize, *mut SharedMemoryUsageRecorder),
    pub dispose: unsafe fn(*mut StringResourceReportingSize),
    pub lock: unsafe fn(*const StringResourceReportingSize),
    pub unlock: unsafe fn(*const StringResourceReportingSize),
    pub data: unsafe fn(*const StringResourceReportingSize) -> *const i8,
    pub length: unsafe fn(*const StringResourceReportingSize) -> usize,
}

pub static STRING_RESOURCE_REPORTING_SIZE_VTABLE: rt::Const<(rt::VTable<StringResourceReportingSizeVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: StringResourceReportingSizeVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            is_cacheable: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).is_cacheable() },
            unaccount: |p0, p1| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unaccount(Ptr::new(p1)) },
            estimate_memory_usage: |p0| unsafe { (*p0).estimate_memory_usage() },
            estimate_shared_memory_usage: |p0, p1| unsafe {
                Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_shared_memory_usage(Ptr::new(p1))
            },
            dispose: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).dispose() },
            lock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).lock() },
            unlock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unlock() },
            data: |p0| unsafe { (*p0).data().raw() as *const i8 },
            length: |p0| unsafe { (*p0).length() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringResourceWithSecondaryStorage {
    pub base: ExternalOneByteStringResource,
    pub data: shared_ptr<string>,
    pub other_data: shared_ptr<usize>,
}

rt::derives!(StringResourceWithSecondaryStorage, base: ExternalOneByteStringResource);

impl StringResourceWithSecondaryStorage {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(STRING_RESOURCE_WITH_SECONDARY_STORAGE_VTABLE));
        self.other_data.destroy();
        self.data.destroy();
        ExternalOneByteStringResource::destroy(self);
    }

    #[inline]
    pub unsafe fn new(mut data: shared_ptr<string>, mut other_data: shared_ptr<usize>) -> Self {
        let _data = rt::guard(data.p());
        let _other_data = rt::guard(other_data.p());
        let mut this = Self {
            base: ExternalOneByteStringResource::new(),
            data: shared_ptr::new_move(data.p()),
            other_data: shared_ptr::new_move(other_data.p()),
        };
        this.vptr = Ptr::new(rt::table!(STRING_RESOURCE_WITH_SECONDARY_STORAGE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn data(&self) -> Ptr<i8> { self.data.c_str() }

    #[inline]
    pub unsafe fn length(&self) -> usize { self.data.size() }

    #[inline]
    pub unsafe fn estimate_memory_usage(&self) -> usize { size_of::<Self>() }

    #[inline]
    pub unsafe fn estimate_shared_memory_usage(&self, recorder: Ptr<SharedMemoryUsageRecorder>) {
        recorder
            .cast::<ExternalStringRecorder>()
            .record_shared_memory_usage(self.data.get().cast(), size_of::<string>().wrapping_add(self.length()));
        if !eq_value_ptrrtcvoid(self.other_data, Ptr::null()) {
            recorder
                .cast::<ExternalStringRecorder>()
                .record_shared_memory_usage(self.other_data.get().cast(), size_of::<usize>());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringResourceWithSecondaryStorageVtable {
    pub destroy: unsafe fn(*mut StringResourceWithSecondaryStorage),
    pub delete: unsafe fn(*mut StringResourceWithSecondaryStorage),
    pub is_cacheable: unsafe fn(*const StringResourceWithSecondaryStorage) -> bool,
    pub unaccount: unsafe fn(*mut StringResourceWithSecondaryStorage, *mut Isolate),
    pub estimate_memory_usage: unsafe fn(*const StringResourceWithSecondaryStorage) -> usize,
    pub estimate_shared_memory_usage:
        unsafe fn(*const StringResourceWithSecondaryStorage, *mut SharedMemoryUsageRecorder),
    pub dispose: unsafe fn(*mut StringResourceWithSecondaryStorage),
    pub lock: unsafe fn(*const StringResourceWithSecondaryStorage),
    pub unlock: unsafe fn(*const StringResourceWithSecondaryStorage),
    pub data: unsafe fn(*const StringResourceWithSecondaryStorage) -> *const i8,
    pub length: unsafe fn(*const StringResourceWithSecondaryStorage) -> usize,
}

pub static STRING_RESOURCE_WITH_SECONDARY_STORAGE_VTABLE: rt::Const<(
    rt::VTable<StringResourceWithSecondaryStorageVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StringResourceWithSecondaryStorageVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        is_cacheable: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).is_cacheable() },
        unaccount: |p0, p1| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unaccount(Ptr::new(p1)) },
        estimate_memory_usage: |p0| unsafe { (*p0).estimate_memory_usage() },
        estimate_shared_memory_usage: |p0, p1| unsafe { (*p0).estimate_shared_memory_usage(Ptr::new(p1)) },
        dispose: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).dispose() },
        lock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).lock() },
        unlock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unlock() },
        data: |p0| unsafe { (*p0).data().raw() as *const i8 },
        length: |p0| unsafe { (*p0).length() },
    },
},));

pub unsafe fn test_heap_snapshot_external_string() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let heap_profiler = isolate.get_heap_profiler();
    let mut f = Local::<Function>::cast(compile_run_str(c"(function (name, value) { globalThis[name] = value; })".p()));
    let f = f.p();
    let add_global = move |name: Local<String>, value: Local<Value>| {
        let mut args: [Local<Value>; 2] = [Local::<Value>::from_local(name), value];
        Ptr::to(&mut f.call(env.local(), Local::from_local_object(env.arrow().global()), 2, args.p().cast()))
            .to_local_checked();
    };
    add_global(
        v8_str(PROPERTY_NAME1.p().cast()),
        Local::<Value>::from_local(
            Ptr::to(&mut String::new_external_two_byte(
                isolate,
                rt::new_at(
                    rt::operator_new(size_of::<StringResourceNotReportingSize>())
                        .cast::<StringResourceNotReportingSize>(),
                    StringResourceNotReportingSize::new(),
                )
                .cast(),
            ))
            .to_local_checked(),
        ),
    );
    add_global(
        v8_str(PROPERTY_NAME2.p().cast()),
        Local::<Value>::from_local(
            Ptr::to(&mut String::new_external_one_byte(
                isolate,
                rt::new_at(
                    rt::operator_new(size_of::<StringResourceReportingSize>()).cast::<StringResourceReportingSize>(),
                    StringResourceReportingSize::new(),
                )
                .cast(),
            ))
            .to_local_checked(),
        ),
    );
    rt::scoped!(
        shared_ptr<string>,
        shared_content_1 =
            make_shared_with_arg::<string, Ptr<[i8; 16]>, Ptr<[i8; 16]>>(Ptr::new(rt::literal(b"a shared string\0")))
    );
    rt::scoped!(
        shared_ptr<string>,
        shared_content_2 = make_shared_with_arg::<string, Ptr<[i8; 22]>, Ptr<[i8; 22]>>(Ptr::new(rt::literal(
            b"another shared string\0"
        )))
    );
    rt::scoped!(shared_ptr<usize>, shared_number = make_shared::<usize>());
    add_global(
        v8_str(PROPERTY_NAME3.p().cast()),
        Local::<Value>::from_local(
            Ptr::to(&mut String::new_external_one_byte(
                isolate,
                rt::new_at(
                    rt::operator_new(size_of::<StringResourceWithSecondaryStorage>())
                        .cast::<StringResourceWithSecondaryStorage>(),
                    StringResourceWithSecondaryStorage::new(
                        shared_ptr::new_copy(shared_content_1),
                        shared_ptr::new_copy(shared_number),
                    ),
                )
                .cast(),
            ))
            .to_local_checked(),
        ),
    );
    add_global(
        v8_str(PROPERTY_NAME4.p().cast()),
        Local::<Value>::from_local(
            Ptr::to(&mut String::new_external_one_byte(
                isolate,
                rt::new_at(
                    rt::operator_new(size_of::<StringResourceWithSecondaryStorage>())
                        .cast::<StringResourceWithSecondaryStorage>(),
                    StringResourceWithSecondaryStorage::new(
                        shared_ptr::new_copy(shared_content_1),
                        shared_ptr::from_ptrrtcvoid(Ptr::null()),
                    ),
                )
                .cast(),
            ))
            .to_local_checked(),
        ),
    );
    add_global(
        v8_str(PROPERTY_NAME5.p().cast()),
        Local::<Value>::from_local(
            Ptr::to(&mut String::new_external_one_byte(
                isolate,
                rt::new_at(
                    rt::operator_new(size_of::<StringResourceWithSecondaryStorage>())
                        .cast::<StringResourceWithSecondaryStorage>(),
                    StringResourceWithSecondaryStorage::new(
                        shared_ptr::new_copy(shared_content_2),
                        shared_ptr::new_copy(shared_number),
                    ),
                )
                .cast(),
            ))
            .to_local_checked(),
        ),
    );
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let string_1 = get_property(isolate, global, v8_profiler::HeapGraphEdgeType::Property, PROPERTY_NAME1.p().cast());
    check_2!(string_1, c"string_1");
    check_eq!(get_size(string_1), size_of::<ExternalTwoByteString>().wrapping_add(2usize.wrapping_mul(34)), c"GetSize(string_1) == sizeof(i::ExternalTwoByteString) + 2 * strlen(StringResourceNotReportingSize::kNarrowString)");
    let string_2 = get_property(isolate, global, v8_profiler::HeapGraphEdgeType::Property, PROPERTY_NAME2.p().cast());
    check_2!(string_2, c"string_2");
    check_eq!(
        get_size(string_2),
        size_of::<ExternalOneByteString>() + StringResourceReportingSize::MEMORY_USAGE,
        c"GetSize(string_2) == sizeof(i::ExternalOneByteString) + StringResourceReportingSize::kMemoryUsage"
    );
    let string_3 = get_property(isolate, global, v8_profiler::HeapGraphEdgeType::Property, PROPERTY_NAME3.p().cast());
    check_2!(string_3, c"string_3");
    check_eq!(
        get_size(string_3),
        size_of::<ExternalOneByteString>() + size_of::<StringResourceWithSecondaryStorage>(),
        c"GetSize(string_3) == sizeof(i::ExternalOneByteString) + sizeof(StringResourceWithSecondaryStorage)"
    );
    let string_3_data =
        get_property(isolate, string_3, v8_profiler::HeapGraphEdgeType::Internal, c"1 / backing_store".p());
    check_2!(string_3_data, c"string_3_data");
    check_eq!(
        get_size(string_3_data),
        size_of::<string>().wrapping_add(shared_content_1.size()),
        c"GetSize(string_3_data) == sizeof(std::string) + shared_content_1->size()"
    );
    let string_3_other_data =
        get_property(isolate, string_3, v8_profiler::HeapGraphEdgeType::Internal, c"2 / backing_store".p());
    check_2!(string_3_other_data, c"string_3_other_data");
    check_eq!(get_size(string_3_other_data), size_of::<usize>(), c"GetSize(string_3_other_data) == sizeof(size_t)");
    let string_4 = get_property(isolate, global, v8_profiler::HeapGraphEdgeType::Property, PROPERTY_NAME4.p().cast());
    check_2!(string_4, c"string_4");
    check_eq!(
        get_size(string_4),
        size_of::<ExternalOneByteString>() + size_of::<StringResourceWithSecondaryStorage>(),
        c"GetSize(string_4) == sizeof(i::ExternalOneByteString) + sizeof(StringResourceWithSecondaryStorage)"
    );
    let string_4_data =
        get_property(isolate, string_4, v8_profiler::HeapGraphEdgeType::Internal, c"1 / backing_store".p());
    check_eq!(string_3_data, string_4_data, c"string_3_data == string_4_data");
    let string_4_other_data =
        get_property(isolate, string_4, v8_profiler::HeapGraphEdgeType::Internal, c"2 / backing_store".p());
    check_null!(string_4_other_data, c"(string_4_other_data) == nullptr");
    let string_5 = get_property(isolate, global, v8_profiler::HeapGraphEdgeType::Property, PROPERTY_NAME5.p().cast());
    check_2!(string_5, c"string_5");
    check_eq!(
        get_size(string_5),
        size_of::<ExternalOneByteString>() + size_of::<StringResourceWithSecondaryStorage>(),
        c"GetSize(string_5) == sizeof(i::ExternalOneByteString) + sizeof(StringResourceWithSecondaryStorage)"
    );
    let string_5_data =
        get_property(isolate, string_5, v8_profiler::HeapGraphEdgeType::Internal, c"1 / backing_store".p());
    check_2!(string_5_data, c"string_5_data");
    check_eq!(
        get_size(string_5_data),
        size_of::<string>().wrapping_add(shared_content_2.size()),
        c"GetSize(string_5_data) == sizeof(std::string) + shared_content_2->size()"
    );
    let string_5_other_data =
        get_property(isolate, string_5, v8_profiler::HeapGraphEdgeType::Internal, c"2 / backing_store".p());
    check_eq!(string_3_other_data, string_5_other_data, c"string_3_other_data == string_5_other_data");
    heap_profiler.delete_all_heap_snapshots();
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_EXTERNAL_STRING: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_external_string() {
    REGISTER_TEST_HEAP_SNAPSHOT_EXTERNAL_STRING.p().construct(
        Some(test_heap_snapshot_external_string),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"HeapSnapshotExternalString".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_EXTERNAL_STRING.p());
}

pub static PROPERTY_NAME1: rt::Const<[i8; 22]> = rt::Const::new(rt::chars(b"first external string"));

pub static PROPERTY_NAME2: rt::Const<[i8; 23]> = rt::Const::new(rt::chars(b"second external string"));

pub static PROPERTY_NAME3: rt::Const<[i8; 22]> = rt::Const::new(rt::chars(b"third external string"));

pub static PROPERTY_NAME4: rt::Const<[i8; 23]> = rt::Const::new(rt::chars(b"fourth external string"));

pub static PROPERTY_NAME5: rt::Const<[i8; 22]> = rt::Const::new(rt::chars(b"fifth external string"));

/// TODO(https://crbug.com/333672197): remove.
pub unsafe fn get_hidden_prototype(isolate: Ptr<Isolate>, global_proxy: Local<Object>) -> Local<Object> {
    let i_isolate = isolate.cast::<isolate::Isolate>();
    // DCHECK(is_js_global_proxy(*v8::Utils::open_handle(*global_proxy)));
    let i_global_proxy =
        <DirectHandle<JSGlobalProxy>>::from_handle(cast::<JSGlobalProxy, JSReceiver, _, Handle_2<JSGlobalProxy>>(
            Utils::open_handle_object(global_proxy.deref()),
        ));
    // DCHECK(!i_global_proxy->is_detached());
    let global = <DirectHandle<JSObject>>::with_object(
        cast::<JSObject, JSPrototype, _, Tagged<JSObject>>(i_global_proxy.map().prototype()),
        i_isolate,
    );
    Utils::to_local_js_object(global)
}

pub unsafe fn test_heap_snapshot_cons_string() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let global_template = ObjectTemplate::make(isolate, Local::new());
    global_template.set_internal_field_count(1);
    rt::object!(env = LocalContext::construct(Ptr::null(), global_template, Local::new()));
    let global_proxy = env.arrow().global();
    check_eq!(1, global_proxy.internal_field_count(), c"1 == global_proxy->InternalFieldCount()");
    let global = get_hidden_prototype(isolate, global_proxy);
    check_eq!(1, global.internal_field_count(), c"1 == global->InternalFieldCount()");
    let factory = CcTest::i_isolate().factory();
    let first =
        factory.new_string_from_static_chars::<11>(Ptr::new(rt::literal(b"0123456789\0")), AllocationType::Young);
    let second =
        factory.new_string_from_static_chars::<11>(Ptr::new(rt::literal(b"0123456789\0")), AllocationType::Young);
    let cons_string = <DirectHandle<crate::src::objects::string::String>>::from_handle(
        factory.new_cons_string_left_handle(first, second, AllocationType::Young).to_handle_checked(),
    );
    global_proxy.set_internal_field(0, Local::from_local(to_api_handle(DirectHandle::from_direct_handle(cons_string))));
    global.set_internal_field(0, Local::from_local(to_api_handle(DirectHandle::from_direct_handle(cons_string))));
    let heap_profiler = isolate.get_heap_profiler();
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global_node = get_global_object(snapshot, true);
    let string_node = get_property(isolate, global_node, v8_profiler::HeapGraphEdgeType::Internal, c"0".p());
    check_2!(string_node, c"string_node");
    let _cmp = matches!(string_node.get_type(), HeapGraphNodeType::ConsString);
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphNode::kConsString == string_node->GetType()");
    let first_node = get_property(isolate, string_node, v8_profiler::HeapGraphEdgeType::Internal, c"first".p());
    let _cmp = matches!(first_node.get_type(), HeapGraphNodeType::String);
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphNode::kString == first_node->GetType()");
    let second_node = get_property(isolate, string_node, v8_profiler::HeapGraphEdgeType::Internal, c"second".p());
    let _cmp = matches!(second_node.get_type(), HeapGraphNodeType::String);
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphNode::kString == second_node->GetType()");
    heap_profiler.delete_all_heap_snapshots();
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_CONS_STRING: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_cons_string() {
    REGISTER_TEST_HEAP_SNAPSHOT_CONS_STRING.p().construct(
        Some(test_heap_snapshot_cons_string),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"HeapSnapshotConsString".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_CONS_STRING.p());
}

pub unsafe fn test_heap_snapshot_symbol() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let heap_profiler = env.isolate().get_heap_profiler();
    compile_run_str(c"a = Symbol('mySymbol');\n".p());
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let a = get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Property, c"a".p());
    check_2!(a, c"a");
    let _cmp = matches!(a.get_type(), HeapGraphNodeType::Symbol);
    rt::check!(_cmp, v8_fatal, c"a->GetType() == v8::HeapGraphNode::kSymbol");
    check!(
        Ptr::to(&mut v8_str(c"symbol".p()).equals(env.local(), Local::from_local(a.get_name()))).from_just_move(),
        c"v8_str(\"symbol\")->Equals(env.local(), a->GetName()).FromJust()"
    );
    let name = get_property(env.isolate(), a, v8_profiler::HeapGraphEdgeType::Internal, c"name".p());
    check_2!(name, c"name");
    check!(
        Ptr::to(&mut v8_str(c"mySymbol".p()).equals(env.local(), Local::from_local(name.get_name()))).from_just_move(),
        c"v8_str(\"mySymbol\")->Equals(env.local(), name->GetName()).FromJust()"
    );
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_SYMBOL: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_symbol() {
    REGISTER_TEST_HEAP_SNAPSHOT_SYMBOL.p().construct(
        Some(test_heap_snapshot_symbol),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"HeapSnapshotSymbol".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_SYMBOL.p());
}

pub unsafe fn test_heap_snapshot_weak_collection() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let heap_profiler = env.isolate().get_heap_profiler();
    compile_run_str(c"k = {}; v = {}; s = 'str';\nws = new WeakSet(); ws.add(k); ws.add(v); ws[s] = s;\nwm = new WeakMap(); wm.set(k, v); wm[s] = s;\n".p());
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let k = get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Property, c"k".p());
    check_2!(k, c"k");
    let v = get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Property, c"v".p());
    check_2!(v, c"v");
    let s = get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Property, c"s".p());
    check_2!(s, c"s");
    let ws = get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Property, c"ws".p());
    check_2!(ws, c"ws");
    let _cmp = matches!(ws.get_type(), HeapGraphNodeType::Object);
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphNode::kObject == ws->GetType()");
    check!(
        Ptr::to(&mut v8_str(c"WeakSet".p()).equals(env.local(), Local::from_local(ws.get_name()))).from_just_move(),
        c"v8_str(\"WeakSet\")->Equals(env.local(), ws->GetName()).FromJust()"
    );
    let ws_table = get_property(env.isolate(), ws, v8_profiler::HeapGraphEdgeType::Internal, c"table".p());
    let _cmp = matches!(ws_table.get_type(), HeapGraphNodeType::Array);
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphNode::kArray == ws_table->GetType()");
    check_eq!(3, ws_table.get_children_count(), c"3 == ws_table->GetChildrenCount()");
    // Verify that WeakSet table has NO edges to k and v.
    let mut i: i32 = 0;
    let count = ws_table.get_children_count();
    while i < count {
        let prop = ws_table.get_child(i);
        check_ne!(k.get_id(), prop.get_to_node().get_id(), c"k->GetId() != prop->GetToNode()->GetId()");
        i += 1;
    }
    let edge_k = find_ephemeron_edge(env.isolate(), ws_table, k);
    let edge_v = find_ephemeron_edge(env.isolate(), ws_table, v);
    check_not_null!(edge_k, c"(edge_k) != nullptr");
    check_not_null!(edge_v, c"(edge_v) != nullptr");
    check_eq!(
        edge_k.get_to_node().get_id(),
        edge_v.get_to_node().get_id(),
        c"edge_k->GetToNode()->GetId() == edge_v->GetToNode()->GetId()"
    );
    let ws_s = get_property(env.isolate(), ws, v8_profiler::HeapGraphEdgeType::Property, c"str".p());
    check_2!(ws_s, c"ws_s");
    check_eq!(s.get_id(), ws_s.get_id(), c"s->GetId() == ws_s->GetId()");
    let wm = get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Property, c"wm".p());
    check_2!(wm, c"wm");
    let _cmp = matches!(wm.get_type(), HeapGraphNodeType::Object);
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphNode::kObject == wm->GetType()");
    check!(
        Ptr::to(&mut v8_str(c"WeakMap".p()).equals(env.local(), Local::from_local(wm.get_name()))).from_just_move(),
        c"v8_str(\"WeakMap\")->Equals(env.local(), wm->GetName()).FromJust()"
    );
    let wm_table = get_property(env.isolate(), wm, v8_profiler::HeapGraphEdgeType::Internal, c"table".p());
    let _cmp = matches!(wm_table.get_type(), HeapGraphNodeType::Array);
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphNode::kArray == wm_table->GetType()");
    check_gt!(wm_table.get_children_count(), 0, c"wm_table->GetChildrenCount() > 0");
    let mut wm_ephemeron_edges_to_v: i32 = 0;
    let mut i: i32 = 0;
    let count = wm_table.get_children_count();
    while i < count {
        let prop = wm_table.get_child(i);
        // Verify NO edge to k.
        check_ne!(k.get_id(), prop.get_to_node().get_id(), c"k->GetId() != prop->GetToNode()->GetId()");
        if prop.get_to_node().get_id() == v.get_id() {
            let _cmp = matches!(prop.get_type(), v8_profiler::HeapGraphEdgeType::Internal);
            rt::check!(_cmp, v8_fatal, c"v8::HeapGraphEdge::kInternal == prop->GetType()");
            rt::object!(prop_name = Utf8Value::construct(env.isolate(), prop.get_name()));
            check_not_null!(
                strstr((*prop_name).deref_mut(), c"pair in WeakMap".p()),
                c"(strstr(*prop_name, \"pair in WeakMap\")) != nullptr"
            );
            wm_ephemeron_edges_to_v = wm_ephemeron_edges_to_v.wrapping_add(1);
        }
        i += 1;
    }
    check_eq!(1, wm_ephemeron_edges_to_v, c"1 == wm_ephemeron_edges_to_v");
    // Verify that k has an ephemeron edge to v.
    let mut k_ephemeron_edges_to_v: i32 = 0;
    let mut i: i32 = 0;
    let count = k.get_children_count();
    while i < count {
        let prop = k.get_child(i);
        if prop.get_to_node().get_id() == v.get_id() {
            let _cmp = matches!(prop.get_type(), v8_profiler::HeapGraphEdgeType::Internal);
            rt::check!(_cmp, v8_fatal, c"v8::HeapGraphEdge::kInternal == prop->GetType()");
            rt::object!(prop_name = Utf8Value::construct(env.isolate(), prop.get_name()));
            check_not_null!(
                strstr((*prop_name).deref_mut(), c"pair in WeakMap".p()),
                c"(strstr(*prop_name, \"pair in WeakMap\")) != nullptr"
            );
            k_ephemeron_edges_to_v = k_ephemeron_edges_to_v.wrapping_add(1);
        }
        i += 1;
    }
    check_eq!(1, k_ephemeron_edges_to_v, c"1 == k_ephemeron_edges_to_v");
    let wm_s = get_property(env.isolate(), wm, v8_profiler::HeapGraphEdgeType::Property, c"str".p());
    check_2!(wm_s, c"wm_s");
    check_eq!(s.get_id(), wm_s.get_id(), c"s->GetId() == wm_s->GetId()");
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_WEAK_COLLECTION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_weak_collection() {
    REGISTER_TEST_HEAP_SNAPSHOT_WEAK_COLLECTION.p().construct(
        Some(test_heap_snapshot_weak_collection),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"HeapSnapshotWeakCollection".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_WEAK_COLLECTION.p());
}

pub unsafe fn test_heap_snapshot_collection() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let heap_profiler = env.isolate().get_heap_profiler();
    compile_run_str(c"k = {}; v = {}; s = 'str';\nset = new Set(); set.add(k); set.add(v); set[s] = s;\nmap = new Map(); map.set(k, v); map[s] = s;\n".p());
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let k = get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Property, c"k".p());
    check_2!(k, c"k");
    let v = get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Property, c"v".p());
    check_2!(v, c"v");
    let s = get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Property, c"s".p());
    check_2!(s, c"s");
    let set = get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Property, c"set".p());
    check_2!(set, c"set");
    let _cmp = matches!(set.get_type(), HeapGraphNodeType::Object);
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphNode::kObject == set->GetType()");
    check!(
        Ptr::to(&mut v8_str(c"Set".p()).equals(env.local(), Local::from_local(set.get_name()))).from_just_move(),
        c"v8_str(\"Set\")->Equals(env.local(), set->GetName()).FromJust()"
    );
    let set_table = get_property(env.isolate(), set, v8_profiler::HeapGraphEdgeType::Internal, c"table".p());
    let _cmp = matches!(set_table.get_type(), HeapGraphNodeType::Array);
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphNode::kArray == set_table->GetType()");
    check_gt!(set_table.get_children_count(), 0, c"set_table->GetChildrenCount() > 0");
    let mut entries: i32 = 0;
    let mut i: i32 = 0;
    let count = set_table.get_children_count();
    while i < count {
        let prop = set_table.get_child(i);
        let to_node_id = prop.get_to_node().get_id();
        if to_node_id == k.get_id() || to_node_id == v.get_id() {
            entries = entries.wrapping_add(1);
        }
        i += 1;
    }
    check_eq!(2, entries, c"2 == entries");
    let set_s = get_property(env.isolate(), set, v8_profiler::HeapGraphEdgeType::Property, c"str".p());
    check_2!(set_s, c"set_s");
    check_eq!(s.get_id(), set_s.get_id(), c"s->GetId() == set_s->GetId()");
    let map = get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Property, c"map".p());
    check_2!(map, c"map");
    let _cmp = matches!(map.get_type(), HeapGraphNodeType::Object);
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphNode::kObject == map->GetType()");
    check!(
        Ptr::to(&mut v8_str(c"Map".p()).equals(env.local(), Local::from_local(map.get_name()))).from_just_move(),
        c"v8_str(\"Map\")->Equals(env.local(), map->GetName()).FromJust()"
    );
    let map_table = get_property(env.isolate(), map, v8_profiler::HeapGraphEdgeType::Internal, c"table".p());
    let _cmp = matches!(map_table.get_type(), HeapGraphNodeType::Array);
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphNode::kArray == map_table->GetType()");
    check_gt!(map_table.get_children_count(), 0, c"map_table->GetChildrenCount() > 0");
    entries = 0;
    let mut i: i32 = 0;
    let count = map_table.get_children_count();
    while i < count {
        let prop = map_table.get_child(i);
        let to_node_id = prop.get_to_node().get_id();
        if to_node_id == k.get_id() || to_node_id == v.get_id() {
            entries = entries.wrapping_add(1);
        }
        i += 1;
    }
    check_eq!(2, entries, c"2 == entries");
    let map_s = get_property(env.isolate(), map, v8_profiler::HeapGraphEdgeType::Property, c"str".p());
    check_2!(map_s, c"map_s");
    check_eq!(s.get_id(), map_s.get_id(), c"s->GetId() == map_s->GetId()");
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_COLLECTION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_collection() {
    REGISTER_TEST_HEAP_SNAPSHOT_COLLECTION.p().construct(
        Some(test_heap_snapshot_collection),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"HeapSnapshotCollection".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_COLLECTION.p());
}

pub static DEFERRED_MODULE_DEPENDENCY: rt::Global<Global<Module>> = rt::Global::zeroed();

pub unsafe fn start_deferred_module_dependency() {
    rt::at_exit!(DEFERRED_MODULE_DEPENDENCY.p());
}

pub unsafe fn deferred_module_resolve_callback(
    context: Local<Context>,
    specifier: Local<String>,
    import_attributes: Local<FixedArray>,
    referrer: Local<Module>,
) -> MaybeLocal<Module> {
    MaybeLocal::from_local(DEFERRED_MODULE_DEPENDENCY.p().get(CcTest::isolate()))
}

pub unsafe fn deferred_module_resolve_callback_plain(p0: usize, p1: usize, p2: usize, p3: usize) -> MaybeLocal<Module> {
    deferred_module_resolve_callback(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
}

pub unsafe fn compile_module_for_snapshot(isolate: Ptr<Isolate>, name: Ptr<i8>, source: Ptr<i8>) -> Local<Module> {
    rt::local!(
        origin = ScriptOrigin::construct(
            Local::from_local(v8_str(name)),
            0,
            0,
            false,
            -1,
            Local::new(),
            false,
            false,
            true,
            Local::new()
        )
    );
    rt::scoped!(
        ScriptCompilerSource,
        compiler_source = ScriptCompilerSource::with_origin(v8_str(source), origin, Ptr::null(), Ptr::null())
    );
    Ptr::to(&mut ScriptCompiler::compile_module(
        isolate,
        compiler_source.p(),
        ScriptCompiler::NO_COMPILE_OPTIONS,
        NoCacheReason::NoCacheNoReason,
    ))
    .to_local_checked()
}

/// Evaluates a module whose imports all resolve to deferred_module_dependency.
pub unsafe fn evaluate_module_for_snapshot(context: Local<Context>, name: Ptr<i8>, source: Ptr<i8>) {
    let module = compile_module_for_snapshot(CcTest::isolate(), name, source);
    check!(
        module.instantiate_module_2(context, Some(deferred_module_resolve_callback_plain), None).to_checked(),
        c"module->InstantiateModule(context, DeferredModuleResolveCallback) .ToChecked()"
    );
    Ptr::to(&mut module.evaluate(context)).to_local_checked();
}

/// Returns whether |to| can be reached from |from| by following at most |depth|
/// edges.
pub unsafe fn is_reachable(from: Ptr<HeapGraphNode>, to: Ptr<HeapGraphNode>, depth: i32) -> bool {
    if from.get_id() == to.get_id() {
        return true;
    }
    if depth == 0 {
        return false;
    }
    let mut i: i32 = 0;
    let count = from.get_children_count();
    while i < count {
        if is_reachable(from.get_child(i).get_to_node(), to, depth.wrapping_sub(1)) {
            return true;
        }
        i += 1;
    }
    false
}

/// A deferred module namespace must reference its module in heap snapshots,
/// and the module must reference both its namespaces and, once evaluated, its
/// exports. Taking a snapshot must not evaluate the deferred module.
pub unsafe fn test_heap_snapshot_deferred_module_namespace() {
    V8_FLAGS.js_defer_import_eval.set(true);
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = env.local();
    let heap_profiler = isolate.get_heap_profiler();
    DEFERRED_MODULE_DEPENDENCY.p().reset_with_isolate(
        isolate,
        Ptr::to(&mut compile_module_for_snapshot(
            isolate,
            c"dependency".p(),
            c"globalThis.evaluated = true;\nexport const foo = {};\nglobalThis.foo = foo;".p(),
        )),
    );
    evaluate_module_for_snapshot(
        context,
        c"deferred-importer".p(),
        c"import defer * as ns from 'dependency';\nglobalThis.ns = ns;".p(),
    );
    let mut snapshot: Ptr<HeapSnapshot> = {
        // Evaluating the deferred module while taking the snapshot would be fatal.
        rt::object!(no_js = DisallowJavascriptExecutionScope::construct(isolate, OnFailure::CRASH_ON_FAILURE));
        heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()))
    };
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    check!(
        Ptr::to(&mut env.arrow().global().get(context, Local::from_local(v8_str(c"evaluated".p()))))
            .to_local_checked()
            .is_undefined(),
        c"env->Global() ->Get(context, v8_str(\"evaluated\")) .ToLocalChecked() ->IsUndefined()"
    );
    let mut global = get_global_object(snapshot, true);
    let mut ns = get_property(isolate, global, v8_profiler::HeapGraphEdgeType::Property, c"ns".p());
    check_not_null!(ns, c"(ns) != nullptr");
    let _cmp = matches!(ns.get_type(), HeapGraphNodeType::Object);
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphNode::kObject == ns->GetType()");
    let _cmp = cmp_eq_impl_string_view(string_view::of(c"Deferred Module"), string_view::from_value(get_name(ns)));
    rt::check!(_cmp, v8_fatal, c"std::string_view{\"Deferred Module\"} == std::string_view{GetName(ns)}");
    let mut module = get_child_by_name(ns, c"system / SourceTextModule".p());
    check_not_null!(module, c"(module) != nullptr");
    // The module holds the namespace through a Cell.
    check!(is_reachable(module, ns, 2), c"IsReachable(module, ns, 2)");
    // Evaluate the module, and import it eagerly as well.
    compile_run_str(c"ns.foo".p());
    evaluate_module_for_snapshot(
        context,
        c"eager-importer".p(),
        c"import * as eager from 'dependency';\nglobalThis.eager = eager;".p(),
    );
    check!(
        Ptr::to(&mut env.arrow().global().get(context, Local::from_local(v8_str(c"evaluated".p()))))
            .to_local_checked()
            .is_true(),
        c"env->Global() ->Get(context, v8_str(\"evaluated\")) .ToLocalChecked() ->IsTrue()"
    );
    snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    global = get_global_object(snapshot, true);
    ns = get_property(isolate, global, v8_profiler::HeapGraphEdgeType::Property, c"ns".p());
    check_not_null!(ns, c"(ns) != nullptr");
    let _cmp = cmp_eq_impl_string_view(string_view::of(c"Deferred Module"), string_view::from_value(get_name(ns)));
    rt::check!(_cmp, v8_fatal, c"std::string_view{\"Deferred Module\"} == std::string_view{GetName(ns)}");
    let eager = get_property(isolate, global, v8_profiler::HeapGraphEdgeType::Property, c"eager".p());
    check_not_null!(eager, c"(eager) != nullptr");
    let _cmp = matches!(eager.get_type(), HeapGraphNodeType::Object);
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphNode::kObject == eager->GetType()");
    let _cmp = cmp_eq_impl_string_view(string_view::of(c"Module"), string_view::from_value(get_name(eager)));
    rt::check!(_cmp, v8_fatal, c"std::string_view{\"Module\"} == std::string_view{GetName(eager)}");
    check_ne!(ns.get_id(), eager.get_id(), c"ns->GetId() != eager->GetId()");
    // Both namespaces reference the same module, which references both of them.
    module = get_child_by_name(ns, c"system / SourceTextModule".p());
    check_not_null!(module, c"(module) != nullptr");
    let eager_module = get_child_by_name(eager, c"system / SourceTextModule".p());
    check_not_null!(eager_module, c"(eager_module) != nullptr");
    check_eq!(module.get_id(), eager_module.get_id(), c"module->GetId() == eager_module->GetId()");
    check!(is_reachable(module, ns, 2), c"IsReachable(module, ns, 2)");
    check!(is_reachable(module, eager, 2), c"IsReachable(module, eager, 2)");
    // The module references the value of its export through the export's Cell.
    let foo = get_property(isolate, global, v8_profiler::HeapGraphEdgeType::Property, c"foo".p());
    check_not_null!(foo, c"(foo) != nullptr");
    check!(is_reachable(module, foo, 3), c"IsReachable(module, foo, 3)");
    DEFERRED_MODULE_DEPENDENCY.p().reset();
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_DEFERRED_MODULE_NAMESPACE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_deferred_module_namespace() {
    REGISTER_TEST_HEAP_SNAPSHOT_DEFERRED_MODULE_NAMESPACE.p().construct(
        Some(test_heap_snapshot_deferred_module_namespace),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"HeapSnapshotDeferredModuleNamespace".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_DEFERRED_MODULE_NAMESPACE.p());
}

pub unsafe fn test_heap_snapshot_map() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let heap_profiler = env.isolate().get_heap_profiler();
    compile_run_str(c"function Z() { this.foo = {}; this.bar = 0; }\nz = new Z();\n".p());
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let z = get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Property, c"z".p());
    check_2!(z, c"z");
    let map = get_property(env.isolate(), z, v8_profiler::HeapGraphEdgeType::Internal, c"map".p());
    check_2!(map, c"map");
    check_2!(
        get_property(env.isolate(), map, v8_profiler::HeapGraphEdgeType::Internal, c"map".p()),
        c"GetProperty(env.isolate(), map, v8::HeapGraphEdge::kInternal, \"map\")"
    );
    check_2!(
        get_property(env.isolate(), map, v8_profiler::HeapGraphEdgeType::Internal, c"prototype".p()),
        c"GetProperty(env.isolate(), map, v8::HeapGraphEdge::kInternal, \"prototype\")"
    );
    let parent_map = get_property(env.isolate(), map, v8_profiler::HeapGraphEdgeType::Internal, c"back_pointer".p());
    check_2!(parent_map, c"parent_map");
    check_2!(
        get_property(env.isolate(), map, v8_profiler::HeapGraphEdgeType::Internal, c"back_pointer".p()),
        c"GetProperty(env.isolate(), map, v8::HeapGraphEdge::kInternal, \"back_pointer\")"
    );
    check_2!(
        get_property(env.isolate(), map, v8_profiler::HeapGraphEdgeType::Internal, c"descriptors".p()),
        c"GetProperty(env.isolate(), map, v8::HeapGraphEdge::kInternal, \"descriptors\")"
    );
    check_2!(
        get_property(env.isolate(), parent_map, v8_profiler::HeapGraphEdgeType::Weak, c"transition".p()),
        c"GetProperty(env.isolate(), parent_map, v8::HeapGraphEdge::kWeak, \"transition\")"
    );
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_MAP: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_map() {
    REGISTER_TEST_HEAP_SNAPSHOT_MAP.p().construct(
        Some(test_heap_snapshot_map),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"HeapSnapshotMap".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_MAP.p());
}

pub unsafe fn test_heap_snapshot_internal_references() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let global_template = ObjectTemplate::make(isolate, Local::new());
    global_template.set_internal_field_count(2);
    rt::object!(env = LocalContext::construct(Ptr::null(), global_template, Local::new()));
    let global_proxy = env.arrow().global();
    let global = get_hidden_prototype(isolate, global_proxy);
    check_eq!(2, global.internal_field_count(), c"2 == global->InternalFieldCount()");
    let obj = Object::make(isolate);
    global.set_internal_field(0, Local::from_local_number(v8_num(17.0)));
    global.set_internal_field(1, Local::from_local_object(obj));
    let heap_profiler = isolate.get_heap_profiler();
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global_node = get_global_object(snapshot, true);
    // The first reference will not present, because it's a Smi.
    check!(
        get_property(env.isolate(), global_node, v8_profiler::HeapGraphEdgeType::Internal, c"0".p()).is_null(),
        c"!GetProperty(env.isolate(), global_node, v8::HeapGraphEdge::kInternal, \"0\")"
    );
    // The second reference is to an object.
    check_2!(
        get_property(env.isolate(), global_node, v8_profiler::HeapGraphEdgeType::Internal, c"1".p()),
        c"GetProperty(env.isolate(), global_node, v8::HeapGraphEdge::kInternal, \"1\")"
    );
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_INTERNAL_REFERENCES: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_internal_references() {
    REGISTER_TEST_HEAP_SNAPSHOT_INTERNAL_REFERENCES.p().construct(
        Some(test_heap_snapshot_internal_references),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"HeapSnapshotInternalReferences".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_INTERNAL_REFERENCES.p());
}

pub unsafe fn test_heap_snapshot_ephemeron() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let heap_profiler = env.isolate().get_heap_profiler();
    compile_run_str(c"class KeyClass{};\nclass ValueClass{};\nvar wm = new WeakMap();\nfunction foo(key) { wm.set(key, new ValueClass()); }\nvar key = new KeyClass();\nfoo(key);".p());
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let key = get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Property, c"key".p());
    check_2!(key, c"key");
    let weakmap = get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Property, c"wm".p());
    check_2!(weakmap, c"weakmap");
    let weakmap_table = get_property(env.isolate(), weakmap, v8_profiler::HeapGraphEdgeType::Internal, c"table".p());
    {
        rt::check!(!weakmap_table.is_null(), v8_fatal, c"weakmap_table");
    }
    let mut success = false;
    let mut i: i32 = 0;
    let count = key.get_children_count();
    while i < count {
        let edge = key.get_child(i);
        let child = edge.get_to_node();
        if strcmp(c"ValueClass".as_ptr(), get_name(child).raw()) == 0 {
            rt::object!(edge_name = Utf8Value::construct(CcTest::isolate(), edge.get_name()));
            rt::object!(end_of_label = stringstream::construct());
            print_str(
                print_str(
                    print_str(
                        print_str(
                            end_of_label.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                            c"/ part of key (KeyClass @".p(),
                        )
                        .shl_u32(key.get_id()),
                        c") -> value (ValueClass @".p(),
                    )
                    .shl_u32(child.get_id()),
                    c") pair in WeakMap (table @".p(),
                )
                .shl_u32(weakmap_table.get_id()),
                c")".p(),
            );
            rt::check!(
                !{
                    let a = (*edge_name).deref_mut();
                    rt::temp!(t, string);
                    end_of_label.str(t.p());
                    !ends_with(a, t.live().c_str())
                },
                v8_fatal,
                c"EndsWith(*edge_name, end_of_label.str().c_str())"
            );
            success = true;
            break;
        }
        i += 1;
    }
    check!(success, c"success");
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_EPHEMERON: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_ephemeron() {
    REGISTER_TEST_HEAP_SNAPSHOT_EPHEMERON.p().construct(
        Some(test_heap_snapshot_ephemeron),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"HeapSnapshotEphemeron".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_EPHEMERON.p());
}

pub unsafe fn test_heap_snapshot_address_reuse() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let heap_profiler = env.isolate().get_heap_profiler();
    compile_run_str(c"function A() {}\nvar a = [];\nfor (var i = 0; i < 10000; ++i)\n  a[i] = new A();\n".p());
    let snapshot1 = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot1, 3), c"ValidateSnapshot(snapshot1)");
    let max_id1 = snapshot1.get_max_snapshot_js_object_id();
    compile_run_str(c"for (var i = 0; i < 10000; ++i)\n  a[i] = new A();\n".p());
    invoke_major_gc(CcTest::heap());
    let snapshot2 = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot2, 3), c"ValidateSnapshot(snapshot2)");
    let global2 = get_global_object(snapshot2, true);
    let array_node = get_property(env.isolate(), global2, v8_profiler::HeapGraphEdgeType::Property, c"a".p());
    check_2!(array_node, c"array_node");
    let mut wrong_count: i32 = 0;
    let mut i: i32 = 0;
    let count = array_node.get_children_count();
    while i < count {
        'next: {
            let prop = array_node.get_child(i);
            if !matches!(prop.get_type(), v8_profiler::HeapGraphEdgeType::Element) {
                break 'next;
            }
            let id = prop.get_to_node().get_id();
            if id < max_id1 {
                wrong_count = wrong_count.wrapping_add(1);
            }
        }
        i += 1;
    }
    check_eq!(0, wrong_count, c"0 == wrong_count");
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_ADDRESS_REUSE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_address_reuse() {
    REGISTER_TEST_HEAP_SNAPSHOT_ADDRESS_REUSE.p().construct(
        Some(test_heap_snapshot_address_reuse),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"HeapSnapshotAddressReuse".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_ADDRESS_REUSE.p());
}

pub unsafe fn test_heap_entry_ids_and_array_shift() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let heap_profiler = env.isolate().get_heap_profiler();
    compile_run_str(c"function AnObject() {\n    this.first = 'first';\n    this.second = 'second';\n}\nvar a = new Array();\nfor (var i = 0; i < 10; ++i)\n  a.push(new AnObject());\n".p());
    let snapshot1 = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot1, 3), c"ValidateSnapshot(snapshot1)");
    compile_run_str(c"for (var i = 0; i < 1; ++i)\n  a.shift();\n".p());
    invoke_major_gc(CcTest::heap());
    let snapshot2 = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot2, 3), c"ValidateSnapshot(snapshot2)");
    let global1 = get_global_object(snapshot1, true);
    let global2 = get_global_object(snapshot2, true);
    check_ne!(0, global1.get_id(), c"0u != global1->GetId()");
    check_eq!(global1.get_id(), global2.get_id(), c"global1->GetId() == global2->GetId()");
    let a1 = get_property(env.isolate(), global1, v8_profiler::HeapGraphEdgeType::Property, c"a".p());
    check_2!(a1, c"a1");
    let _1 = get_property(env.isolate(), a1, v8_profiler::HeapGraphEdgeType::Internal, c"elements".p());
    check_2!(_1, c"k1");
    let a2 = get_property(env.isolate(), global2, v8_profiler::HeapGraphEdgeType::Property, c"a".p());
    check_2!(a2, c"a2");
    let _2 = get_property(env.isolate(), a2, v8_profiler::HeapGraphEdgeType::Internal, c"elements".p());
    check_2!(_2, c"k2");
    check_eq!(a1.get_id(), a2.get_id(), c"a1->GetId() == a2->GetId()");
    check_eq!(_1.get_id(), _2.get_id(), c"k1->GetId() == k2->GetId()");
}

pub static REGISTER_TEST_HEAP_ENTRY_IDS_AND_ARRAY_SHIFT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_entry_ids_and_array_shift() {
    REGISTER_TEST_HEAP_ENTRY_IDS_AND_ARRAY_SHIFT.p().construct(
        Some(test_heap_entry_ids_and_array_shift),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"HeapEntryIdsAndArrayShift".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_ENTRY_IDS_AND_ARRAY_SHIFT.p());
}

pub unsafe fn test_heap_entry_ids_and_gc() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let heap_profiler = env.isolate().get_heap_profiler();
    compile_run_str(c"function A() {}\nfunction B(x) { this.x = x; }\nvar a = new A();\nvar b = new B(a);".p());
    let snapshot1 = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot1, 3), c"ValidateSnapshot(snapshot1)");
    invoke_major_gc(CcTest::heap());
    let snapshot2 = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot2, 3), c"ValidateSnapshot(snapshot2)");
    check_gt!(snapshot1.get_max_snapshot_js_object_id(), 7000, c"snapshot1->GetMaxSnapshotJSObjectId() > 7000u");
    check!(
        snapshot1.get_max_snapshot_js_object_id() <= snapshot2.get_max_snapshot_js_object_id(),
        c"snapshot1->GetMaxSnapshotJSObjectId() <= snapshot2->GetMaxSnapshotJSObjectId()"
    );
    let global1 = get_global_object(snapshot1, true);
    let global2 = get_global_object(snapshot2, true);
    check_ne!(0, global1.get_id(), c"0u != global1->GetId()");
    check_eq!(global1.get_id(), global2.get_id(), c"global1->GetId() == global2->GetId()");
    let a1 = get_property(env.isolate(), global1, v8_profiler::HeapGraphEdgeType::Property, c"A".p());
    check_2!(a1, c"A1");
    let a2 = get_property(env.isolate(), global2, v8_profiler::HeapGraphEdgeType::Property, c"A".p());
    check_2!(a2, c"A2");
    check_ne!(0, a1.get_id(), c"0u != A1->GetId()");
    check_eq!(a1.get_id(), a2.get_id(), c"A1->GetId() == A2->GetId()");
    let b1 = get_property(env.isolate(), global1, v8_profiler::HeapGraphEdgeType::Property, c"B".p());
    check_2!(b1, c"B1");
    let b2 = get_property(env.isolate(), global2, v8_profiler::HeapGraphEdgeType::Property, c"B".p());
    check_2!(b2, c"B2");
    check_ne!(0, b1.get_id(), c"0u != B1->GetId()");
    check_eq!(b1.get_id(), b2.get_id(), c"B1->GetId() == B2->GetId()");
    let a1_2 = get_property(env.isolate(), global1, v8_profiler::HeapGraphEdgeType::Property, c"a".p());
    check_2!(a1_2, c"a1");
    let a2_2 = get_property(env.isolate(), global2, v8_profiler::HeapGraphEdgeType::Property, c"a".p());
    check_2!(a2_2, c"a2");
    check_ne!(0, a1_2.get_id(), c"0u != a1->GetId()");
    check_eq!(a1_2.get_id(), a2_2.get_id(), c"a1->GetId() == a2->GetId()");
    let b1_2 = get_property(env.isolate(), global1, v8_profiler::HeapGraphEdgeType::Property, c"b".p());
    check_2!(b1_2, c"b1");
    let b2_2 = get_property(env.isolate(), global2, v8_profiler::HeapGraphEdgeType::Property, c"b".p());
    check_2!(b2_2, c"b2");
    check_ne!(0, b1_2.get_id(), c"0u != b1->GetId()");
    check_eq!(b1_2.get_id(), b2_2.get_id(), c"b1->GetId() == b2->GetId()");
}

pub static REGISTER_TEST_HEAP_ENTRY_IDS_AND_GC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_entry_ids_and_gc() {
    REGISTER_TEST_HEAP_ENTRY_IDS_AND_GC.p().construct(
        Some(test_heap_entry_ids_and_gc),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"HeapEntryIdsAndGC".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_ENTRY_IDS_AND_GC.p());
}

pub unsafe fn test_heap_snapshot_json_serialization() {
    let isolate = CcTest::isolate();
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(isolate));
    let heap_profiler = isolate.get_heap_profiler();
    compile_run_str(c"function A(s) { this.s = s; }\nfunction B(x) { this.x = x; }\nvar a = new A(\"String \\n\\r\\u0008\\u0081\\u0101\\u0801\\u8001\");\nvar b = new B(a);".p());
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    rt::scoped!(TestJSONStream, stream = TestJSONStream::new());
    snapshot.serialize(stream.p().cast(), HeapSnapshotSerializationFormat::JSON);
    check_gt!(stream.size(), 0, c"stream.size() > 0");
    check_eq!(1, stream.eos_signaled(), c"1 == stream.eos_signaled()");
    rt::object!(mut json = UniqueArray::<i8>::new_for_overwrite(stream.size() as usize));
    stream.write_to(Vector::from_span(json.as_span()));
    // Verify that snapshot string is valid JSON.
    let json_res = rt::new_at(
        rt::operator_new(size_of::<OneByteResource>()).cast::<OneByteResource>(),
        OneByteResource::new(Vector::from_span(json.as_span())),
    );
    let json_string = Ptr::to(&mut String::new_external_one_byte(env.isolate(), json_res.cast())).to_local_checked();
    let context = Context::make(
        env.isolate(),
        Ptr::null(),
        MaybeLocal::new(),
        MaybeLocal::new(),
        DeserializeInternalFieldsCallback::new(None, Ptr::null()),
        Ptr::null(),
        DeserializeContextDataCallback::new(None, Ptr::null()),
        DeserializeAPIWrapperCallback::new(None, Ptr::null()),
    );
    let snapshot_parse_result =
        Ptr::to(&mut JSON::parse(context, json_string, OptionalScriptOrigin::from_nullopt_t(NULLOPT)))
            .to_local_checked();
    check!(snapshot_parse_result.is_object(), c"snapshot_parse_result->IsObject()");
    // Verify that snapshot object has required fields.
    let parsed_snapshot = snapshot_parse_result.as_();
    check!(
        Ptr::to(&mut parsed_snapshot.get(env.local(), Local::from_local(v8_str(c"snapshot".p()))))
            .to_local_checked()
            .is_object(),
        c"parsed_snapshot->Get(env.local(), v8_str(\"snapshot\")) .ToLocalChecked() ->IsObject()"
    );
    check!(
        Ptr::to(&mut parsed_snapshot.get(env.local(), Local::from_local(v8_str(c"nodes".p()))))
            .to_local_checked()
            .is_array(),
        c"parsed_snapshot->Get(env.local(), v8_str(\"nodes\")) .ToLocalChecked() ->IsArray()"
    );
    check!(
        Ptr::to(&mut parsed_snapshot.get(env.local(), Local::from_local(v8_str(c"edges".p()))))
            .to_local_checked()
            .is_array(),
        c"parsed_snapshot->Get(env.local(), v8_str(\"edges\")) .ToLocalChecked() ->IsArray()"
    );
    check!(
        Ptr::to(&mut parsed_snapshot.get(env.local(), Local::from_local(v8_str(c"locations".p()))))
            .to_local_checked()
            .is_array(),
        c"parsed_snapshot->Get(env.local(), v8_str(\"locations\")) .ToLocalChecked() ->IsArray()"
    );
    check!(
        Ptr::to(&mut parsed_snapshot.get(env.local(), Local::from_local(v8_str(c"strings".p()))))
            .to_local_checked()
            .is_array(),
        c"parsed_snapshot->Get(env.local(), v8_str(\"strings\")) .ToLocalChecked() ->IsArray()"
    );
    // Get node and edge "member" offsets.
    Ptr::to(&mut env.arrow().global().set(
        env.local(),
        Local::from_local(v8_str(c"parsed".p())),
        Local::from_local_object(parsed_snapshot),
    ))
    .from_just_move();
    let meta_analysis_result = compile_run_str(c"var meta = parsed.snapshot.meta;\nvar edge_count_offset = meta.node_fields.indexOf('edge_count');\nvar node_fields_count = meta.node_fields.length;\nvar edge_fields_count = meta.edge_fields.length;\nvar edge_type_offset = meta.edge_fields.indexOf('type');\nvar edge_name_offset = meta.edge_fields.indexOf('name_or_index');\nvar edge_to_node_offset = meta.edge_fields.indexOf('to_node');\nvar property_type =    meta.edge_types[edge_type_offset].indexOf('property');\nvar shortcut_type =    meta.edge_types[edge_type_offset].indexOf('shortcut');\nvar internal_type =    meta.edge_types[edge_type_offset].indexOf('internal');\nvar node_count = parsed.nodes.length / node_fields_count;\nvar first_edge_indexes = parsed.first_edge_indexes = [];\nfor (var i = 0, first_edge_index = 0; i < node_count; ++i) {\n  first_edge_indexes[i] = first_edge_index;\n  first_edge_index += edge_fields_count *\n      parsed.nodes[i * node_fields_count + edge_count_offset];\n}\nfirst_edge_indexes[node_count] = first_edge_index;\n".p());
    check!(!meta_analysis_result.base.is_empty(), c"!meta_analysis_result.IsEmpty()");
    // A helper function for processing encoded nodes.
    compile_run_str(c"function GetChildPosByProperty(pos, prop_name, prop_type) {\n  if (typeof(pos) != 'number') {\n    throw new Error('Pos must be a number: ' + pos);\n  }\n  var nodes = parsed.nodes;\n  var edges = parsed.edges;\n  var strings = parsed.strings;\n  var node_ordinal = pos / node_fields_count;\n  for (var i = parsed.first_edge_indexes[node_ordinal],\n      count = parsed.first_edge_indexes[node_ordinal + 1];\n      i < count; i += edge_fields_count) {\n    if (edges[i + edge_type_offset] === prop_type\n        && strings[edges[i + edge_name_offset]] === prop_name)\n      return edges[i + edge_to_node_offset];\n  }\n  var prop_type_name = meta.edge_types[edge_type_offset][prop_type];\n  throw new Error('Child property \"' + prop_name + '\" with type \"' +                  prop_type_name + '\" not found');\n}\n".p());
    // Get the string index using the path:
    //   <root> -> <native_context>.<global_object>.b.x.s
    let string_obj_pos_val = compile_run_str(c"var name_offset = meta.node_fields.indexOf('name');\nvar native_context_pos = -1;\nfor (var i = 0; i < parsed.nodes.length; i += node_fields_count) {\n  var name = parsed.strings[parsed.nodes[i + name_offset]];\n  if (name && name.indexOf('system / NativeContext') === 0) {\n    native_context_pos = i;\n    break;\n  }\n}\nGetChildPosByProperty(\n  GetChildPosByProperty(\n    GetChildPosByProperty(      GetChildPosByProperty(        native_context_pos,        \"global_object\", internal_type),\n      \"b\", property_type),\n    \"x\", property_type),  \"s\", property_type)".p());
    check!(!string_obj_pos_val.base.is_empty(), c"!string_obj_pos_val.IsEmpty()");
    let string_obj_pos: i32 =
        rt::f64_to_i32(Ptr::to(&mut string_obj_pos_val.to_number(env.local())).to_local_checked().value());
    let nodes_array = Ptr::to(
        &mut Ptr::to(&mut parsed_snapshot.get(env.local(), Local::from_local(v8_str(c"nodes".p()))))
            .to_local_checked()
            .to_object(env.local()),
    )
    .to_local_checked();
    let string_index: i32 = rt::f64_to_i32(
        Ptr::to(
            &mut Ptr::to(&mut nodes_array.get_u32(env.local(), string_obj_pos.wrapping_add(1) as u32))
                .to_local_checked()
                .to_number(env.local()),
        )
        .to_local_checked()
        .value(),
    );
    check_gt!(string_index, 0, c"string_index > 0");
    let strings_array = Ptr::to(
        &mut Ptr::to(&mut parsed_snapshot.get(env.local(), Local::from_local(v8_str(c"strings".p()))))
            .to_local_checked()
            .to_object(env.local()),
    )
    .to_local_checked();
    let string = Ptr::to(
        &mut Ptr::to(&mut strings_array.get_u32(env.local(), string_index as u32))
            .to_local_checked()
            .to_string(env.local()),
    )
    .to_local_checked();
    let ref_string = Ptr::to(
        &mut compile_run_str(c"\"String \\n\\r\\u0008\\u0081\\u0101\\u0801\\u8001\"".p()).to_string(env.local()),
    )
    .to_local_checked();
    let _cmp: bool = {
        rt::temp!(t, Utf8Value);
        t.p().construct(env.isolate(), Local::from_local(ref_string));
        rt::scoped!(string, t_2 = string::with_value((*t.live()).deref_mut(), rt::zeroed!(allocator<i8>)));
        rt::temp!(t_3, Utf8Value);
        t_3.p().construct(env.isolate(), Local::from_local(string));
        rt::scoped!(string, t_4 = string::with_value((*t_3.live()).deref_mut(), rt::zeroed!(allocator<i8>)));
        cmp_eq_impl_string_2(t_2.p(), t_4.p())
    };
    rt::check!(_cmp, v8_fatal, c"std::string(*v8::String::Utf8Value(env.isolate(), ref_string)) == std::string(*v8::String::Utf8Value(env.isolate(), string))");
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_JSON_SERIALIZATION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_json_serialization() {
    REGISTER_TEST_HEAP_SNAPSHOT_JSON_SERIALIZATION.p().construct(
        Some(test_heap_snapshot_json_serialization),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"HeapSnapshotJSONSerialization".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_JSON_SERIALIZATION.p());
}

pub unsafe fn test_heap_snapshot_json_serialization_aborting() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let heap_profiler = env.isolate().get_heap_profiler();
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    rt::scoped!(TestJSONStream, stream = TestJSONStream::with_abort_countdown(5));
    snapshot.serialize(stream.p().cast(), HeapSnapshotSerializationFormat::JSON);
    check_gt!(stream.size(), 0, c"stream.size() > 0");
    check_eq!(0, stream.eos_signaled(), c"0 == stream.eos_signaled()");
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_JSON_SERIALIZATION_ABORTING: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_json_serialization_aborting() {
    REGISTER_TEST_HEAP_SNAPSHOT_JSON_SERIALIZATION_ABORTING.p().construct(
        Some(test_heap_snapshot_json_serialization_aborting),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"HeapSnapshotJSONSerializationAborting".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_JSON_SERIALIZATION_ABORTING.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestStatsStream {
    pub base: OutputStream,
    pub eos_signaled: i32,
    pub updates_written: i32,
    pub entries_count: u32,
    pub entries_size: u32,
    pub intervals_count: i32,
    pub first_interval_index: i32,
}

rt::derives!(TestStatsStream, base: OutputStream);

impl TestStatsStream {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: OutputStream::new(),
            eos_signaled: 0,
            updates_written: 0,
            entries_count: 0,
            entries_size: 0,
            intervals_count: 0,
            first_interval_index: -1,
        };
        this.vptr = Ptr::new(rt::table!(TEST_STATS_STREAM_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { OutputStream::destroy(self); }

    #[inline]
    pub unsafe fn end_of_stream(&self) { self.m().eos_signaled = self.eos_signaled.wrapping_add(1); }

    #[inline]
    pub unsafe fn write_ascii_chunk(&self, buffer: Ptr<i8>, chars_written: i32) -> WriteResult { unreachable!() }

    #[inline]
    pub unsafe fn write_heap_stats_chunk(&self, buffer: Ptr<HeapStatsUpdate>, updates_written: i32) -> WriteResult {
        self.m().intervals_count = self.intervals_count.wrapping_add(1);
        check_4!(updates_written, c"updates_written");
        self.m().updates_written = self.updates_written.wrapping_add(updates_written);
        self.m().entries_count = 0;
        if self.first_interval_index == -1 && updates_written != 0 {
            self.m().first_interval_index = buffer.add(0).index as i32;
        }
        for i in 0..updates_written {
            self.m().entries_count = self.entries_count.wrapping_add(buffer.offset(i as isize).count);
            self.m().entries_size = self.entries_size.wrapping_add(buffer.offset(i as isize).size);
        }
        WriteResult::Continue
    }

    #[inline]
    pub unsafe fn eos_signaled(&self) -> i32 { self.eos_signaled }

    #[inline]
    pub unsafe fn updates_written(&self) -> i32 { self.updates_written }

    #[inline]
    pub unsafe fn entries_count(&self) -> u32 { self.entries_count }

    #[inline]
    pub unsafe fn entries_size(&self) -> u32 { self.entries_size }

    #[inline]
    pub unsafe fn intervals_count(&self) -> i32 { self.intervals_count }

    #[inline]
    pub unsafe fn first_interval_index(&self) -> i32 { self.first_interval_index }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestStatsStreamVtable {
    pub destroy: unsafe fn(*mut TestStatsStream),
    pub delete: unsafe fn(*mut TestStatsStream),
    pub end_of_stream: unsafe fn(*mut TestStatsStream),
    pub get_chunk_size: unsafe fn(*mut TestStatsStream) -> i32,
    pub write_ascii_chunk: unsafe fn(*mut TestStatsStream, *mut i8, i32) -> u32,
    pub write_heap_stats_chunk: unsafe fn(*mut TestStatsStream, *mut HeapStatsUpdate, i32) -> u32,
}

impl rt::Destroy for TestStatsStream {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestStatsStream) { TestStatsStream::destroy(&*this) }
}

pub static TEST_STATS_STREAM_VTABLE: rt::Const<(rt::VTable<TestStatsStreamVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestStatsStreamVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        end_of_stream: |p0| unsafe { (*p0).end_of_stream() },
        get_chunk_size: |p0| unsafe { Ptr::new(p0 as *mut OutputStream).get_chunk_size() },
        write_ascii_chunk: |p0, p1, p2| unsafe { (*p0).write_ascii_chunk(Ptr::new(p1), p2) as u32 },
        write_heap_stats_chunk: |p0, p1, p2| unsafe { (*p0).write_heap_stats_chunk(Ptr::new(p1), p2) as u32 },
    },
},));

pub unsafe fn get_heap_stats_update(ret: Ptr<TestStatsStream>, heap_profiler: Ptr<HeapProfiler>, object_id: Ptr<u32>) {
    *ret.m() = TestStatsStream::new();
    let mut timestamp: isize = -1;
    let last_seen_id = heap_profiler.get_heap_stats(ret.cast(), timestamp.p());
    if !object_id.is_null() {
        *object_id.m() = last_seen_id;
    }
    check_ne!(-1, timestamp, c"-1 != timestamp");
    check_eq!(1, ret.eos_signaled(), c"1 == stream.eos_signaled()");
}

pub unsafe fn test_heap_snapshot_objects_stats() {
    // Concurrent allocation and conservative stack scanning might break results.
    V8_FLAGS.stress_concurrent_allocation.set(false);
    rt::object!(no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(CcTest::heap()));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let heap_profiler = isolate.get_heap_profiler();
    heap_profiler.start_tracking_heap_objects(false);
    // We have to call GC 6 times. In other case the garbage will be
    // the reason of flakiness.
    for _ in 0..6i32 {
        invoke_major_gc(CcTest::heap());
    }
    let mut initial_id: u32 = 0;
    {
        // Single chunk of data expected in update. Initial data.
        rt::local!(TestStatsStream, stats_update = get_heap_stats_update(heap_profiler, initial_id.p()));
        check_eq!(1, stats_update.intervals_count(), c"1 == stats_update.intervals_count()");
        check_eq!(1, stats_update.updates_written(), c"1 == stats_update.updates_written()");
        check_lt!(0, stats_update.entries_size(), c"0u < stats_update.entries_size()");
        check_eq!(0, stats_update.first_interval_index(), c"0 == stats_update.first_interval_index()");
    }
    // No data expected in update because nothing has happened.
    let mut same_id: u32 = 0;
    let _cmp: bool = {
        rt::temp!(t, TestStatsStream);
        get_heap_stats_update(t.p(), heap_profiler, same_id.p());
        0 == t.live().updates_written()
    };
    rt::check!(_cmp, v8_fatal, c"0 == GetHeapStatsUpdate(heap_profiler, &same_id).updates_written()");
    check_eq!(initial_id, same_id, c"initial_id == same_id");
    {
        let mut additional_string_id: u32 = 0;
        let _inner_scope_1 = rt::scoped(HandleScope::new(isolate));
        v8_str(c"string1".p());
        {
            // Single chunk of data with one new entry expected in update.
            rt::local!(TestStatsStream, stats_update = get_heap_stats_update(heap_profiler, additional_string_id.p()));
            check_lt!(same_id, additional_string_id, c"same_id < additional_string_id");
            check_eq!(1, stats_update.intervals_count(), c"1 == stats_update.intervals_count()");
            check_eq!(1, stats_update.updates_written(), c"1 == stats_update.updates_written()");
            check_lt!(0, stats_update.entries_size(), c"0u < stats_update.entries_size()");
            check_eq!(1, stats_update.entries_count(), c"1u == stats_update.entries_count()");
            check_eq!(2, stats_update.first_interval_index(), c"2 == stats_update.first_interval_index()");
        }
        // No data expected in update because nothing happened.
        let mut last_id: u32 = 0;
        let _cmp: bool = {
            rt::temp!(t, TestStatsStream);
            get_heap_stats_update(t.p(), heap_profiler, last_id.p());
            0 == t.live().updates_written()
        };
        rt::check!(_cmp, v8_fatal, c"0 == GetHeapStatsUpdate(heap_profiler, &last_id).updates_written()");
        check_eq!(additional_string_id, last_id, c"additional_string_id == last_id");
        {
            let _inner_scope_2 = rt::scoped(HandleScope::new(isolate));
            v8_str(c"string2".p());
            let entries_size: u32;
            {
                let _inner_scope_3 = rt::scoped(HandleScope::new(isolate));
                v8_str(c"string3".p());
                v8_str(c"string4".p());
                // Single chunk of data with three new entries expected in update.
                rt::local!(TestStatsStream, stats_update = get_heap_stats_update(heap_profiler, Ptr::null()));
                check_eq!(1, stats_update.intervals_count(), c"1 == stats_update.intervals_count()");
                check_eq!(1, stats_update.updates_written(), c"1 == stats_update.updates_written()");
                entries_size = stats_update.entries_size();
                let _cmp = 0 < entries_size;
                rt::check!(_cmp, v8_fatal, c"0u < entries_size = stats_update.entries_size()");
                check_eq!(3, stats_update.entries_count(), c"3u == stats_update.entries_count()");
                check_eq!(4, stats_update.first_interval_index(), c"4 == stats_update.first_interval_index()");
            }
            // Single chunk of data with two left entries expected in update.
            rt::local!(TestStatsStream, stats_update = get_heap_stats_update(heap_profiler, Ptr::null()));
            check_eq!(1, stats_update.intervals_count(), c"1 == stats_update.intervals_count()");
            check_eq!(1, stats_update.updates_written(), c"1 == stats_update.updates_written()");
            check_gt!(entries_size, stats_update.entries_size(), c"entries_size > stats_update.entries_size()");
            check_eq!(1, stats_update.entries_count(), c"1u == stats_update.entries_count()");
            // Two strings from forth interval were released.
            check_eq!(4, stats_update.first_interval_index(), c"4 == stats_update.first_interval_index()");
        }
        // Single chunk of data with 0 left entries expected in update.
        rt::local!(TestStatsStream, stats_update = get_heap_stats_update(heap_profiler, Ptr::null()));
        check_eq!(1, stats_update.intervals_count(), c"1 == stats_update.intervals_count()");
        check_eq!(1, stats_update.updates_written(), c"1 == stats_update.updates_written()");
        check_eq!(0, stats_update.entries_size(), c"0u == stats_update.entries_size()");
        check_eq!(0, stats_update.entries_count(), c"0u == stats_update.entries_count()");
        // The last string from forth interval was released.
        check_eq!(4, stats_update.first_interval_index(), c"4 == stats_update.first_interval_index()");
    }
    {
        // Single chunk of data with 0 left entries expected in update.
        rt::local!(TestStatsStream, stats_update = get_heap_stats_update(heap_profiler, Ptr::null()));
        check_eq!(1, stats_update.intervals_count(), c"1 == stats_update.intervals_count()");
        check_eq!(1, stats_update.updates_written(), c"1 == stats_update.updates_written()");
        check_eq!(0, stats_update.entries_size(), c"0u == stats_update.entries_size()");
        check_eq!(0, stats_update.entries_count(), c"0u == stats_update.entries_count()");
        // The only string from the second interval was released.
        check_eq!(2, stats_update.first_interval_index(), c"2 == stats_update.first_interval_index()");
    }
    // With conservative stack scanning disabled and with direct locals, a
    // v8::Local<v8::Array> here would be reclaimed by get_heap_stats_update.
    rt::scoped!(Persistent<Array>, array = Persistent::with_isolate(isolate, Array::make(isolate, 0)));
    check_eq!(0, array.get(isolate).length(), c"0u == array.Get(isolate)->Length()");
    // Force array's buffer allocation.
    Ptr::to(&mut array.get(isolate).set_u32(env.local(), 2, Local::from_local_number(v8_num(7.0)))).from_just_move();
    let entries_size: u32;
    {
        // Single chunk of data with 2 entries expected in update.
        rt::local!(TestStatsStream, stats_update = get_heap_stats_update(heap_profiler, Ptr::null()));
        check_eq!(1, stats_update.intervals_count(), c"1 == stats_update.intervals_count()");
        check_eq!(1, stats_update.updates_written(), c"1 == stats_update.updates_written()");
        entries_size = stats_update.entries_size();
        let _cmp = 0 < entries_size;
        rt::check!(_cmp, v8_fatal, c"0u < entries_size = stats_update.entries_size()");
        // They are the array and its buffer.
        check_eq!(2, stats_update.entries_count(), c"2u == stats_update.entries_count()");
        check_eq!(8, stats_update.first_interval_index(), c"8 == stats_update.first_interval_index()");
    }
    for i in 0..100i32 {
        Ptr::to(&mut array.get(isolate).set_u32(env.local(), i as u32, Local::from_local_number(v8_num(i as f64))))
            .from_just_move();
    }
    {
        // Single chunk of data with 1 entry expected in update.
        rt::local!(TestStatsStream, stats_update = get_heap_stats_update(heap_profiler, Ptr::null()));
        check_eq!(1, stats_update.intervals_count(), c"1 == stats_update.intervals_count()");
        // The first interval was changed because old buffer was collected.
        // The second interval was changed because new buffer was allocated.
        check_eq!(2, stats_update.updates_written(), c"2 == stats_update.updates_written()");
        check_lt!(entries_size, stats_update.entries_size(), c"entries_size < stats_update.entries_size()");
        check_eq!(2, stats_update.entries_count(), c"2u == stats_update.entries_count()");
        check_eq!(8, stats_update.first_interval_index(), c"8 == stats_update.first_interval_index()");
    }
    heap_profiler.stop_tracking_heap_objects();
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_OBJECTS_STATS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_objects_stats() {
    REGISTER_TEST_HEAP_SNAPSHOT_OBJECTS_STATS.p().construct(
        Some(test_heap_snapshot_objects_stats),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"HeapSnapshotObjectsStats".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_OBJECTS_STATS.p());
}

pub unsafe fn test_heap_object_ids() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let heap_profiler = env.isolate().get_heap_profiler();
    let length: i32 = 10;
    rt::local!(objects, [Local<Object>; 10]);
    rt::construct_array(objects.cast::<Local<Object>>(), rt::len(objects), |e_1| *e_1.m() = Local::<Object>::new());
    rt::local!(ids, [u32; 10]);
    heap_profiler.start_tracking_heap_objects(false);
    for i in 0..length {
        *objects.cast::<Local<Object>>().offset(i as isize).m() = Object::make(isolate);
    }
    {
        rt::object!(TestStatsStream, t = get_heap_stats_update(heap_profiler, Ptr::null()));
    }
    for i in 0..length {
        let id =
            heap_profiler.get_object_id(Local::from_local_object(*objects.cast::<Local<Object>>().offset(i as isize)));
        let _cmp = HeapProfiler::UNKNOWN_OBJECT_ID != id;
        rt::check!(_cmp, v8_fatal, c"v8::HeapProfiler::kUnknownObjectId != id");
        *ids.cast::<u32>().offset(i as isize).m() = id;
    }
    heap_profiler.stop_tracking_heap_objects();
    invoke_memory_reducing_major_gcs(CcTest::heap());
    for i in 0..length {
        let id =
            heap_profiler.get_object_id(Local::from_local_object(*objects.cast::<Local<Object>>().offset(i as isize)));
        check_eq!(*ids.cast::<u32>().offset(i as isize), id, c"ids[i] == id");
        let obj = heap_profiler.find_object_by_id(*ids.cast::<u32>().offset(i as isize));
        check!(
            Ptr::to(&mut objects.cast::<Local<Object>>().offset(i as isize).equals(env.local(), obj)).from_just_move(),
            c"objects[i]->Equals(env.local(), obj).FromJust()"
        );
    }
    heap_profiler.clear_object_ids();
    for i in 0..length {
        let id =
            heap_profiler.get_object_id(Local::from_local_object(*objects.cast::<Local<Object>>().offset(i as isize)));
        let _cmp = HeapProfiler::UNKNOWN_OBJECT_ID == id;
        rt::check!(_cmp, v8_fatal, c"v8::HeapProfiler::kUnknownObjectId == id");
        let obj = heap_profiler.find_object_by_id(*ids.cast::<u32>().offset(i as isize));
        check!(obj.base.is_empty(), c"obj.IsEmpty()");
    }
}

pub static REGISTER_TEST_HEAP_OBJECT_IDS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_object_ids() {
    REGISTER_TEST_HEAP_OBJECT_IDS.p().construct(
        Some(test_heap_object_ids),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"HeapObjectIds".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_OBJECT_IDS.p());
}

pub unsafe fn check_children_ids(snapshot: Ptr<HeapSnapshot>, node: Ptr<HeapGraphNode>, level_: i32, max_level: i32) {
    if level_ > max_level {
        return;
    }
    check_eq!(node, snapshot.get_node_by_id(node.get_id()), c"node == snapshot->GetNodeById(node->GetId())");
    let mut i: i32 = 0;
    let count = node.get_children_count();
    while i < count {
        let prop = node.get_child(i);
        let child = snapshot.get_node_by_id(prop.get_to_node().get_id());
        check_eq!(prop.get_to_node().get_id(), child.get_id(), c"prop->GetToNode()->GetId() == child->GetId()");
        check_eq!(prop.get_to_node(), child, c"prop->GetToNode() == child");
        check_children_ids(snapshot, child, level_.wrapping_add(1), max_level);
        i += 1;
    }
}

pub unsafe fn test_heap_snapshot_get_node_by_id() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let heap_profiler = env.isolate().get_heap_profiler();
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let root = snapshot.get_root();
    check_children_ids(snapshot, root, 0, 3);
    // Check a big id, which should not exist yet.
    check!(snapshot.get_node_by_id(0x1000000).is_null(), c"!snapshot->GetNodeById(0x1000000UL)");
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_GET_NODE_BY_ID: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_get_node_by_id() {
    REGISTER_TEST_HEAP_SNAPSHOT_GET_NODE_BY_ID.p().construct(
        Some(test_heap_snapshot_get_node_by_id),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"HeapSnapshotGetNodeById".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_GET_NODE_BY_ID.p());
}

pub unsafe fn test_heap_snapshot_get_snapshot_object_id() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let heap_profiler = env.isolate().get_heap_profiler();
    compile_run_str(c"globalObject = {};\n".p());
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let global_object =
        get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Property, c"globalObject".p());
    check_2!(global_object, c"global_object");
    let global_object_handle =
        Ptr::to(&mut env.arrow().global().get(env.local(), Local::from_local(v8_str(c"globalObject".p()))))
            .to_local_checked();
    check!(!global_object_handle.base.is_empty(), c"!globalObjectHandle.IsEmpty()");
    check!(global_object_handle.is_object(), c"globalObjectHandle->IsObject()");
    let id = heap_profiler.get_object_id(global_object_handle);
    let _cmp = HeapProfiler::UNKNOWN_OBJECT_ID != id;
    rt::check!(_cmp, v8_fatal, c"v8::HeapProfiler::kUnknownObjectId != id");
    check_eq!(id, global_object.get_id(), c"id == global_object->GetId()");
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_GET_SNAPSHOT_OBJECT_ID: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_get_snapshot_object_id() {
    REGISTER_TEST_HEAP_SNAPSHOT_GET_SNAPSHOT_OBJECT_ID.p().construct(
        Some(test_heap_snapshot_get_snapshot_object_id),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"HeapSnapshotGetSnapshotObjectId".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_GET_SNAPSHOT_OBJECT_ID.p());
}

pub unsafe fn test_heap_snapshot_unknown_snapshot_object_id() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let heap_profiler = env.isolate().get_heap_profiler();
    compile_run_str(c"globalObject = {};\n".p());
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let node = snapshot.get_node_by_id(HeapProfiler::UNKNOWN_OBJECT_ID);
    check!(node.is_null(), c"!node");
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_UNKNOWN_SNAPSHOT_OBJECT_ID: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_unknown_snapshot_object_id() {
    REGISTER_TEST_HEAP_SNAPSHOT_UNKNOWN_SNAPSHOT_OBJECT_ID.p().construct(
        Some(test_heap_snapshot_unknown_snapshot_object_id),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"HeapSnapshotUnknownSnapshotObjectId".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_UNKNOWN_SNAPSHOT_OBJECT_ID.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestActivityControl {
    pub base: ActivityControl,
    pub done: i32,
    pub total: i32,
    pub abort_count: i32,
    pub reported_finish: bool,
}

rt::derives!(TestActivityControl, base: ActivityControl);

impl TestActivityControl {
    #[inline]
    pub unsafe fn destroy(&self) { ActivityControl::destroy(self); }

    #[inline]
    pub unsafe fn new(abort_count: i32) -> Self {
        let mut this = Self { base: ActivityControl::new(), done: 0, total: 0, abort_count, reported_finish: false };
        this.vptr = Ptr::new(rt::table!(TEST_ACTIVITY_CONTROL_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn report_progress_value(&self, done: u32, total: u32) -> ControlOption {
        self.m().done = done as i32;
        self.m().total = total as i32;
        check_le!(self.done, self.total, c"done_ <= total_");
        if self.done == self.total {
            check!(!self.reported_finish, c"!reported_finish_");
            self.m().reported_finish = true;
        }
        self.m().abort_count = self.abort_count.wrapping_sub(1);
        if self.abort_count != 0 { ControlOption::Continue } else { ControlOption::Abort }
    }

    #[inline]
    pub unsafe fn done(&self) -> i32 { self.done }

    #[inline]
    pub unsafe fn total(&self) -> i32 { self.total }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestActivityControlVtable {
    pub destroy: unsafe fn(*mut TestActivityControl),
    pub delete: unsafe fn(*mut TestActivityControl),
    pub report_progress_value: unsafe fn(*mut TestActivityControl, u32, u32) -> u32,
}

pub static TEST_ACTIVITY_CONTROL_VTABLE: rt::Const<(rt::VTable<TestActivityControlVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TestActivityControlVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            report_progress_value: |p0, p1, p2| unsafe { (*p0).report_progress_value(p1, p2) as u32 },
        },
    },));

pub unsafe fn test_take_heap_snapshot_aborting() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let heap_profiler = env.isolate().get_heap_profiler();
    let snapshots_count = heap_profiler.get_snapshot_count();
    let mut aborting_control = TestActivityControl::new(1);
    let no_snapshot =
        heap_profiler.take_heap_snapshot_activity_control(aborting_control.p().cast(), Ptr::null(), true, false);
    check!(no_snapshot.is_null(), c"!no_snapshot");
    check_eq!(
        snapshots_count,
        heap_profiler.get_snapshot_count(),
        c"snapshots_count == heap_profiler->GetSnapshotCount()"
    );
    check_gt!(aborting_control.total(), aborting_control.done(), c"aborting_control.total() > aborting_control.done()");
    let mut control = TestActivityControl::new(-1); // Don't abort.
    let snapshot = heap_profiler.take_heap_snapshot_activity_control(control.p().cast(), Ptr::null(), true, false);
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    check_2!(snapshot, c"snapshot");
    check_eq!(
        snapshots_count.wrapping_add(1),
        heap_profiler.get_snapshot_count(),
        c"snapshots_count + 1 == heap_profiler->GetSnapshotCount()"
    );
    check_eq!(control.total(), control.done(), c"control.total() == control.done()");
    check_gt!(control.total(), 0, c"control.total() > 0");
}

pub static REGISTER_TEST_TAKE_HEAP_SNAPSHOT_ABORTING: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_take_heap_snapshot_aborting() {
    REGISTER_TEST_TAKE_HEAP_SNAPSHOT_ABORTING.p().construct(
        Some(test_take_heap_snapshot_aborting),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"TakeHeapSnapshotAborting".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TAKE_HEAP_SNAPSHOT_ABORTING.p());
}

pub unsafe fn test_take_heap_snapshot_report_finish_once() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let heap_profiler = env.isolate().get_heap_profiler();
    let mut control = TestActivityControl::new(-1);
    let snapshot = heap_profiler.take_heap_snapshot_activity_control(control.p().cast(), Ptr::null(), true, false);
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    check_eq!(control.total(), control.done(), c"control.total() == control.done()");
    check_gt!(control.total(), 0, c"control.total() > 0");
}

pub static REGISTER_TEST_TAKE_HEAP_SNAPSHOT_REPORT_FINISH_ONCE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_take_heap_snapshot_report_finish_once() {
    REGISTER_TEST_TAKE_HEAP_SNAPSHOT_REPORT_FINISH_ONCE.p().construct(
        Some(test_take_heap_snapshot_report_finish_once),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"TakeHeapSnapshotReportFinishOnce".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TAKE_HEAP_SNAPSHOT_REPORT_FINISH_ONCE.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderGraphBuilder {
    pub base: PersistentHandleVisitor,
    pub isolate: Ptr<Isolate>,
    pub graph: Ptr<EmbedderGraph>,
    pub classid_to_group: [Ptr<EmbedderGraphNode>; 3],
}

rt::derives!(EmbedderGraphBuilder, base: PersistentHandleVisitor);

impl EmbedderGraphBuilder {
    #[inline]
    pub unsafe fn destroy(&self) { PersistentHandleVisitor::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderGraphBuilderNode {
    pub base: EmbedderGraphNode,
    pub name: Ptr<i8>,
    pub size: usize,
}

rt::derives!(EmbedderGraphBuilderNode, base: EmbedderGraphNode);

impl EmbedderGraphBuilderNode {
    #[inline]
    pub unsafe fn new(name: Ptr<i8>, size: usize) -> Self {
        let mut this = Self { base: EmbedderGraphNode::new(), name, size };
        this.vptr = Ptr::new(rt::table!(EMBEDDER_GRAPH_BUILDER_NODE_VTABLE));
        this
    }

    /// v8::EmbedderGraph::Node
    #[inline]
    pub unsafe fn name(&self) -> Ptr<i8> { self.name }

    #[inline]
    pub unsafe fn size_in_bytes(&self) -> usize { self.size }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderGraphBuilderNodeVtable {
    pub destroy: unsafe fn(*mut EmbedderGraphBuilderNode),
    pub delete: unsafe fn(*mut EmbedderGraphBuilderNode),
    pub name: unsafe fn(*mut EmbedderGraphBuilderNode) -> *const i8,
    pub size_in_bytes: unsafe fn(*mut EmbedderGraphBuilderNode) -> usize,
    pub wrapper_node: unsafe fn(*mut EmbedderGraphBuilderNode) -> *mut EmbedderGraphNode,
    pub is_root_node: unsafe fn(*mut EmbedderGraphBuilderNode) -> bool,
    pub is_embedder_node: unsafe fn(*mut EmbedderGraphBuilderNode) -> bool,
    pub name_prefix: unsafe fn(*mut EmbedderGraphBuilderNode) -> *const i8,
    pub get_native_object: unsafe fn(*mut EmbedderGraphBuilderNode) -> *mut rt::c_void,
    pub get_detachedness: unsafe fn(*mut EmbedderGraphBuilderNode) -> u8,
    pub get_address: unsafe fn(*mut EmbedderGraphBuilderNode) -> *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderGraphBuilderGroup {
    pub base: EmbedderGraphBuilderNode,
}

rt::derives!(EmbedderGraphBuilderGroup, base: EmbedderGraphBuilderNode);

impl EmbedderGraphBuilderGroup {
    #[inline]
    pub unsafe fn new(name: Ptr<i8>) -> Self {
        let mut this = Self { base: EmbedderGraphBuilderNode::new(name, 0) };
        this.vptr = Ptr::new(rt::table!(EMBEDDER_GRAPH_BUILDER_GROUP_VTABLE));
        this
    }

    /// v8::EmbedderGraph::EmbedderNode
    #[inline]
    pub unsafe fn is_root_node(&self) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderGraphBuilderGroupVtable {
    pub destroy: unsafe fn(*mut EmbedderGraphBuilderGroup),
    pub delete: unsafe fn(*mut EmbedderGraphBuilderGroup),
    pub name: unsafe fn(*mut EmbedderGraphBuilderGroup) -> *const i8,
    pub size_in_bytes: unsafe fn(*mut EmbedderGraphBuilderGroup) -> usize,
    pub wrapper_node: unsafe fn(*mut EmbedderGraphBuilderGroup) -> *mut EmbedderGraphNode,
    pub is_root_node: unsafe fn(*mut EmbedderGraphBuilderGroup) -> bool,
    pub is_embedder_node: unsafe fn(*mut EmbedderGraphBuilderGroup) -> bool,
    pub name_prefix: unsafe fn(*mut EmbedderGraphBuilderGroup) -> *const i8,
    pub get_native_object: unsafe fn(*mut EmbedderGraphBuilderGroup) -> *mut rt::c_void,
    pub get_detachedness: unsafe fn(*mut EmbedderGraphBuilderGroup) -> u8,
    pub get_address: unsafe fn(*mut EmbedderGraphBuilderGroup) -> *const rt::c_void,
}

impl EmbedderGraphBuilderNode {
    #[inline]
    pub unsafe fn destroy(&self) { EmbedderGraphNode::destroy(self); }
}

pub static EMBEDDER_GRAPH_BUILDER_NODE_VTABLE: rt::Const<(rt::VTable<EmbedderGraphBuilderNodeVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: EmbedderGraphBuilderNodeVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            name: |p0| unsafe { (*p0).name().raw() as *const i8 },
            size_in_bytes: |p0| unsafe { (*p0).size_in_bytes() },
            wrapper_node: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut EmbedderGraphNode).wrapper_node();
                p_.raw()
            },
            is_root_node: |p0| unsafe { Ptr::new(p0 as *mut EmbedderGraphNode).is_root_node() },
            is_embedder_node: |p0| unsafe { Ptr::new(p0 as *mut EmbedderGraphNode).is_embedder_node() },
            name_prefix: |p0| unsafe { Ptr::new(p0 as *mut EmbedderGraphNode).name_prefix().raw() as *const i8 },
            get_native_object: |p0| unsafe { Ptr::new(p0 as *mut EmbedderGraphNode).get_native_object().raw() },
            get_detachedness: |p0| unsafe { Ptr::new(p0 as *mut EmbedderGraphNode).get_detachedness() as u8 },
            get_address: |p0| unsafe {
                Ptr::new(p0 as *mut EmbedderGraphNode).get_address().raw() as *const rt::c_void
            },
        },
    },));

impl EmbedderGraphBuilderGroup {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<EmbedderGraphBuilderGroupVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { EmbedderGraphBuilderNode::destroy(self); }
}

pub static EMBEDDER_GRAPH_BUILDER_GROUP_VTABLE: rt::Const<(rt::VTable<EmbedderGraphBuilderGroupVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: EmbedderGraphBuilderGroupVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            name: |p0| unsafe { Ptr::new(p0 as *mut EmbedderGraphBuilderNode).name().raw() as *const i8 },
            size_in_bytes: |p0| unsafe { Ptr::new(p0 as *mut EmbedderGraphBuilderNode).size_in_bytes() },
            wrapper_node: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut EmbedderGraphNode).wrapper_node();
                p_.raw()
            },
            is_root_node: |p0| unsafe { (*p0).is_root_node() },
            is_embedder_node: |p0| unsafe { Ptr::new(p0 as *mut EmbedderGraphNode).is_embedder_node() },
            name_prefix: |p0| unsafe { Ptr::new(p0 as *mut EmbedderGraphNode).name_prefix().raw() as *const i8 },
            get_native_object: |p0| unsafe { Ptr::new(p0 as *mut EmbedderGraphNode).get_native_object().raw() },
            get_detachedness: |p0| unsafe { Ptr::new(p0 as *mut EmbedderGraphNode).get_detachedness() as u8 },
            get_address: |p0| unsafe {
                Ptr::new(p0 as *mut EmbedderGraphNode).get_address().raw() as *const rt::c_void
            },
        },
    },));

impl EmbedderGraphBuilder {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, graph: Ptr<EmbedderGraph>) -> Self {
        let mut this = Self {
            base: PersistentHandleVisitor::new(),
            isolate,
            graph,
            classid_to_group: rt::room!([Ptr<EmbedderGraphNode>; 3]),
        };
        this.vptr = Ptr::new(rt::table!(EMBEDDER_GRAPH_BUILDER_VTABLE));
        this.classid_to_group[0] = Ptr::null();
        this.classid_to_group[1] = graph.cast::<EmbedderGraphImpl>().add_node(unique_ptr::<EmbedderGraphNode, default_delete<EmbedderGraphNode>>::from_unique_ptr_embedder_graph_builder_group(Ptr::to(&mut rt::scoped(unique_ptr::<EmbedderGraphBuilderGroup, default_delete<EmbedderGraphBuilderGroup>>::with_ptr(rt::new_at(rt::operator_new(size_of::<EmbedderGraphBuilderGroup>()).cast::<EmbedderGraphBuilderGroup>(), EmbedderGraphBuilderGroup::new(c"aaa-group".p())))).0)));
        this.classid_to_group[2] = graph.cast::<EmbedderGraphImpl>().add_node(unique_ptr::<EmbedderGraphNode, default_delete<EmbedderGraphNode>>::from_unique_ptr_embedder_graph_builder_group(Ptr::to(&mut rt::scoped(unique_ptr::<EmbedderGraphBuilderGroup, default_delete<EmbedderGraphBuilderGroup>>::with_ptr(rt::new_at(rt::operator_new(size_of::<EmbedderGraphBuilderGroup>()).cast::<EmbedderGraphBuilderGroup>(), EmbedderGraphBuilderGroup::new(c"ccc-group".p())))).0)));
        this
    }

    #[inline]
    pub unsafe fn build_embedder_graph(isolate: Ptr<Isolate>, graph: Ptr<EmbedderGraph>, data: Ptr<rt::c_void>) {
        let mut builder = Self::new(isolate, graph);
        isolate.cast::<isolate::Isolate>().global_handles().iterate_all_roots_for_testing(builder.p().cast());
    }

    pub unsafe fn build_embedder_graph_plain(p0: *mut Isolate, p1: *mut EmbedderGraph, p2: *mut rt::c_void) {
        Self::build_embedder_graph(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn visit_persistent_handle(&self, value: Ptr<Persistent<Value>>, class_id: u16) {
        let wrapper = Local::<Value>::make_persistent_base(self.isolate, value.cast());
        if class_id == 1 {
            if wrapper.is_string() {
                rt::object!(utf8 = Utf8Value::construct(CcTest::isolate(), wrapper));
                // DCHECK(!strcmp(*utf8, "AAA") || !strcmp(*utf8, "BBB"));
                let node = self.graph.cast::<EmbedderGraphImpl>().v8_node(wrapper.p());
                let group = self.classid_to_group[1];
                self.graph.cast::<EmbedderGraphImpl>().add_edge(node, group, Ptr::null());
                self.graph.cast::<EmbedderGraphImpl>().add_edge(group, node, Ptr::null());
            }
        } else if class_id == 2 {
            if wrapper.is_string() {
                rt::object!(utf8 = Utf8Value::construct(CcTest::isolate(), wrapper));
                // DCHECK(!strcmp(*utf8, "CCC"));
                let node = self.graph.cast::<EmbedderGraphImpl>().v8_node(wrapper.p());
                let group = self.classid_to_group[2];
                self.graph.cast::<EmbedderGraphImpl>().add_edge(node, group, Ptr::null());
                self.graph.cast::<EmbedderGraphImpl>().add_edge(group, node, Ptr::null());
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderGraphBuilderVtable {
    pub destroy: unsafe fn(*mut EmbedderGraphBuilder),
    pub delete: unsafe fn(*mut EmbedderGraphBuilder),
    pub visit_persistent_handle: unsafe fn(*mut EmbedderGraphBuilder, *mut Persistent<Value>, u16),
}

pub static EMBEDDER_GRAPH_BUILDER_VTABLE: rt::Const<(rt::VTable<EmbedderGraphBuilderVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: EmbedderGraphBuilderVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_persistent_handle: |p0, p1, p2| unsafe { (*p0).visit_persistent_handle(Ptr::new(p1), p2) },
        },
    },));

pub unsafe fn get_node(parent: Ptr<HeapGraphNode>, type_: HeapGraphNodeType, name: Ptr<i8>) -> Ptr<HeapGraphNode> {
    let mut i: i32 = 0;
    let count = parent.get_children_count();
    while i < count {
        let node = parent.get_child(i).get_to_node();
        if node.get_type() == type_ && strcmp(name.raw(), get_name(node).raw()) == 0 {
            return node;
        }
        i += 1;
    }
    Ptr::null()
}

pub unsafe fn test_heap_snapshot_retained_object_info() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let heap_profiler = isolate.get_heap_profiler();
    heap_profiler
        .add_build_embedder_graph_callback(Some(EmbedderGraphBuilder::build_embedder_graph_plain), Ptr::null());
    rt::scoped!(Persistent<String>, p_aaa = Persistent::with_isolate(isolate, v8_str(c"AAA".p())));
    p_aaa.set_wrapper_class_id(1);
    rt::scoped!(Persistent<String>, p_bbb = Persistent::with_isolate(isolate, v8_str(c"BBB".p())));
    p_bbb.set_wrapper_class_id(1);
    rt::scoped!(Persistent<String>, p_ccc = Persistent::with_isolate(isolate, v8_str(c"CCC".p())));
    p_ccc.set_wrapper_class_id(2);
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let gc_roots = get_node(snapshot.get_root(), HeapGraphNodeType::Synthetic, c"(GC roots)".p());
    check_not_null!(gc_roots, c"(gc_roots) != nullptr");
    let native_group_aaa = get_node(gc_roots, HeapGraphNodeType::Synthetic, c"aaa-group".p());
    check_not_null!(native_group_aaa, c"(native_group_aaa) != nullptr");
    let native_group_ccc = get_node(gc_roots, HeapGraphNodeType::Synthetic, c"ccc-group".p());
    check_not_null!(native_group_ccc, c"(native_group_ccc) != nullptr");
    let n_aaa = get_node(native_group_aaa, HeapGraphNodeType::String, c"AAA".p());
    check_2!(n_aaa, c"n_AAA");
    let n_bbb = get_node(native_group_aaa, HeapGraphNodeType::String, c"BBB".p());
    check_2!(n_bbb, c"n_BBB");
    let n_ccc = get_node(native_group_ccc, HeapGraphNodeType::String, c"CCC".p());
    check_2!(n_ccc, c"n_CCC");
    check_eq!(
        native_group_aaa,
        get_child_by_name(n_aaa, c"aaa-group".p()),
        c"native_group_aaa == GetChildByName(n_AAA, \"aaa-group\")"
    );
    check_eq!(
        native_group_aaa,
        get_child_by_name(n_bbb, c"aaa-group".p()),
        c"native_group_aaa == GetChildByName(n_BBB, \"aaa-group\")"
    );
    check_eq!(
        native_group_ccc,
        get_child_by_name(n_ccc, c"ccc-group".p()),
        c"native_group_ccc == GetChildByName(n_CCC, \"ccc-group\")"
    );
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_RETAINED_OBJECT_INFO: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_retained_object_info() {
    REGISTER_TEST_HEAP_SNAPSHOT_RETAINED_OBJECT_INFO.p().construct(
        Some(test_heap_snapshot_retained_object_info),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"HeapSnapshotRetainedObjectInfo".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_RETAINED_OBJECT_INFO.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderGraphBuilderForNativeSnapshotObjectId {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegularNode {
    pub base: EmbedderGraphNode,
    pub name: Ptr<i8>,
    pub size: usize,
    pub native_object: Ptr<rt::c_void>,
    pub wrapper_node: Ptr<EmbedderGraphNode>,
}

rt::derives!(RegularNode, base: EmbedderGraphNode);

impl RegularNode {
    #[inline]
    pub unsafe fn new(
        native_object: Ptr<rt::c_void>,
        name: Ptr<i8>,
        size: usize,
        wrapper_node: Ptr<EmbedderGraphNode>,
    ) -> Self {
        let mut this = Self { base: EmbedderGraphNode::new(), name, size, native_object, wrapper_node };
        this.vptr = Ptr::new(rt::table!(REGULAR_NODE_VTABLE));
        this
    }

    /// v8::EmbedderGraph::Node
    #[inline]
    pub unsafe fn name(&self) -> Ptr<i8> { self.name }

    #[inline]
    pub unsafe fn size_in_bytes(&self) -> usize { self.size }

    #[inline]
    pub unsafe fn wrapper_node(&self) -> Ptr<EmbedderGraphNode> { self.wrapper_node }

    #[inline]
    pub unsafe fn get_native_object(&self) -> Ptr<rt::c_void> {
        if !self.native_object.is_null() { self.native_object } else { self.p().cast() }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegularNodeVtable {
    pub destroy: unsafe fn(*mut RegularNode),
    pub delete: unsafe fn(*mut RegularNode),
    pub name: unsafe fn(*mut RegularNode) -> *const i8,
    pub size_in_bytes: unsafe fn(*mut RegularNode) -> usize,
    pub wrapper_node: unsafe fn(*mut RegularNode) -> *mut EmbedderGraphNode,
    pub is_root_node: unsafe fn(*mut RegularNode) -> bool,
    pub is_embedder_node: unsafe fn(*mut RegularNode) -> bool,
    pub name_prefix: unsafe fn(*mut RegularNode) -> *const i8,
    pub get_native_object: unsafe fn(*mut RegularNode) -> *mut rt::c_void,
    pub get_detachedness: unsafe fn(*mut RegularNode) -> u8,
    pub get_address: unsafe fn(*mut RegularNode) -> *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootNode {
    pub base: RegularNode,
}

rt::derives!(RootNode, base: RegularNode);

impl RootNode {
    #[inline]
    pub unsafe fn new(name: Ptr<i8>) -> Self {
        let mut this = Self { base: RegularNode::new(Ptr::null(), name, 0, Ptr::null()) };
        this.vptr = Ptr::new(rt::table!(ROOT_NODE_VTABLE));
        this
    }

    /// v8::EmbedderGraph::EmbedderNode
    #[inline]
    pub unsafe fn is_root_node(&self) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootNodeVtable {
    pub destroy: unsafe fn(*mut RootNode),
    pub delete: unsafe fn(*mut RootNode),
    pub name: unsafe fn(*mut RootNode) -> *const i8,
    pub size_in_bytes: unsafe fn(*mut RootNode) -> usize,
    pub wrapper_node: unsafe fn(*mut RootNode) -> *mut EmbedderGraphNode,
    pub is_root_node: unsafe fn(*mut RootNode) -> bool,
    pub is_embedder_node: unsafe fn(*mut RootNode) -> bool,
    pub name_prefix: unsafe fn(*mut RootNode) -> *const i8,
    pub get_native_object: unsafe fn(*mut RootNode) -> *mut rt::c_void,
    pub get_detachedness: unsafe fn(*mut RootNode) -> u8,
    pub get_address: unsafe fn(*mut RootNode) -> *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuildParameter {
    pub wrapper: Ptr<Persistent<String>>,
    pub native1: Ptr<rt::c_void>,
    pub native2: Ptr<rt::c_void>,
}

impl RegularNode {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<RegularNodeVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { EmbedderGraphNode::destroy(self); }
}

pub static REGULAR_NODE_VTABLE: rt::Const<(rt::VTable<RegularNodeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegularNodeVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        name: |p0| unsafe { (*p0).name().raw() as *const i8 },
        size_in_bytes: |p0| unsafe { (*p0).size_in_bytes() },
        wrapper_node: |p0| unsafe {
            let p_ = (*p0).wrapper_node();
            p_.raw()
        },
        is_root_node: |p0| unsafe { Ptr::new(p0 as *mut EmbedderGraphNode).is_root_node() },
        is_embedder_node: |p0| unsafe { Ptr::new(p0 as *mut EmbedderGraphNode).is_embedder_node() },
        name_prefix: |p0| unsafe { Ptr::new(p0 as *mut EmbedderGraphNode).name_prefix().raw() as *const i8 },
        get_native_object: |p0| unsafe { (*p0).get_native_object().raw() },
        get_detachedness: |p0| unsafe { Ptr::new(p0 as *mut EmbedderGraphNode).get_detachedness() as u8 },
        get_address: |p0| unsafe { Ptr::new(p0 as *mut EmbedderGraphNode).get_address().raw() as *const rt::c_void },
    },
},));

impl RootNode {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<RootNodeVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { RegularNode::destroy(self); }
}

pub static ROOT_NODE_VTABLE: rt::Const<(rt::VTable<RootNodeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RootNodeVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        name: |p0| unsafe { Ptr::new(p0 as *mut RegularNode).name().raw() as *const i8 },
        size_in_bytes: |p0| unsafe { Ptr::new(p0 as *mut RegularNode).size_in_bytes() },
        wrapper_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut RegularNode).wrapper_node();
            p_.raw()
        },
        is_root_node: |p0| unsafe { (*p0).is_root_node() },
        is_embedder_node: |p0| unsafe { Ptr::new(p0 as *mut EmbedderGraphNode).is_embedder_node() },
        name_prefix: |p0| unsafe { Ptr::new(p0 as *mut EmbedderGraphNode).name_prefix().raw() as *const i8 },
        get_native_object: |p0| unsafe { Ptr::new(p0 as *mut RegularNode).get_native_object().raw() },
        get_detachedness: |p0| unsafe { Ptr::new(p0 as *mut EmbedderGraphNode).get_detachedness() as u8 },
        get_address: |p0| unsafe { Ptr::new(p0 as *mut EmbedderGraphNode).get_address().raw() as *const rt::c_void },
    },
},));

impl EmbedderGraphBuilderForNativeSnapshotObjectId {
    #[inline]
    pub unsafe fn build_embedder_graph(isolate: Ptr<Isolate>, graph: Ptr<EmbedderGraph>, data: Ptr<rt::c_void>) {
        let parameter = data.cast::<BuildParameter>();
        let local_str = Local::<String>::make_persistent_base(isolate, parameter.wrapper.cast());
        let v8_node = graph.cast::<EmbedderGraphImpl>().v8_node(Ptr::to(&mut local_str.as_value()));
        check!(!v8_node.dyn_is_embedder_node(), c"!v8_node->IsEmbedderNode()");
        let root_node = graph.cast::<EmbedderGraphImpl>().add_node(unique_ptr::<
            EmbedderGraphNode,
            default_delete<EmbedderGraphNode>,
        >::from_unique_ptr_root_node(Ptr::to(
            &mut rt::scoped(unique_ptr::<RootNode, default_delete<RootNode>>::with_ptr(rt::new_at(
                rt::operator_new(size_of::<RootNode>()).cast::<RootNode>(),
                RootNode::new(c"root".p()),
            )))
            .0,
        )));
        let non_merged_node = graph.cast::<EmbedderGraphImpl>().add_node(unique_ptr::<
            EmbedderGraphNode,
            default_delete<EmbedderGraphNode>,
        >::from_unique_ptr(Ptr::to(
            &mut rt::scoped(unique_ptr::<RegularNode, default_delete<RegularNode>>::with_ptr(rt::new_at(
                rt::operator_new(size_of::<RegularNode>()).cast::<RegularNode>(),
                RegularNode::new(parameter.native1, c"non-merged".p(), 0, Ptr::null()),
            )))
            .0,
        )));
        let merged_node = graph.cast::<EmbedderGraphImpl>().add_node(unique_ptr::<
            EmbedderGraphNode,
            default_delete<EmbedderGraphNode>,
        >::from_unique_ptr(Ptr::to(
            &mut rt::scoped(unique_ptr::<RegularNode, default_delete<RegularNode>>::with_ptr(rt::new_at(
                rt::operator_new(size_of::<RegularNode>()).cast::<RegularNode>(),
                RegularNode::new(parameter.native2, c"merged".p(), 0, v8_node),
            )))
            .0,
        )));
        graph.cast::<EmbedderGraphImpl>().add_edge(root_node, non_merged_node, Ptr::null());
        graph.cast::<EmbedderGraphImpl>().add_edge(root_node, merged_node, Ptr::null());
    }

    pub unsafe fn build_embedder_graph_plain(p0: *mut Isolate, p1: *mut EmbedderGraph, p2: *mut rt::c_void) {
        Self::build_embedder_graph(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }
}

pub unsafe fn test_native_snapshot_object_id() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let heap_profiler = isolate.get_heap_profiler();
    rt::scoped!(Persistent<String>, wrapper = Persistent::with_isolate(isolate, v8_str(c"wrapper".p())));
    let mut native1: i32 = 0;
    let mut native2: i32 = 0;
    let mut parameter =
        BuildParameter { wrapper: wrapper.p(), native1: native1.p().cast(), native2: native2.p().cast() };
    heap_profiler.add_build_embedder_graph_callback(
        Some(EmbedderGraphBuilderForNativeSnapshotObjectId::build_embedder_graph_plain),
        parameter.p().cast(),
    );
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let non_merged_id = heap_profiler.get_object_id_void(native1.p().cast());
    let _cmp = HeapProfiler::UNKNOWN_OBJECT_ID != non_merged_id;
    rt::check!(_cmp, v8_fatal, c"v8::HeapProfiler::kUnknownObjectId != non_merged_id");
    let merged_id = heap_profiler.get_object_id_void(native2.p().cast());
    let _cmp = HeapProfiler::UNKNOWN_OBJECT_ID != merged_id;
    rt::check!(_cmp, v8_fatal, c"v8::HeapProfiler::kUnknownObjectId != merged_id");
    check_ne!(non_merged_id, merged_id, c"non_merged_id != merged_id");
    let non_merged_node = snapshot.get_node_by_id(non_merged_id);
    check_not_null!(non_merged_node, c"(non_merged_node) != nullptr");
    let merged_node = snapshot.get_node_by_id(merged_id);
    check_not_null!(merged_node, c"(merged_node) != nullptr");
    heap_profiler.clear_object_ids();
    let _cmp = HeapProfiler::UNKNOWN_OBJECT_ID == heap_profiler.get_object_id_void(native1.p().cast());
    rt::check!(_cmp, v8_fatal, c"v8::HeapProfiler::kUnknownObjectId == heap_profiler->GetObjectId(&native1)");
    let _cmp = HeapProfiler::UNKNOWN_OBJECT_ID == heap_profiler.get_object_id_void(native2.p().cast());
    rt::check!(_cmp, v8_fatal, c"v8::HeapProfiler::kUnknownObjectId == heap_profiler->GetObjectId(&native2)");
}

pub static REGISTER_TEST_NATIVE_SNAPSHOT_OBJECT_ID: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_native_snapshot_object_id() {
    REGISTER_TEST_NATIVE_SNAPSHOT_OBJECT_ID.p().construct(
        Some(test_native_snapshot_object_id),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"NativeSnapshotObjectId".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NATIVE_SNAPSHOT_OBJECT_ID.p());
}

pub unsafe fn test_native_snapshot_object_id_moving() {
    // Required to allow moving specific objects.
    rt::object!(manual_gc_scope = ManualGCScope::construct((*CC_TEST_ISOLATE.p()).cast()));
    let _manual_evacuation_candidate_selection_scope =
        rt::scoped(ManualEvacuationCandidatesSelectionScope::new(manual_gc_scope));
    // Concurrent allocation writes page flags in a racy way.
    V8_FLAGS.stress_concurrent_allocation.set(false);
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let heap_profiler = isolate.get_heap_profiler();
    heap_profiler.start_tracking_heap_objects(true);
    rt::scoped!(Persistent<String>, wrapper = Persistent::with_isolate(isolate, v8_str(c"wrapper".p())));
    let mut native1: i32 = 0;
    let mut native2: i32 = 0;
    let mut parameter =
        BuildParameter { wrapper: wrapper.p(), native1: native1.p().cast(), native2: native2.p().cast() };
    heap_profiler.add_build_embedder_graph_callback(
        Some(EmbedderGraphBuilderForNativeSnapshotObjectId::build_embedder_graph_plain),
        parameter.p().cast(),
    );
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let mut non_merged_id = heap_profiler.get_object_id_void(native1.p().cast());
    let _cmp = HeapProfiler::UNKNOWN_OBJECT_ID != non_merged_id;
    rt::check!(_cmp, v8_fatal, c"v8::HeapProfiler::kUnknownObjectId != non_merged_id");
    let mut merged_id = heap_profiler.get_object_id_void(native2.p().cast());
    let _cmp = HeapProfiler::UNKNOWN_OBJECT_ID != merged_id;
    rt::check!(_cmp, v8_fatal, c"v8::HeapProfiler::kUnknownObjectId != merged_id");
    check_ne!(non_merged_id, merged_id, c"non_merged_id != merged_id");
    let non_merged_node = snapshot.get_node_by_id(non_merged_id);
    check_not_null!(non_merged_node, c"(non_merged_node) != nullptr");
    let merged_node = snapshot.get_node_by_id(merged_id);
    check_not_null!(merged_node, c"(merged_node) != nullptr");
    {
        let _inner_scope = rt::scoped(HandleScope::new(isolate));
        let local = Local::make_persistent_base(isolate, wrapper.base.p());
        let internal = cast::<
            crate::src::objects::string::String,
            crate::src::objects::string::String,
            _,
            DirectHandle<crate::src::objects::string::String>,
        >(Utils::open_direct_handle_string(Local::cast_2(local).deref()));
        force_evacuation_candidate(NormalPage::from_heap_object(internal.deref().base));
    }
    invoke_major_gc(CcTest::heap());
    non_merged_id = heap_profiler.get_object_id_void(native1.p().cast());
    let _cmp = HeapProfiler::UNKNOWN_OBJECT_ID != non_merged_id;
    rt::check!(_cmp, v8_fatal, c"v8::HeapProfiler::kUnknownObjectId != non_merged_id");
    merged_id = heap_profiler.get_object_id_void(native2.p().cast());
    let _cmp = HeapProfiler::UNKNOWN_OBJECT_ID != merged_id;
    rt::check!(_cmp, v8_fatal, c"v8::HeapProfiler::kUnknownObjectId != merged_id");
    check_ne!(non_merged_id, merged_id, c"non_merged_id != merged_id");
    heap_profiler.stop_tracking_heap_objects();
}

pub static REGISTER_TEST_NATIVE_SNAPSHOT_OBJECT_ID_MOVING: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_native_snapshot_object_id_moving() {
    REGISTER_TEST_NATIVE_SNAPSHOT_OBJECT_ID_MOVING.p().construct(
        Some(test_native_snapshot_object_id_moving),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"NativeSnapshotObjectIdMoving".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NATIVE_SNAPSHOT_OBJECT_ID_MOVING.p());
}

pub unsafe fn test_native_snapshot_object_id_replaced() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let heap_profiler = isolate.get_heap_profiler();
    rt::scoped!(Persistent<String>, wrapper = Persistent::with_isolate(isolate, v8_str(c"wrapper".p())));
    let mut native1: i32 = 0;
    let mut native2: i32 = 0;
    let mut replacement: i32 = 0;
    let mut parameter =
        BuildParameter { wrapper: wrapper.p(), native1: native1.p().cast(), native2: native2.p().cast() };
    let callback: Option<unsafe fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)> =
        Some(EmbedderGraphBuilderForNativeSnapshotObjectId::build_embedder_graph_plain);
    heap_profiler.add_build_embedder_graph_callback(callback, parameter.p().cast());
    check!(
        validate_snapshot(heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new())), 3),
        c"ValidateSnapshot(heap_profiler->TakeHeapSnapshot())"
    );
    let wrapper_id = heap_profiler.get_object_id_void(native2.p().cast());
    let _cmp = HeapProfiler::UNKNOWN_OBJECT_ID != wrapper_id;
    rt::check!(_cmp, v8_fatal, c"v8::HeapProfiler::kUnknownObjectId != wrapper_id");
    check_eq!(
        wrapper_id,
        heap_profiler.get_object_id(Local::from_local(wrapper.get(isolate))),
        c"wrapper_id == heap_profiler->GetObjectId(wrapper.Get(isolate))"
    );
    check!(
        validate_snapshot(heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new())), 3),
        c"ValidateSnapshot(heap_profiler->TakeHeapSnapshot())"
    );
    check_eq!(
        wrapper_id,
        heap_profiler.get_object_id_void(native2.p().cast()),
        c"wrapper_id == heap_profiler->GetObjectId(&native2)"
    );
    check_eq!(
        wrapper_id,
        heap_profiler.get_object_id(Local::from_local(wrapper.get(isolate))),
        c"wrapper_id == heap_profiler->GetObjectId(wrapper.Get(isolate))"
    );
    parameter.native2 = replacement.p().cast();
    check!(
        validate_snapshot(heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new())), 3),
        c"ValidateSnapshot(heap_profiler->TakeHeapSnapshot())"
    );
    check_eq!(
        wrapper_id,
        heap_profiler.get_object_id_void(replacement.p().cast()),
        c"wrapper_id == heap_profiler->GetObjectId(&replacement)"
    );
    check_eq!(
        wrapper_id,
        heap_profiler.get_object_id(Local::from_local(wrapper.get(isolate))),
        c"wrapper_id == heap_profiler->GetObjectId(wrapper.Get(isolate))"
    );
    let _cmp = HeapProfiler::UNKNOWN_OBJECT_ID == heap_profiler.get_object_id_void(native2.p().cast());
    rt::check!(_cmp, v8_fatal, c"v8::HeapProfiler::kUnknownObjectId == heap_profiler->GetObjectId(&native2)");
    heap_profiler.remove_build_embedder_graph_callback(callback, parameter.p().cast());
    check!(
        validate_snapshot(heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new())), 3),
        c"ValidateSnapshot(heap_profiler->TakeHeapSnapshot())"
    );
    let _cmp = HeapProfiler::UNKNOWN_OBJECT_ID == heap_profiler.get_object_id_void(replacement.p().cast());
    rt::check!(_cmp, v8_fatal, c"v8::HeapProfiler::kUnknownObjectId == heap_profiler->GetObjectId(&replacement)");
}

pub static REGISTER_TEST_NATIVE_SNAPSHOT_OBJECT_ID_REPLACED: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_native_snapshot_object_id_replaced() {
    REGISTER_TEST_NATIVE_SNAPSHOT_OBJECT_ID_REPLACED.p().construct(
        Some(test_native_snapshot_object_id_replaced),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"NativeSnapshotObjectIdReplaced".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NATIVE_SNAPSHOT_OBJECT_ID_REPLACED.p());
}

pub unsafe fn test_native_snapshot_object_id_unmerged() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let heap_profiler = isolate.get_heap_profiler();
    rt::scoped!(Persistent<String>, wrapper = Persistent::with_isolate(isolate, v8_str(c"wrapper".p())));
    let mut native1: i32 = 0;
    let mut native2: i32 = 0;
    let mut replacement: i32 = 0;
    let mut parameter =
        BuildParameter { wrapper: wrapper.p(), native1: native1.p().cast(), native2: native2.p().cast() };
    let callback: Option<unsafe fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)> =
        Some(EmbedderGraphBuilderForNativeSnapshotObjectId::build_embedder_graph_plain);
    heap_profiler.add_build_embedder_graph_callback(callback, parameter.p().cast());
    check!(
        validate_snapshot(heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new())), 3),
        c"ValidateSnapshot(heap_profiler->TakeHeapSnapshot())"
    );
    let wrapper_id = heap_profiler.get_object_id_void(native2.p().cast());
    let _cmp = HeapProfiler::UNKNOWN_OBJECT_ID != wrapper_id;
    rt::check!(_cmp, v8_fatal, c"v8::HeapProfiler::kUnknownObjectId != wrapper_id");
    check_eq!(
        wrapper_id,
        heap_profiler.get_object_id(Local::from_local(wrapper.get(isolate))),
        c"wrapper_id == heap_profiler->GetObjectId(wrapper.Get(isolate))"
    );
    // The old native object stays in the graph without its former wrapper.
    parameter.native1 = native2.p().cast();
    parameter.native2 = replacement.p().cast();
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let unmerged_id = heap_profiler.get_object_id_void(native2.p().cast());
    let _cmp = HeapProfiler::UNKNOWN_OBJECT_ID != unmerged_id;
    rt::check!(_cmp, v8_fatal, c"v8::HeapProfiler::kUnknownObjectId != unmerged_id");
    check_ne!(wrapper_id, unmerged_id, c"wrapper_id != unmerged_id");
    check_not_null!(snapshot.get_node_by_id(unmerged_id), c"(snapshot->GetNodeById(unmerged_id)) != nullptr");
    check_eq!(
        wrapper_id,
        heap_profiler.get_object_id_void(replacement.p().cast()),
        c"wrapper_id == heap_profiler->GetObjectId(&replacement)"
    );
    check_eq!(
        wrapper_id,
        heap_profiler.get_object_id(Local::from_local(wrapper.get(isolate))),
        c"wrapper_id == heap_profiler->GetObjectId(wrapper.Get(isolate))"
    );
    check_not_null!(snapshot.get_node_by_id(wrapper_id), c"(snapshot->GetNodeById(wrapper_id)) != nullptr");
    heap_profiler.remove_build_embedder_graph_callback(callback, parameter.p().cast());
}

pub static REGISTER_TEST_NATIVE_SNAPSHOT_OBJECT_ID_UNMERGED: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_native_snapshot_object_id_unmerged() {
    REGISTER_TEST_NATIVE_SNAPSHOT_OBJECT_ID_UNMERGED.p().construct(
        Some(test_native_snapshot_object_id_unmerged),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"NativeSnapshotObjectIdUnmerged".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NATIVE_SNAPSHOT_OBJECT_ID_UNMERGED.p());
}

pub unsafe fn test_delete_all_heap_snapshots() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let heap_profiler = env.isolate().get_heap_profiler();
    check_eq!(0, heap_profiler.get_snapshot_count(), c"0 == heap_profiler->GetSnapshotCount()");
    heap_profiler.delete_all_heap_snapshots();
    check_eq!(0, heap_profiler.get_snapshot_count(), c"0 == heap_profiler->GetSnapshotCount()");
    check_2!(
        heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new())),
        c"heap_profiler->TakeHeapSnapshot()"
    );
    check_eq!(1, heap_profiler.get_snapshot_count(), c"1 == heap_profiler->GetSnapshotCount()");
    heap_profiler.delete_all_heap_snapshots();
    check_eq!(0, heap_profiler.get_snapshot_count(), c"0 == heap_profiler->GetSnapshotCount()");
    check_2!(
        heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new())),
        c"heap_profiler->TakeHeapSnapshot()"
    );
    check_2!(
        heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new())),
        c"heap_profiler->TakeHeapSnapshot()"
    );
    check_eq!(2, heap_profiler.get_snapshot_count(), c"2 == heap_profiler->GetSnapshotCount()");
    heap_profiler.delete_all_heap_snapshots();
    check_eq!(0, heap_profiler.get_snapshot_count(), c"0 == heap_profiler->GetSnapshotCount()");
}

pub static REGISTER_TEST_DELETE_ALL_HEAP_SNAPSHOTS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_delete_all_heap_snapshots() {
    REGISTER_TEST_DELETE_ALL_HEAP_SNAPSHOTS.p().construct(
        Some(test_delete_all_heap_snapshots),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"DeleteAllHeapSnapshots".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_DELETE_ALL_HEAP_SNAPSHOTS.p());
}

pub unsafe fn find_heap_snapshot(profiler: Ptr<HeapProfiler>, snapshot: Ptr<HeapSnapshot>) -> bool {
    let length = profiler.get_snapshot_count();
    for i in 0..length {
        if snapshot == profiler.get_heap_snapshot(i) {
            return true;
        }
    }
    false
}

pub unsafe fn test_delete_heap_snapshot() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let heap_profiler = env.isolate().get_heap_profiler();
    check_eq!(0, heap_profiler.get_snapshot_count(), c"0 == heap_profiler->GetSnapshotCount()");
    let s1 = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check_2!(s1, c"s1");
    check_eq!(1, heap_profiler.get_snapshot_count(), c"1 == heap_profiler->GetSnapshotCount()");
    check!(find_heap_snapshot(heap_profiler, s1), c"FindHeapSnapshot(heap_profiler, s1)");
    s1.delete();
    check_eq!(0, heap_profiler.get_snapshot_count(), c"0 == heap_profiler->GetSnapshotCount()");
    check!(!find_heap_snapshot(heap_profiler, s1), c"!FindHeapSnapshot(heap_profiler, s1)");
    let s2 = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check_2!(s2, c"s2");
    check_eq!(1, heap_profiler.get_snapshot_count(), c"1 == heap_profiler->GetSnapshotCount()");
    check!(find_heap_snapshot(heap_profiler, s2), c"FindHeapSnapshot(heap_profiler, s2)");
    let s3 = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check_2!(s3, c"s3");
    check_eq!(2, heap_profiler.get_snapshot_count(), c"2 == heap_profiler->GetSnapshotCount()");
    check_ne!(s2, s3, c"s2 != s3");
    check!(find_heap_snapshot(heap_profiler, s3), c"FindHeapSnapshot(heap_profiler, s3)");
    s2.delete();
    check_eq!(1, heap_profiler.get_snapshot_count(), c"1 == heap_profiler->GetSnapshotCount()");
    check!(!find_heap_snapshot(heap_profiler, s2), c"!FindHeapSnapshot(heap_profiler, s2)");
    check!(find_heap_snapshot(heap_profiler, s3), c"FindHeapSnapshot(heap_profiler, s3)");
    s3.delete();
    check_eq!(0, heap_profiler.get_snapshot_count(), c"0 == heap_profiler->GetSnapshotCount()");
    check!(!find_heap_snapshot(heap_profiler, s3), c"!FindHeapSnapshot(heap_profiler, s3)");
}

pub static REGISTER_TEST_DELETE_HEAP_SNAPSHOT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_delete_heap_snapshot() {
    REGISTER_TEST_DELETE_HEAP_SNAPSHOT.p().construct(
        Some(test_delete_heap_snapshot),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"DeleteHeapSnapshot".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_DELETE_HEAP_SNAPSHOT.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextNameResolver {
    pub base: HeapProfilerContextNameResolver,
}

rt::derives!(ContextNameResolver, base: HeapProfilerContextNameResolver);

impl ContextNameResolver {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: HeapProfilerContextNameResolver::new() };
        this.vptr = Ptr::new(rt::table!(CONTEXT_NAME_RESOLVER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapProfilerContextNameResolver::destroy(self); }

    #[inline]
    pub unsafe fn get_name(&self, context: Local<Context>) -> Ptr<i8> { c"Native context name".p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextNameResolverVtable {
    pub get_name: unsafe fn(*mut ContextNameResolver, usize) -> *const i8,
    pub destroy: unsafe fn(*mut ContextNameResolver),
    pub delete: unsafe fn(*mut ContextNameResolver),
}

pub static CONTEXT_NAME_RESOLVER_VTABLE: rt::Const<(rt::VTable<ContextNameResolverVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ContextNameResolverVtable {
            get_name: |p0, p1| unsafe { (*p0).get_name(rt::same_bytes(p1)).raw() as *const i8 },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

pub unsafe fn test_context_name_simple() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let heap_profiler = env.isolate().get_heap_profiler();
    compile_run_str(c"document = { URL:\"abcdefgh\" };".p());
    let mut name_resolver = ContextNameResolver::new();
    let snapshot =
        heap_profiler.take_heap_snapshot_activity_control(Ptr::null(), name_resolver.p().cast(), true, false);
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let native_context = get_native_context(snapshot);
    check_not_null!(native_context, c"(native_context) != nullptr");
    let _cmp = cmp_eq_impl_string_2(
        Ptr::to(
            &mut rt::scoped(string::with_value(
                c"system / NativeContext / Native context name".p(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ),
        Ptr::to(&mut rt::scoped(string::with_value(get_name(native_context), rt::zeroed!(allocator<i8>))).0),
    );
    rt::check!(
        _cmp,
        v8_fatal,
        c"std::string(\"system / NativeContext / Native context name\") == std::string(GetName(native_context))"
    );
    let global = get_global_object(snapshot, true);
    check_not_null!(global, c"(global) != nullptr");
    let _cmp = cmp_eq_impl_string_2(
        Ptr::to(
            &mut rt::scoped(string::with_value(
                c"Object [JSGlobalObject] / Native context name".p(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ),
        Ptr::to(&mut rt::scoped(string::with_value(get_name(global), rt::zeroed!(allocator<i8>))).0),
    );
    rt::check!(
        _cmp,
        v8_fatal,
        c"std::string(\"Object [JSGlobalObject] / Native context name\") == std::string(GetName(global))"
    );
    let global_proxy =
        get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Internal, c"global_proxy".p());
    check_not_null!(global_proxy, c"(global_proxy) != nullptr");
    let _cmp = cmp_eq_impl_string_2(
        Ptr::to(
            &mut rt::scoped(string::with_value(
                c"Object [JSGlobalProxy] / Native context name".p(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ),
        Ptr::to(&mut rt::scoped(string::with_value(get_name(global_proxy), rt::zeroed!(allocator<i8>))).0),
    );
    rt::check!(
        _cmp,
        v8_fatal,
        c"std::string(\"Object [JSGlobalProxy] / Native context name\") == std::string(GetName(global_proxy))"
    );
}

pub static REGISTER_TEST_CONTEXT_NAME_SIMPLE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_context_name_simple() {
    REGISTER_TEST_CONTEXT_NAME_SIMPLE.p().construct(
        Some(test_context_name_simple),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"ContextNameSimple".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CONTEXT_NAME_SIMPLE.p());
}

pub unsafe fn test_context_name() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let global_constructor = FunctionTemplate::make(
        isolate,
        None,
        Local::new(),
        Local::new(),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
        Ptr::null(),
        0,
        0,
        0,
    );
    global_constructor.set_class_name(v8_str(c"MyGlobal".p()));
    let global_template = ObjectTemplate::make(isolate, global_constructor);
    rt::object!(env = LocalContext::construct_with_isolate(isolate, Ptr::null(), global_template, Local::new()));
    let heap_profiler = env.isolate().get_heap_profiler();
    compile_run_str(c"document = { URL:\"abcdefgh\" };".p());
    let mut name_resolver = ContextNameResolver::new();
    let snapshot =
        heap_profiler.take_heap_snapshot_activity_control(Ptr::null(), name_resolver.p().cast(), true, false);
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let native_context = get_native_context(snapshot);
    check_not_null!(native_context, c"(native_context) != nullptr");
    let _cmp = cmp_eq_impl_string_2(
        Ptr::to(
            &mut rt::scoped(string::with_value(
                c"system / NativeContext / Native context name".p(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ),
        Ptr::to(&mut rt::scoped(string::with_value(get_name(native_context), rt::zeroed!(allocator<i8>))).0),
    );
    rt::check!(
        _cmp,
        v8_fatal,
        c"std::string(\"system / NativeContext / Native context name\") == std::string(GetName(native_context))"
    );
    let global = get_global_object(snapshot, false);
    check_not_null!(global, c"(global) != nullptr");
    let _cmp = cmp_eq_impl_string_2(
        Ptr::to(
            &mut rt::scoped(string::with_value(
                c"MyGlobal [JSGlobalObject] / Native context name".p(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ),
        Ptr::to(&mut rt::scoped(string::with_value(get_name(global), rt::zeroed!(allocator<i8>))).0),
    );
    rt::check!(
        _cmp,
        v8_fatal,
        c"std::string(\"MyGlobal [JSGlobalObject] / Native context name\") == std::string(GetName(global))"
    );
    let global_proxy =
        get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Internal, c"global_proxy".p());
    check_not_null!(global_proxy, c"(global_proxy) != nullptr");
    let _cmp = cmp_eq_impl_string_2(
        Ptr::to(
            &mut rt::scoped(string::with_value(
                c"MyGlobal [JSGlobalProxy] / Native context name".p(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ),
        Ptr::to(&mut rt::scoped(string::with_value(get_name(global_proxy), rt::zeroed!(allocator<i8>))).0),
    );
    rt::check!(
        _cmp,
        v8_fatal,
        c"std::string(\"MyGlobal [JSGlobalProxy] / Native context name\") == std::string(GetName(global_proxy))"
    );
}

pub static REGISTER_TEST_CONTEXT_NAME: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_context_name() {
    REGISTER_TEST_CONTEXT_NAME.p().construct(
        Some(test_context_name),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"ContextName".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CONTEXT_NAME.p());
}

pub unsafe fn test_context_name_detached() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let global_constructor = FunctionTemplate::make(
        isolate,
        None,
        Local::new(),
        Local::new(),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
        Ptr::null(),
        0,
        0,
        0,
    );
    global_constructor.set_class_name(v8_str(c"MyGlobal".p()));
    let global_template = ObjectTemplate::make(isolate, global_constructor);
    rt::object!(env = LocalContext::construct_with_isolate(isolate, Ptr::null(), global_template, Local::new()));
    let heap_profiler = env.isolate().get_heap_profiler();
    compile_run_str(c"document = { URL:\"abcdefgh\" };".p());
    env.arrow().detach_global();
    let mut name_resolver = ContextNameResolver::new();
    let snapshot =
        heap_profiler.take_heap_snapshot_activity_control(Ptr::null(), name_resolver.p().cast(), true, false);
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let native_context = get_native_context(snapshot);
    check_not_null!(native_context, c"(native_context) != nullptr");
    let _cmp = cmp_eq_impl_string_2(
        Ptr::to(
            &mut rt::scoped(string::with_value(
                c"system / NativeContext / Native context name".p(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ),
        Ptr::to(&mut rt::scoped(string::with_value(get_name(native_context), rt::zeroed!(allocator<i8>))).0),
    );
    rt::check!(
        _cmp,
        v8_fatal,
        c"std::string(\"system / NativeContext / Native context name\") == std::string(GetName(native_context))"
    );
    let global = get_global_object(snapshot, false);
    check_not_null!(global, c"(global) != nullptr");
    let _cmp = cmp_eq_impl_string_2(
        Ptr::to(
            &mut rt::scoped(string::with_value(
                c"MyGlobal [JSGlobalObject] / Native context name".p(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ),
        Ptr::to(&mut rt::scoped(string::with_value(get_name(global), rt::zeroed!(allocator<i8>))).0),
    );
    rt::check!(
        _cmp,
        v8_fatal,
        c"std::string(\"MyGlobal [JSGlobalObject] / Native context name\") == std::string(GetName(global))"
    );
    let global_proxy =
        get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Internal, c"global_proxy".p());
    check_not_null!(global_proxy, c"(global_proxy) != nullptr");
    let _cmp = cmp_eq_impl_string_2(
        Ptr::to(
            &mut rt::scoped(string::with_value(c"Object [JSGlobalProxy] / <detached>".p(), rt::zeroed!(allocator<i8>)))
                .0,
        ),
        Ptr::to(&mut rt::scoped(string::with_value(get_name(global_proxy), rt::zeroed!(allocator<i8>))).0),
    );
    rt::check!(
        _cmp,
        v8_fatal,
        c"std::string(\"Object [JSGlobalProxy] / <detached>\") == std::string(GetName(global_proxy))"
    );
}

pub static REGISTER_TEST_CONTEXT_NAME_DETACHED: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_context_name_detached() {
    REGISTER_TEST_CONTEXT_NAME_DETACHED.p().construct(
        Some(test_context_name_detached),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"ContextNameDetached".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CONTEXT_NAME_DETACHED.p());
}

pub unsafe fn test_global_object_fields() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let heap_profiler = env.isolate().get_heap_profiler();
    compile_run_str(c"obj = {};".p());
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let global_proxy =
        get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Internal, c"global_proxy".p());
    check_2!(global_proxy, c"global_proxy");
}

pub static REGISTER_TEST_GLOBAL_OBJECT_FIELDS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_global_object_fields() {
    REGISTER_TEST_GLOBAL_OBJECT_FIELDS.p().construct(
        Some(test_global_object_fields),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"GlobalObjectFields".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_GLOBAL_OBJECT_FIELDS.p());
}

pub unsafe fn test_no_handle_leaks() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let heap_profiler = env.isolate().get_heap_profiler();
    compile_run_str(c"document = { URL:\"abcdefgh\" };".p());
    let isolate = CcTest::i_isolate();
    let count_before = handles::HandleScope::number_of_handles(isolate);
    heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    let count_after = handles::HandleScope::number_of_handles(isolate);
    check_eq!(count_before, count_after, c"count_before == count_after");
}

pub static REGISTER_TEST_NO_HANDLE_LEAKS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_no_handle_leaks() {
    REGISTER_TEST_NO_HANDLE_LEAKS.p().construct(
        Some(test_no_handle_leaks),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"NoHandleLeaks".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NO_HANDLE_LEAKS.p());
}

pub unsafe fn test_nodes_iteration() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let heap_profiler = env.isolate().get_heap_profiler();
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    check_2!(global, c"global");
    // Verify that we can find this object by iteration.
    let nodes_count = snapshot.get_nodes_count();
    let mut count: i32 = 0;
    for i in 0..nodes_count {
        if snapshot.get_node(i) == global {
            count = count.wrapping_add(1);
        }
    }
    check_eq!(1, count, c"1 == count");
}

pub static REGISTER_TEST_NODES_ITERATION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_nodes_iteration() {
    REGISTER_TEST_NODES_ITERATION.p().construct(
        Some(test_nodes_iteration),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"NodesIteration".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NODES_ITERATION.p());
}

pub unsafe fn test_get_heap_value_for_node() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let heap_profiler = env.isolate().get_heap_profiler();
    compile_run_str(c"a = { s_prop: 'value', n_prop: 'value2' };".p());
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    check!(
        heap_profiler.find_object_by_id(global.get_id()).is_object(),
        c"heap_profiler->FindObjectById(global->GetId())->IsObject()"
    );
    let js_global = get_hidden_prototype(env.isolate(), env.arrow().global());
    let _cmp = cmp_eq_impl_local_2(js_global.p(), Ptr::to(&mut heap_profiler.find_object_by_id(global.get_id())));
    rt::check!(_cmp, v8_fatal, c"js_global == heap_profiler->FindObjectById(global->GetId())");
    let obj = get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Property, c"a".p());
    check!(
        heap_profiler.find_object_by_id(obj.get_id()).is_object(),
        c"heap_profiler->FindObjectById(obj->GetId())->IsObject()"
    );
    let js_obj = Ptr::to(&mut js_global.get(env.local(), Local::from_local(v8_str(c"a".p())))).to_local_checked().as_();
    let _cmp = cmp_eq_impl_local_2(js_obj.p(), Ptr::to(&mut heap_profiler.find_object_by_id(obj.get_id())));
    rt::check!(_cmp, v8_fatal, c"js_obj == heap_profiler->FindObjectById(obj->GetId())");
    let s_prop = get_property(env.isolate(), obj, v8_profiler::HeapGraphEdgeType::Property, c"s_prop".p());
    let js_s_prop =
        Ptr::to(&mut js_obj.get(env.local(), Local::from_local(v8_str(c"s_prop".p())))).to_local_checked().as_string();
    let _cmp = cmp_eq_impl_local_2(js_s_prop.p(), Ptr::to(&mut heap_profiler.find_object_by_id(s_prop.get_id())));
    rt::check!(_cmp, v8_fatal, c"js_s_prop == heap_profiler->FindObjectById(s_prop->GetId())");
    let n_prop = get_property(env.isolate(), obj, v8_profiler::HeapGraphEdgeType::Property, c"n_prop".p());
    let js_n_prop =
        Ptr::to(&mut js_obj.get(env.local(), Local::from_local(v8_str(c"n_prop".p())))).to_local_checked().as_string();
    let _cmp = cmp_eq_impl_local_2(js_n_prop.p(), Ptr::to(&mut heap_profiler.find_object_by_id(n_prop.get_id())));
    rt::check!(_cmp, v8_fatal, c"js_n_prop == heap_profiler->FindObjectById(n_prop->GetId())");
}

pub static REGISTER_TEST_GET_HEAP_VALUE_FOR_NODE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_get_heap_value_for_node() {
    REGISTER_TEST_GET_HEAP_VALUE_FOR_NODE.p().construct(
        Some(test_get_heap_value_for_node),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"GetHeapValueForNode".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_GET_HEAP_VALUE_FOR_NODE.p());
}

pub unsafe fn test_get_heap_value_for_deleted_object() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let heap_profiler = env.isolate().get_heap_profiler();
    // It is impossible to delete a global property, so we are about to delete a
    // property of the "a" object. Also, the "p" object can't be an empty one
    // because the empty object is static and isn't actually deleted.
    compile_run_str(c"a = { p: { r: {} } };".p());
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let obj = get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Property, c"a".p());
    let prop = get_property(env.isolate(), obj, v8_profiler::HeapGraphEdgeType::Property, c"p".p());
    {
        // Perform the check inside a nested local scope to avoid creating a
        // reference to the object we are deleting.
        let _inner_scope = rt::scoped(HandleScope::new(env.isolate()));
        check!(
            heap_profiler.find_object_by_id(prop.get_id()).is_object(),
            c"heap_profiler->FindObjectById(prop->GetId())->IsObject()"
        );
    }
    compile_run_str(c"delete a.p;".p());
    // Exclude the stack during object finding, so that conservative stack
    // scanning may not accidentally mark the object as reachable.
    let heap = env.isolate().cast::<isolate::Isolate>().heap_mut();
    rt::object!(no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(heap));
    check!(
        heap_profiler.find_object_by_id(prop.get_id()).base.is_empty(),
        c"heap_profiler->FindObjectById(prop->GetId()).IsEmpty()"
    );
}

pub static REGISTER_TEST_GET_HEAP_VALUE_FOR_DELETED_OBJECT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_get_heap_value_for_deleted_object() {
    REGISTER_TEST_GET_HEAP_VALUE_FOR_DELETED_OBJECT.p().construct(
        Some(test_get_heap_value_for_deleted_object),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"GetHeapValueForDeletedObject".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_GET_HEAP_VALUE_FOR_DELETED_OBJECT.p());
}

pub unsafe fn string_cmp(ref_: Ptr<i8>, act: Tagged<crate::src::objects::string::String>) -> i32 {
    rt::scoped!(UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>, s_act = act.to_c_string(Ptr::null()));
    let result = strcmp(ref_.raw(), s_act.get().raw());
    if result != 0 {
        rt::fprintf(*stderr.p(), c"Expected: \"%s\", Actual: \"%s\"\n".p(), rt::va!(ref_, s_act.get()));
    }
    result
}

pub unsafe fn test_get_constructor() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let i_isolate = env.isolate().cast::<isolate::Isolate>();
    compile_run_str(c"function Constructor1() {};\nvar obj1 = new Constructor1();\nvar Constructor2 = function() {};\nvar obj2 = new Constructor2();\nvar obj3 = {};\nobj3.__proto__ = { constructor: function Constructor3() {} };\nvar obj4 = {};\n// Slow properties\nfor (var i=0; i<2000; ++i) obj4[\"p\" + i] = i;\nobj4.__proto__ = { constructor: function Constructor4() {} };\nvar obj5 = {};\nvar obj6 = {};\nobj6.constructor = 6;".p());
    let js_global = get_hidden_prototype(env.isolate(), env.arrow().global());
    let obj1 =
        Ptr::to(&mut js_global.get(env.local(), Local::from_local(v8_str(c"obj1".p())))).to_local_checked().as_();
    let js_obj1 =
        cast::<JSObject, JSReceiver, _, DirectHandle<JSObject>>(Utils::open_direct_handle_object(obj1.deref()));
    check!(
        !V8HeapExplorer::get_constructor(i_isolate, Tagged::from_tagged(js_obj1.deref())).base.is_null(),
        c"!i::V8HeapExplorer::GetConstructor(i_isolate, *js_obj1).is_null()"
    );
    let obj2 =
        Ptr::to(&mut js_global.get(env.local(), Local::from_local(v8_str(c"obj2".p())))).to_local_checked().as_();
    let js_obj2 =
        cast::<JSObject, JSReceiver, _, DirectHandle<JSObject>>(Utils::open_direct_handle_object(obj2.deref()));
    check!(
        !V8HeapExplorer::get_constructor(i_isolate, Tagged::from_tagged(js_obj2.deref())).base.is_null(),
        c"!i::V8HeapExplorer::GetConstructor(i_isolate, *js_obj2).is_null()"
    );
    let obj3 =
        Ptr::to(&mut js_global.get(env.local(), Local::from_local(v8_str(c"obj3".p())))).to_local_checked().as_();
    let js_obj3 =
        cast::<JSObject, JSReceiver, _, DirectHandle<JSObject>>(Utils::open_direct_handle_object(obj3.deref()));
    check!(
        !V8HeapExplorer::get_constructor(i_isolate, Tagged::from_tagged(js_obj3.deref())).base.is_null(),
        c"!i::V8HeapExplorer::GetConstructor(i_isolate, *js_obj3).is_null()"
    );
    let obj4 =
        Ptr::to(&mut js_global.get(env.local(), Local::from_local(v8_str(c"obj4".p())))).to_local_checked().as_();
    let js_obj4 =
        cast::<JSObject, JSReceiver, _, DirectHandle<JSObject>>(Utils::open_direct_handle_object(obj4.deref()));
    check!(
        !V8HeapExplorer::get_constructor(i_isolate, Tagged::from_tagged(js_obj4.deref())).base.is_null(),
        c"!i::V8HeapExplorer::GetConstructor(i_isolate, *js_obj4).is_null()"
    );
    let obj5 =
        Ptr::to(&mut js_global.get(env.local(), Local::from_local(v8_str(c"obj5".p())))).to_local_checked().as_();
    let js_obj5 =
        cast::<JSObject, JSReceiver, _, DirectHandle<JSObject>>(Utils::open_direct_handle_object(obj5.deref()));
    check!(
        V8HeapExplorer::get_constructor(i_isolate, Tagged::from_tagged(js_obj5.deref())).base.is_null(),
        c"i::V8HeapExplorer::GetConstructor(i_isolate, *js_obj5).is_null()"
    );
    let obj6 =
        Ptr::to(&mut js_global.get(env.local(), Local::from_local(v8_str(c"obj6".p())))).to_local_checked().as_();
    let js_obj6 =
        cast::<JSObject, JSReceiver, _, DirectHandle<JSObject>>(Utils::open_direct_handle_object(obj6.deref()));
    check!(
        V8HeapExplorer::get_constructor(i_isolate, Tagged::from_tagged(js_obj6.deref())).base.is_null(),
        c"i::V8HeapExplorer::GetConstructor(i_isolate, *js_obj6).is_null()"
    );
}

pub static REGISTER_TEST_GET_CONSTRUCTOR: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_get_constructor() {
    REGISTER_TEST_GET_CONSTRUCTOR.p().construct(
        Some(test_get_constructor),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"GetConstructor".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_GET_CONSTRUCTOR.p());
}

pub unsafe fn test_get_constructor_name() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let i_isolate = env.isolate().cast::<isolate::Isolate>();
    compile_run_str(c"function Constructor1() {};\nvar obj1 = new Constructor1();\nvar Constructor2 = function() {};\nvar obj2 = new Constructor2();\nvar obj3 = {};\nobj3.__proto__ = { constructor: function Constructor3() {} };\nvar obj4 = {};\n// Slow properties\nfor (var i=0; i<2000; ++i) obj4[\"p\" + i] = i;\nobj4.__proto__ = { constructor: function Constructor4() {} };\nvar obj5 = {};\nvar obj6 = {};\nobj6.constructor = 6;".p());
    let js_global = get_hidden_prototype(env.isolate(), env.arrow().global());
    let obj1 =
        Ptr::to(&mut js_global.get(env.local(), Local::from_local(v8_str(c"obj1".p())))).to_local_checked().as_();
    let js_obj1 =
        cast::<JSObject, JSReceiver, _, DirectHandle<JSObject>>(Utils::open_direct_handle_object(obj1.deref()));
    check_eq!(
        0,
        string_cmp(c"Constructor1".p(), V8HeapExplorer::get_constructor_name(i_isolate, js_obj1.deref())),
        c"0 == StringCmp(\"Constructor1\", i::V8HeapExplorer::GetConstructorName( i_isolate, *js_obj1))"
    );
    let obj2 =
        Ptr::to(&mut js_global.get(env.local(), Local::from_local(v8_str(c"obj2".p())))).to_local_checked().as_();
    let js_obj2 =
        cast::<JSObject, JSReceiver, _, DirectHandle<JSObject>>(Utils::open_direct_handle_object(obj2.deref()));
    check_eq!(
        0,
        string_cmp(c"Constructor2".p(), V8HeapExplorer::get_constructor_name(i_isolate, js_obj2.deref())),
        c"0 == StringCmp(\"Constructor2\", i::V8HeapExplorer::GetConstructorName( i_isolate, *js_obj2))"
    );
    let obj3 =
        Ptr::to(&mut js_global.get(env.local(), Local::from_local(v8_str(c"obj3".p())))).to_local_checked().as_();
    let js_obj3 =
        cast::<JSObject, JSReceiver, _, DirectHandle<JSObject>>(Utils::open_direct_handle_object(obj3.deref()));
    check_eq!(
        0,
        string_cmp(c"Constructor3".p(), V8HeapExplorer::get_constructor_name(i_isolate, js_obj3.deref())),
        c"0 == StringCmp(\"Constructor3\", i::V8HeapExplorer::GetConstructorName( i_isolate, *js_obj3))"
    );
    let obj4 =
        Ptr::to(&mut js_global.get(env.local(), Local::from_local(v8_str(c"obj4".p())))).to_local_checked().as_();
    let js_obj4 =
        cast::<JSObject, JSReceiver, _, DirectHandle<JSObject>>(Utils::open_direct_handle_object(obj4.deref()));
    check_eq!(
        0,
        string_cmp(c"Constructor4".p(), V8HeapExplorer::get_constructor_name(i_isolate, js_obj4.deref())),
        c"0 == StringCmp(\"Constructor4\", i::V8HeapExplorer::GetConstructorName( i_isolate, *js_obj4))"
    );
    let obj5 =
        Ptr::to(&mut js_global.get(env.local(), Local::from_local(v8_str(c"obj5".p())))).to_local_checked().as_();
    let js_obj5 =
        cast::<JSObject, JSReceiver, _, DirectHandle<JSObject>>(Utils::open_direct_handle_object(obj5.deref()));
    check_eq!(
        0,
        string_cmp(c"Object".p(), V8HeapExplorer::get_constructor_name(i_isolate, js_obj5.deref())),
        c"0 == StringCmp(\"Object\", i::V8HeapExplorer::GetConstructorName( i_isolate, *js_obj5))"
    );
    let obj6 =
        Ptr::to(&mut js_global.get(env.local(), Local::from_local(v8_str(c"obj6".p())))).to_local_checked().as_();
    let js_obj6 =
        cast::<JSObject, JSReceiver, _, DirectHandle<JSObject>>(Utils::open_direct_handle_object(obj6.deref()));
    check_eq!(
        0,
        string_cmp(c"Object".p(), V8HeapExplorer::get_constructor_name(i_isolate, js_obj6.deref())),
        c"0 == StringCmp(\"Object\", i::V8HeapExplorer::GetConstructorName( i_isolate, *js_obj6))"
    );
}

pub static REGISTER_TEST_GET_CONSTRUCTOR_NAME: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_get_constructor_name() {
    REGISTER_TEST_GET_CONSTRUCTOR_NAME.p().construct(
        Some(test_get_constructor_name),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"GetConstructorName".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_GET_CONSTRUCTOR_NAME.p());
}

pub unsafe fn test_fast_case_accessors() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let heap_profiler = env.isolate().get_heap_profiler();
    compile_run_str(c"var obj1 = {};\nobj1.__defineGetter__('propWithGetter', function Y() {\n  return 42;\n});\nobj1.__defineSetter__('propWithSetter', function Z(value) {\n  return this.value_ = value;\n});\n".p());
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    check_2!(global, c"global");
    let obj1 = get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Property, c"obj1".p());
    check_2!(obj1, c"obj1");
    let mut func =
        get_property(env.isolate(), obj1, v8_profiler::HeapGraphEdgeType::Property, c"get propWithGetter".p());
    check_2!(func, c"func");
    func = get_property(env.isolate(), obj1, v8_profiler::HeapGraphEdgeType::Property, c"set propWithGetter".p());
    check!(func.is_null(), c"!func");
    func = get_property(env.isolate(), obj1, v8_profiler::HeapGraphEdgeType::Property, c"set propWithSetter".p());
    check_2!(func, c"func");
    func = get_property(env.isolate(), obj1, v8_profiler::HeapGraphEdgeType::Property, c"get propWithSetter".p());
    check!(func.is_null(), c"!func");
}

pub static REGISTER_TEST_FAST_CASE_ACCESSORS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_fast_case_accessors() {
    REGISTER_TEST_FAST_CASE_ACCESSORS.p().construct(
        Some(test_fast_case_accessors),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"FastCaseAccessors".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_FAST_CASE_ACCESSORS.p());
}

pub unsafe fn test_fast_case_redefined_accessors() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let heap_profiler = env.isolate().get_heap_profiler();
    compile_run_str(c"var obj1 = {};\nObject.defineProperty(obj1, 'prop', {   get: function() { return 42; },\n  set: function(value) { return this.prop_ = value; },\n  configurable: true,\n  enumerable: true,\n});\nObject.defineProperty(obj1, 'prop', {   get: function() { return 153; },\n  set: function(value) { return this.prop_ = value; },\n  configurable: true,\n  enumerable: true,\n});\n".p());
    let js_global = get_hidden_prototype(env.isolate(), env.arrow().global());
    Utils::open_handle_object(
        Ptr::to(&mut js_global.get(env.local(), Local::from_local(v8_str(c"obj1".p()))))
            .to_local_checked()
            .as_()
            .deref(),
    );
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    check_2!(global, c"global");
    let obj1 = get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Property, c"obj1".p());
    check_2!(obj1, c"obj1");
    let mut func = get_property(env.isolate(), obj1, v8_profiler::HeapGraphEdgeType::Property, c"get prop".p());
    check_2!(func, c"func");
    func = get_property(env.isolate(), obj1, v8_profiler::HeapGraphEdgeType::Property, c"set prop".p());
    check_2!(func, c"func");
}

pub static REGISTER_TEST_FAST_CASE_REDEFINED_ACCESSORS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_fast_case_redefined_accessors() {
    REGISTER_TEST_FAST_CASE_REDEFINED_ACCESSORS.p().construct(
        Some(test_fast_case_redefined_accessors),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"FastCaseRedefinedAccessors".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_FAST_CASE_REDEFINED_ACCESSORS.p());
}

pub unsafe fn test_slow_case_accessors() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let heap_profiler = env.isolate().get_heap_profiler();
    compile_run_str(c"var obj1 = {};\nfor (var i = 0; i < 100; ++i) obj1['z' + i] = {};obj1.__defineGetter__('propWithGetter', function Y() {\n  return 42;\n});\nobj1.__defineSetter__('propWithSetter', function Z(value) {\n  return this.value_ = value;\n});\n".p());
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    check_2!(global, c"global");
    let obj1 = get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Property, c"obj1".p());
    check_2!(obj1, c"obj1");
    let mut func =
        get_property(env.isolate(), obj1, v8_profiler::HeapGraphEdgeType::Property, c"get propWithGetter".p());
    check_2!(func, c"func");
    func = get_property(env.isolate(), obj1, v8_profiler::HeapGraphEdgeType::Property, c"set propWithGetter".p());
    check!(func.is_null(), c"!func");
    func = get_property(env.isolate(), obj1, v8_profiler::HeapGraphEdgeType::Property, c"set propWithSetter".p());
    check_2!(func, c"func");
    func = get_property(env.isolate(), obj1, v8_profiler::HeapGraphEdgeType::Property, c"get propWithSetter".p());
    check!(func.is_null(), c"!func");
}

pub static REGISTER_TEST_SLOW_CASE_ACCESSORS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_slow_case_accessors() {
    REGISTER_TEST_SLOW_CASE_ACCESSORS.p().construct(
        Some(test_slow_case_accessors),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"SlowCaseAccessors".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SLOW_CASE_ACCESSORS.p());
}

pub unsafe fn test_hidden_properties_fast_case() {
    let isolate = CcTest::isolate();
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(isolate));
    let heap_profiler = isolate.get_heap_profiler();
    compile_run_str(c"function C(x) { this.a = this; this.b = x; }\nc = new C(2012);\n".p());
    let mut snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let mut global = get_global_object(snapshot, true);
    let mut c = get_property(isolate, global, v8_profiler::HeapGraphEdgeType::Property, c"c".p());
    check_2!(c, c"c");
    let mut hidden_props = get_property(isolate, c, v8_profiler::HeapGraphEdgeType::Property, c"<symbol key>".p());
    check!(hidden_props.is_null(), c"!hidden_props");
    let c_handle =
        Ptr::to(&mut env.arrow().global().get(env.local(), Local::from_local(v8_str(c"c".p())))).to_local_checked();
    check!(!c_handle.base.is_empty() && c_handle.is_object(), c"!cHandle.IsEmpty() && cHandle->IsObject()");
    Ptr::to(&mut Ptr::to(&mut c_handle.to_object(env.local())).to_local_checked().set_private(
        env.local(),
        Private::for_api(env.isolate(), v8_str(c"key".p())),
        Local::from_local(v8_str(c"val".p())),
    ))
    .from_just_move();
    snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    global = get_global_object(snapshot, true);
    c = get_property(isolate, global, v8_profiler::HeapGraphEdgeType::Property, c"c".p());
    check_2!(c, c"c");
    hidden_props = get_property(isolate, c, v8_profiler::HeapGraphEdgeType::Property, c"<symbol key>".p());
    check_2!(hidden_props, c"hidden_props");
}

pub static REGISTER_TEST_HIDDEN_PROPERTIES_FAST_CASE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_hidden_properties_fast_case() {
    REGISTER_TEST_HIDDEN_PROPERTIES_FAST_CASE.p().construct(
        Some(test_hidden_properties_fast_case),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"HiddenPropertiesFastCase".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HIDDEN_PROPERTIES_FAST_CASE.p());
}

pub unsafe fn test_symbols_and_private_class_fields() {
    let isolate = CcTest::isolate();
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(isolate));
    let heap_profiler = isolate.get_heap_profiler();
    compile_run_str(c"class C { #private = this; [Symbol('MySymbol')] = this; };\nc = new C;\n".p());
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let c = get_property(isolate, global, v8_profiler::HeapGraphEdgeType::Property, c"c".p());
    check_2!(c, c"c");
    let mut prop = get_property(isolate, c, v8_profiler::HeapGraphEdgeType::Property, c"#private".p());
    check_2!(prop, c"prop");
    prop = get_property(isolate, c, v8_profiler::HeapGraphEdgeType::Property, c"<symbol MySymbol>".p());
    check_2!(prop, c"prop");
}

pub static REGISTER_TEST_SYMBOLS_AND_PRIVATE_CLASS_FIELDS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_symbols_and_private_class_fields() {
    REGISTER_TEST_SYMBOLS_AND_PRIVATE_CLASS_FIELDS.p().construct(
        Some(test_symbols_and_private_class_fields),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"SymbolsAndPrivateClassFields".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SYMBOLS_AND_PRIVATE_CLASS_FIELDS.p());
}

pub unsafe fn test_accessor_info() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let heap_profiler = env.isolate().get_heap_profiler();
    compile_run_str(c"function foo(x) { }\n".p());
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let foo = get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Property, c"foo".p());
    check_2!(foo, c"foo");
    let map = get_property(env.isolate(), foo, v8_profiler::HeapGraphEdgeType::Internal, c"map".p());
    check_2!(map, c"map");
    let descriptors = get_property(env.isolate(), map, v8_profiler::HeapGraphEdgeType::Internal, c"descriptors".p());
    check_2!(descriptors, c"descriptors");
    let length_name = get_property(env.isolate(), descriptors, v8_profiler::HeapGraphEdgeType::Internal, c"0".p());
    check_2!(length_name, c"length_name");
    let _cmp: bool = {
        rt::temp!(t, Utf8Value);
        t.p().construct(env.isolate(), Local::from_local(length_name.get_name()));
        0 == strcmp(c"length".as_ptr(), (*t.live()).deref_mut().raw())
    };
    rt::check!(
        _cmp,
        v8_fatal,
        c"0 == strcmp(\"length\", *v8::String::Utf8Value(env.isolate(), length_name->GetName()))"
    );
    let length_accessor = get_property(env.isolate(), descriptors, v8_profiler::HeapGraphEdgeType::Internal, c"2".p());
    check_2!(length_accessor, c"length_accessor");
    let _cmp: bool = {
        rt::temp!(t, Utf8Value);
        t.p().construct(env.isolate(), Local::from_local(length_accessor.get_name()));
        0 == strcmp(c"system / AccessorInfo".as_ptr(), (*t.live()).deref_mut().raw())
    };
    rt::check!(
        _cmp,
        v8_fatal,
        c"0 == strcmp(\"system / AccessorInfo\", *v8::String::Utf8Value(env.isolate(), length_accessor->GetName()))"
    );
    let name = get_property(env.isolate(), length_accessor, v8_profiler::HeapGraphEdgeType::Internal, c"name".p());
    check_2!(name, c"name");
}

pub static REGISTER_TEST_ACCESSOR_INFO: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_accessor_info() {
    REGISTER_TEST_ACCESSOR_INFO.p().construct(
        Some(test_accessor_info),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"AccessorInfo".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ACCESSOR_INFO.p());
}

pub unsafe fn test_js_generator_object() {
    let isolate = CcTest::isolate();
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(isolate));
    let heap_profiler = isolate.get_heap_profiler();
    compile_run_str(c"function* foo() { yield 1; }\ng = foo();\n".p());
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let g = get_property(isolate, global, v8_profiler::HeapGraphEdgeType::Property, c"g".p());
    check_2!(g, c"g");
    let function = get_property(env.isolate(), g, v8_profiler::HeapGraphEdgeType::Internal, c"function".p());
    check_2!(function, c"function");
    let context = get_property(env.isolate(), g, v8_profiler::HeapGraphEdgeType::Internal, c"context".p());
    check_2!(context, c"context");
    let receiver = get_property(env.isolate(), g, v8_profiler::HeapGraphEdgeType::Internal, c"receiver".p());
    check_2!(receiver, c"receiver");
    let parameters_and_registers =
        get_property(env.isolate(), g, v8_profiler::HeapGraphEdgeType::Internal, c"parameters_and_registers".p());
    check_2!(parameters_and_registers, c"parameters_and_registers");
    let continuation = get_property(env.isolate(), g, v8_profiler::HeapGraphEdgeType::Internal, c"continuation".p());
    check_2!(continuation, c"continuation");
}

pub static REGISTER_TEST_JS_GENERATOR_OBJECT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_js_generator_object() {
    REGISTER_TEST_JS_GENERATOR_OBJECT.p().construct(
        Some(test_js_generator_object),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"JSGeneratorObject".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_JS_GENERATOR_OBJECT.p());
}

pub unsafe fn has_weak_edge(node: Ptr<HeapGraphNode>) -> bool {
    let mut i: i32 = 0;
    while i < node.get_children_count() {
        let handle_edge = node.get_child(i);
        if matches!(handle_edge.get_type(), v8_profiler::HeapGraphEdgeType::Weak) {
            return true;
        }
        i += 1;
    }
    false
}

pub unsafe fn has_weak_global_handle() -> bool {
    let isolate = CcTest::isolate();
    let heap_profiler = isolate.get_heap_profiler();
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let gc_roots = get_node(snapshot.get_root(), HeapGraphNodeType::Synthetic, c"(GC roots)".p());
    check_2!(gc_roots, c"gc_roots");
    let global_handles = get_node(gc_roots, HeapGraphNodeType::Synthetic, c"(Global handles)".p());
    check_2!(global_handles, c"global_handles");
    has_weak_edge(global_handles)
}

pub unsafe fn test_weak_global_handle() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    check!(!has_weak_global_handle(), c"!HasWeakGlobalHandle()");
    rt::scoped!(Global<Object>, handle = Global::<Object>::new());
    handle.reset_with_isolate(env.isolate(), Ptr::to(&mut Object::make(env.isolate())));
    handle.set_weak();
    check!(has_weak_global_handle(), c"HasWeakGlobalHandle()");
}

pub static REGISTER_TEST_WEAK_GLOBAL_HANDLE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_weak_global_handle() {
    REGISTER_TEST_WEAK_GLOBAL_HANDLE.p().construct(
        Some(test_weak_global_handle),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"WeakGlobalHandle".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_WEAK_GLOBAL_HANDLE.p());
}

pub unsafe fn test_sfi_and_js_function_weak_refs() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let heap_profiler = env.isolate().get_heap_profiler();
    compile_run_str(c"fun = (function (x) { return function () { return x + 1; } })(1);".p());
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    check_2!(global, c"global");
    let fun = get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Property, c"fun".p());
    check!(!has_weak_edge(fun), c"!HasWeakEdge(fun)");
    let shared = get_property(env.isolate(), fun, v8_profiler::HeapGraphEdgeType::Internal, c"shared".p());
    check!(!has_weak_edge(shared), c"!HasWeakEdge(shared)");
}

pub static REGISTER_TEST_SFI_AND_JS_FUNCTION_WEAK_REFS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_sfi_and_js_function_weak_refs() {
    REGISTER_TEST_SFI_AND_JS_FUNCTION_WEAK_REFS.p().construct(
        Some(test_sfi_and_js_function_weak_refs),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"SfiAndJsFunctionWeakRefs".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SFI_AND_JS_FUNCTION_WEAK_REFS.p());
}

pub unsafe fn test_all_strong_gc_roots_have_names() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let heap_profiler = env.isolate().get_heap_profiler();
    compile_run_str(c"foo = {};".p());
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let gc_roots = get_node(snapshot.get_root(), HeapGraphNodeType::Synthetic, c"(GC roots)".p());
    check_2!(gc_roots, c"gc_roots");
    let strong_roots = get_node(gc_roots, HeapGraphNodeType::Synthetic, c"(Strong roots)".p());
    check_2!(strong_roots, c"strong_roots");
    let mut i: i32 = 0;
    while i < strong_roots.get_children_count() {
        {
            let edge = strong_roots.get_child(i);
            let _cmp = matches!(edge.get_type(), v8_profiler::HeapGraphEdgeType::Internal);
            rt::check!(_cmp, v8_fatal, c"v8::HeapGraphEdge::kInternal == edge->GetType()");
            rt::object!(name = Utf8Value::construct(env.isolate(), edge.get_name()));
            check_4!(isalpha(*(*name).deref_mut() as i32), c"isalpha(**name)");
        }
        i += 1;
    }
}

pub static REGISTER_TEST_ALL_STRONG_GC_ROOTS_HAVE_NAMES: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_all_strong_gc_roots_have_names() {
    REGISTER_TEST_ALL_STRONG_GC_ROOTS_HAVE_NAMES.p().construct(
        Some(test_all_strong_gc_roots_have_names),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"AllStrongGcRootsHaveNames".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ALL_STRONG_GC_ROOTS_HAVE_NAMES.p());
}

pub unsafe fn test_no_refs_to_non_essential_entries() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let heap_profiler = env.isolate().get_heap_profiler();
    compile_run_str(c"global_object = {};\n".p());
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let global_object =
        get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Property, c"global_object".p());
    check_2!(global_object, c"global_object");
    let properties =
        get_property(env.isolate(), global_object, v8_profiler::HeapGraphEdgeType::Internal, c"properties".p());
    check!(properties.is_null(), c"!properties");
    let elements =
        get_property(env.isolate(), global_object, v8_profiler::HeapGraphEdgeType::Internal, c"elements".p());
    check!(elements.is_null(), c"!elements");
}

pub static REGISTER_TEST_NO_REFS_TO_NON_ESSENTIAL_ENTRIES: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_no_refs_to_non_essential_entries() {
    REGISTER_TEST_NO_REFS_TO_NON_ESSENTIAL_ENTRIES.p().construct(
        Some(test_no_refs_to_non_essential_entries),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"NoRefsToNonEssentialEntries".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NO_REFS_TO_NON_ESSENTIAL_ENTRIES.p());
}

pub unsafe fn test_map_has_descriptors_and_transitions() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let heap_profiler = env.isolate().get_heap_profiler();
    compile_run_str(c"obj = { a: 10 };\n".p());
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let global_object = get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Property, c"obj".p());
    check_2!(global_object, c"global_object");
    let map = get_property(env.isolate(), global_object, v8_profiler::HeapGraphEdgeType::Internal, c"map".p());
    check_2!(map, c"map");
    let own_descriptors =
        get_property(env.isolate(), map, v8_profiler::HeapGraphEdgeType::Internal, c"descriptors".p());
    check_2!(own_descriptors, c"own_descriptors");
    let own_transitions =
        get_property(env.isolate(), map, v8_profiler::HeapGraphEdgeType::Internal, c"transitions".p());
    check!(own_transitions.is_null(), c"!own_transitions");
}

pub static REGISTER_TEST_MAP_HAS_DESCRIPTORS_AND_TRANSITIONS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_map_has_descriptors_and_transitions() {
    REGISTER_TEST_MAP_HAS_DESCRIPTORS_AND_TRANSITIONS.p().construct(
        Some(test_map_has_descriptors_and_transitions),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"MapHasDescriptorsAndTransitions".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_MAP_HAS_DESCRIPTORS_AND_TRANSITIONS.p());
}

pub unsafe fn test_many_locals_in_shared_context() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let heap_profiler = env.isolate().get_heap_profiler();
    let num_objects: i32 = 6000;
    compile_run_str(c"var n = 6000;var result = [];result.push('(function outer() {');for (var i = 0; i < n; i++) {    var f = 'function f_' + i + '() { ';    if (i > 0)        f += 'f_' + (i - 1) + '();';    f += ' }';    result.push(f);}result.push('return f_' + (n - 1) + ';');result.push('})()');var ok = eval(result.join('\\n'));".p());
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    check_2!(global, c"global");
    let ok_object = get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Property, c"ok".p());
    check_2!(ok_object, c"ok_object");
    let context_object =
        get_property(env.isolate(), ok_object, v8_profiler::HeapGraphEdgeType::Internal, c"context".p());
    check_2!(context_object, c"context_object");
    // Check the objects are not duplicated in the context.
    check_eq!(
        ContextField::MIN_CONTEXT_EXTENDED_SLOTS as i32 + num_objects - 1,
        context_object.get_children_count(),
        c"i::Context::MIN_CONTEXT_EXTENDED_SLOTS + num_objects - 1 == context_object->GetChildrenCount()"
    );
    // Check all the objects have got their names.
    // ... well check just every 15th because otherwise it's too slow in debug.
    let mut i: i32 = 0;
    while i < num_objects - 1 {
        {
            rt::local!(var_name, array<i8, 100>);
            snprintf(span::from_array_mut(var_name), c"f_%d".p(), rt::va!(i));
            let f_object = get_property(
                env.isolate(),
                context_object,
                v8_profiler::HeapGraphEdgeType::ContextVariable,
                var_name.data_mut(),
            );
            check_2!(f_object, c"f_object");
        }
        i += 15;
    }
}

pub static REGISTER_TEST_MANY_LOCALS_IN_SHARED_CONTEXT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_many_locals_in_shared_context() {
    REGISTER_TEST_MANY_LOCALS_IN_SHARED_CONTEXT.p().construct(
        Some(test_many_locals_in_shared_context),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"ManyLocalsInSharedContext".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_MANY_LOCALS_IN_SHARED_CONTEXT.p());
}

pub unsafe fn test_allocation_sites_are_visible() {
    V8_FLAGS.lazy_feedback_allocation.set(false);
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let heap_profiler = isolate.get_heap_profiler();
    compile_run_str(c"fun = function () { var a = [3, 2, 1]; return a; }\nfun();".p());
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    check_2!(global, c"global");
    let fun_code = get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Property, c"fun".p());
    check_2!(fun_code, c"fun_code");
    let feedback_cell =
        get_property(env.isolate(), fun_code, v8_profiler::HeapGraphEdgeType::Internal, c"feedback_cell".p());
    check_2!(feedback_cell, c"feedback_cell");
    let vector = get_property(env.isolate(), feedback_cell, v8_profiler::HeapGraphEdgeType::Internal, c"value".p());
    let _cmp = matches!(vector.get_type(), HeapGraphNodeType::Code);
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphNode::kCode == vector->GetType()");
    check_eq!(5, vector.get_children_count(), c"5 == vector->GetChildrenCount()");
    // The last value in the feedback vector should be the boilerplate,
    // found in AllocationSite.transition_info.
    let prop = vector.get_child(4);
    let allocation_site = prop.get_to_node();
    rt::object!(name = Utf8Value::construct(env.isolate(), Local::from_local(allocation_site.get_name())));
    check_eq!(
        0,
        strcmp(c"system / AllocationSite".as_ptr(), (*name).deref_mut().raw()),
        c"0 == strcmp(\"system / AllocationSite\", *name)"
    );
    let transition_info =
        get_property(env.isolate(), allocation_site, v8_profiler::HeapGraphEdgeType::Internal, c"transition_info".p());
    check_2!(transition_info, c"transition_info");
    let elements =
        get_property(env.isolate(), transition_info, v8_profiler::HeapGraphEdgeType::Internal, c"elements".p());
    check_2!(elements, c"elements");
    let _cmp = matches!(elements.get_type(), HeapGraphNodeType::Code);
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphNode::kCode == elements->GetType()");
    check_eq!(
        <TaggedArrayBase<fixed_array::FixedArray, objects::Object>>::size_for(3),
        elements.get_shallow_size() as i32,
        c"i::FixedArray::SizeFor(3) == static_cast<int>(elements->GetShallowSize())"
    );
    let array_val = heap_profiler.find_object_by_id(transition_info.get_id());
    check!(array_val.is_array(), c"array_val->IsArray()");
    let array = Local::<Array>::cast(array_val);
    // Verify the array is "a" in the code above.
    check_eq!(3, array.length(), c"3u == array->Length()");
    check!(Ptr::to(&mut Integer::make(isolate, 3).equals(env.local(), Ptr::to(&mut array.get(env.local(), Local::from_local_integer(Integer::make(isolate, 0)))).to_local_checked())).from_just_move(), c"v8::Integer::New(isolate, 3) ->Equals(env.local(), array->Get(env.local(), v8::Integer::New(isolate, 0)) .ToLocalChecked()) .FromJust()");
    check!(Ptr::to(&mut Integer::make(isolate, 2).equals(env.local(), Ptr::to(&mut array.get(env.local(), Local::from_local_integer(Integer::make(isolate, 1)))).to_local_checked())).from_just_move(), c"v8::Integer::New(isolate, 2) ->Equals(env.local(), array->Get(env.local(), v8::Integer::New(isolate, 1)) .ToLocalChecked()) .FromJust()");
    check!(Ptr::to(&mut Integer::make(isolate, 1).equals(env.local(), Ptr::to(&mut array.get(env.local(), Local::from_local_integer(Integer::make(isolate, 2)))).to_local_checked())).from_just_move(), c"v8::Integer::New(isolate, 1) ->Equals(env.local(), array->Get(env.local(), v8::Integer::New(isolate, 2)) .ToLocalChecked()) .FromJust()");
}

pub static REGISTER_TEST_ALLOCATION_SITES_ARE_VISIBLE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_allocation_sites_are_visible() {
    REGISTER_TEST_ALLOCATION_SITES_ARE_VISIBLE.p().construct(
        Some(test_allocation_sites_are_visible),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"AllocationSitesAreVisible".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ALLOCATION_SITES_ARE_VISIBLE.p());
}

pub unsafe fn test_js_function_has_code_link() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let heap_profiler = env.isolate().get_heap_profiler();
    compile_run_str(c"function foo(x, y) { return x + y; }\n".p());
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let foo_func = get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Property, c"foo".p());
    check_2!(foo_func, c"foo_func");
    let code = get_property(env.isolate(), foo_func, v8_profiler::HeapGraphEdgeType::Internal, c"code".p());
    check_2!(code, c"code");
}

pub static REGISTER_TEST_JS_FUNCTION_HAS_CODE_LINK: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_js_function_has_code_link() {
    REGISTER_TEST_JS_FUNCTION_HAS_CODE_LINK.p().construct(
        Some(test_js_function_has_code_link),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"JSFunctionHasCodeLink".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_JS_FUNCTION_HAS_CODE_LINK.p());
}

pub unsafe fn get_node_by_path(
    isolate: Ptr<Isolate>,
    snapshot: Ptr<HeapSnapshot>,
    path: Ptr<Ptr<i8>>,
    depth: i32,
) -> Ptr<HeapGraphNode> {
    let mut node = snapshot.get_root();
    for current_depth in 0..depth {
        let count = node.get_children_count();
        let mut i: i32 = 0;
        while i < count {
            {
                let edge = node.get_child(i);
                let to_node = edge.get_to_node();
                rt::object!(edge_name = Utf8Value::construct(isolate, edge.get_name()));
                rt::object!(node_name = Utf8Value::construct(isolate, Local::from_local(to_node.get_name())));
                rt::local!(name, array<i8, 100>);
                snprintf(
                    span::from_array_mut(name),
                    c"%s::%s".p(),
                    rt::va!((*edge_name).deref_mut(), (*node_name).deref_mut()),
                );
                if !strstr(name.data_mut(), *path.offset(current_depth as isize)).is_null() {
                    node = to_node;
                    break;
                }
            }
            i += 1;
        }
        if i == count {
            return Ptr::null();
        }
    }
    node
}

pub unsafe fn test_check_code_names() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let heap_profiler = env.isolate().get_heap_profiler();
    compile_run_str(c"var a = 1.1;".p());
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let mut builtin_path1: [Ptr<i8>; 3] =
        [c"::(GC roots)".p(), c"::(Builtins)".p(), c"::system / Code / KeyedLoadIC_PolymorphicName (builtin)".p()];
    let mut node = get_node_by_path(env.isolate(), snapshot, builtin_path1.p().cast(), arraysize_2!(builtin_path1));
    check_2!(node, c"node");
    let mut builtin_path2: [Ptr<i8>; 3] =
        [c"::(GC roots)".p(), c"::(Builtins)".p(), c"::system / Code / CompileLazy (builtin)".p()];
    node = get_node_by_path(env.isolate(), snapshot, builtin_path2.p().cast(), arraysize_2!(builtin_path2));
    check_2!(node, c"node");
    rt::object!(node_name = Utf8Value::construct(env.isolate(), Local::from_local(node.get_name())));
    check_eq!(
        0,
        strcmp(c"system / Code / CompileLazy (builtin)".as_ptr(), (*node_name).deref_mut().raw()),
        c"0 == strcmp(\"system / Code / CompileLazy (builtin)\", *node_name)"
    );
}

pub static REGISTER_TEST_CHECK_CODE_NAMES: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_check_code_names() {
    REGISTER_TEST_CHECK_CODE_NAMES.p().construct(
        Some(test_check_code_names),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"CheckCodeNames".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CHECK_CODE_NAMES.p());
}

pub static RECORD_TRACE_TREE_SOURCE: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"var topFunctions = [];\nvar global = this;\nfunction generateFunctions(width, depth) {\n  var script = [];\n  for (var i = 0; i < width; i++) {\n    for (var j = 0; j < depth; j++) {\n      script.push('function f_' + i + '_' + j + '(x) {\\n');\n      script.push('  try {\\n');\n      if (j < depth-2) {\n        script.push('    return f_' + i + '_' + (j+1) + '(x+1);\\n');\n      } else if (j == depth - 2) {\n        script.push('    return new f_' + i + '_' + (depth - 1) + '();\\n');\n      } else if (j == depth - 1) {\n        script.push('    this.ts = Date.now();\\n');\n      }\n      script.push('  } catch (e) {}\\n');\n      script.push('}\\n');\n      \n    }\n  }\n  var script = script.join('');\n  // throw script;\n  global.eval(script);\n  for (var i = 0; i < width; i++) {\n    topFunctions.push(this['f_' + i + '_0']);\n  }\n}\n\nvar width = 3;\nvar depth = 3;\ngenerateFunctions(width, depth);\nvar instances = [];\nfunction start() {\n  for (var i = 0; i < width; i++) {\n    instances.push(topFunctions[i](0));\n  }\n}\n\nfor (var i = 0; i < 100; i++) start();\n".as_ptr()));

pub unsafe fn find_node(tracker: Ptr<AllocationTracker>, names: Vector<Ptr<i8>>) -> Ptr<AllocationTraceNode> {
    let mut node = tracker.trace_tree().root();
    let mut i: i32 = 0;
    while !node.is_null() && i < names.length() {
        let name = *names.index(i as usize);
        let children = node.children();
        node = Ptr::null();
        for child in rt::values(children.begin().__i, children.end().__i) {
            let index = child.function_info_index();
            let info = *tracker.function_info_list().index(index as usize);
            if !info.is_null() && strcmp(info.name.raw(), name.raw()) == 0 {
                node = child;
                break;
            }
        }
        i += 1;
    }
    node
}

pub unsafe fn test_array_grow_left_trim() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let heap_profiler = env.isolate().get_heap_profiler();
    heap_profiler.start_tracking_heap_objects(true);
    compile_run_str(
        c"var a = [];\nfor (var i = 0; i < 5; ++i)\n    a[i] = i;\nfor (var i = 0; i < 3; ++i)\n    a.shift();\n".p(),
    );
    let mut names: [Ptr<i8>; 1] = [Ptr::new(rt::EMPTY.as_ptr())];
    let tracker = heap_profiler.cast::<heap_profiler::HeapProfiler>().allocation_tracker();
    check_2!(tracker, c"tracker");
    // Print for better diagnostics in case of failure.
    tracker.trace_tree().print(tracker);
    let node = find_node(tracker, array_vector(names.p()));
    check_2!(node, c"node");
    check_ge!(node.allocation_count(), 2, c"node->allocation_count() >= 2u");
    check_ge!(node.allocation_size(), 4 * 5, c"node->allocation_size() >= 4u * 5u");
    heap_profiler.stop_tracking_heap_objects();
}

pub static REGISTER_TEST_ARRAY_GROW_LEFT_TRIM: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_array_grow_left_trim() {
    REGISTER_TEST_ARRAY_GROW_LEFT_TRIM.p().construct(
        Some(test_array_grow_left_trim),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"ArrayGrowLeftTrim".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_GROW_LEFT_TRIM.p());
}

pub unsafe fn test_track_heap_allocations_with_inlining() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let heap_profiler = env.isolate().get_heap_profiler();
    heap_profiler.start_tracking_heap_objects(true);
    compile_run_str(*RECORD_TRACE_TREE_SOURCE.p());
    let tracker = heap_profiler.cast::<heap_profiler::HeapProfiler>().allocation_tracker();
    check_2!(tracker, c"tracker");
    // Print for better diagnostics in case of failure.
    tracker.trace_tree().print(tracker);
    let mut names: [Ptr<i8>; 3] = [Ptr::new(rt::EMPTY.as_ptr()), c"start".p(), c"f_0_0".p()];
    let node = find_node(tracker, array_vector(names.p()));
    check_2!(node, c"node");
    // In lite mode, there is feedback and feedback metadata.
    let mut num_nodes = if V8_FLAGS.lite_mode.to_value() { 6i32 } else { 8i32 } as u32;
    // Without forced source position collection, there is no source position
    // table.
    if V8_FLAGS.enable_lazy_source_positions.to_value() {
        num_nodes = num_nodes.wrapping_sub(1);
    }
    check_ge!(node.allocation_count(), num_nodes, c"node->allocation_count() >= num_nodes");
    check_ge!(
        node.allocation_size(),
        4u32.wrapping_mul(node.allocation_count()),
        c"node->allocation_size() >= 4 * node->allocation_count()"
    );
    heap_profiler.stop_tracking_heap_objects();
}

pub static REGISTER_TEST_TRACK_HEAP_ALLOCATIONS_WITH_INLINING: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_track_heap_allocations_with_inlining() {
    REGISTER_TEST_TRACK_HEAP_ALLOCATIONS_WITH_INLINING.p().construct(
        Some(test_track_heap_allocations_with_inlining),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"TrackHeapAllocationsWithInlining".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TRACK_HEAP_ALLOCATIONS_WITH_INLINING.p());
}

pub unsafe fn test_track_heap_allocations_without_inlining() {
    V8_FLAGS.turbo_inlining.set(false);
    // Disable inlining
    V8_FLAGS.max_inlined_bytecode_size.set(0);
    V8_FLAGS.max_inlined_bytecode_size_small.set(0);
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let heap_profiler = env.isolate().get_heap_profiler();
    heap_profiler.start_tracking_heap_objects(true);
    compile_run_str(*RECORD_TRACE_TREE_SOURCE.p());
    let tracker = heap_profiler.cast::<heap_profiler::HeapProfiler>().allocation_tracker();
    check_2!(tracker, c"tracker");
    // Print for better diagnostics in case of failure.
    tracker.trace_tree().print(tracker);
    let mut names: [Ptr<i8>; 5] =
        [Ptr::new(rt::EMPTY.as_ptr()), c"start".p(), c"f_0_0".p(), c"f_0_1".p(), c"f_0_2".p()];
    let node = find_node(tracker, array_vector(names.p()));
    check_2!(node, c"node");
    check_ge!(node.allocation_count(), 100, c"node->allocation_count() >= 100u");
    check_ge!(
        node.allocation_size(),
        4u32.wrapping_mul(node.allocation_count()),
        c"node->allocation_size() >= 4 * node->allocation_count()"
    );
    heap_profiler.stop_tracking_heap_objects();
}

pub static REGISTER_TEST_TRACK_HEAP_ALLOCATIONS_WITHOUT_INLINING: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_track_heap_allocations_without_inlining() {
    REGISTER_TEST_TRACK_HEAP_ALLOCATIONS_WITHOUT_INLINING.p().construct(
        Some(test_track_heap_allocations_without_inlining),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"TrackHeapAllocationsWithoutInlining".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TRACK_HEAP_ALLOCATIONS_WITHOUT_INLINING.p());
}

pub static INLINE_HEAP_ALLOCATION_SOURCE: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"function f_0(x) {\n  return f_1(x+1);\n}\n%NeverOptimizeFunction(f_0);\nfunction f_1(x) {\n  return new f_2(x+1);\n}\n%NeverOptimizeFunction(f_1);\nfunction f_2(x) {\n  this.foo = x;\n}\nvar instances = [];\nfunction start() {\n  instances.push(f_0(0));\n}\n\nfor (var i = 0; i < 100; i++) start();\n".as_ptr()));

pub unsafe fn test_track_bump_pointer_allocations() {
    V8_FLAGS.allow_natives_syntax.set(true);
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let heap_profiler = env.isolate().get_heap_profiler();
    let mut names: [Ptr<i8>; 4] = [Ptr::new(rt::EMPTY.as_ptr()), c"start".p(), c"f_0".p(), c"f_1".p()];
    // First check that normally all allocations are recorded.
    heap_profiler.start_tracking_heap_objects(true);
    compile_run_str(*INLINE_HEAP_ALLOCATION_SOURCE.p());
    let tracker = heap_profiler.cast::<heap_profiler::HeapProfiler>().allocation_tracker();
    check_2!(tracker, c"tracker");
    // Print for better diagnostics in case of failure.
    tracker.trace_tree().print(tracker);
    let node = find_node(tracker, array_vector(names.p()));
    check_2!(node, c"node");
    check_ge!(node.allocation_count(), 100, c"node->allocation_count() >= 100u");
    check_ge!(
        node.allocation_size(),
        4u32.wrapping_mul(node.allocation_count()),
        c"node->allocation_size() >= 4 * node->allocation_count()"
    );
    heap_profiler.stop_tracking_heap_objects();
    heap_profiler.start_tracking_heap_objects(true);
    // Now check that not all allocations are tracked if we manually reenable
    // inline allocations.
    check!(
        FlagValues::SINGLE_GENERATION.to_value() || !CcTest::heap().is_inline_allocation_enabled(),
        c"i::v8_flags.single_generation || !CcTest::heap()->IsInlineAllocationEnabled()"
    );
    CcTest::heap().enable_inline_allocation();
    compile_run_str(*INLINE_HEAP_ALLOCATION_SOURCE.p());
    let tracker = heap_profiler.cast::<heap_profiler::HeapProfiler>().allocation_tracker();
    check_2!(tracker, c"tracker");
    // Print for better diagnostics in case of failure.
    tracker.trace_tree().print(tracker);
    let node = find_node(tracker, array_vector(names.p()));
    check_2!(node, c"node");
    check_lt!(node.allocation_count(), 100, c"node->allocation_count() < 100u");
    CcTest::heap().disable_inline_allocation();
    heap_profiler.stop_tracking_heap_objects();
}

pub static REGISTER_TEST_TRACK_BUMP_POINTER_ALLOCATIONS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_track_bump_pointer_allocations() {
    REGISTER_TEST_TRACK_BUMP_POINTER_ALLOCATIONS.p().construct(
        Some(test_track_bump_pointer_allocations),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"TrackBumpPointerAllocations".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TRACK_BUMP_POINTER_ALLOCATIONS.p());
}

pub unsafe fn test_track_v8_api_allocation() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let heap_profiler = env.isolate().get_heap_profiler();
    let mut names: [Ptr<i8>; 1] = [c"(V8 API)".p()];
    heap_profiler.start_tracking_heap_objects(true);
    let o1 = Object::make(env.isolate());
    (*o1.arrow()).clone();
    let tracker = heap_profiler.cast::<heap_profiler::HeapProfiler>().allocation_tracker();
    check_2!(tracker, c"tracker");
    // Print for better diagnostics in case of failure.
    tracker.trace_tree().print(tracker);
    let node = find_node(tracker, array_vector(names.p()));
    check_2!(node, c"node");
    check_ge!(node.allocation_count(), 2, c"node->allocation_count() >= 2u");
    check_ge!(
        node.allocation_size(),
        4u32.wrapping_mul(node.allocation_count()),
        c"node->allocation_size() >= 4 * node->allocation_count()"
    );
    heap_profiler.stop_tracking_heap_objects();
}

pub static REGISTER_TEST_TRACK_V8_API_ALLOCATION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_track_v8_api_allocation() {
    REGISTER_TEST_TRACK_V8_API_ALLOCATION.p().construct(
        Some(test_track_v8_api_allocation),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"TrackV8ApiAllocation".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TRACK_V8_API_ALLOCATION.p());
}

pub unsafe fn test_array_buffer_and_array_buffer_view() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let heap_profiler = env.isolate().get_heap_profiler();
    compile_run_str(c"arr1 = new Uint32Array(100);\n".p());
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let arr1_obj = get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Property, c"arr1".p());
    check_2!(arr1_obj, c"arr1_obj");
    let arr1_buffer = get_property(env.isolate(), arr1_obj, v8_profiler::HeapGraphEdgeType::Internal, c"buffer".p());
    check_2!(arr1_buffer, c"arr1_buffer");
    let backing_store =
        get_property(env.isolate(), arr1_buffer, v8_profiler::HeapGraphEdgeType::Internal, c"backing_store".p());
    check_2!(backing_store, c"backing_store");
    check_eq!(
        400,
        backing_store.get_shallow_size() as i32,
        c"400 == static_cast<int>(backing_store->GetShallowSize())"
    );
}

pub static REGISTER_TEST_ARRAY_BUFFER_AND_ARRAY_BUFFER_VIEW: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_array_buffer_and_array_buffer_view() {
    REGISTER_TEST_ARRAY_BUFFER_AND_ARRAY_BUFFER_VIEW.p().construct(
        Some(test_array_buffer_and_array_buffer_view),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"ArrayBufferAndArrayBufferView".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_AND_ARRAY_BUFFER_VIEW.p());
}

pub unsafe fn get_retainers_count(snapshot: Ptr<HeapSnapshot>, node: Ptr<HeapGraphNode>) -> i32 {
    let mut count: i32 = 0;
    let mut i: i32 = 0;
    let l = snapshot.get_nodes_count();
    while i < l {
        let parent = snapshot.get_node(i);
        let mut j: i32 = 0;
        let l2 = parent.get_children_count();
        while j < l2 {
            if parent.get_child(j).get_to_node() == node {
                count = count.wrapping_add(1);
            }
            j += 1;
        }
        i += 1;
    }
    count
}

pub unsafe fn test_array_buffer_shared_backing_store() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let heap_profiler = isolate.get_heap_profiler();
    let ab = ArrayBuffer::make_usize(isolate, 1024, BackingStoreInitializationMode::ZeroInitialized);
    check_eq!(1024, ab.byte_length() as i32, c"1024 == static_cast<int>(ab->ByteLength())");
    rt::scoped!(shared_ptr<BackingStore>, backing_store = ab.get_backing_store());
    check_eq!(1024, backing_store.byte_length() as i32, c"1024 == static_cast<int>(backing_store->ByteLength())");
    let data = backing_store.data();
    check_not_null!(data, c"(data) != nullptr");
    let ab2 = ArrayBuffer::make(isolate, shared_ptr::new_copy(backing_store));
    Ptr::to(&mut env.arrow().global().set(
        env.local(),
        Local::from_local(v8_str(c"ab1".p())),
        Local::from_local_array_buffer(ab),
    ))
    .from_just_move();
    Ptr::to(&mut env.arrow().global().set(
        env.local(),
        Local::from_local(v8_str(c"ab2".p())),
        Local::from_local_array_buffer(ab2),
    ))
    .from_just_move();
    let result = compile_run_str(c"ab2.byteLength".p());
    check_eq!(
        1024,
        Ptr::to(&mut result.int32_value(env.local())).from_just_move(),
        c"1024 == result->Int32Value(env.local()).FromJust()"
    );
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let ab1_node = get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Property, c"ab1".p());
    check_2!(ab1_node, c"ab1_node");
    let ab1_data =
        get_property(env.isolate(), ab1_node, v8_profiler::HeapGraphEdgeType::Internal, c"backing_store".p());
    check_2!(ab1_data, c"ab1_data");
    let ab2_node = get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Property, c"ab2".p());
    check_2!(ab2_node, c"ab2_node");
    let ab2_data =
        get_property(env.isolate(), ab2_node, v8_profiler::HeapGraphEdgeType::Internal, c"backing_store".p());
    check_2!(ab2_data, c"ab2_data");
    check_eq!(ab1_data, ab2_data, c"ab1_data == ab2_data");
    check_eq!(2, get_retainers_count(snapshot, ab1_data), c"2 == GetRetainersCount(snapshot, ab1_data)");
}

pub static REGISTER_TEST_ARRAY_BUFFER_SHARED_BACKING_STORE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_array_buffer_shared_backing_store() {
    REGISTER_TEST_ARRAY_BUFFER_SHARED_BACKING_STORE.p().construct(
        Some(test_array_buffer_shared_backing_store),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"ArrayBufferSharedBackingStore".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_SHARED_BACKING_STORE.p());
}

pub unsafe fn test_weak_containers() {
    V8_FLAGS.allow_natives_syntax.set(true);
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    if !CcTest::i_isolate().use_optimizer() {
        return;
    }
    let heap_profiler = env.isolate().get_heap_profiler();
    compile_run_str(c"function foo(a) { return a.x; }\nobj = {x : 123};\n%PrepareFunctionForOptimization(foo);foo(obj);\nfoo(obj);\n%OptimizeFunctionOnNextCall(foo);\nfoo(obj);\n".p());
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let obj = get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Property, c"obj".p());
    check_2!(obj, c"obj");
    let map = get_property(env.isolate(), obj, v8_profiler::HeapGraphEdgeType::Internal, c"map".p());
    check_2!(map, c"map");
    let dependent_code =
        get_property(env.isolate(), map, v8_profiler::HeapGraphEdgeType::Internal, c"dependent_code".p());
    if dependent_code.is_null() {
        return;
    }
    let count = dependent_code.get_children_count();
    check_ne!(0, count, c"0 != count");
    for i in 0..count {
        let prop = dependent_code.get_child(i);
        check!(
            matches!(prop.get_type(), v8_profiler::HeapGraphEdgeType::Internal)
                || matches!(prop.get_type(), v8_profiler::HeapGraphEdgeType::Weak),
            c"prop->GetType() == v8::HeapGraphEdge::kInternal || prop->GetType() == v8::HeapGraphEdge::kWeak"
        );
    }
}

pub static REGISTER_TEST_WEAK_CONTAINERS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_weak_containers() {
    REGISTER_TEST_WEAK_CONTAINERS.p().construct(
        Some(test_weak_containers),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"WeakContainers".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_WEAK_CONTAINERS.p());
}

pub unsafe fn test_js_promise() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let heap_profiler = env.isolate().get_heap_profiler();
    compile_run_str(c"function A() {}\nfunction B() {}\nresolved = Promise.resolve(new A());\nrejected = Promise.reject(new B());\npending = new Promise(() => 0);\nchained = pending.then(A, B);\n".p());
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let resolved = get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Property, c"resolved".p());
    check_2!(
        get_property(env.isolate(), resolved, v8_profiler::HeapGraphEdgeType::Internal, c"reactions_or_result".p()),
        c"GetProperty(env.isolate(), resolved, v8::HeapGraphEdge::kInternal, \"reactions_or_result\")"
    );
    let rejected = get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Property, c"rejected".p());
    check_2!(
        get_property(env.isolate(), rejected, v8_profiler::HeapGraphEdgeType::Internal, c"reactions_or_result".p()),
        c"GetProperty(env.isolate(), rejected, v8::HeapGraphEdge::kInternal, \"reactions_or_result\")"
    );
    let pending = get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Property, c"pending".p());
    check_2!(
        get_property(env.isolate(), pending, v8_profiler::HeapGraphEdgeType::Internal, c"reactions_or_result".p()),
        c"GetProperty(env.isolate(), pending, v8::HeapGraphEdge::kInternal, \"reactions_or_result\")"
    );
    let mut object_names: [Ptr<i8>; 4] = [c"resolved".p(), c"rejected".p(), c"pending".p(), c"chained".p()];
    for object_name in rt::values_in(object_names.p()) {
        let promise = get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Property, object_name);
        ensure_no_uninstrumented_internals(env.isolate(), promise);
    }
}

pub static REGISTER_TEST_JS_PROMISE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_js_promise() {
    REGISTER_TEST_JS_PROMISE.p().construct(
        Some(test_js_promise),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"JSPromise".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_JS_PROMISE.p());
}

pub unsafe fn test_heap_snapshot_script_context() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let heap_profiler = env.isolate().get_heap_profiler();
    compile_run_str(c"class Foo{}; const foo = new Foo();".p());
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let global_map = get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Internal, c"map".p());
    let map_map = get_property(env.isolate(), global_map, v8_profiler::HeapGraphEdgeType::Internal, c"map".p());
    let native_context =
        get_property(env.isolate(), map_map, v8_profiler::HeapGraphEdgeType::Internal, c"native_context".p());
    let script_context_table = get_property(
        env.isolate(),
        native_context,
        v8_profiler::HeapGraphEdgeType::Internal,
        c"script_context_table".p(),
    );
    check_2!(script_context_table, c"script_context_table");
    let mut found_foo = false;
    let mut i: i32 = 0;
    let count = script_context_table.get_children_count();
    while i < count {
        let context = script_context_table.get_child(i).get_to_node();
        let foo = get_property(env.isolate(), context, v8_profiler::HeapGraphEdgeType::ContextVariable, c"foo".p());
        if !foo.is_null() {
            found_foo = true;
        }
        i += 1;
    }
    check!(found_foo, c"found_foo");
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_SCRIPT_CONTEXT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_script_context() {
    REGISTER_TEST_HEAP_SNAPSHOT_SCRIPT_CONTEXT.p().construct(
        Some(test_heap_snapshot_script_context),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"HeapSnapshotScriptContext".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_SCRIPT_CONTEXT.p());
}

pub unsafe fn test_heap_snapshot_script_source_url() {
    // The source_url node of a script is named by the source URL, even if it is
    // long enough to be a sliced string. DevTools relies on this.
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let heap_profiler = env.isolate().get_heap_profiler();
    compile_run_str(c"eval('globalThis.f = function f() {};\\n//# sourceURL=inside-direct-eval.js');".p());
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let f = get_property(env.isolate(), global, v8_profiler::HeapGraphEdgeType::Property, c"f".p());
    check_2!(f, c"f");
    let shared = get_property(env.isolate(), f, v8_profiler::HeapGraphEdgeType::Internal, c"shared".p());
    check_2!(shared, c"shared");
    let script = get_property(env.isolate(), shared, v8_profiler::HeapGraphEdgeType::Internal, c"script".p());
    check_2!(script, c"script");
    let source_url = get_property(env.isolate(), script, v8_profiler::HeapGraphEdgeType::Internal, c"source_url".p());
    check_2!(source_url, c"source_url");
    let _cmp = matches!(source_url.get_type(), HeapGraphNodeType::String);
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphNode::kString == source_url->GetType()");
    rt::object!(name = Utf8Value::construct(env.isolate(), Local::from_local(source_url.get_name())));
    check_eq!(
        0,
        strcmp(c"inside-direct-eval.js".as_ptr(), (*name).deref_mut().raw()),
        c"0 == strcmp(\"inside-direct-eval.js\", *name)"
    );
    heap_profiler.delete_all_heap_snapshots();
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_SCRIPT_SOURCE_URL: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_script_source_url() {
    REGISTER_TEST_HEAP_SNAPSHOT_SCRIPT_SOURCE_URL.p().construct(
        Some(test_heap_snapshot_script_source_url),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"HeapSnapshotScriptSourceUrl".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_SCRIPT_SOURCE_URL.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderNode {
    pub base: EmbedderGraphNode,
    pub name: Ptr<i8>,
    pub size: usize,
    pub wrapper_node: Ptr<EmbedderGraphNode>,
}

rt::derives!(EmbedderNode, base: EmbedderGraphNode);

impl EmbedderNode {
    #[inline]
    pub unsafe fn destroy(&self) { EmbedderGraphNode::destroy(self); }

    #[inline]
    pub unsafe fn new(name: Ptr<i8>, size: usize, wrapper_node: Ptr<EmbedderGraphNode>) -> Self {
        let mut this = Self { base: EmbedderGraphNode::new(), name, size, wrapper_node };
        this.vptr = Ptr::new(rt::table!(EMBEDDER_NODE_VTABLE));
        this
    }

    /// Graph::Node overrides.
    #[inline]
    pub unsafe fn name(&self) -> Ptr<i8> { self.name }

    #[inline]
    pub unsafe fn size_in_bytes(&self) -> usize { self.size }

    #[inline]
    pub unsafe fn wrapper_node(&self) -> Ptr<EmbedderGraphNode> { self.wrapper_node }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderNodeVtable {
    pub destroy: unsafe fn(*mut EmbedderNode),
    pub delete: unsafe fn(*mut EmbedderNode),
    pub name: unsafe fn(*mut EmbedderNode) -> *const i8,
    pub size_in_bytes: unsafe fn(*mut EmbedderNode) -> usize,
    pub wrapper_node: unsafe fn(*mut EmbedderNode) -> *mut EmbedderGraphNode,
    pub is_root_node: unsafe fn(*mut EmbedderNode) -> bool,
    pub is_embedder_node: unsafe fn(*mut EmbedderNode) -> bool,
    pub name_prefix: unsafe fn(*mut EmbedderNode) -> *const i8,
    pub get_native_object: unsafe fn(*mut EmbedderNode) -> *mut rt::c_void,
    pub get_detachedness: unsafe fn(*mut EmbedderNode) -> u8,
    pub get_address: unsafe fn(*mut EmbedderNode) -> *const rt::c_void,
}

pub static EMBEDDER_NODE_VTABLE: rt::Const<(rt::VTable<EmbedderNodeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EmbedderNodeVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        name: |p0| unsafe { (*p0).name().raw() as *const i8 },
        size_in_bytes: |p0| unsafe { (*p0).size_in_bytes() },
        wrapper_node: |p0| unsafe {
            let p_ = (*p0).wrapper_node();
            p_.raw()
        },
        is_root_node: |p0| unsafe { Ptr::new(p0 as *mut EmbedderGraphNode).is_root_node() },
        is_embedder_node: |p0| unsafe { Ptr::new(p0 as *mut EmbedderGraphNode).is_embedder_node() },
        name_prefix: |p0| unsafe { Ptr::new(p0 as *mut EmbedderGraphNode).name_prefix().raw() as *const i8 },
        get_native_object: |p0| unsafe { Ptr::new(p0 as *mut EmbedderGraphNode).get_native_object().raw() },
        get_detachedness: |p0| unsafe { Ptr::new(p0 as *mut EmbedderGraphNode).get_detachedness() as u8 },
        get_address: |p0| unsafe { Ptr::new(p0 as *mut EmbedderGraphNode).get_address().raw() as *const rt::c_void },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderRootNode {
    pub base: EmbedderNode,
}

rt::derives!(EmbedderRootNode, base: EmbedderNode);

impl EmbedderRootNode {
    #[inline]
    pub unsafe fn destroy(&self) { EmbedderNode::destroy(self); }

    #[inline]
    pub unsafe fn new(name: Ptr<i8>) -> Self {
        let mut this = Self { base: EmbedderNode::new(name, 0, Ptr::null()) };
        this.vptr = Ptr::new(rt::table!(EMBEDDER_ROOT_NODE_VTABLE));
        this
    }

    /// Graph::Node override.
    #[inline]
    pub unsafe fn is_root_node(&self) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderRootNodeVtable {
    pub destroy: unsafe fn(*mut EmbedderRootNode),
    pub delete: unsafe fn(*mut EmbedderRootNode),
    pub name: unsafe fn(*mut EmbedderRootNode) -> *const i8,
    pub size_in_bytes: unsafe fn(*mut EmbedderRootNode) -> usize,
    pub wrapper_node: unsafe fn(*mut EmbedderRootNode) -> *mut EmbedderGraphNode,
    pub is_root_node: unsafe fn(*mut EmbedderRootNode) -> bool,
    pub is_embedder_node: unsafe fn(*mut EmbedderRootNode) -> bool,
    pub name_prefix: unsafe fn(*mut EmbedderRootNode) -> *const i8,
    pub get_native_object: unsafe fn(*mut EmbedderRootNode) -> *mut rt::c_void,
    pub get_detachedness: unsafe fn(*mut EmbedderRootNode) -> u8,
    pub get_address: unsafe fn(*mut EmbedderRootNode) -> *const rt::c_void,
}

pub static EMBEDDER_ROOT_NODE_VTABLE: rt::Const<(rt::VTable<EmbedderRootNodeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EmbedderRootNodeVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        name: |p0| unsafe { Ptr::new(p0 as *mut EmbedderNode).name().raw() as *const i8 },
        size_in_bytes: |p0| unsafe { Ptr::new(p0 as *mut EmbedderNode).size_in_bytes() },
        wrapper_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut EmbedderNode).wrapper_node();
            p_.raw()
        },
        is_root_node: |p0| unsafe { (*p0).is_root_node() },
        is_embedder_node: |p0| unsafe { Ptr::new(p0 as *mut EmbedderGraphNode).is_embedder_node() },
        name_prefix: |p0| unsafe { Ptr::new(p0 as *mut EmbedderGraphNode).name_prefix().raw() as *const i8 },
        get_native_object: |p0| unsafe { Ptr::new(p0 as *mut EmbedderGraphNode).get_native_object().raw() },
        get_detachedness: |p0| unsafe { Ptr::new(p0 as *mut EmbedderGraphNode).get_detachedness() as u8 },
        get_address: |p0| unsafe { Ptr::new(p0 as *mut EmbedderGraphNode).get_address().raw() as *const rt::c_void },
    },
},));

/// Used to pass the global object to the build_embedder_graph callback.
/// Otherwise, the callback has to iterate the global handles to find the
/// global object.
pub static GLOBAL_OBJECT_POINTER: rt::Global<Ptr<Local<Value>>> = rt::Global::zeroed();

pub unsafe fn build_embedder_graph_plain(p0: *mut Isolate, p1: *mut EmbedderGraph, p2: *mut rt::c_void) {
    build_embedder_graph(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn build_embedder_graph(v8_isolate: Ptr<Isolate>, graph: Ptr<EmbedderGraph>, data: Ptr<rt::c_void>) {
    let global_node = graph.cast::<EmbedderGraphImpl>().v8_node(*GLOBAL_OBJECT_POINTER.p());
    let embedder_node_a = graph.cast::<EmbedderGraphImpl>().add_node(unique_ptr::with_ptr(
        rt::new_at(
            rt::operator_new(size_of::<EmbedderNode>()).cast::<EmbedderNode>(),
            EmbedderNode::new(c"EmbedderNodeA".p(), 10, Ptr::null()),
        )
        .cast(),
    ));
    let embedder_node_b = graph.cast::<EmbedderGraphImpl>().add_node(unique_ptr::with_ptr(
        rt::new_at(
            rt::operator_new(size_of::<EmbedderNode>()).cast::<EmbedderNode>(),
            EmbedderNode::new(c"EmbedderNodeB".p(), 20, Ptr::null()),
        )
        .cast(),
    ));
    let embedder_node_c = graph.cast::<EmbedderGraphImpl>().add_node(unique_ptr::with_ptr(
        rt::new_at(
            rt::operator_new(size_of::<EmbedderNode>()).cast::<EmbedderNode>(),
            EmbedderNode::new(c"EmbedderNodeC".p(), 30, Ptr::null()),
        )
        .cast(),
    ));
    let embedder_root = graph.cast::<EmbedderGraphImpl>().add_node(unique_ptr::with_ptr(
        rt::new_at(
            rt::operator_new(size_of::<EmbedderRootNode>()).cast::<EmbedderRootNode>(),
            EmbedderRootNode::new(c"EmbedderRoot".p()),
        )
        .base
        .base
        .p(),
    ));
    graph.cast::<EmbedderGraphImpl>().add_edge(global_node, embedder_node_a, Ptr::null());
    graph.cast::<EmbedderGraphImpl>().add_edge(embedder_node_a, embedder_node_b, Ptr::null());
    graph.cast::<EmbedderGraphImpl>().add_edge(embedder_root, embedder_node_c, Ptr::null());
    graph.cast::<EmbedderGraphImpl>().add_edge(embedder_node_c, global_node, Ptr::null());
}

pub unsafe fn check_embedder_graph_snapshot(isolate: Ptr<Isolate>, snapshot: Ptr<HeapSnapshot>) {
    let global = get_global_object(snapshot, true);
    let embedder_node_a = get_child_by_name(global, c"EmbedderNodeA".p());
    check_eq_2!(10, get_size(embedder_node_a), c"10 == GetSize(embedder_node_A)");
    let embedder_node_b = get_child_by_name(embedder_node_a, c"EmbedderNodeB".p());
    check_eq_2!(20, get_size(embedder_node_b), c"20 == GetSize(embedder_node_B)");
    let gc_roots = get_root_child(snapshot, c"(GC roots)".p());
    check_2!(gc_roots, c"gc_roots");
    let embedder_root = get_child_by_name(gc_roots, c"EmbedderRoot".p());
    check_2!(embedder_root, c"embedder_root");
    let embedder_node_c = get_child_by_name(embedder_root, c"EmbedderNodeC".p());
    check_eq_2!(30, get_size(embedder_node_c), c"30 == GetSize(embedder_node_C)");
    let global_reference = get_child_by_name(embedder_node_c, c"Object [JSGlobalObject]".p());
    check_2!(global_reference, c"global_reference");
}

pub unsafe fn test_embedder_graph() {
    V8_FLAGS.heap_profiler_use_embedder_graph.set(true);
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let isolate = env.isolate().cast::<isolate::Isolate>();
    let mut global_object =
        Local::<Value>::from_local_object(Utils::to_local_js_object(<DirectHandle<JSObject>>::with_object(
            <Tagged<JSObject>>::from_tagged(isolate.context().native_context().global_object()),
            isolate,
        )));
    *GLOBAL_OBJECT_POINTER.p().m() = global_object.p();
    let heap_profiler = env.isolate().get_heap_profiler();
    heap_profiler.add_build_embedder_graph_callback(Some(build_embedder_graph_plain), Ptr::null());
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    check_embedder_graph_snapshot(env.isolate(), snapshot);
    *GLOBAL_OBJECT_POINTER.p().m() = Ptr::null();
}

pub static REGISTER_TEST_EMBEDDER_GRAPH: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_embedder_graph() {
    REGISTER_TEST_EMBEDDER_GRAPH.p().construct(
        Some(test_embedder_graph),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"EmbedderGraph".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_EMBEDDER_GRAPH.p());
}

pub unsafe fn build_embedder_graph_with_named_edges_plain(
    p0: *mut Isolate,
    p1: *mut EmbedderGraph,
    p2: *mut rt::c_void,
) {
    build_embedder_graph_with_named_edges(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn build_embedder_graph_with_named_edges(
    v8_isolate: Ptr<Isolate>,
    graph: Ptr<EmbedderGraph>,
    data: Ptr<rt::c_void>,
) {
    let global_node = graph.cast::<EmbedderGraphImpl>().v8_node(*GLOBAL_OBJECT_POINTER.p());
    let embedder_node_a = graph.cast::<EmbedderGraphImpl>().add_node(unique_ptr::with_ptr(
        rt::new_at(
            rt::operator_new(size_of::<EmbedderNode>()).cast::<EmbedderNode>(),
            EmbedderNode::new(c"EmbedderNodeA".p(), 10, Ptr::null()),
        )
        .cast(),
    ));
    let embedder_node_b = graph.cast::<EmbedderGraphImpl>().add_node(unique_ptr::with_ptr(
        rt::new_at(
            rt::operator_new(size_of::<EmbedderNode>()).cast::<EmbedderNode>(),
            EmbedderNode::new(c"EmbedderNodeB".p(), 20, Ptr::null()),
        )
        .cast(),
    ));
    let embedder_node_c = graph.cast::<EmbedderGraphImpl>().add_node(unique_ptr::with_ptr(
        rt::new_at(
            rt::operator_new(size_of::<EmbedderNode>()).cast::<EmbedderNode>(),
            EmbedderNode::new(c"EmbedderNodeC".p(), 30, Ptr::null()),
        )
        .cast(),
    ));
    graph.cast::<EmbedderGraphImpl>().add_edge(global_node, embedder_node_a, c"global_to_a".p());
    graph.cast::<EmbedderGraphImpl>().add_edge(embedder_node_a, embedder_node_b, c"a_to_b".p());
    graph.cast::<EmbedderGraphImpl>().add_edge(embedder_node_b, embedder_node_c, Ptr::null());
}

pub unsafe fn check_embedder_graph_with_named_edges(isolate: Ptr<Isolate>, snapshot: Ptr<HeapSnapshot>) {
    let global = get_global_object(snapshot, true);
    let global_to_a = get_edge_by_child_name(global, c"EmbedderNodeA".p());
    check_2!(global_to_a, c"global_to_a");
    let _cmp = matches!(global_to_a.get_type(), v8_profiler::HeapGraphEdgeType::Internal);
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphEdge::kInternal == global_to_a->GetType()");
    check!(global_to_a.get_name().is_string(), c"global_to_a->GetName()->IsString()");
    check_eq!(
        0,
        strcmp(c"global_to_a".as_ptr(), get_name_heap_graph_edge(global_to_a).raw()),
        c"0 == strcmp(\"global_to_a\", GetName(global_to_a))"
    );
    let embedder_node_a = global_to_a.get_to_node();
    check_eq!(
        0,
        strcmp(c"EmbedderNodeA".as_ptr(), get_name(embedder_node_a).raw()),
        c"0 == strcmp(\"EmbedderNodeA\", GetName(embedder_node_A))"
    );
    check_eq_2!(10, get_size(embedder_node_a), c"10 == GetSize(embedder_node_A)");
    let a_to_b = get_edge_by_child_name(embedder_node_a, c"EmbedderNodeB".p());
    check_2!(a_to_b, c"a_to_b");
    check!(a_to_b.get_name().is_string(), c"a_to_b->GetName()->IsString()");
    check_eq!(
        0,
        strcmp(c"a_to_b".as_ptr(), get_name_heap_graph_edge(a_to_b).raw()),
        c"0 == strcmp(\"a_to_b\", GetName(a_to_b))"
    );
    let _cmp = matches!(a_to_b.get_type(), v8_profiler::HeapGraphEdgeType::Internal);
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphEdge::kInternal == a_to_b->GetType()");
    let embedder_node_b = a_to_b.get_to_node();
    check_eq!(
        0,
        strcmp(c"EmbedderNodeB".as_ptr(), get_name(embedder_node_b).raw()),
        c"0 == strcmp(\"EmbedderNodeB\", GetName(embedder_node_B))"
    );
    check_eq_2!(20, get_size(embedder_node_b), c"20 == GetSize(embedder_node_B)");
    let b_to_c = get_edge_by_child_name(embedder_node_b, c"EmbedderNodeC".p());
    check_2!(b_to_c, c"b_to_c");
    check!(b_to_c.get_name().is_number(), c"b_to_c->GetName()->IsNumber()");
    let _cmp = matches!(b_to_c.get_type(), v8_profiler::HeapGraphEdgeType::Element);
    rt::check!(_cmp, v8_fatal, c"v8::HeapGraphEdge::kElement == b_to_c->GetType()");
    let embedder_node_c = b_to_c.get_to_node();
    check_eq!(
        0,
        strcmp(c"EmbedderNodeC".as_ptr(), get_name(embedder_node_c).raw()),
        c"0 == strcmp(\"EmbedderNodeC\", GetName(embedder_node_C))"
    );
    check_eq_2!(30, get_size(embedder_node_c), c"30 == GetSize(embedder_node_C)");
}

pub unsafe fn test_embedder_graph_with_named_edges() {
    V8_FLAGS.heap_profiler_use_embedder_graph.set(true);
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let isolate = env.isolate().cast::<isolate::Isolate>();
    let mut global_object =
        Local::<Value>::from_local_object(Utils::to_local_js_object(<DirectHandle<JSObject>>::with_object(
            <Tagged<JSObject>>::from_tagged(isolate.context().native_context().global_object()),
            isolate,
        )));
    *GLOBAL_OBJECT_POINTER.p().m() = global_object.p();
    let heap_profiler = env.isolate().get_heap_profiler();
    heap_profiler.add_build_embedder_graph_callback(Some(build_embedder_graph_with_named_edges_plain), Ptr::null());
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    check_embedder_graph_with_named_edges(env.isolate(), snapshot);
    *GLOBAL_OBJECT_POINTER.p().m() = Ptr::null();
}

pub static REGISTER_TEST_EMBEDDER_GRAPH_WITH_NAMED_EDGES: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_embedder_graph_with_named_edges() {
    REGISTER_TEST_EMBEDDER_GRAPH_WITH_NAMED_EDGES.p().construct(
        Some(test_embedder_graph_with_named_edges),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"EmbedderGraphWithNamedEdges".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_EMBEDDER_GRAPH_WITH_NAMED_EDGES.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphBuildingContext {
    pub counter: i32,
}

impl GraphBuildingContext {
    #[inline]
    pub unsafe fn new() -> Self { Self { counter: 0 } }
}

pub unsafe fn check_embedder_graph_snapshot_with_context(
    isolate: Ptr<Isolate>,
    snapshot: Ptr<HeapSnapshot>,
    context: Ptr<GraphBuildingContext>,
) {
    let global = get_global_object(snapshot, true);
    check_ge!(context.counter, 1, c"context->counter >= 1");
    check_le!(context.counter, 2, c"context->counter <= 2");
    let embedder_node_a = get_child_by_name(global, c"EmbedderNodeA".p());
    check_eq_2!(10, get_size(embedder_node_a), c"10 == GetSize(embedder_node_A)");
    let embedder_node_b = get_child_by_name(global, c"EmbedderNodeB".p());
    if context.counter == 2 {
        check_not_null!(embedder_node_b, c"(embedder_node_B) != nullptr");
        check_eq_2!(20, get_size(embedder_node_b), c"20 == GetSize(embedder_node_B)");
    } else {
        check_null!(embedder_node_b, c"(embedder_node_B) == nullptr");
    }
}

pub unsafe fn build_embedder_graph_with_context_plain(p0: *mut Isolate, p1: *mut EmbedderGraph, p2: *mut rt::c_void) {
    build_embedder_graph_with_context(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn build_embedder_graph_with_context(
    v8_isolate: Ptr<Isolate>,
    graph: Ptr<EmbedderGraph>,
    data: Ptr<rt::c_void>,
) {
    let context = data.cast::<GraphBuildingContext>();
    let global_node = graph.cast::<EmbedderGraphImpl>().v8_node(*GLOBAL_OBJECT_POINTER.p());
    check_ge!(context.counter, 0, c"context->counter >= 0");
    check_le!(context.counter, 1, c"context->counter <= 1");
    let v = context.counter;
    context.m().counter = v.wrapping_add(1);
    match v {
        0 => {
            let embedder_node_a = graph.cast::<EmbedderGraphImpl>().add_node(unique_ptr::with_ptr(
                rt::new_at(
                    rt::operator_new(size_of::<EmbedderNode>()).cast::<EmbedderNode>(),
                    EmbedderNode::new(c"EmbedderNodeA".p(), 10, Ptr::null()),
                )
                .cast(),
            ));
            graph.cast::<EmbedderGraphImpl>().add_edge(global_node, embedder_node_a, Ptr::null());
        }
        1 => {
            let embedder_node_b = graph.cast::<EmbedderGraphImpl>().add_node(unique_ptr::with_ptr(
                rt::new_at(
                    rt::operator_new(size_of::<EmbedderNode>()).cast::<EmbedderNode>(),
                    EmbedderNode::new(c"EmbedderNodeB".p(), 20, Ptr::null()),
                )
                .cast(),
            ));
            graph.cast::<EmbedderGraphImpl>().add_edge(global_node, embedder_node_b, Ptr::null());
        }
        _ => {}
    }
}

pub unsafe fn test_embedder_graph_multiple_callbacks() {
    V8_FLAGS.heap_profiler_use_embedder_graph.set(true);
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let isolate = env.isolate().cast::<isolate::Isolate>();
    let mut global_object =
        Local::<Value>::from_local_object(Utils::to_local_js_object(<DirectHandle<JSObject>>::with_object(
            <Tagged<JSObject>>::from_tagged(isolate.context().native_context().global_object()),
            isolate,
        )));
    *GLOBAL_OBJECT_POINTER.p().m() = global_object.p();
    let heap_profiler = env.isolate().get_heap_profiler();
    let mut context = GraphBuildingContext::new();
    heap_profiler.add_build_embedder_graph_callback(Some(build_embedder_graph_with_context_plain), context.p().cast());
    heap_profiler.add_build_embedder_graph_callback(Some(build_embedder_graph_with_context_plain), context.p().cast());
    let mut snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check_eq!(context.counter, 2, c"context.counter == 2");
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    check_embedder_graph_snapshot_with_context(env.isolate(), snapshot, context.p());
    heap_profiler
        .remove_build_embedder_graph_callback(Some(build_embedder_graph_with_context_plain), context.p().cast());
    context.counter = 0;
    snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check_eq!(context.counter, 1, c"context.counter == 1");
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    check_embedder_graph_snapshot_with_context(env.isolate(), snapshot, context.p());
    *GLOBAL_OBJECT_POINTER.p().m() = Ptr::null();
}

pub static REGISTER_TEST_EMBEDDER_GRAPH_MULTIPLE_CALLBACKS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_embedder_graph_multiple_callbacks() {
    REGISTER_TEST_EMBEDDER_GRAPH_MULTIPLE_CALLBACKS.p().construct(
        Some(test_embedder_graph_multiple_callbacks),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"EmbedderGraphMultipleCallbacks".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_EMBEDDER_GRAPH_MULTIPLE_CALLBACKS.p());
}

pub unsafe fn test_strong_handle_annotation() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    rt::scoped!(Persistent<Object>, handle1 = Persistent::<Object>::new());
    rt::scoped!(Persistent<Object>, handle2 = Persistent::<Object>::new());
    handle1.reset_with_isolate(env.isolate(), Ptr::to(&mut Object::make(env.isolate())));
    handle2.reset_with_isolate(env.isolate(), Ptr::to(&mut Object::make(env.isolate())));
    handle1.annotate_strong_retainer(c"my_label".p());
    handle2.annotate_strong_retainer(c"my_label".p());
    let heap_profiler = env.isolate().get_heap_profiler();
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    let gc_roots = get_root_child(snapshot, c"(GC roots)".p());
    check_2!(gc_roots, c"gc_roots");
    let global_handles = get_child_by_name(gc_roots, c"(Global handles)".p());
    check_2!(global_handles, c"global_handles");
    let mut found: i32 = 0;
    let mut i: i32 = 0;
    let count = global_handles.get_children_count();
    while i < count {
        {
            let edge = global_handles.get_child(i);
            rt::object!(edge_name = Utf8Value::construct(CcTest::isolate(), edge.get_name()));
            if ends_with((*edge_name).deref_mut(), c"my_label".p()) {
                found = found.wrapping_add(1);
            }
        }
        i += 1;
    }
    check_eq!(2, found, c"2 == found");
}

pub static REGISTER_TEST_STRONG_HANDLE_ANNOTATION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_strong_handle_annotation() {
    REGISTER_TEST_STRONG_HANDLE_ANNOTATION.p().construct(
        Some(test_strong_handle_annotation),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"StrongHandleAnnotation".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_STRONG_HANDLE_ANNOTATION.p());
}

pub unsafe fn build_embedder_graph_with_wrapper_node_plain(
    p0: *mut Isolate,
    p1: *mut EmbedderGraph,
    p2: *mut rt::c_void,
) {
    build_embedder_graph_with_wrapper_node(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn build_embedder_graph_with_wrapper_node(
    v8_isolate: Ptr<Isolate>,
    graph: Ptr<EmbedderGraph>,
    data: Ptr<rt::c_void>,
) {
    let global_node = graph.cast::<EmbedderGraphImpl>().v8_node(*GLOBAL_OBJECT_POINTER.p());
    let wrapper_node = graph.cast::<EmbedderGraphImpl>().add_node(unique_ptr::with_ptr(
        rt::new_at(
            rt::operator_new(size_of::<EmbedderNode>()).cast::<EmbedderNode>(),
            EmbedderNode::new(c"WrapperNode / TAG".p(), 10, Ptr::null()),
        )
        .cast(),
    ));
    let embedder_node = graph.cast::<EmbedderGraphImpl>().add_node(unique_ptr::with_ptr(
        rt::new_at(
            rt::operator_new(size_of::<EmbedderNode>()).cast::<EmbedderNode>(),
            EmbedderNode::new(c"EmbedderNode".p(), 10, wrapper_node),
        )
        .cast(),
    ));
    let other_node = graph.cast::<EmbedderGraphImpl>().add_node(unique_ptr::with_ptr(
        rt::new_at(
            rt::operator_new(size_of::<EmbedderNode>()).cast::<EmbedderNode>(),
            EmbedderNode::new(c"OtherNode".p(), 20, Ptr::null()),
        )
        .cast(),
    ));
    graph.cast::<EmbedderGraphImpl>().add_edge(global_node, embedder_node, Ptr::null());
    graph.cast::<EmbedderGraphImpl>().add_edge(wrapper_node, other_node, Ptr::null());
    let wrapper_node2 = graph.cast::<EmbedderGraphImpl>().add_node(unique_ptr::with_ptr(
        rt::new_at(
            rt::operator_new(size_of::<EmbedderNode>()).cast::<EmbedderNode>(),
            EmbedderNode::new(c"WrapperNode2".p(), 10, Ptr::null()),
        )
        .cast(),
    ));
    let embedder_node2 = graph.cast::<EmbedderGraphImpl>().add_node(unique_ptr::with_ptr(
        rt::new_at(
            rt::operator_new(size_of::<EmbedderNode>()).cast::<EmbedderNode>(),
            EmbedderNode::new(c"EmbedderNode2".p(), 10, wrapper_node2),
        )
        .cast(),
    ));
    graph.cast::<EmbedderGraphImpl>().add_edge(global_node, embedder_node2, Ptr::null());
    graph.cast::<EmbedderGraphImpl>().add_edge(embedder_node2, wrapper_node2, Ptr::null());
    graph.cast::<EmbedderGraphImpl>().add_edge(wrapper_node2, other_node, Ptr::null());
}

pub unsafe fn test_embedder_graph_with_wrapper_node() {
    V8_FLAGS.heap_profiler_use_embedder_graph.set(true);
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let isolate = env.isolate().cast::<isolate::Isolate>();
    let mut global_object =
        Local::<Value>::from_local_object(Utils::to_local_js_object(<DirectHandle<JSObject>>::with_object(
            <Tagged<JSObject>>::from_tagged(isolate.context().native_context().global_object()),
            isolate,
        )));
    *GLOBAL_OBJECT_POINTER.p().m() = global_object.p();
    let heap_profiler = env.isolate().get_heap_profiler();
    heap_profiler.add_build_embedder_graph_callback(Some(build_embedder_graph_with_wrapper_node_plain), Ptr::null());
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let embedder_node = get_child_by_name(global, c"EmbedderNode / TAG".p());
    let mut other_node = get_child_by_name(embedder_node, c"OtherNode".p());
    check_2!(other_node, c"other_node");
    let wrapper_node = get_child_by_name(embedder_node, c"WrapperNode / TAG".p());
    check!(wrapper_node.is_null(), c"!wrapper_node");
    let embedder_node2 = get_child_by_name(global, c"EmbedderNode2".p());
    other_node = get_child_by_name(embedder_node2, c"OtherNode".p());
    check_2!(other_node, c"other_node");
    let wrapper_node2 = get_child_by_name(embedder_node, c"WrapperNode2".p());
    check!(wrapper_node2.is_null(), c"!wrapper_node2");
    *GLOBAL_OBJECT_POINTER.p().m() = Ptr::null();
}

pub static REGISTER_TEST_EMBEDDER_GRAPH_WITH_WRAPPER_NODE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_embedder_graph_with_wrapper_node() {
    REGISTER_TEST_EMBEDDER_GRAPH_WITH_WRAPPER_NODE.p().construct(
        Some(test_embedder_graph_with_wrapper_node),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"EmbedderGraphWithWrapperNode".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_EMBEDDER_GRAPH_WITH_WRAPPER_NODE.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderNodeWithPrefix {
    pub base: EmbedderGraphNode,
    pub prefix: Ptr<i8>,
    pub name: Ptr<i8>,
}

rt::derives!(EmbedderNodeWithPrefix, base: EmbedderGraphNode);

impl EmbedderNodeWithPrefix {
    #[inline]
    pub unsafe fn destroy(&self) { EmbedderGraphNode::destroy(self); }

    #[inline]
    pub unsafe fn new(prefix: Ptr<i8>, name: Ptr<i8>) -> Self {
        let mut this = Self { base: EmbedderGraphNode::new(), prefix, name };
        this.vptr = Ptr::new(rt::table!(EMBEDDER_NODE_WITH_PREFIX_VTABLE));
        this
    }

    /// Graph::Node overrides.
    #[inline]
    pub unsafe fn name(&self) -> Ptr<i8> { self.name }

    #[inline]
    pub unsafe fn size_in_bytes(&self) -> usize { 0 }

    #[inline]
    pub unsafe fn name_prefix(&self) -> Ptr<i8> { self.prefix }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderNodeWithPrefixVtable {
    pub destroy: unsafe fn(*mut EmbedderNodeWithPrefix),
    pub delete: unsafe fn(*mut EmbedderNodeWithPrefix),
    pub name: unsafe fn(*mut EmbedderNodeWithPrefix) -> *const i8,
    pub size_in_bytes: unsafe fn(*mut EmbedderNodeWithPrefix) -> usize,
    pub wrapper_node: unsafe fn(*mut EmbedderNodeWithPrefix) -> *mut EmbedderGraphNode,
    pub is_root_node: unsafe fn(*mut EmbedderNodeWithPrefix) -> bool,
    pub is_embedder_node: unsafe fn(*mut EmbedderNodeWithPrefix) -> bool,
    pub name_prefix: unsafe fn(*mut EmbedderNodeWithPrefix) -> *const i8,
    pub get_native_object: unsafe fn(*mut EmbedderNodeWithPrefix) -> *mut rt::c_void,
    pub get_detachedness: unsafe fn(*mut EmbedderNodeWithPrefix) -> u8,
    pub get_address: unsafe fn(*mut EmbedderNodeWithPrefix) -> *const rt::c_void,
}

pub static EMBEDDER_NODE_WITH_PREFIX_VTABLE: rt::Const<(rt::VTable<EmbedderNodeWithPrefixVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: EmbedderNodeWithPrefixVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            name: |p0| unsafe { (*p0).name().raw() as *const i8 },
            size_in_bytes: |p0| unsafe { (*p0).size_in_bytes() },
            wrapper_node: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut EmbedderGraphNode).wrapper_node();
                p_.raw()
            },
            is_root_node: |p0| unsafe { Ptr::new(p0 as *mut EmbedderGraphNode).is_root_node() },
            is_embedder_node: |p0| unsafe { Ptr::new(p0 as *mut EmbedderGraphNode).is_embedder_node() },
            name_prefix: |p0| unsafe { (*p0).name_prefix().raw() as *const i8 },
            get_native_object: |p0| unsafe { Ptr::new(p0 as *mut EmbedderGraphNode).get_native_object().raw() },
            get_detachedness: |p0| unsafe { Ptr::new(p0 as *mut EmbedderGraphNode).get_detachedness() as u8 },
            get_address: |p0| unsafe {
                Ptr::new(p0 as *mut EmbedderGraphNode).get_address().raw() as *const rt::c_void
            },
        },
    },));

pub unsafe fn build_embedder_graph_with_prefix_plain(p0: *mut Isolate, p1: *mut EmbedderGraph, p2: *mut rt::c_void) {
    build_embedder_graph_with_prefix(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn build_embedder_graph_with_prefix(
    v8_isolate: Ptr<Isolate>,
    graph: Ptr<EmbedderGraph>,
    data: Ptr<rt::c_void>,
) {
    let global_node = graph.cast::<EmbedderGraphImpl>().v8_node(*GLOBAL_OBJECT_POINTER.p());
    let node = graph.cast::<EmbedderGraphImpl>().add_node(unique_ptr::with_ptr(
        rt::new_at(
            rt::operator_new(size_of::<EmbedderNodeWithPrefix>()).cast::<EmbedderNodeWithPrefix>(),
            EmbedderNodeWithPrefix::new(c"Detached".p(), c"Node".p()),
        )
        .cast(),
    ));
    graph.cast::<EmbedderGraphImpl>().add_edge(global_node, node, Ptr::null());
}

pub unsafe fn test_embedder_graph_with_prefix() {
    V8_FLAGS.heap_profiler_use_embedder_graph.set(true);
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let isolate = env.isolate().cast::<isolate::Isolate>();
    let mut global_object =
        Local::<Value>::from_local_object(Utils::to_local_js_object(<DirectHandle<JSObject>>::with_object(
            <Tagged<JSObject>>::from_tagged(isolate.context().native_context().global_object()),
            isolate,
        )));
    *GLOBAL_OBJECT_POINTER.p().m() = global_object.p();
    let heap_profiler = env.isolate().get_heap_profiler();
    heap_profiler.add_build_embedder_graph_callback(Some(build_embedder_graph_with_prefix_plain), Ptr::null());
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    let node = get_child_by_name(global, c"Detached Node".p());
    check_2!(node, c"node");
    *GLOBAL_OBJECT_POINTER.p().m() = Ptr::null();
}

pub static REGISTER_TEST_EMBEDDER_GRAPH_WITH_PREFIX: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_embedder_graph_with_prefix() {
    REGISTER_TEST_EMBEDDER_GRAPH_WITH_PREFIX.p().construct(
        Some(test_embedder_graph_with_prefix),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"EmbedderGraphWithPrefix".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_EMBEDDER_GRAPH_WITH_PREFIX.p());
}

#[inline]
pub unsafe fn to_address(n: i32) -> usize { n as usize }

pub unsafe fn test_address_to_trace_map() {
    rt::object!(map = AddressToTraceMap::construct());
    check_eq!(0, map.get_trace_node_id(to_address(150)), c"0u == map.GetTraceNodeId(ToAddress(150))");
    // [0x100, 0x200) -> 1
    map.add_range(to_address(0x100), 0x100, 1);
    check_eq!(0, map.get_trace_node_id(to_address(0x50)), c"0u == map.GetTraceNodeId(ToAddress(0x50))");
    check_eq!(1, map.get_trace_node_id(to_address(0x100)), c"1u == map.GetTraceNodeId(ToAddress(0x100))");
    check_eq!(1, map.get_trace_node_id(to_address(0x150)), c"1u == map.GetTraceNodeId(ToAddress(0x150))");
    check_eq!(
        0,
        map.get_trace_node_id(to_address(0x100 + 0x100)),
        c"0u == map.GetTraceNodeId(ToAddress(0x100 + 0x100))"
    );
    check_eq!(1, map.size(), c"1u == map.size()");
    // [0x100, 0x200) -> 1, [0x200, 0x300) -> 2
    map.add_range(to_address(0x200), 0x100, 2);
    check_eq!(2, map.get_trace_node_id(to_address(0x2A0)), c"2u == map.GetTraceNodeId(ToAddress(0x2A0))");
    check_eq!(2, map.size(), c"2u == map.size()");
    // [0x100, 0x180) -> 1, [0x180, 0x280) -> 3, [0x280, 0x300) -> 2
    map.add_range(to_address(0x180), 0x100, 3);
    check_eq!(1, map.get_trace_node_id(to_address(0x17F)), c"1u == map.GetTraceNodeId(ToAddress(0x17F))");
    check_eq!(2, map.get_trace_node_id(to_address(0x280)), c"2u == map.GetTraceNodeId(ToAddress(0x280))");
    check_eq!(3, map.get_trace_node_id(to_address(0x180)), c"3u == map.GetTraceNodeId(ToAddress(0x180))");
    check_eq!(3, map.size(), c"3u == map.size()");
    // [0x100, 0x180) -> 1, [0x180, 0x280) -> 3, [0x280, 0x300) -> 2,
    // [0x400, 0x500) -> 4
    map.add_range(to_address(0x400), 0x100, 4);
    check_eq!(1, map.get_trace_node_id(to_address(0x17F)), c"1u == map.GetTraceNodeId(ToAddress(0x17F))");
    check_eq!(2, map.get_trace_node_id(to_address(0x280)), c"2u == map.GetTraceNodeId(ToAddress(0x280))");
    check_eq!(3, map.get_trace_node_id(to_address(0x180)), c"3u == map.GetTraceNodeId(ToAddress(0x180))");
    check_eq!(4, map.get_trace_node_id(to_address(0x450)), c"4u == map.GetTraceNodeId(ToAddress(0x450))");
    check_eq!(0, map.get_trace_node_id(to_address(0x500)), c"0u == map.GetTraceNodeId(ToAddress(0x500))");
    check_eq!(0, map.get_trace_node_id(to_address(0x350)), c"0u == map.GetTraceNodeId(ToAddress(0x350))");
    check_eq!(4, map.size(), c"4u == map.size()");
    // [0x100, 0x180) -> 1, [0x180, 0x200) -> 3, [0x200, 0x600) -> 5
    map.add_range(to_address(0x200), 0x400, 5);
    check_eq!(5, map.get_trace_node_id(to_address(0x200)), c"5u == map.GetTraceNodeId(ToAddress(0x200))");
    check_eq!(5, map.get_trace_node_id(to_address(0x400)), c"5u == map.GetTraceNodeId(ToAddress(0x400))");
    check_eq!(3, map.size(), c"3u == map.size()");
    // [0x100, 0x180) -> 1, [0x180, 0x200) -> 7, [0x200, 0x600) ->5
    map.add_range(to_address(0x180), 0x80, 6);
    map.add_range(to_address(0x180), 0x80, 7);
    check_eq!(7, map.get_trace_node_id(to_address(0x180)), c"7u == map.GetTraceNodeId(ToAddress(0x180))");
    check_eq!(5, map.get_trace_node_id(to_address(0x200)), c"5u == map.GetTraceNodeId(ToAddress(0x200))");
    check_eq!(3, map.size(), c"3u == map.size()");
    map.clear();
    check_eq!(0, map.size(), c"0u == map.size()");
    check_eq!(0, map.get_trace_node_id(to_address(0x400)), c"0u == map.GetTraceNodeId(ToAddress(0x400))");
}

pub static REGISTER_TEST_ADDRESS_TO_TRACE_MAP: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_address_to_trace_map() {
    REGISTER_TEST_ADDRESS_TO_TRACE_MAP.p().construct(
        Some(test_address_to_trace_map),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"AddressToTraceMap".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ADDRESS_TO_TRACE_MAP.p());
}

pub unsafe fn find_allocation_profile_node(
    isolate: Ptr<Isolate>,
    profile: Ptr<AllocationProfile>,
    names: Vector<Ptr<i8>>,
) -> Ptr<AllocationProfileNode> {
    let mut node = profile.cast::<sampling_heap_profiler::AllocationProfile>().get_root_node();
    let mut i: i32 = 0;
    while !node.is_null() && i < names.length() {
        {
            let name = *names.index(i as usize);
            rt::scoped!(
                vector<Ptr<AllocationProfileNode>, allocator<Ptr<AllocationProfileNode>>>,
                children = vector::new_copy(node.children.p())
            );
            node = Ptr::null();
            for child in rt::values(children.begin_mut().__i, children.end_mut().__i) {
                rt::object!(child_name = Utf8Value::construct(isolate, Local::from_local(child.name)));
                if strcmp((*child_name).deref_mut().raw(), name.raw()) == 0 {
                    node = child;
                    break;
                }
            }
        }
        i += 1;
    }
    node
}

pub unsafe fn check_no_zero_count_nodes(node: Ptr<AllocationProfileNode>) {
    for alloc_ in rt::values(node.allocations.begin_mut().__i, node.allocations.end_mut().__i) {
        check_gt!(alloc_.count, 0, c"alloc.count > 0u");
    }
    for child in rt::values(node.children.begin_mut().__i, node.children.end_mut().__i) {
        check_no_zero_count_nodes(child);
    }
}

pub unsafe fn number_of_allocations(node: Ptr<AllocationProfileNode>) -> i32 {
    let mut count: i32 = 0;
    for allocation in rt::values(node.allocations.begin().__i, node.allocations.end().__i) {
        count = count.wrapping_add(allocation.count as i32);
    }
    count
}

pub static SIMPLE_SAMPLING_HEAP_PROFILER_SCRIPT: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"var A = [];\nfunction bar(size) { return new Array(size); }\n%NeverOptimizeFunction(bar);\nvar foo = function() {\n  for (var i = 0; i < 2048; ++i) {\n    A[i] = bar(1024);\n  }\n}\nfoo();".as_ptr()));

pub unsafe fn test_sampling_heap_profiler() {
    V8_FLAGS.allow_natives_syntax.set(true);
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let heap_profiler = env.isolate().get_heap_profiler();
    // Suppress randomness to avoid flakiness in tests.
    V8_FLAGS.sampling_heap_profiler_suppress_randomness.set(true);
    // Sample should be empty if requested before sampling has started.
    let mut profile = heap_profiler.get_allocation_profile();
    check_null!(profile, c"(profile) == nullptr");
    {
        heap_profiler.start_sampling_heap_profiler(1024, 16, HeapProfiler::SAMPLING_NO_FLAGS, None);
        compile_run_str(*SIMPLE_SAMPLING_HEAP_PROFILER_SCRIPT.p());
        rt::scoped!(unique_ptr<AllocationProfile, default_delete<AllocationProfile>>, profile = unique_ptr::<AllocationProfile, default_delete<AllocationProfile>>::with_ptr(heap_profiler.get_allocation_profile()));
        check_5!(profile, c"profile");
        let mut names: [Ptr<i8>; 3] = [Ptr::new(rt::EMPTY.as_ptr()), c"foo".p(), c"bar".p()];
        let node_bar = find_allocation_profile_node(env.isolate(), profile.get(), array_vector(names.p()));
        check_2!(node_bar, c"node_bar");
        heap_profiler.stop_sampling_heap_profiler();
    }
    // Samples should get cleared once sampling is stopped.
    let mut profile = heap_profiler.get_allocation_profile();
    check_null!(profile, c"(profile) == nullptr");
    // A more complicated test cases with deeper call graph and dynamically
    // generated function names.
    {
        heap_profiler.start_sampling_heap_profiler(64, 16, HeapProfiler::SAMPLING_NO_FLAGS, None);
        compile_run_str(*RECORD_TRACE_TREE_SOURCE.p());
        rt::scoped!(unique_ptr<AllocationProfile, default_delete<AllocationProfile>>, profile = unique_ptr::<AllocationProfile, default_delete<AllocationProfile>>::with_ptr(heap_profiler.get_allocation_profile()));
        check_5!(profile, c"profile");
        let mut names1: [Ptr<i8>; 5] =
            [Ptr::new(rt::EMPTY.as_ptr()), c"start".p(), c"f_0_0".p(), c"f_0_1".p(), c"f_0_2".p()];
        let node1 = find_allocation_profile_node(env.isolate(), profile.get(), array_vector(names1.p()));
        check_2!(node1, c"node1");
        let mut names2: [Ptr<i8>; 2] = [Ptr::new(rt::EMPTY.as_ptr()), c"generateFunctions".p()];
        let node2 = find_allocation_profile_node(env.isolate(), profile.get(), array_vector(names2.p()));
        check_2!(node2, c"node2");
        heap_profiler.stop_sampling_heap_profiler();
    }
    // A test case with scripts unloaded before profile gathered
    heap_profiler.start_sampling_heap_profiler(64, 16, HeapProfiler::SAMPLING_NO_FLAGS, None);
    compile_run_str(c"for (var i = 0; i < 1024; i++) {\n  eval(\"new Array(100)\");\n}\n".p());
    invoke_major_gc(CcTest::heap());
    rt::scoped!(unique_ptr<AllocationProfile, default_delete<AllocationProfile>>, profile = unique_ptr::<AllocationProfile, default_delete<AllocationProfile>>::with_ptr(heap_profiler.get_allocation_profile()));
    check_5!(profile, c"profile");
    check_no_zero_count_nodes(profile.arrow().cast::<sampling_heap_profiler::AllocationProfile>().get_root_node());
    heap_profiler.stop_sampling_heap_profiler();
}

pub static REGISTER_TEST_SAMPLING_HEAP_PROFILER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_sampling_heap_profiler() {
    REGISTER_TEST_SAMPLING_HEAP_PROFILER.p().construct(
        Some(test_sampling_heap_profiler),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"SamplingHeapProfiler".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SAMPLING_HEAP_PROFILER.p());
}

pub unsafe fn test_sampling_heap_profiler_rate_agnostic_estimates() {
    V8_FLAGS.allow_natives_syntax.set(true);
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let heap_profiler = env.isolate().get_heap_profiler();
    // Disable compilation cache to force compilation in both cases
    V8_FLAGS.compilation_cache.set(false);
    // Suppress randomness to avoid flakiness in tests.
    V8_FLAGS.sampling_heap_profiler_suppress_randomness.set(true);
    // stress_incremental_marking adds randomness to the test.
    V8_FLAGS.stress_incremental_marking.set(false);
    // warmup compilation
    compile_run_str(*SIMPLE_SAMPLING_HEAP_PROFILER_SCRIPT.p());
    let count_1024: i32;
    {
        heap_profiler.start_sampling_heap_profiler(1024, 16, HeapProfiler::SAMPLING_NO_FLAGS, None);
        compile_run_str(*SIMPLE_SAMPLING_HEAP_PROFILER_SCRIPT.p());
        rt::scoped!(unique_ptr<AllocationProfile, default_delete<AllocationProfile>>, profile = unique_ptr::<AllocationProfile, default_delete<AllocationProfile>>::with_ptr(heap_profiler.get_allocation_profile()));
        check_5!(profile, c"profile");
        let mut path_to_foo: [Ptr<i8>; 2] = [Ptr::new(rt::EMPTY.as_ptr()), c"foo".p()];
        let node_foo = find_allocation_profile_node(env.isolate(), profile.get(), array_vector(path_to_foo.p()));
        check_2!(node_foo, c"node_foo");
        let mut path_to_bar: [Ptr<i8>; 3] = [Ptr::new(rt::EMPTY.as_ptr()), c"foo".p(), c"bar".p()];
        let node_bar = find_allocation_profile_node(env.isolate(), profile.get(), array_vector(path_to_bar.p()));
        check_2!(node_bar, c"node_bar");
        // Function bar can be inlined in foo.
        count_1024 = number_of_allocations(node_foo).wrapping_add(number_of_allocations(node_bar));
        heap_profiler.stop_sampling_heap_profiler();
    }
    // Sampling at a higher rate should give us similar numbers of objects.
    heap_profiler.start_sampling_heap_profiler(128, 16, HeapProfiler::SAMPLING_NO_FLAGS, None);
    compile_run_str(*SIMPLE_SAMPLING_HEAP_PROFILER_SCRIPT.p());
    rt::scoped!(unique_ptr<AllocationProfile, default_delete<AllocationProfile>>, profile = unique_ptr::<AllocationProfile, default_delete<AllocationProfile>>::with_ptr(heap_profiler.get_allocation_profile()));
    check_5!(profile, c"profile");
    let mut path_to_foo: [Ptr<i8>; 2] = [Ptr::new(rt::EMPTY.as_ptr()), c"foo".p()];
    let node_foo = find_allocation_profile_node(env.isolate(), profile.get(), array_vector(path_to_foo.p()));
    check_2!(node_foo, c"node_foo");
    let mut path_to_bar: [Ptr<i8>; 3] = [Ptr::new(rt::EMPTY.as_ptr()), c"foo".p(), c"bar".p()];
    let node_bar = find_allocation_profile_node(env.isolate(), profile.get(), array_vector(path_to_bar.p()));
    check_2!(node_bar, c"node_bar");
    // Function bar can be inlined in foo.
    let count_128 = number_of_allocations(node_foo).wrapping_add(number_of_allocations(node_bar));
    // We should have similar unsampled counts of allocations. Though
    // we will sample different numbers of objects at different rates,
    // the unsampling process should produce similar final estimates
    // at the true number of allocations. However, the process to
    // determine these unsampled counts is probabilisitic so we need to
    // account for error.
    let max_count = count_128.max(count_1024) as f64;
    let min_count = count_128.min(count_1024) as f64;
    let percent_difference = (max_count - min_count) / min_count;
    check_lt!(percent_difference, 0.1, c"percent_difference < 0.1");
    heap_profiler.stop_sampling_heap_profiler();
}

pub static REGISTER_TEST_SAMPLING_HEAP_PROFILER_RATE_AGNOSTIC_ESTIMATES: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_sampling_heap_profiler_rate_agnostic_estimates() {
    REGISTER_TEST_SAMPLING_HEAP_PROFILER_RATE_AGNOSTIC_ESTIMATES.p().construct(
        Some(test_sampling_heap_profiler_rate_agnostic_estimates),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"SamplingHeapProfilerRateAgnosticEstimates".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SAMPLING_HEAP_PROFILER_RATE_AGNOSTIC_ESTIMATES.p());
}

pub unsafe fn test_sampling_heap_profiler_api_allocation() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let heap_profiler = env.isolate().get_heap_profiler();
    // Suppress randomness to avoid flakiness in tests.
    V8_FLAGS.sampling_heap_profiler_suppress_randomness.set(true);
    heap_profiler.start_sampling_heap_profiler(256, 16, HeapProfiler::SAMPLING_NO_FLAGS, None);
    for _ in 0..8i32 * 1024 {
        Object::make(env.isolate());
    }
    rt::scoped!(unique_ptr<AllocationProfile, default_delete<AllocationProfile>>, profile = unique_ptr::<AllocationProfile, default_delete<AllocationProfile>>::with_ptr(heap_profiler.get_allocation_profile()));
    check_5!(profile, c"profile");
    let mut names: [Ptr<i8>; 1] = [c"(V8 API)".p()];
    let node = find_allocation_profile_node(env.isolate(), profile.get(), array_vector(names.p()));
    check_2!(node, c"node");
    heap_profiler.stop_sampling_heap_profiler();
}

pub static REGISTER_TEST_SAMPLING_HEAP_PROFILER_API_ALLOCATION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_sampling_heap_profiler_api_allocation() {
    REGISTER_TEST_SAMPLING_HEAP_PROFILER_API_ALLOCATION.p().construct(
        Some(test_sampling_heap_profiler_api_allocation),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"SamplingHeapProfilerApiAllocation".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SAMPLING_HEAP_PROFILER_API_ALLOCATION.p());
}

pub unsafe fn test_sampling_heap_profiler_api_samples() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let heap_profiler = env.isolate().get_heap_profiler();
    // Suppress randomness to avoid flakiness in tests.
    V8_FLAGS.sampling_heap_profiler_suppress_randomness.set(true);
    heap_profiler.start_sampling_heap_profiler(1024, 16, HeapProfiler::SAMPLING_NO_FLAGS, None);
    let count = (8i32 * 1024) as usize;
    for _ in 0..count {
        Object::make(env.isolate());
    }
    rt::scoped!(unique_ptr<AllocationProfile, default_delete<AllocationProfile>>, profile = unique_ptr::<AllocationProfile, default_delete<AllocationProfile>>::with_ptr(heap_profiler.get_allocation_profile()));
    check_5!(profile, c"profile");
    rt::scoped!(
        vector<Ptr<AllocationProfileNode>, allocator<Ptr<AllocationProfileNode>>>,
        nodes_to_visit = vector::<Ptr<AllocationProfileNode>, allocator<Ptr<AllocationProfileNode>>>::new()
    );
    rt::scoped!(UnorderedSetU32, node_ids = UnorderedSetU32::new());
    nodes_to_visit.push_back_move(profile.arrow().cast::<sampling_heap_profiler::AllocationProfile>().get_root_node());
    while !nodes_to_visit.empty() {
        let node = *nodes_to_visit.back_mut();
        nodes_to_visit.pop_back();
        let _cmp = cmp_lt_impl_i32_u32(0, node.node_id);
        rt::check!(_cmp, v8_fatal, c"0 < node->node_id");
        check_eq_2!(0, node_ids.count(node.node_id.p()), c"0 == node_ids.count(node->node_id)");
        node_ids.insert_copy(node.node_id.p());
        nodes_to_visit.insert_copy_with_last(
            __wrap_iter::from_ptr(nodes_to_visit.end_mut()),
            node.children.begin_mut(),
            node.children.end_mut(),
        );
    }
    let mut total_size: usize = 0;
    rt::scoped!(UnorderedSetUsize, samples_set = UnorderedSetUsize::new());
    let range = profile.arrow().cast::<sampling_heap_profiler::AllocationProfile>().get_samples();
    for sample in rt::each(range.begin().__i, range.end().__i) {
        total_size = total_size.wrapping_add(sample.size.wrapping_mul(sample.count as usize));
        check_eq_2!(0, samples_set.count(sample.sample_id.p()), c"0 == samples_set.count(sample.sample_id)");
        check_eq_2!(1, node_ids.count(sample.node_id.p()), c"1 == node_ids.count(sample.node_id)");
        check_gt_2!(sample.node_id, 0, c"sample.node_id > 0");
        check_gt_2!(sample.sample_id, 0, c"sample.sample_id > 0");
        samples_set.insert_copy(sample.sample_id.p());
    }
    let object_size = total_size / count;
    check_ge!(object_size, size_of::<Ptr<rt::c_void>>() * 2, c"object_size >= sizeof(void*) * 2");
    heap_profiler.stop_sampling_heap_profiler();
}

pub static REGISTER_TEST_SAMPLING_HEAP_PROFILER_API_SAMPLES: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_sampling_heap_profiler_api_samples() {
    REGISTER_TEST_SAMPLING_HEAP_PROFILER_API_SAMPLES.p().construct(
        Some(test_sampling_heap_profiler_api_samples),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"SamplingHeapProfilerApiSamples".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SAMPLING_HEAP_PROFILER_API_SAMPLES.p());
}

pub unsafe fn test_sampling_heap_profiler_set_interval() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let heap_profiler = env.isolate().get_heap_profiler();
    V8_FLAGS.sampling_heap_profiler_suppress_randomness.set(true);
    let initial_interval: usize = 1024;
    let updated_interval: usize = 4096;
    heap_profiler.start_sampling_heap_profiler(initial_interval, 16, HeapProfiler::SAMPLING_NO_FLAGS, None);
    compile_run_str(c"for (var i = 0; i < 1024; i++) new Array(64);".p());
    rt::object!(vector<AllocationProfileSample, allocator<AllocationProfileSample>>, samples_before = heap_profiler.get_sampling_heap_profiler_samples());
    check_gt!(samples_before.size(), 0, c"samples_before.size() > 0u");
    let mut max_id_before: usize = 0;
    for s in rt::each(samples_before.begin_mut().__i, samples_before.end_mut().__i) {
        check_eq!(initial_interval, s.sample_interval, c"initial_interval == s.sample_interval");
        if s.sample_id > max_id_before {
            max_id_before = s.sample_id;
        }
    }
    heap_profiler.set_sampling_heap_profiler_interval(updated_interval);
    compile_run_str(c"for (var i = 0; i < 1024; i++) new Array(64);".p());
    let mut saw_new_sample = false;
    {
        rt::object!(vector<AllocationProfileSample, allocator<AllocationProfileSample>>, range = heap_profiler.get_sampling_heap_profiler_samples());
        for s in rt::each(range.begin_mut().__i, range.end_mut().__i) {
            if s.sample_id > max_id_before {
                check_eq!(updated_interval, s.sample_interval, c"updated_interval == s.sample_interval");
                saw_new_sample = true;
            } else {
                check_eq!(initial_interval, s.sample_interval, c"initial_interval == s.sample_interval");
            }
        }
    }
    check!(saw_new_sample, c"saw_new_sample");
    heap_profiler.stop_sampling_heap_profiler();
}

pub static REGISTER_TEST_SAMPLING_HEAP_PROFILER_SET_INTERVAL: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_sampling_heap_profiler_set_interval() {
    REGISTER_TEST_SAMPLING_HEAP_PROFILER_SET_INTERVAL.p().construct(
        Some(test_sampling_heap_profiler_set_interval),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"SamplingHeapProfilerSetInterval".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SAMPLING_HEAP_PROFILER_SET_INTERVAL.p());
}

pub unsafe fn test_sampling_heap_profiler_sample_interval_survives_gc() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let heap_profiler = env.isolate().get_heap_profiler();
    V8_FLAGS.sampling_heap_profiler_suppress_randomness.set(true);
    let interval: usize = 1024;
    heap_profiler.start_sampling_heap_profiler(
        interval,
        16,
        HeapProfiler::SAMPLING_INCLUDE_OBJECTS_COLLECTED_BY_MAJOR_GC,
        None,
    );
    compile_run_str(c"for (var i = 0; i < 1024; i++) new Array(64);".p());
    invoke_major_gc(CcTest::heap());
    let mut saw_dead = false;
    {
        rt::object!(vector<AllocationProfileSample, allocator<AllocationProfileSample>>, range = heap_profiler.get_sampling_heap_profiler_samples());
        for s in rt::each(range.begin_mut().__i, range.end_mut().__i) {
            check_eq!(interval, s.sample_interval, c"interval == s.sample_interval");
            if !s.is_live {
                saw_dead = true;
            }
        }
    }
    check!(saw_dead, c"saw_dead");
    heap_profiler.stop_sampling_heap_profiler();
}

pub static REGISTER_TEST_SAMPLING_HEAP_PROFILER_SAMPLE_INTERVAL_SURVIVES_GC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_sampling_heap_profiler_sample_interval_survives_gc() {
    REGISTER_TEST_SAMPLING_HEAP_PROFILER_SAMPLE_INTERVAL_SURVIVES_GC.p().construct(
        Some(test_sampling_heap_profiler_sample_interval_survives_gc),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"SamplingHeapProfilerSampleIntervalSurvivesGC".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SAMPLING_HEAP_PROFILER_SAMPLE_INTERVAL_SURVIVES_GC.p());
}

pub unsafe fn test_sampling_heap_profiler_set_interval_noop() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let heap_profiler = env.isolate().get_heap_profiler();
    // Safe before Start.
    heap_profiler.set_sampling_heap_profiler_interval(2048);
    let _cmp: bool = {
        rt::temp!(t, vector<AllocationProfileSample, allocator<AllocationProfileSample>>);
        heap_profiler.get_sampling_heap_profiler_samples(t.p());
        0 == t.live().size()
    };
    rt::check!(_cmp, v8_fatal, c"0u == heap_profiler->GetSamplingHeapProfilerSamples().size()");
    // Safe after Stop.
    heap_profiler.start_sampling_heap_profiler(1024, 16, HeapProfiler::SAMPLING_NO_FLAGS, None);
    heap_profiler.stop_sampling_heap_profiler();
    heap_profiler.set_sampling_heap_profiler_interval(2048);
    let _cmp: bool = {
        rt::temp!(t, vector<AllocationProfileSample, allocator<AllocationProfileSample>>);
        heap_profiler.get_sampling_heap_profiler_samples(t.p());
        0 == t.live().size()
    };
    rt::check!(_cmp, v8_fatal, c"0u == heap_profiler->GetSamplingHeapProfilerSamples().size()");
}

pub static REGISTER_TEST_SAMPLING_HEAP_PROFILER_SET_INTERVAL_NOOP: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_sampling_heap_profiler_set_interval_noop() {
    REGISTER_TEST_SAMPLING_HEAP_PROFILER_SET_INTERVAL_NOOP.p().construct(
        Some(test_sampling_heap_profiler_set_interval_noop),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"SamplingHeapProfilerSetIntervalNoop".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SAMPLING_HEAP_PROFILER_SET_INTERVAL_NOOP.p());
}

pub unsafe fn test_sampling_heap_profiler_left_trimming() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let heap_profiler = env.isolate().get_heap_profiler();
    // Suppress randomness to avoid flakiness in tests.
    V8_FLAGS.sampling_heap_profiler_suppress_randomness.set(true);
    heap_profiler.start_sampling_heap_profiler(64, 16, HeapProfiler::SAMPLING_NO_FLAGS, None);
    compile_run_str(c"for (var j = 0; j < 500; ++j) {\n  var a = [];\n  for (var i = 0; i < 5; ++i)\n      a[i] = i;\n  for (var i = 0; i < 3; ++i)\n      a.shift();\n}\n".p());
    invoke_minor_gc(CcTest::heap());
    // Should not crash.

    heap_profiler.stop_sampling_heap_profiler();
}

pub static REGISTER_TEST_SAMPLING_HEAP_PROFILER_LEFT_TRIMMING: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_sampling_heap_profiler_left_trimming() {
    REGISTER_TEST_SAMPLING_HEAP_PROFILER_LEFT_TRIMMING.p().construct(
        Some(test_sampling_heap_profiler_left_trimming),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"SamplingHeapProfilerLeftTrimming".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SAMPLING_HEAP_PROFILER_LEFT_TRIMMING.p());
}

pub unsafe fn test_sampling_heap_profiler_large_interval() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let heap_profiler = env.isolate().get_heap_profiler();
    // Suppress randomness to avoid flakiness in tests.
    V8_FLAGS.sampling_heap_profiler_suppress_randomness.set(true);
    heap_profiler.start_sampling_heap_profiler((512i32 * 1024) as usize, 16, HeapProfiler::SAMPLING_NO_FLAGS, None);
    for _ in 0..8i32 * 1024 {
        CcTest::i_isolate().factory().new_fixed_array(1024, AllocationType::Young, AllocationHint::new());
    }
    rt::scoped!(unique_ptr<AllocationProfile, default_delete<AllocationProfile>>, profile = unique_ptr::<AllocationProfile, default_delete<AllocationProfile>>::with_ptr(heap_profiler.get_allocation_profile()));
    check_5!(profile, c"profile");
    let mut names: [Ptr<i8>; 1] = [c"(IDLE)".p()];
    let node = find_allocation_profile_node(env.isolate(), profile.get(), array_vector(names.p()));
    check_2!(node, c"node");
    heap_profiler.stop_sampling_heap_profiler();
}

pub static REGISTER_TEST_SAMPLING_HEAP_PROFILER_LARGE_INTERVAL: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_sampling_heap_profiler_large_interval() {
    REGISTER_TEST_SAMPLING_HEAP_PROFILER_LARGE_INTERVAL.p().construct(
        Some(test_sampling_heap_profiler_large_interval),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"SamplingHeapProfilerLargeInterval".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SAMPLING_HEAP_PROFILER_LARGE_INTERVAL.p());
}

pub unsafe fn test_sampling_heap_profiler_sample_without_gc_flags() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let heap_profiler = env.isolate().get_heap_profiler();
    // Suppress randomness to avoid flakiness in tests.
    V8_FLAGS.sampling_heap_profiler_suppress_randomness.set(true);
    heap_profiler.start_sampling_heap_profiler(1024, 16, HeapProfiler::SAMPLING_NO_FLAGS, None);
    // Allocate objects that will be retained
    compile_run_str(c"var retained = [];\nfor (var i = 0; i < 500; i++) retained.push(new Array(10));\n".p());
    compile_run_str(c"for (var i = 0; i < 500; i++) new Array(10);\n".p());
    rt::scoped!(unique_ptr<AllocationProfile, default_delete<AllocationProfile>>, profile = unique_ptr::<AllocationProfile, default_delete<AllocationProfile>>::with_ptr(heap_profiler.get_allocation_profile()));
    check_5!(profile, c"profile");
    let samples = profile.arrow().cast::<sampling_heap_profiler::AllocationProfile>().get_samples();
    check!(!samples.empty(), c"!samples.empty()");
    for sample in rt::each(samples.begin().__i, samples.end().__i) {
        check!(sample.is_live, c"sample.is_live");
    }
    heap_profiler.stop_sampling_heap_profiler();
}

pub static REGISTER_TEST_SAMPLING_HEAP_PROFILER_SAMPLE_WITHOUT_GC_FLAGS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_sampling_heap_profiler_sample_without_gc_flags() {
    REGISTER_TEST_SAMPLING_HEAP_PROFILER_SAMPLE_WITHOUT_GC_FLAGS.p().construct(
        Some(test_sampling_heap_profiler_sample_without_gc_flags),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"SamplingHeapProfilerSampleWithoutGCFlags".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SAMPLING_HEAP_PROFILER_SAMPLE_WITHOUT_GC_FLAGS.p());
}

pub unsafe fn test_sampling_heap_profiler_sample_is_live() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let heap_profiler = env.isolate().get_heap_profiler();
    // Suppress randomness to avoid flakiness in tests.
    V8_FLAGS.sampling_heap_profiler_suppress_randomness.set(true);
    heap_profiler.start_sampling_heap_profiler(
        64,
        16,
        HeapProfiler::SAMPLING_FORCE_GC | HeapProfiler::SAMPLING_INCLUDE_OBJECTS_COLLECTED_BY_MAJOR_GC,
        None,
    );
    // Allocate objects that will be retained
    compile_run_str(c"var retained = [];\nfor (var i = 0; i < 500; i++) retained.push(new Array(10));\n".p());
    compile_run_str(c"for (var i = 0; i < 500; i++) new Array(10);\n".p());
    rt::scoped!(unique_ptr<AllocationProfile, default_delete<AllocationProfile>>, profile = unique_ptr::<AllocationProfile, default_delete<AllocationProfile>>::with_ptr(heap_profiler.get_allocation_profile()));
    check_5!(profile, c"profile");
    let samples = profile.arrow().cast::<sampling_heap_profiler::AllocationProfile>().get_samples();
    check!(!samples.empty(), c"!samples.empty()");
    let mut live_samples: i32 = 0;
    let mut dead_samples: i32 = 0;
    for sample in rt::each(samples.begin().__i, samples.end().__i) {
        if sample.is_live {
            live_samples = live_samples.wrapping_add(1);
        } else {
            dead_samples = dead_samples.wrapping_add(1);
        }
    }
    // We expect both retained and collected allocations in this profile.
    check_gt!(live_samples, 0, c"live_samples > 0");
    check_gt!(dead_samples, 0, c"dead_samples > 0");
    heap_profiler.stop_sampling_heap_profiler();
}

pub static REGISTER_TEST_SAMPLING_HEAP_PROFILER_SAMPLE_IS_LIVE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_sampling_heap_profiler_sample_is_live() {
    REGISTER_TEST_SAMPLING_HEAP_PROFILER_SAMPLE_IS_LIVE.p().construct(
        Some(test_sampling_heap_profiler_sample_is_live),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"SamplingHeapProfilerSampleIsLive".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SAMPLING_HEAP_PROFILER_SAMPLE_IS_LIVE.p());
}

pub static SAMPLE_CONTEXT_CALLS: rt::Global<usize> = rt::Global::new(0);

pub unsafe fn counting_sample_context_extractor_plain(p0: *mut Isolate) -> *mut rt::c_void {
    counting_sample_context_extractor(Ptr::new(p0)).raw()
}

pub unsafe fn counting_sample_context_extractor(p1: Ptr<Isolate>) -> Ptr<rt::c_void> {
    *SAMPLE_CONTEXT_CALLS.p().m() = (*SAMPLE_CONTEXT_CALLS.p()).wrapping_add(1);
    Ptr::new((*SAMPLE_CONTEXT_CALLS.p() << 1) as *mut rt::c_void)
}

pub unsafe fn null_sample_context_extractor_plain(p0: *mut Isolate) -> *mut rt::c_void {
    null_sample_context_extractor(Ptr::new(p0)).raw()
}

pub unsafe fn null_sample_context_extractor(p1: Ptr<Isolate>) -> Ptr<rt::c_void> {
    *SAMPLE_CONTEXT_CALLS.p().m() = (*SAMPLE_CONTEXT_CALLS.p()).wrapping_add(1);
    Ptr::null()
}

/// Checks that each sample's context is the one the counting extractor returned
/// for it, and returns the number of samples whose object was collected.
pub unsafe fn check_counting_sample_contexts(
    samples: Ptr<vector<AllocationProfileSample, allocator<AllocationProfileSample>>>,
) -> usize {
    check!(!samples.empty(), c"!samples.empty()");
    let mut dead_samples: usize = 0;
    for sample in rt::each(samples.begin().__i, samples.end().__i) {
        // Sample ids and extractor calls both count from 1.
        check_eq!(
            Ptr::new((sample.sample_id << 1) as *mut rt::c_void),
            sample.context,
            c"reinterpret_cast<void*>(sample.sample_id << 1) == sample.context"
        );
        if !sample.is_live {
            dead_samples = dead_samples.wrapping_add(1);
        }
    }
    dead_samples
}

pub unsafe fn test_sampling_heap_profiler_sample_context() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let heap_profiler = env.isolate().get_heap_profiler();
    // Suppress randomness to avoid flakiness in tests.
    V8_FLAGS.sampling_heap_profiler_suppress_randomness.set(true);
    *SAMPLE_CONTEXT_CALLS.p().m() = 0;
    check!(heap_profiler.start_sampling_heap_profiler(64, 16, HeapProfiler::SAMPLING_FORCE_GC | HeapProfiler::SAMPLING_INCLUDE_OBJECTS_COLLECTED_BY_MAJOR_GC | HeapProfiler::SAMPLING_INCLUDE_OBJECTS_COLLECTED_BY_MINOR_GC, Some(counting_sample_context_extractor_plain)), c"heap_profiler->StartSamplingHeapProfiler( 64, 16, static_cast<v8::HeapProfiler::SamplingFlags>( v8::HeapProfiler::kSamplingForceGC | v8::HeapProfiler::kSamplingIncludeObjectsCollectedByMajorGC | v8::HeapProfiler::kSamplingIncludeObjectsCollectedByMinorGC), CountingSampleContextExtractor)");
    compile_run_str(c"var retained = [];\nfor (var i = 0; i < 500; i++) retained.push(new Array(10));\nfor (var i = 0; i < 500; i++) new Array(10);\n".p());
    rt::scoped!(unique_ptr<AllocationProfile, default_delete<AllocationProfile>>, profile = unique_ptr::<AllocationProfile, default_delete<AllocationProfile>>::with_ptr(heap_profiler.get_allocation_profile()));
    check_5!(profile, c"profile");
    check_gt_2!(
        check_counting_sample_contexts(
            profile.arrow().cast::<sampling_heap_profiler::AllocationProfile>().get_samples()
        ),
        0,
        c"CheckCountingSampleContexts(profile->GetSamples()) > 0"
    );
    {
        rt::object!(vector<AllocationProfileSample, allocator<AllocationProfileSample>>, t = heap_profiler.get_sampling_heap_profiler_samples());
        check_counting_sample_contexts(t);
    }
    heap_profiler.stop_sampling_heap_profiler();
}

pub static REGISTER_TEST_SAMPLING_HEAP_PROFILER_SAMPLE_CONTEXT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_sampling_heap_profiler_sample_context() {
    REGISTER_TEST_SAMPLING_HEAP_PROFILER_SAMPLE_CONTEXT.p().construct(
        Some(test_sampling_heap_profiler_sample_context),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"SamplingHeapProfilerSampleContext".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SAMPLING_HEAP_PROFILER_SAMPLE_CONTEXT.p());
}

pub unsafe fn test_sampling_heap_profiler_sample_context_minor_gc() {
    // The samples must be collected by a minor GC.
    if FlagValues::SINGLE_GENERATION.to_value()
        || V8_FLAGS.gc_global.to_value()
        || V8_FLAGS.stress_compaction.to_value()
    {
        return;
    }
    rt::object!(manual_gc_scope = ManualGCScope::construct((*CC_TEST_ISOLATE.p()).cast()));
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let heap_profiler = env.isolate().get_heap_profiler();
    // Suppress randomness to avoid flakiness in tests.
    V8_FLAGS.sampling_heap_profiler_suppress_randomness.set(true);
    *SAMPLE_CONTEXT_CALLS.p().m() = 0;
    check!(heap_profiler.start_sampling_heap_profiler(64, 16, HeapProfiler::SAMPLING_INCLUDE_OBJECTS_COLLECTED_BY_MINOR_GC, Some(counting_sample_context_extractor_plain)), c"heap_profiler->StartSamplingHeapProfiler( 64, 16, v8::HeapProfiler::kSamplingIncludeObjectsCollectedByMinorGC, CountingSampleContextExtractor)");
    compile_run_str(c"for (var i = 0; i < 500; i++) new Array(10);\n".p());
    {
        rt::object!(no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(CcTest::heap()));
        invoke_minor_gc(CcTest::heap());
    }
    check!(
        Heap::is_young_generation_collector(CcTest::heap().current_or_last_garbage_collector()),
        c"i::Heap::IsYoungGenerationCollector( CcTest::heap()->current_or_last_garbage_collector())"
    );
    rt::scoped!(unique_ptr<AllocationProfile, default_delete<AllocationProfile>>, profile = unique_ptr::<AllocationProfile, default_delete<AllocationProfile>>::with_ptr(heap_profiler.get_allocation_profile()));
    check_5!(profile, c"profile");
    check_gt_2!(
        check_counting_sample_contexts(
            profile.arrow().cast::<sampling_heap_profiler::AllocationProfile>().get_samples()
        ),
        0,
        c"CheckCountingSampleContexts(profile->GetSamples()) > 0"
    );
    heap_profiler.stop_sampling_heap_profiler();
}

pub static REGISTER_TEST_SAMPLING_HEAP_PROFILER_SAMPLE_CONTEXT_MINOR_GC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_sampling_heap_profiler_sample_context_minor_gc() {
    REGISTER_TEST_SAMPLING_HEAP_PROFILER_SAMPLE_CONTEXT_MINOR_GC.p().construct(
        Some(test_sampling_heap_profiler_sample_context_minor_gc),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"SamplingHeapProfilerSampleContextMinorGC".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SAMPLING_HEAP_PROFILER_SAMPLE_CONTEXT_MINOR_GC.p());
}

pub unsafe fn test_sampling_heap_profiler_null_sample_context() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let heap_profiler = env.isolate().get_heap_profiler();
    // Suppress randomness to avoid flakiness in tests.
    V8_FLAGS.sampling_heap_profiler_suppress_randomness.set(true);
    let mut t = rt::room!([Option<unsafe fn(*mut Isolate) -> *mut rt::c_void>; 2]);
    *t.p().cast::<Option<unsafe fn(*mut Isolate) -> *mut rt::c_void>>().m() = None;
    *t.p().cast::<Option<unsafe fn(*mut Isolate) -> *mut rt::c_void>>().add(1).m() =
        Some(null_sample_context_extractor_plain);
    let range = initializer_list::<Option<unsafe fn(*mut Isolate) -> *mut rt::c_void>>::of(t.p().raw());
    for extractor in rt::values(range.begin(), range.end()) {
        *SAMPLE_CONTEXT_CALLS.p().m() = 0;
        check!(
            heap_profiler.start_sampling_heap_profiler(64, 16, HeapProfiler::SAMPLING_NO_FLAGS, extractor),
            c"heap_profiler->StartSamplingHeapProfiler( 64, 16, v8::HeapProfiler::kSamplingNoFlags, extractor)"
        );
        compile_run_str(c"var retained = [];\nfor (var i = 0; i < 100; i++) retained.push(new Array(10));\n".p());
        rt::scoped!(unique_ptr<AllocationProfile, default_delete<AllocationProfile>>, profile = unique_ptr::<AllocationProfile, default_delete<AllocationProfile>>::with_ptr(heap_profiler.get_allocation_profile()));
        check_5!(profile, c"profile");
        check!(
            !profile.arrow().cast::<sampling_heap_profiler::AllocationProfile>().get_samples().empty(),
            c"!profile->GetSamples().empty()"
        );
        let range_2 = profile.arrow().cast::<sampling_heap_profiler::AllocationProfile>().get_samples();
        for sample in rt::each(range_2.begin().__i, range_2.end().__i) {
            check_null!(sample.context, c"(sample.context) == nullptr");
        }
        check_eq!(
            extractor.is_none(),
            (*SAMPLE_CONTEXT_CALLS.p() == 0),
            c"extractor == nullptr == sample_context_calls == 0"
        );
        heap_profiler.stop_sampling_heap_profiler();
    }
}

pub static REGISTER_TEST_SAMPLING_HEAP_PROFILER_NULL_SAMPLE_CONTEXT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_sampling_heap_profiler_null_sample_context() {
    REGISTER_TEST_SAMPLING_HEAP_PROFILER_NULL_SAMPLE_CONTEXT.p().construct(
        Some(test_sampling_heap_profiler_null_sample_context),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"SamplingHeapProfilerNullSampleContext".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SAMPLING_HEAP_PROFILER_NULL_SAMPLE_CONTEXT.p());
}

pub static LOOKUP_MAP: rt::Global<Ptr<Global<Map>>> = rt::Global::new(Ptr::null());

pub static LOOKUP_KEY: rt::Global<Ptr<Global<Object>>> = rt::Global::new(Ptr::null());

pub static LOOKUP_HITS: rt::Global<i32> = rt::Global::new(0);

pub static LOOKUP_FAILURES: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn map_lookup_sample_context_extractor(isolate: Ptr<Isolate>) -> Ptr<rt::c_void> {
    let mut found = false;
    (*LOOKUP_MAP.p()).get(isolate).get_value(Local::from_local_object((*LOOKUP_KEY.p()).get(isolate)), found.p());
    if found {
        *LOOKUP_HITS.p().m() = (*LOOKUP_HITS.p()).wrapping_add(1);
    } else {
        *LOOKUP_FAILURES.p().m() = (*LOOKUP_FAILURES.p()).wrapping_add(1);
    }
    Ptr::null()
}

pub unsafe fn map_lookup_sample_context_extractor_plain(p0: *mut Isolate) -> *mut rt::c_void {
    map_lookup_sample_context_extractor(Ptr::new(p0)).raw()
}

pub unsafe fn test_sampling_heap_profiler_map_lookup_in_extractor() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let heap_profiler = isolate.get_heap_profiler();
    rt::scoped!(
        Global<Map>,
        map = Global::with_isolate(
            isolate,
            compile_run_str(c"var key = {}; var map = new Map([[key, 1]]); map".p()).as_map()
        )
    );
    rt::scoped!(Global<Object>, key = Global::with_isolate(isolate, compile_run_str(c"key".p()).as_()));
    *LOOKUP_MAP.p().m() = map.p();
    *LOOKUP_KEY.p().m() = key.p();
    *LOOKUP_FAILURES.p().m() = 0;
    *LOOKUP_HITS.p().m() = 0;
    V8_FLAGS.sampling_heap_profiler_suppress_randomness.set(true);
    check!(heap_profiler.start_sampling_heap_profiler(64, 16, HeapProfiler::SAMPLING_NO_FLAGS, Some(map_lookup_sample_context_extractor_plain)), c"heap_profiler->StartSamplingHeapProfiler( 64, 16, v8::HeapProfiler::kSamplingNoFlags, MapLookupSampleContextExtractor)");
    // Growing and shrinking the Map allocates replacement tables, so some
    // lookups run before the replacement is installed. They must still find
    // the key.
    compile_run_str(c"for (var i = 0; i < 100; i++) {\n  var others = [];\n  for (var j = 0; j < 40; j++) others.push({});\n  for (var j = 0; j < 40; j++) map.set(others[j], j);\n  for (var j = 0; j < 40; j++) map.delete(others[j]);\n}\n".p());
    heap_profiler.stop_sampling_heap_profiler();
    *LOOKUP_MAP.p().m() = Ptr::null();
    *LOOKUP_KEY.p().m() = Ptr::null();
    check_gt!(*LOOKUP_HITS.p(), 0, c"lookup_hits > 0");
    check_eq!(0, *LOOKUP_FAILURES.p(), c"0 == lookup_failures");
}

pub static REGISTER_TEST_SAMPLING_HEAP_PROFILER_MAP_LOOKUP_IN_EXTRACTOR: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_sampling_heap_profiler_map_lookup_in_extractor() {
    REGISTER_TEST_SAMPLING_HEAP_PROFILER_MAP_LOOKUP_IN_EXTRACTOR.p().construct(
        Some(test_sampling_heap_profiler_map_lookup_in_extractor),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"SamplingHeapProfilerMapLookupInExtractor".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SAMPLING_HEAP_PROFILER_MAP_LOOKUP_IN_EXTRACTOR.p());
}

pub unsafe fn test_heap_snapshot_prototype_not_js_receiver() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let heap_profiler = env.isolate().get_heap_profiler();
    compile_run_str(c"function object() {}object.prototype = 42;".p());
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_PROTOTYPE_NOT_JS_RECEIVER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_prototype_not_js_receiver() {
    REGISTER_TEST_HEAP_SNAPSHOT_PROTOTYPE_NOT_JS_RECEIVER.p().construct(
        Some(test_heap_snapshot_prototype_not_js_receiver),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"HeapSnapshotPrototypeNotJSReceiver".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_PROTOTYPE_NOT_JS_RECEIVER.p());
}

pub unsafe fn test_sampling_heap_profiler_sample_during_deopt() {
    V8_FLAGS.allow_natives_syntax.set(true);
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let heap_profiler = env.isolate().get_heap_profiler();
    // Suppress randomness to avoid flakiness in tests.
    V8_FLAGS.sampling_heap_profiler_suppress_randomness.set(true);
    // Small sample interval to force each object to be sampled.
    heap_profiler.start_sampling_heap_profiler(TAGGED_SIZE as usize, 16, HeapProfiler::SAMPLING_NO_FLAGS, None);
    // Lazy deopt from runtime call from inlined callback function.
    let source = c"var b =   [1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25];(function f() {  var result = 0;  var lazyDeopt = function(deopt) {    var callback = function(v,i,o) {      result += i;      if (i == 13 && deopt) {          %DeoptimizeNow();      }      return v;    };    b.map(callback);  };  %PrepareFunctionForOptimization(lazyDeopt);  lazyDeopt();  lazyDeopt();  %OptimizeFunctionOnNextCall(lazyDeopt);  lazyDeopt();  lazyDeopt(true);  lazyDeopt();})();".p();
    compile_run_str(source);
    // Should not crash.

    rt::scoped!(unique_ptr<AllocationProfile, default_delete<AllocationProfile>>, profile = unique_ptr::<AllocationProfile, default_delete<AllocationProfile>>::with_ptr(heap_profiler.get_allocation_profile()));
    check_5!(profile, c"profile");
    heap_profiler.stop_sampling_heap_profiler();
}

pub static REGISTER_TEST_SAMPLING_HEAP_PROFILER_SAMPLE_DURING_DEOPT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_sampling_heap_profiler_sample_during_deopt() {
    REGISTER_TEST_SAMPLING_HEAP_PROFILER_SAMPLE_DURING_DEOPT.p().construct(
        Some(test_sampling_heap_profiler_sample_during_deopt),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"SamplingHeapProfilerSampleDuringDeopt".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SAMPLING_HEAP_PROFILER_SAMPLE_DURING_DEOPT.p());
}

pub unsafe fn test_sampling_heap_profiler_function_name_change() {
    V8_FLAGS.allow_natives_syntax.set(true);
    if V8_FLAGS.flush_bytecode.to_value() || V8_FLAGS.flush_baseline_code.to_value() {
        V8_FLAGS.stress_flush_code.set(true);
        FlagList::enforce_flag_implications();
    }
    V8_FLAGS.sampling_heap_profiler_suppress_randomness.set(true);
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let heap_profiler = env.isolate().get_heap_profiler();
    if V8_FLAGS.stress_sampling_allocation_profiler.to_value() > 0 {
        heap_profiler.stop_sampling_heap_profiler();
    }
    check!(
        heap_profiler.start_sampling_heap_profiler(64, 16, HeapProfiler::SAMPLING_NO_FLAGS, None),
        c"heap_profiler->StartSamplingHeapProfiler(64)"
    );
    compile_run_str(c"var retained = [];\nfunction Outer() {\n  return (function() {\n    var a = {};\n    a.b = function() {\n      for (var i = 0; i < 128; ++i) retained.push(new Array(64));\n    };\n    a.b();\n  });\n}\nvar inner = Outer();\ninner();\n%CollectGarbage(0);\ninner();\nfunction runEvalClass() {\n  var C = eval('class C extends Array {}; for (var i = 0; i < 128; ++i) retained.push(new Array(64)); C');\n  for (var i = 0; i < 128; ++i) retained.push(new C(64));\n}\nrunEvalClass();\n".p());
    rt::scoped!(unique_ptr<AllocationProfile, default_delete<AllocationProfile>>, profile = unique_ptr::<AllocationProfile, default_delete<AllocationProfile>>::with_ptr(heap_profiler.get_allocation_profile()));
    check_5!(profile, c"profile");
    check!(
        !profile.arrow().cast::<sampling_heap_profiler::AllocationProfile>().get_samples().empty(),
        c"!profile->GetSamples().empty()"
    );
    if V8_FLAGS.lazy.to_value() {
        let expected_ab_name: Ptr<i8> = if V8_FLAGS.max_lazy.to_value() { c"a.b".p() } else { c"Outer.a.b".p() };
        let mut path_to_ab: [Ptr<i8>; 3] =
            [Ptr::new(rt::EMPTY.as_ptr()), Ptr::new(rt::EMPTY.as_ptr()), expected_ab_name];
        let node_ab = find_allocation_profile_node(env.isolate(), profile.get(), array_vector(path_to_ab.p()));
        check_not_null!(node_ab, c"(node_ab) != nullptr");
        check_gt!(number_of_allocations(node_ab), 0, c"NumberOfAllocations(node_ab) > 0");
    } else {
        let mut path_to_script: [Ptr<i8>; 1] = [Ptr::new(rt::EMPTY.as_ptr())];
        let node_script = find_allocation_profile_node(env.isolate(), profile.get(), array_vector(path_to_script.p()));
        check_not_null!(node_script, c"(node_script) != nullptr");
        check_ge!(node_script.children.size(), 2, c"node_script->children.size() >= 2u");
    }
    let mut path_to_eval: [Ptr<i8>; 3] =
        [Ptr::new(rt::EMPTY.as_ptr()), c"runEvalClass".p(), Ptr::new(rt::EMPTY.as_ptr())];
    let node_eval = find_allocation_profile_node(env.isolate(), profile.get(), array_vector(path_to_eval.p()));
    check_not_null!(node_eval, c"(node_eval) != nullptr");
    heap_profiler.stop_sampling_heap_profiler();
}

pub static REGISTER_TEST_SAMPLING_HEAP_PROFILER_FUNCTION_NAME_CHANGE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_sampling_heap_profiler_function_name_change() {
    REGISTER_TEST_SAMPLING_HEAP_PROFILER_FUNCTION_NAME_CHANGE.p().construct(
        Some(test_sampling_heap_profiler_function_name_change),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"SamplingHeapProfilerFunctionNameChange".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SAMPLING_HEAP_PROFILER_FUNCTION_NAME_CHANGE.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestQueryObjectPredicate {
    pub base: QueryObjectPredicate,
    pub context: Local<Context>,
    pub symbol: Local<Symbol>,
}

rt::derives!(TestQueryObjectPredicate, base: QueryObjectPredicate);

impl TestQueryObjectPredicate {
    #[inline]
    pub unsafe fn destroy(&self) { QueryObjectPredicate::destroy(self); }

    #[inline]
    pub unsafe fn new(context: Local<Context>, symbol: Local<Symbol>) -> Self {
        let mut this = Self { base: QueryObjectPredicate::new(), context, symbol };
        this.vptr = Ptr::new(rt::table!(TEST_QUERY_OBJECT_PREDICATE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn filter(&self, object: Local<Object>) -> bool {
        object.has_own_property(self.context, Local::from_local_symbol(self.symbol)).from_maybe(Ptr::to(&mut false))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestQueryObjectPredicateVtable {
    pub destroy: unsafe fn(*mut TestQueryObjectPredicate),
    pub delete: unsafe fn(*mut TestQueryObjectPredicate),
    pub filter: unsafe fn(*mut TestQueryObjectPredicate, usize) -> bool,
}

pub static TEST_QUERY_OBJECT_PREDICATE_VTABLE: rt::Const<(rt::VTable<TestQueryObjectPredicateVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TestQueryObjectPredicateVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            filter: |p0, p1| unsafe { (*p0).filter(rt::same_bytes(p1)) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncludeAllQueryObjectPredicate {
    pub base: QueryObjectPredicate,
}

rt::derives!(IncludeAllQueryObjectPredicate, base: QueryObjectPredicate);

impl IncludeAllQueryObjectPredicate {
    #[inline]
    pub unsafe fn destroy(&self) { QueryObjectPredicate::destroy(self); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: QueryObjectPredicate::new() };
        this.vptr = Ptr::new(rt::table!(INCLUDE_ALL_QUERY_OBJECT_PREDICATE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn filter(&self, object: Local<Object>) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncludeAllQueryObjectPredicateVtable {
    pub destroy: unsafe fn(*mut IncludeAllQueryObjectPredicate),
    pub delete: unsafe fn(*mut IncludeAllQueryObjectPredicate),
    pub filter: unsafe fn(*mut IncludeAllQueryObjectPredicate, usize) -> bool,
}

pub static INCLUDE_ALL_QUERY_OBJECT_PREDICATE_VTABLE: rt::Const<(rt::VTable<IncludeAllQueryObjectPredicateVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IncludeAllQueryObjectPredicateVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            filter: |p0, p1| unsafe { (*p0).filter(rt::same_bytes(p1)) },
        },
    },));

pub unsafe fn test_query_objects() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = env.local();
    let sym = Symbol::make(isolate, v8_str(c"query_object_test".p()));
    context.global().set(context, Local::from_local(v8_str(c"test_symbol".p())), Local::from_local_symbol(sym)).check();
    let arr = compile_run_str(c"\n      const arr = [];\n      for (let i = 0; i < 10; ++i) {\n        arr.push({[test_symbol]: true});\n      }\n      arr;\n    ".p());
    context.global().set(context, Local::from_local(v8_str(c"arr".p())), arr).check();
    let heap_profiler = isolate.get_heap_profiler();
    {
        let mut predicate = TestQueryObjectPredicate::new(context, sym);
        rt::scoped!(VectorObjectGlobal, out = VectorObjectGlobal::new());
        heap_profiler.query_objects(context, predicate.p().cast(), out.p());
        check_eq_3!(out.size(), 10, c"out.size() == 10");
        let mut i: usize = 0;
        while i < out.size() {
            check!(
                out.index_mut(i)
                    .get(isolate)
                    .has_own_property(context, Local::from_local_symbol(sym))
                    .from_maybe(Ptr::to(&mut false)),
                c"out[i].Get(isolate)->HasOwnProperty(context, sym).FromMaybe(false)"
            );
            i += 1;
        }
    }
    let mut predicate = IncludeAllQueryObjectPredicate::new();
    rt::scoped!(VectorObjectGlobal, out = VectorObjectGlobal::new());
    heap_profiler.query_objects(context, predicate.p().cast(), out.p());
    check_ge_2!(out.size(), 10, c"out.size() >= 10");
}

pub static REGISTER_TEST_QUERY_OBJECTS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_query_objects() {
    REGISTER_TEST_QUERY_OBJECTS.p().construct(
        Some(test_query_objects),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"QueryObjects".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_QUERY_OBJECTS.p());
}

pub unsafe fn test_weak_reference() {
    let isolate = CcTest::isolate();
    let i_isolate = CcTest::i_isolate();
    let factory = i_isolate.factory();
    let _scope = rt::scoped(handles::HandleScope::new(i_isolate));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    // Create a FeedbackVector.
    let script = Ptr::to(&mut Script::compile(
        isolate.get_current_context(),
        String::new_from_utf8_literal_with_type::<18, 18>(
            isolate,
            Ptr::new(rt::literal(b"function foo() {}\0")),
            NewStringType::Normal,
        ),
        Ptr::null(),
    ))
    .to_local_checked();
    let value = script.run(isolate.get_current_context());
    check!(!value.is_empty(), c"!value.IsEmpty()");
    let obj = DirectHandle::<objects::Object, Handle<objects::Object>>::from_direct_handle_js_function(
        Utils::open_direct_handle_script(script.deref()),
    );
    let shared_function = <DirectHandle<SharedFunctionInfo>>::with_object(
        cast::<JSFunction, objects::Object, _, Tagged<JSFunction>>(obj.deref_object()).shared(),
        i_isolate,
    );
    let feedback_cell_array = ClosureFeedbackCellArray::make(i_isolate, shared_function, AllocationType::Young);
    <DirectHandle<FeedbackVector>>::from_handle(factory.new_feedback_vector(
        shared_function,
        feedback_cell_array,
        direct_handle_tagged(
            cast::<JSFunction, objects::Object, _, Tagged<JSFunction>>(obj.deref_object()).raw_feedback_cell(),
            i_isolate,
        ),
    ));
    // Create a Code object.
    rt::object!(
        assm = Assembler::construct_zone(
            Ptr::to(&mut variant_3::<__traits_2<Ptr<Zone>, Ptr<AccountingAllocator>>, UnionZone>::new::<
                _,
                Ptr<AccountingAllocator>,
            >(i_isolate.allocator())),
            Ptr::to(&mut AssemblerOptions {
                record_reloc_info_for_serialization: true,
                enable_root_relative_access: false,
                enable_simulator_code: false,
                isolate_independent_code: false,
                builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                generating_embedded_builtin: false,
                code_range_base: 0,
                collect_win64_unwind_info: false,
                emit_code_comments: FlagValues::CODE_COMMENTS.to_value(),
                is_wasm: false
            }),
            unique_ptr::new()
        )
    );
    assm.nop(); // supported on all architectures
    let mut desc = CodeDesc::new();
    assm.get_code_isolate(i_isolate, desc.p());
    let code: DirectHandle<Code> = {
        rt::local!(t = CodeBuilder::construct(i_isolate, desc.p(), CodeKind::FOR_TESTING));
        <DirectHandle<Code>>::from_handle(t.build())
    };
    check!(is_code_heap_object(code.deref().base), c"IsCode(*code)");
    let heap_profiler = isolate.get_heap_profiler();
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
}

pub static REGISTER_TEST_WEAK_REFERENCE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_weak_reference() {
    REGISTER_TEST_WEAK_REFERENCE.p().construct(
        Some(test_weak_reference),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"WeakReference".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_WEAK_REFERENCE.p());
}

pub unsafe fn test_bug8373_1() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let heap_profiler = env.isolate().get_heap_profiler();
    heap_profiler.start_sampling_heap_profiler(100, 16, HeapProfiler::SAMPLING_NO_FLAGS, None);
    heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    // Causes the StringsStorage to be deleted.
    heap_profiler.delete_all_heap_snapshots();
    // Triggers an allocation sample that tries to use the StringsStorage.
    for _ in 0..2i32 * 1024 {
        compile_run_str(c"new Array(64);new Uint8Array(16);".p());
    }
    heap_profiler.stop_sampling_heap_profiler();
}

pub static REGISTER_TEST_BUG8373_1: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_bug8373_1() {
    REGISTER_TEST_BUG8373_1.p().construct(
        Some(test_bug8373_1),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"Bug8373_1".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_BUG8373_1.p());
}

pub unsafe fn test_bug8373_2() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let heap_profiler = env.isolate().get_heap_profiler();
    heap_profiler.start_tracking_heap_objects(true);
    heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    // Causes the StringsStorage to be deleted.
    heap_profiler.delete_all_heap_snapshots();
    // Triggers an allocations that try to use the StringsStorage.
    for _ in 0..2i32 * 1024 {
        compile_run_str(c"new Array(64);new Uint8Array(16);".p());
    }
    heap_profiler.stop_tracking_heap_objects();
}

pub static REGISTER_TEST_BUG8373_2: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_bug8373_2() {
    REGISTER_TEST_BUG8373_2.p().construct(
        Some(test_bug8373_2),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"Bug8373_2".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_BUG8373_2.p());
}

pub unsafe fn test_heap_snapshot_delete_during_take_snapshot() {
    // Check that a heap snapshot can be deleted during GC while another one
    // is being taken.

    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.isolate()));
    let heap_profiler = env.isolate().get_heap_profiler();
    let mut gc_calls: i32 = 0;
    rt::scoped!(Global<Object>, handle = Global::<Object>::new());
    let isolate = env.isolate();
    let heap = isolate.cast::<isolate::Isolate>().heap_mut();
    {
        let data = rt::new_at(
            rt::operator_new(size_of::<WeakData>()).cast::<WeakData>(),
            WeakData {
                snapshot: heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new())),
                gc_calls: gc_calls.p(),
                handle: handle.p(),
            },
        );
        let _inner_scope = rt::scoped(HandleScope::new(isolate));
        handle.reset_with_isolate(isolate, Ptr::to(&mut Object::make(isolate)));
        handle.set_weak_with_parameter::<WeakData>(data, Some(|data: *const WeakCallbackInfo<WeakData>| {
            let data = Ptr::new(data);
            rt::scoped!(unique_ptr<WeakData, default_delete<WeakData>>, weakdata = unique_ptr::<WeakData, default_delete<WeakData>>::with_ptr(data.get_parameter()));
            weakdata.snapshot.delete();
            let p = weakdata.gc_calls;
            *p.m() = (*p).wrapping_add(1);
            weakdata.handle.reset();
        }), WeakCallbackType::Parameter);
    }
    check_eq!(gc_calls, 0, c"gc_calls == 0");
    // We need to invoke GC without stack, otherwise some objects may survive.
    rt::object!(no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(heap));
    // For the same reason, we need to take the snapshot without scanning the
    // stack.
    let mut options = HeapSnapshotOptions::new();
    options.stack_state = EmbedderStackState::NoHeapPointers;
    check!(
        validate_snapshot(heap_profiler.take_heap_snapshot(options.p()), 3),
        c"ValidateSnapshot(heap_profiler->TakeHeapSnapshot(options))"
    );
    check_eq!(gc_calls, 1, c"gc_calls == 1");
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_DELETE_DURING_TAKE_SNAPSHOT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_delete_during_take_snapshot() {
    REGISTER_TEST_HEAP_SNAPSHOT_DELETE_DURING_TAKE_SNAPSHOT.p().construct(
        Some(test_heap_snapshot_delete_during_take_snapshot),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"HeapSnapshotDeleteDuringTakeSnapshot".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_DELETE_DURING_TAKE_SNAPSHOT.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakData {
    pub snapshot: Ptr<HeapSnapshot>,
    pub gc_calls: Ptr<i32>,
    pub handle: Ptr<Global<Object>>,
}

pub unsafe fn test_object_retained_in_handle() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let i_isolate = isolate.cast::<isolate::Isolate>();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let heap_profiler = isolate.get_heap_profiler();
    // Allocate an array and keep a handle to it.
    let handle = <DirectHandle<fixed_array::FixedArray>>::from_handle(i_isolate.factory().new_fixed_array(
        1024,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    // Make sure to keep the handle alive.
    check!(!handle.is_null(), c"!handle.is_null()");
}

pub static REGISTER_TEST_OBJECT_RETAINED_IN_HANDLE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_object_retained_in_handle() {
    REGISTER_TEST_OBJECT_RETAINED_IN_HANDLE.p().construct(
        Some(test_object_retained_in_handle),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"ObjectRetainedInHandle".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_OBJECT_RETAINED_IN_HANDLE.p());
}

pub unsafe fn test_object_retained_in_direct_handle() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let i_isolate = isolate.cast::<isolate::Isolate>();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let heap_profiler = isolate.get_heap_profiler();
    // Allocate an array and keep a direct handle to it.
    let direct: DirectHandle<fixed_array::FixedArray> = {
        // Make sure the temporary indirect handle goes away.
        let _inner_scope = rt::scoped(HandleScope::new(isolate));
        <DirectHandle<fixed_array::FixedArray>>::from_handle(i_isolate.factory().new_fixed_array(
            1024,
            AllocationType::Young,
            AllocationHint::new(),
        ))
    };
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    // Make sure to keep the handle alive.
    check!(!direct.is_null(), c"!direct.is_null()");
}

pub static REGISTER_TEST_OBJECT_RETAINED_IN_DIRECT_HANDLE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_object_retained_in_direct_handle() {
    REGISTER_TEST_OBJECT_RETAINED_IN_DIRECT_HANDLE.p().construct(
        Some(test_object_retained_in_direct_handle),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"ObjectRetainedInDirectHandle".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_OBJECT_RETAINED_IN_DIRECT_HANDLE.p());
}

/// Regression test for crbug.com/579051834: The allocation tracker computes
/// line ends of scripts lazily inside a no-GC scope. This must not allocate on
/// the V8 heap (e.g. by flattening a non-flat script source).
pub unsafe fn test_allocation_tracker_cons_string_script_source() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let i_isolate = isolate.cast::<isolate::Isolate>();
    let factory = i_isolate.factory();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let part1 = c"function allocateOnHeap() {\n".p();
    let part2 = c"  return new Array(10000);\n}\nallocateOnHeap;".p();
    rt::object!(string, mut full_source = add_string(Ptr::to(&mut rt::scoped(string::with_value(part1, rt::zeroed!(allocator<i8>))).0), part2));
    let fn_ = compile_run_str(full_source.c_str()).as_function();
    // Make sure the function is compiled, since compiling it would flatten the
    // source again.
    Ptr::to(&mut fn_.call(env.local(), Local::from_local_object(env.arrow().global()), 0, Ptr::null()))
        .to_local_checked();
    // Replace the script source with an equivalent non-flat ConsString.
    let function =
        cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(Utils::open_direct_handle_function(fn_.deref()));
    let script = <DirectHandle<script::Script>>::with_object(
        cast::<script::Script, HeapObject, _, Tagged<script::Script>>(function.shared().script()),
        i_isolate,
    );
    let cons_source = <DirectHandle<crate::src::objects::string::String>>::from_handle(
        factory
            .new_cons_string_left_handle(
                factory.new_string_from_ascii_checked(part1, AllocationType::Young),
                factory.new_string_from_ascii_checked(part2, AllocationType::Young),
                AllocationType::Young,
            )
            .to_handle_checked(),
    );
    script.set_source(TaggedUnion::from_tagged(cons_source.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    check!(!cons_source.is_flat(), c"!cons_source->IsFlat()");
    check!(!script.has_line_ends(), c"!script->has_line_ends()");
    let heap_profiler = isolate.get_heap_profiler();
    heap_profiler.start_tracking_heap_objects(true);
    Ptr::to(&mut fn_.call(env.local(), Local::from_local_object(env.arrow().global()), 0, Ptr::null()))
        .to_local_checked();
    heap_profiler.stop_tracking_heap_objects();
}

pub static REGISTER_TEST_ALLOCATION_TRACKER_CONS_STRING_SCRIPT_SOURCE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_allocation_tracker_cons_string_script_source() {
    REGISTER_TEST_ALLOCATION_TRACKER_CONS_STRING_SCRIPT_SOURCE.p().construct(
        Some(test_allocation_tracker_cons_string_script_source),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"AllocationTrackerConsStringScriptSource".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ALLOCATION_TRACKER_CONS_STRING_SCRIPT_SOURCE.p());
}

pub unsafe fn test_heap_snapshot_with_wasm_instance() {
    rt::object!(env2 = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env2.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let i_isolate = isolate.cast::<isolate::Isolate>();
    let heap_profiler = isolate.get_heap_profiler();
    rt::object!(zone = Zone::construct(i_isolate.allocator(), c"TestHeapSnapshotWithWasmInstance".p()));
    let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE);
    rt::object!(module_builder = WasmModuleBuilder::construct(zone));
    module_builder.write_to(buffer.p());
    let context = isolate.get_current_context();
    // Get the "WebAssembly.Module" and "WebAssembly.Instance" functions.
    let get_property = move |obj: Local<Object>, property_name: Ptr<i8>| -> Local<Object> {
        let name = Ptr::to(&mut String::new_from_utf8(isolate, property_name, NewStringType::Internalized, -1))
            .to_local_checked();
        Ptr::to(&mut obj.get(context, Local::from_local(name))).to_local_checked().as_()
    };
    let wasm_class: Local<Object> = get_property(context.global(), c"WebAssembly".p());
    let module_class: Local<Object> = get_property(wasm_class, c"Module".p());
    let instance_class: Local<Object> = get_property(wasm_class, c"Instance".p());
    // Create an arraybuffer with the wire bytes.
    let buf = ArrayBuffer::make_usize(isolate, buffer.size(), BackingStoreInitializationMode::ZeroInitialized);
    rt::memcpy(rt::scoped(buf.get_backing_store()).0.data(), buffer.data().cast::<rt::c_void>(), buffer.size());
    // Now call the "WebAssembly.Module" function with the array buffer.
    let mut module_args: [Local<Value>; 1] = [Local::<Value>::from_local_array_buffer(buf)];
    let module_object =
        Ptr::to(&mut module_class.call_as_constructor(context, arraysize_2!(module_args), module_args.p().cast()))
            .to_local_checked();
    let set_property = move |obj: Local<Object>, property_name: Ptr<i8>, value: Local<Value>| {
        let name = Ptr::to(&mut String::new_from_utf8(isolate, property_name, NewStringType::Internalized, -1))
            .to_local_checked();
        check!(
            obj.set(context, Local::from_local(name), value).from_maybe(Ptr::to(&mut false)),
            c"obj->Set(context, name, value).FromMaybe(false)"
        );
    };
    // Store the module as global "module".
    set_property(context.global(), c"module".p(), module_object);
    // Create a Wasm instance by calling "WebAssembly.Instance" with the module.
    let mut instance_args: [Local<Value>; 1] = [module_object];
    let instance_object = Ptr::to(&mut instance_class.call_as_constructor(
        context,
        arraysize_2!(instance_args),
        instance_args.p().cast(),
    ))
    .to_local_checked();
    // Store the instance object as global "instance".
    set_property(context.global(), c"instance".p(), instance_object);
    // Now take a snapshot and check the representation of the Wasm objects.
    let snapshot = heap_profiler.take_heap_snapshot(Ptr::to(&mut HeapSnapshotOptions::new()));
    check!(validate_snapshot(snapshot, 3), c"ValidateSnapshot(snapshot)");
    let global = get_global_object(snapshot, true);
    // Check the properties of the global "instance" (adapt this when fields are
    // added or removed).
    let instance_node = self::get_property(isolate, global, v8_profiler::HeapGraphEdgeType::Property, c"instance".p());
    check_not_null!(instance_node, c"(instance_node) != nullptr");
    check_properties(
        isolate,
        instance_node,
        initializer_list::<string>::of(
            &rt::scoped([
                string::with_value(c"__proto__".p(), rt::zeroed!(allocator<i8>)),
                string::with_value(c"exports".p(), rt::zeroed!(allocator<i8>)),
                string::with_value(c"map".p(), rt::zeroed!(allocator<i8>)),
                string::with_value(c"module_object".p(), rt::zeroed!(allocator<i8>)),
                string::with_value(c"trusted_data".p(), rt::zeroed!(allocator<i8>)),
            ])
            .0,
        ),
    );
    // Check the properties of the WasmTrustedInstanceData.
    let trusted_instance_data_node =
        self::get_property(isolate, instance_node, v8_profiler::HeapGraphEdgeType::Internal, c"trusted_data".p());
    check_not_null!(trusted_instance_data_node, c"(trusted_instance_data_node) != nullptr");
    {
        rt::temp!(t, [string; 10]);
        let a = t.p().cast::<string>();
        *a.m() = string::with_value(c"data_segments".p(), rt::zeroed!(allocator<i8>));
        *a.add(1).m() = string::with_value(c"dispatch_table0".p(), rt::zeroed!(allocator<i8>));
        *a.add(2).m() = string::with_value(c"dispatch_table_for_imports".p(), rt::zeroed!(allocator<i8>));
        *a.add(3).m() = string::with_value(c"dispatch_tables".p(), rt::zeroed!(allocator<i8>));
        *a.add(4).m() = string::with_value(c"instance_object".p(), rt::zeroed!(allocator<i8>));
        *a.add(5).m() = string::with_value(c"managed_native_module".p(), rt::zeroed!(allocator<i8>));
        *a.add(6).m() = string::with_value(c"map".p(), rt::zeroed!(allocator<i8>));
        *a.add(7).m() = string::with_value(c"memory_bases_and_sizes".p(), rt::zeroed!(allocator<i8>));
        *a.add(8).m() = string::with_value(c"native_context".p(), rt::zeroed!(allocator<i8>));
        *a.add(9).m() = string::with_value(c"shared_memory_backing_stores".p(), rt::zeroed!(allocator<i8>));
        check_properties(isolate, trusted_instance_data_node, initializer_list::<string>::of(t.live().raw()));
    }
    // "module_object" should be the same as the global "module".
    let module_node = self::get_property(isolate, global, v8_profiler::HeapGraphEdgeType::Property, c"module".p());
    check_not_null!(module_node, c"(module_node) != nullptr");
    check_eq!(
        module_node,
        self::get_property(isolate, instance_node, v8_profiler::HeapGraphEdgeType::Internal, c"module_object".p()),
        c"module_node == GetProperty(isolate, instance_node, v8::HeapGraphEdge::kInternal, \"module_object\")"
    );
    // Check that all properties of the WasmModuleObject are there (adapt this
    // when fields are added or removed).
    check_properties(
        isolate,
        module_node,
        initializer_list::<string>::of(
            &rt::scoped([
                string::with_value(c"__proto__".p(), rt::zeroed!(allocator<i8>)),
                string::with_value(c"managed_native_module".p(), rt::zeroed!(allocator<i8>)),
                string::with_value(c"map".p(), rt::zeroed!(allocator<i8>)),
                string::with_value(c"script".p(), rt::zeroed!(allocator<i8>)),
            ])
            .0,
        ),
    );
    // Check the "managed_native_module" specifically. It should say
    // "CppGCManaged<wasm::NativeModule>" and should have a reasonable size.
    let managed_node = self::get_property(
        isolate,
        module_node,
        v8_profiler::HeapGraphEdgeType::Internal,
        c"managed_native_module".p(),
    );
    check_not_null!(managed_node, c"(managed_node) != nullptr");
    rt::object!(managed_name = Utf8Value::construct(isolate, Local::from_local(managed_node.get_name())));
    let _cmp = cmp_eq_impl_string_view(
        string_view::of(c"system / CppGCManaged (WasmNativeModule)"),
        string_view::from_value((*managed_name).deref_mut()),
    );
    rt::check!(
        _cmp,
        v8_fatal,
        c"std::string_view{\"system / CppGCManaged (WasmNativeModule)\"} == std::string_view{*managed_name}"
    );
    // The size of the CppGCManaged is computed from the size of the NativeModule.
    // This is multiple kB, just conservatively assume >= 500b here.
    let _cmp = cmp_le_impl(500, managed_node.get_shallow_size());
    rt::check!(_cmp, v8_fatal, c"500 <= managed_node->GetShallowSize()");
}

pub static REGISTER_TEST_HEAP_SNAPSHOT_WITH_WASM_INSTANCE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_heap_snapshot_with_wasm_instance() {
    REGISTER_TEST_HEAP_SNAPSHOT_WITH_WASM_INSTANCE.p().construct(
        Some(test_heap_snapshot_with_wasm_instance),
        c"../../test/cctest/test-heap-profiler.cc".p(),
        c"HeapSnapshotWithWasmInstance".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HEAP_SNAPSHOT_WITH_WASM_INSTANCE.p());
}
