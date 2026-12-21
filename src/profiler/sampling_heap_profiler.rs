// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/sampling-heap-profiler.cc, src/profiler/sampling-heap-profiler.h

use std::ptr;
use crate::imports::exp;
use crate::include::{v8_isolate, v8_profiler};
use crate::include::v8_callbacks::NO_GC_CALLBACK_FLAGS;
use crate::include::v8_local_handle::Local;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_primitive::String;
use crate::include::v8_profiler::{
    AllocationProfileAllocation, AllocationProfileNode, AllocationProfileSample, HeapProfiler, SamplingFlags,
};
use crate::include::v8_script::UnboundScript;
use crate::include::v8_unwinder::StateTag;
use crate::include::v8_value::Value;
use crate::include::v8_weak_callback_info::{WeakCallbackInfo, WeakCallbackType};
use crate::lib::atomic::{MEMORY_ORDER_RELAXED, __atomic_base, atomic};
use crate::lib::deque::deque;
use crate::lib::iterator::ne_ptr___wrap_iter;
use crate::lib::map::{MapAllocationNode, MapScript, MapU32UsizeAllocator, MapU32UsizePair, ne, ne_tree_const_iterator};
use crate::lib::memory::{allocator, default_delete, make_unique, unique_ptr};
use crate::lib::string_view::string_view;
use crate::lib::tree::{TreeNodeU32UsizePair, __tree_node};
use crate::lib::unordered_map::{UnorderedMapSamplingHeapProfilerSample, eq_hash_const_iterator};
use crate::lib::utility::{PairUsizeConstAllocationNode, make_pair_3, pair};
use crate::lib::vector::{VectorSharedFunctionInfoTagged, vector};
use crate::opaque::ValueTypeAllocationNode;
use crate::src::api::api::to_api_handle;
use crate::src::base::flags::GCFlags;
use crate::src::base::ieee754::log;
use crate::src::base::iterator::reversed;
use crate::src::base::logging::check_gt;
use crate::src::base::strong_alias::PerformHeapLimitCheck;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::common::globals::{GarbageCollectionReason, TAGGED_SIZE};
use crate::src::copies::lib::memory::make_unique_allocation_node;
use crate::src::execution::frames::JavaScriptStackFrameIterator;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, direct_handle_tagged, handle};
use crate::src::heap::allocation_observer::AllocationObserver;
use crate::src::heap::heap::{GCFlag, Heap};
use crate::src::objects::string;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::{HeapObject, is_js_function, is_script_heap_object, is_string, is_symbol};
use crate::src::objects::name::Symbol;
use crate::src::objects::objects::Object;
use crate::src::objects::script::{OffsetFlag, Script, ScriptIterator, ScriptPositionInfo};
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::profiler::strings_storage::StringsStorage;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    src::heap::heap::HeapState, src::heap::heap_layout::TrustedHeapLayout,
    src::objects::heap_object::is_map_heap_object, src::objects::object_predicates::is_smi_object,
    src::objects::oddball_predicates::is_the_hole_object,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationProfile {
    pub base: v8_profiler::AllocationProfile,
    pub nodes: deque<AllocationProfileNode>,
    pub samples: vector<AllocationProfileSample, allocator<AllocationProfileSample>>,
}

rt::derives!(AllocationProfile, base: v8_profiler::AllocationProfile);

impl AllocationProfile {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(ALLOCATION_PROFILE_VTABLE));
        self.samples.destroy();
        self.nodes.destroy_2::<5, 5>();
        v8_profiler::AllocationProfile::destroy(self);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this =
            Self { base: v8_profiler::AllocationProfile::new(), nodes: deque::new(), samples: vector::new() };
        this.vptr = Ptr::new(rt::table!(ALLOCATION_PROFILE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn get_root_node(&self) -> Ptr<AllocationProfileNode> {
        if self.nodes.size() == 0 { Ptr::null() } else { self.nodes.front::<5>() }
    }

    #[inline]
    pub unsafe fn get_samples(&self) -> Ptr<vector<AllocationProfileSample, allocator<AllocationProfileSample>>> {
        self.samples.p()
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationProfileVtable {
    pub get_root_node: unsafe fn(*mut AllocationProfile) -> *mut AllocationProfileNode,
    pub get_samples:
        unsafe fn(*mut AllocationProfile) -> *const vector<AllocationProfileSample, allocator<AllocationProfileSample>>,
    pub destroy: unsafe fn(*mut AllocationProfile),
    pub delete: unsafe fn(*mut AllocationProfile),
}

#[cfg(not(feature = "libv8.so"))]
pub static ALLOCATION_PROFILE_VTABLE: rt::Const<(rt::VTable<AllocationProfileVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: AllocationProfileVtable {
            get_root_node: |p0| unsafe {
                let p_ = (*p0).get_root_node();
                p_.raw()
            },
            get_samples: |p0| unsafe {
                let p_ = (*p0).get_samples();
                p_.raw() as *const vector<AllocationProfileSample, allocator<AllocationProfileSample>>
            },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfiler {
    pub isolate: Ptr<Isolate>,
    pub heap: Ptr<Heap>,
    pub last_sample_id: usize,
    pub last_node_id: u32,
    pub allocation_observer: SamplingHeapProfilerObserver,
    pub names: Ptr<StringsStorage>,
    pub profile_root: AllocationNode,
    pub samples: UnorderedMapSamplingHeapProfilerSample,
    pub stack_depth: i32,
    pub interval: atomic<usize, __atomic_base<usize>>,
    pub flags: SamplingFlags,
    pub sample_context_extractor: Option<unsafe fn(*mut v8_isolate::Isolate) -> *mut rt::c_void>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationNode {
    /// Keyed by (allocation size, sampling interval at draw time) so that
    /// samples drawn under different intervals are scaled with the correct
    /// weight when the tree is translated.
    /// TODO(alph): make use of unordered_map's here. Pay attention to
    /// iterator invalidation during translate_allocation_node.
    pub allocations: MapU32UsizePair,
    pub children: MapAllocationNode,
    pub parent: Ptr<AllocationNode>,
    pub script_id: i32,
    pub script_position: i32,
    pub name: Ptr<i8>,
    pub id: u32,
    pub pinned: bool,
}

impl AllocationNode {
    #[inline]
    pub unsafe fn construct(&self, parent: Ptr<Self>, name: Ptr<i8>, script_id: i32, start_position: i32, id: u32) {
        self.allocations.construct();
        self.children.construct();
        self.m().parent = parent;
        self.m().script_id = script_id;
        self.m().script_position = start_position;
        self.m().name = name;
        self.m().id = id;
        self.m().pinned = false;
    }

    #[inline]
    pub unsafe fn find_child_node(&self, id: usize) -> Ptr<Self> {
        let it = self.children.find_mut(id.p());
        if ne(it, self.children.end_mut()) { it.arrow().second.get() } else { Ptr::null() }
    }

    #[inline]
    pub unsafe fn add_child_node(&self, mut id: usize, mut node: unique_ptr<Self, default_delete<Self>>) -> Ptr<Self> {
        let _node = rt::guard(node.p());
        self.children.emplace::<Ptr<usize>, unique_ptr<Self, default_delete<Self>>, _, __tree_node<ValueTypeAllocationNode, PairUsizeConstAllocationNode>, allocator<__tree_node<ValueTypeAllocationNode, PairUsizeConstAllocationNode>>>(id.p(), node.p()).first.arrow().second.get()
    }

    #[inline]
    pub unsafe fn function_id(script_id: i32, start_position: i32, name: Ptr<i8>) -> usize {
        // script_id == NO_SCRIPT_ID case:
        //   Use function name pointer as an id. Names derived from VM state
        //   must not collide with the builtin names. The least significant bit
        //   of the id is set to 1.
        if script_id == UnboundScript::NO_SCRIPT_ID {
            return name.raw() as usize | 1;
        }
        // script_id != NO_SCRIPT_ID case:
        //   Use script_id, start_position pair to uniquelly identify the node.
        //   The least significant bit of the id is set to 0.
        rt::dcheck!((start_position as u32) < 1 << 31);
        ((script_id as usize) << 32).wrapping_add((start_position << 1) as usize)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfilerSample {
    pub size: usize,
    pub owner: Ptr<AllocationNode>,
    pub global: Global<Value>,
    pub profiler: Ptr<SamplingHeapProfiler>,
    pub sample_id: usize,
    pub sample_interval: usize,
    pub context: Ptr<rt::c_void>,
}

impl SamplingHeapProfilerSample {
    #[inline]
    pub unsafe fn new(
        size_: usize,
        owner_: Ptr<AllocationNode>,
        local_: Local<Value>,
        profiler_: Ptr<SamplingHeapProfiler>,
        sample_id_: usize,
        sample_interval_: usize,
        context_: Ptr<rt::c_void>,
    ) -> Self {
        Self {
            size: size_,
            owner: owner_,
            global: Global::with_isolate(profiler_.isolate.cast(), local_),
            profiler: profiler_,
            sample_id: sample_id_,
            sample_interval: sample_interval_,
            context: context_,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfilerObserver {
    pub base: AllocationObserver,
    pub profiler: Ptr<SamplingHeapProfiler>,
    pub heap: Ptr<Heap>,
    pub random: Ptr<RandomNumberGenerator>,
}

rt::derives!(SamplingHeapProfilerObserver, base: AllocationObserver);

impl SamplingHeapProfilerObserver {
    #[inline]
    pub unsafe fn new(
        heap: Ptr<Heap>,
        step_size: isize,
        profiler: Ptr<SamplingHeapProfiler>,
        random: Ptr<RandomNumberGenerator>,
    ) -> Self {
        let mut this = Self { base: AllocationObserver::new(step_size), profiler, heap, random };
        this.vptr = Ptr::new(rt::table!(SAMPLING_HEAP_PROFILER_OBSERVER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn step(&self, bytes_allocated: i32, soon_object: usize, size: usize) {
        rt::dcheck!(matches!(self.heap.gc_state(), HeapState::NOT_IN_GC));
        if soon_object != 0 {
            // TODO(ofrobots): it would be better to sample the next object rather
            // than skipping this sample epoch if soon_object happens to be null.
            self.profiler.sample_object(soon_object, size);
        }
    }

    #[inline]
    pub unsafe fn get_next_step_size(&self) -> isize {
        self.get_next_sample_interval(self.profiler.interval.load(MEMORY_ORDER_RELAXED))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfilerObserverVtable {
    pub destroy: unsafe fn(*mut SamplingHeapProfilerObserver),
    pub delete: unsafe fn(*mut SamplingHeapProfilerObserver),
    pub step: unsafe fn(*mut SamplingHeapProfilerObserver, i32, usize, usize),
    pub get_next_step_size: unsafe fn(*mut SamplingHeapProfilerObserver) -> isize,
}

impl AllocationNode {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.children.destroy();
        self.allocations.destroy_3::<allocator<TreeNodeU32UsizePair>>();
    }
}

impl SamplingHeapProfilerSample {
    #[inline]
    pub unsafe fn destroy(&self) { self.global.destroy(); }
}

impl SamplingHeapProfiler {
    #[inline]
    pub unsafe fn names(&self) -> Ptr<StringsStorage> { self.names }
}

impl SamplingHeapProfilerObserver {
    #[inline]
    pub unsafe fn destroy(&self) { AllocationObserver::destroy(self); }
}

pub static SAMPLING_HEAP_PROFILER_OBSERVER_VTABLE: rt::Const<(rt::VTable<SamplingHeapProfilerObserverVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SamplingHeapProfilerObserverVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            step: |p0, p1, p2, p3| unsafe { (*p0).step(p1, p2, p3) },
            get_next_step_size: |p0| unsafe { (*p0).get_next_step_size() },
        },
    },));

impl SamplingHeapProfiler {
    pub unsafe fn on_weak_callback_plain(p0: *const WeakCallbackInfo<SamplingHeapProfilerSample>) {
        Self::on_weak_callback(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn next_node_id(&self) -> u32 {
        self.m().last_node_id = self.last_node_id.wrapping_add(1);
        self.last_node_id
    }

    #[inline]
    pub unsafe fn next_sample_id(&self) -> usize {
        self.m().last_sample_id = self.last_sample_id.wrapping_add(1);
        self.last_sample_id
    }
}

impl SamplingHeapProfilerObserver {
    /// We sample with a Poisson process, with constant average sampling interval.
    /// This follows the exponential probability distribution with parameter
    /// λ = 1/rate where rate is the average number of bytes between samples.
    ///
    /// Let u be a uniformly distributed random number between 0 and 1, then
    /// next_sample = (- ln u) / λ
    pub unsafe fn get_next_sample_interval(&self, rate: usize) -> isize {
        if V8_FLAGS.sampling_heap_profiler_suppress_randomness.to_value() {
            return rate as isize;
        }
        let u = self.random.next_double();
        let next = -log(u) * rate as f64;
        if next < TAGGED_SIZE as f64 {
            TAGGED_SIZE as isize
        } else if next > 2147483647.0 {
            2147483647
        } else {
            rt::f64_to_isize(next)
        }
    }
}

impl SamplingHeapProfiler {
    /// Samples were collected according to a poisson process. Since we have not
    /// recorded all allocations, we must approximate the shape of the underlying
    /// space of allocations based on the samples we have collected. Given that
    /// we sample at interval I, the probability that an allocation of size S will
    /// be sampled is 1-exp(-S/I). This function uses the above probability to
    /// approximate the true number of allocations with size *size* given that
    /// *count* samples were observed.
    pub unsafe fn scale_sample(&self, size: usize, count: u32, sample_interval: usize) -> AllocationProfileAllocation {
        let scale: f64 = 1.0 / (1.0 - exp(-(size as f64) / sample_interval as f64));
        // Round count instead of truncating.
        AllocationProfileAllocation { size, count: rt::f64_to_u32(count as f64 * scale + 0.5) }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn construct(
        &self,
        heap: Ptr<Heap>,
        names: Ptr<StringsStorage>,
        rate: usize,
        stack_depth: i32,
        flags: SamplingFlags,
        sample_context_extractor: Option<unsafe fn(*mut v8_isolate::Isolate) -> *mut rt::c_void>,
    ) {
        self.m().isolate = Isolate::from_heap(heap);
        self.m().heap = heap;
        self.m().last_sample_id = 0;
        self.m().last_node_id = 0;
        self.m().allocation_observer = SamplingHeapProfilerObserver::new(
            self.heap,
            rate as isize,
            self.p(),
            self.isolate.random_number_generator(),
        );
        self.m().names = names;
        self.profile_root.construct(Ptr::null(), c"(root)".p(), UnboundScript::NO_SCRIPT_ID, 0, self.next_node_id());
        self.m().samples = UnorderedMapSamplingHeapProfilerSample::new();
        self.m().stack_depth = stack_depth;
        self.m().interval = atomic::<usize, __atomic_base<usize>>::from_value(rate);
        self.m().flags = flags;
        self.m().sample_context_extractor = sample_context_extractor;
        check_gt!(self.interval.load(MEMORY_ORDER_RELAXED), 0, c"interval_.load(std::memory_order_relaxed) > 0u");
        self.heap.add_allocation_observers_to_all_spaces(
            self.allocation_observer.p().cast(),
            self.allocation_observer.p().cast(),
        );
    }

    pub unsafe fn destroy(&self) {
        self.heap.remove_allocation_observers_from_all_spaces(
            self.allocation_observer.p().cast(),
            self.allocation_observer.p().cast(),
        );
        self.samples.destroy();
        self.profile_root.destroy();
        self.allocation_observer.destroy();
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn sample_object(&self, soon_object: usize, size: usize) {
        // Check if the area is iterable by confirming that it starts with a map.
        rt::dcheck!(is_map_heap_object(HeapObject::from_address(soon_object).arrow().map().base));
        let _scope = rt::scoped(HandleScope::new(self.isolate));
        let heap_object = HeapObject::from_address(soon_object);
        let obj = Handle::<Object>::with_object_object(TaggedObject::from_tagged_impl(heap_object.base), self.isolate);
        // Since soon_object can be in code space or trusted space we can't use
        // v8::Utils::ToLocal.
        rt::dcheck!(
            obj.base.is_null()
                || (is_smi_object(obj.deref_object())
                    || TrustedHeapLayout::in_code_space(heap_object)
                    || TrustedHeapLayout::in_trusted_space(heap_object)
                    || !is_the_hole_object(obj.deref_object()))
        );
        let loc = Local::<Value>::from_slot(obj.location());
        // Record the current sampling interval so that this sample is scaled
        // with the exact weight in effect at draw time.
        let interval_at_sample = self.interval.load(MEMORY_ORDER_RELAXED);
        let mut context: Ptr<rt::c_void> = Ptr::null();
        if self.sample_context_extractor.is_some() {
            context =
                Ptr::new(rt::known(self.sample_context_extractor)(self.isolate.raw() as *mut v8_isolate::Isolate));
        }
        let node = self.add_stack();
        {
            let mut t = rt::room!(pair<usize, usize>);
            let p = node.allocations.index({
                t = pair::with_u1(size, interval_at_sample);
                t.p()
            });
            *p.m() = (*p).wrapping_add(1);
        }
        rt::scoped!(unique_ptr<SamplingHeapProfilerSample, default_delete<SamplingHeapProfilerSample>>, sample = make_unique::<_, unique_ptr<SamplingHeapProfilerSample, default_delete<SamplingHeapProfilerSample>>>(SamplingHeapProfilerSample::new(size, node, loc, self.p(), self.next_sample_id(), interval_at_sample, context)));
        sample.global.set_weak_with_parameter::<SamplingHeapProfilerSample>(
            sample.get(),
            Some(Self::on_weak_callback_plain),
            WeakCallbackType::Parameter,
        );
        self.samples.emplace_unique_ptr::<SamplingHeapProfilerSample>(Ptr::to(&mut sample.get()), sample.p());
    }

    pub unsafe fn on_weak_callback(data: Ptr<WeakCallbackInfo<SamplingHeapProfilerSample>>) {
        let sample = data.get_parameter();
        let heap = data.get_isolate().cast::<Isolate>().heap_mut();
        let is_minor_gc = Heap::is_young_generation_collector(heap.current_or_last_garbage_collector());
        let should_keep_sample = if is_minor_gc {
            (sample.profiler.flags & HeapProfiler::SAMPLING_INCLUDE_OBJECTS_COLLECTED_BY_MINOR_GC) as i32
        } else {
            (sample.profiler.flags & HeapProfiler::SAMPLING_INCLUDE_OBJECTS_COLLECTED_BY_MAJOR_GC) as i32
        } != 0;
        if should_keep_sample {
            sample.global.reset();
            return;
        }
        let mut node = sample.owner;
        let key = make_pair_3(sample.size, sample.sample_interval);
        // DCHECK_GT(node->allocations[key], 0u);
        let p = node.allocations.index_copy_3(key.p());
        *p.m() = (*p).wrapping_sub(1);
        if *node.allocations.index_copy_3(key.p()) == 0 {
            node.allocations.erase_value::<TreeNodeU32UsizePair, allocator<TreeNodeU32UsizePair>>(key.p());
            while node.allocations.empty() && node.children.empty() && !node.parent.is_null() && !node.parent.pinned {
                let parent = node.parent;
                let id = AllocationNode::function_id(node.script_id, node.script_position, node.name);
                parent.children.erase_value_2(id.p());
                node = parent;
            }
        }
        sample.profiler.samples.erase_value(sample.p());
        // sample is deleted because its unique ptr was erased from samples.
    }

    pub unsafe fn find_or_add_child_node(
        &self,
        parent: Ptr<AllocationNode>,
        name: Ptr<i8>,
        script_id: i32,
        start_position: i32,
    ) -> Ptr<AllocationNode> {
        let id = AllocationNode::function_id(script_id, start_position, name);
        let child = parent.find_child_node(id);
        if !child.is_null() {
            // For script functions, the inferred debug name may change across bytecode
            // flushing and SFI reclamation, or synthetic functions (e.g. default class
            // constructors at offset 0) may share (script_id, start_position) with the
            // top-level script. Only NO_SCRIPT_ID nodes are keyed by name pointer.
            // DCHECK_IMPLIES(script_id == v8::UnboundScript::NO_SCRIPT_ID, strcmp(child->name, name) == 0);
            return child;
        }
        rt::scoped!(unique_ptr<AllocationNode, default_delete<AllocationNode>>, new_child = make_unique_allocation_node(parent, name, script_id, start_position, self.next_node_id()));
        parent.add_child_node(id, unique_ptr::new_move(new_child.p()))
    }

    pub unsafe fn add_stack(&self) -> Ptr<AllocationNode> {
        let mut node = self.profile_root.p();
        rt::scoped!(VectorSharedFunctionInfoTagged, stack = VectorSharedFunctionInfoTagged::new());
        rt::local!(frame_it = JavaScriptStackFrameIterator::construct(self.isolate));
        let mut frames_captured: i32 = 0;
        let mut found_arguments_marker_frames = false;
        while !frame_it.done() && frames_captured < self.stack_depth {
            let frame = frame_it.frame();
            // If we are materializing objects during deoptimization, inlined
            // closures may not yet be materialized, and this includes the
            // closure on the stack. Skip over any such frames (they'll be
            // in the top frames of the stack). The allocations made in this
            // sensitive moment belong to the formerly optimized frame anyway.
            if is_js_function(frame.unchecked_function()) {
                let shared = frame.function().shared();
                stack.push_back_copy(shared);
                frames_captured += 1;
            } else {
                found_arguments_marker_frames = true;
            }
            frame_it.advance();
        }
        if frames_captured == 0 {
            let name: Ptr<i8> = match self.isolate.current_vm_state() {
                StateTag::GC => c"(GC)".p(),
                StateTag::PARSER => c"(PARSER)".p(),
                StateTag::COMPILER => c"(COMPILER)".p(),
                StateTag::BYTECODE_COMPILER => c"(BYTECODE_COMPILER)".p(),
                StateTag::OTHER => c"(V8 API)".p(),
                StateTag::EXTERNAL => c"(EXTERNAL)".p(),
                StateTag::LOGGING => c"(LOGGING)".p(),
                StateTag::IDLE_EXTERNAL => c"(IDLE_EXTERNAL)".p(),
                StateTag::IDLE => c"(IDLE)".p(),
                StateTag::ATOMICS_WAIT | StateTag::JS => c"(JS)".p(),
            };
            return self.find_or_add_child_node(node, name, UnboundScript::NO_SCRIPT_ID, 0);
        }
        // We need to process the stack in reverse order as the top of the stack is
        // the first element in the list.
        let range = reversed(stack.p());
        let begin = range.begin_2();
        let end = range.end_2();
        while ne_ptr___wrap_iter(begin, end) {
            let shared = *begin.deref();
            let name = self.names().get_copy(rt::scoped(shared.debug_name_c_str()).0.get());
            let mut script_id = UnboundScript::NO_SCRIPT_ID;
            if is_script_heap_object(shared.script()) {
                let script = cast::<Script, HeapObject, _, Tagged<Script>>(shared.script());
                script_id = script.id();
            }
            node = self.find_or_add_child_node(node, name, script_id, shared.start_position());
            begin.inc();
        }
        if found_arguments_marker_frames {
            node = self.find_or_add_child_node(node, c"(deopt)".p(), UnboundScript::NO_SCRIPT_ID, 0);
        }
        node
    }

    // Methods that construct v8::AllocationProfile.

    /// Translates the provided AllocationNode *node* returning an equivalent
    /// AllocationProfile::Node. The newly created AllocationProfile::Node is added
    /// to the provided AllocationProfile *profile*. Line numbers, column numbers,
    /// and script names are resolved using *scripts* which maps all currently
    /// loaded scripts keyed by their script id.
    pub unsafe fn translate_allocation_node(
        &self,
        profile: Ptr<AllocationProfile>,
        node: Ptr<AllocationNode>,
        scripts: Ptr<MapScript>,
    ) -> Ptr<AllocationProfileNode> {
        // By pinning the node we make sure its children won't get disposed if
        // a GC kicks in during the tree retrieval.
        node.m().pinned = true;
        let mut script_name = to_api_handle::<String>(DirectHandle::from_handle_internalized_string(
            self.isolate.factory().empty_string(),
        ));
        let mut line = v8_profiler::AllocationProfile::NO_LINE_NUMBER_INFO;
        let mut column = v8_profiler::AllocationProfile::NO_COLUMN_NUMBER_INFO;
        rt::scoped!(vector<AllocationProfileAllocation, allocator<AllocationProfileAllocation>>, allocations = vector::<AllocationProfileAllocation, allocator<AllocationProfileAllocation>>::new());
        allocations.reserve(node.allocations.size());
        if node.script_id != UnboundScript::NO_SCRIPT_ID {
            let script_iterator = scripts.find(node.script_id.p());
            if ne_tree_const_iterator(script_iterator, scripts.end()) {
                let script = <DirectHandle<Script>>::from_handle(script_iterator.second);
                if is_string(script.name()) {
                    script_name = to_api_handle::<String>(DirectHandle::from_direct_handle(
                        self.isolate.factory().internalize_string_direct_handle_string(direct_handle_tagged(
                            cast::<string::String, Object, _, Tagged<string::String>>(script.name()),
                            self.isolate,
                        )),
                    ));
                } else if is_symbol(script.name()) {
                    let symbol = cast::<Symbol, Object, _, Tagged<Symbol>>(script.name());
                    script_name = to_api_handle::<String>(DirectHandle::from_handle_string(
                        self.isolate.factory().internalize_utf8_string(string_view::from_value(
                            self.names.get_name(Tagged::from_tagged(symbol)),
                        )),
                    ));
                }
                let mut pos_info = ScriptPositionInfo::new();
                Script::get_position_info_script(script, node.script_position, pos_info.p(), OffsetFlag::WithOffset);
                line = pos_info.line.wrapping_add(1);
                column = pos_info.column.wrapping_add(1);
            }
        }
        // Entries are keyed by (size, interval). Scale each with its own interval,
        // then merge by size for the public per-size Allocation output.
        rt::object!(per_size = MapU32UsizeAllocator::construct());
        let begin = node.allocations.begin_mut();
        let end = node.allocations.end_mut();
        while ne(begin, end) {
            let parts = begin.deref();
            let key = parts.first.p();
            let count = parts.second.p();
            let parts_2 = key;
            let size = parts_2.first.p();
            let interval = parts_2.second.p();
            let v = self.scale_sample(*size, *count, *interval).count;
            let p = per_size.index_copy_3(size);
            *p.m() = (*p).wrapping_add(v);
            begin.inc();
        }
        let begin_2 = per_size.begin_mut();
        let end_2 = per_size.end_mut();
        while ne(begin_2, end_2) {
            let parts = begin_2.deref();
            let size = parts.first.p();
            let count = parts.second.p();
            allocations.push_back_move(AllocationProfileAllocation { size: *size, count: *count });
            begin_2.inc();
        }
        profile.nodes.push_back::<5>(Ptr::to(
            &mut rt::scoped(AllocationProfileNode {
                name: to_api_handle(DirectHandle::from_handle_string(
                    self.isolate.factory().internalize_utf8_string(string_view::from_value(node.name)),
                )),
                script_name,
                script_id: node.script_id,
                start_position: node.script_position,
                line_number: line,
                column_number: column,
                node_id: node.id,
                children: vector::new(),
                allocations: vector::new_copy(allocations.p()),
            })
            .0,
        ));
        let current = profile.nodes.back_mut::<5>();
        // The |children| map may have nodes inserted into it during translation
        // because the translation may allocate strings on the JS heap that have
        // the potential to be sampled. That's ok since map iterators are not
        // invalidated upon std::map insertion.
        let begin_3 = node.children.begin_mut();
        let end_3 = node.children.end_mut();
        while ne(begin_3, end_3) {
            let it = begin_3.deref();
            current.children.push_back_move(self.translate_allocation_node(profile, it.second.get(), scripts));
            begin_3.inc();
        }
        node.m().pinned = false;
        current
    }

    pub unsafe fn get_allocation_profile(&self) -> Ptr<v8_profiler::AllocationProfile> {
        if (self.flags & HeapProfiler::SAMPLING_FORCE_GC) as i32 != 0 {
            self.isolate.heap_mut().collect_all_garbage(
                GCFlags::from_flag_gc_flag(GCFlag::NoFlags),
                GarbageCollectionReason::SamplingProfiler,
                NO_GC_CALLBACK_FLAGS,
                PerformHeapLimitCheck::new(true),
            );
        }
        // To resolve positions to line/column numbers, we will need to look up
        // scripts. Build a map to allow fast mapping from script id to script.
        rt::object!(scripts = MapScript::construct());
        {
            rt::local!(iterator = ScriptIterator::construct(self.isolate));
            let mut script = iterator.next();
            while !script.base.is_null() {
                *scripts.index(Ptr::to(&mut script.id())).m() = handle(script, self.isolate);
                script = iterator.next();
            }
        }
        let profile = rt::new_at(
            rt::operator_new(size_of::<AllocationProfile>()).cast::<AllocationProfile>(),
            AllocationProfile::new(),
        );
        self.translate_allocation_node(profile, self.profile_root.p(), scripts);
        {
            rt::object!(vector<AllocationProfileSample, allocator<AllocationProfileSample>>, t = self.build_samples());
            profile.samples.assign_value(t);
        }
        profile.cast()
    }

    pub unsafe fn build_samples(&self, ret: Ptr<vector<AllocationProfileSample, allocator<AllocationProfileSample>>>) {
        *ret.m() = vector::new();
        let _samples = rt::guard(ret);
        ret.reserve(self.samples.size());
        let begin = self.samples.begin();
        let end = self.samples.end();
        while !eq_hash_const_iterator(begin, end) {
            let it = begin.deref();
            let sample = it.second.get();
            let is_live = !sample.global.is_empty();
            ret.emplace_back_with_arg::<AllocationProfileSample, Ptr<AllocationProfileSample>>(Ptr::to(
                &mut AllocationProfileSample {
                    node_id: sample.owner.id,
                    size: sample.size,
                    count: self.scale_sample(sample.size, 1, sample.sample_interval).count,
                    sample_id: sample.sample_id,
                    is_live,
                    sample_interval: sample.sample_interval,
                    context: sample.context,
                },
            ));
            begin.inc();
        }
        core::mem::forget(_samples);
    }

    pub unsafe fn get_samples(&self, ret: Ptr<vector<AllocationProfileSample, allocator<AllocationProfileSample>>>) {
        if (self.flags & HeapProfiler::SAMPLING_FORCE_GC) as i32 != 0 {
            self.isolate.heap_mut().collect_all_garbage(
                GCFlags::from_flag_gc_flag(GCFlag::NoFlags),
                GarbageCollectionReason::SamplingProfiler,
                NO_GC_CALLBACK_FLAGS,
                PerformHeapLimitCheck::new(true),
            );
        }
        self.build_samples(ret);
    }

    pub unsafe fn set_sampling_interval(&self, sample_interval: usize) {
        check_gt!(sample_interval, 0, c"sample_interval > 0u");
        self.interval.store(sample_interval, MEMORY_ORDER_RELAXED);
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/profiler/sampling_heap_profiler.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
