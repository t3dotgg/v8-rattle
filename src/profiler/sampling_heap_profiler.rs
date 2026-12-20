// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/sampling-heap-profiler.cc, src/profiler/sampling-heap-profiler.h

use crate::imports::exp;
use crate::include::{v8_isolate, v8_profiler};
use crate::include::v8_callbacks::NO_GC_CALLBACK_FLAGS;
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::Destroy;
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_primitive::String;
use crate::include::v8_profiler::{
    AllocationProfileAllocation, AllocationProfileNode, AllocationProfileSample, HeapProfiler, SamplingFlags,
};
use crate::include::v8_script::UnboundScript;
use crate::include::v8_unwinder::StateTag;
use crate::include::v8_value::Value;
use crate::include::v8_weak_callback_info::{WeakCallbackInfo, WeakCallbackType};
use crate::lib::atomic::{AtomicBaseTrue, MEMORY_ORDER_RELAXED, __atomic_base, __cxx_atomic_base_impl, atomic};
use crate::lib::deque::deque;
use crate::lib::hash_table::{__hash_const_iterator, __hash_node};
use crate::lib::iterator::{__wrap_iter, ne_wrap_iter, reverse_iterator};
use crate::lib::map::{
    MapAllocationNode, MapIteratorAllocationNode, MapIteratorU32Usize, MapScript, MapU32UsizeAllocator,
    MapU32UsizePair, __map_const_iterator, __map_iterator, ne, ne_tree_const_iterator,
};
use crate::lib::memory::{allocator, default_delete, make_unique, unique_ptr};
use crate::lib::string_view::string_view;
use crate::lib::tree::{
    TreeConstIteratorI32ValueTypeScript, TreeIteratorU32, TreeNodeScript, TreeNodeU32UsizePair,
    TreeNodeU32UsizeValueType, __tree_node,
};
use crate::lib::unordered_map::{UnorderedMapSamplingHeapProfilerSample, __hash_map_const_iterator, eq_hash_const_iterator};
use crate::lib::utility::{PairSamplingHeapProfilerSampleConst, PairUsizeConstAllocationNode, make_pair_2, pair};
use crate::lib::vector::{VectorSharedFunctionInfoTagged, vector};
use crate::opaque::{HashValueTypeSamplingHeapProfilerSample, ValueTypeAllocationNode};
use crate::src::api::api::to_api_handle;
use crate::src::base::flags::GCFlags;
use crate::src::base::ieee754::log;
use crate::src::base::iterator::reversed;
use crate::src::base::logging::v8_fatal;
use crate::src::base::strong_alias::PerformHeapLimitCheck;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::common::globals::{GarbageCollectionReason, TAGGED_SIZE};
use crate::src::copies::base::logging::cmp_gt_impl_lhs_usize;
use crate::src::copies::lib::memory::make_unique_allocation_node;
use crate::src::execution::frames::{JavaScriptFrame, JavaScriptStackFrameIterator};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, direct_handle_tagged, handle};
use crate::src::heap::allocation_observer::AllocationObserver;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::{GCFlag, Heap};
use crate::src::objects::string;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::{HeapObject, is_js_function, is_script_heap_object, is_string, is_symbol};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::objects::Object;
use crate::src::objects::script::{OffsetFlag, Script, ScriptIterator, ScriptPositionInfo};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject};
use crate::src::profiler::strings_storage::StringsStorage;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationProfile {
    pub base: v8_profiler::AllocationProfile,
    pub nodes: deque<AllocationProfileNode>,
    pub samples: vector<AllocationProfileSample, allocator<AllocationProfileSample>>,
}

impl AllocationProfile {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(ALLOCATION_PROFILE_VTABLE);
        vector::<AllocationProfileSample, allocator<AllocationProfileSample>>::destroy(&raw mut (*this).samples);
        deque::<AllocationProfileNode>::destroy_2::<5, 5>(&raw mut (*this).nodes);
        v8_profiler::AllocationProfile::destroy(this as *mut v8_profiler::AllocationProfile);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: v8_profiler::AllocationProfile::new(),
            nodes: deque::<AllocationProfileNode>::new(),
            samples: vector::<AllocationProfileSample, allocator<AllocationProfileSample>>::new(),
        };
        this.base.vptr = rt::table!(ALLOCATION_PROFILE_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn get_root_node(this: *mut Self) -> *mut AllocationProfileNode {
        if deque::<AllocationProfileNode>::size(&raw const (*this).nodes) == 0 {
            std::ptr::null_mut::<AllocationProfileNode>()
        } else {
            deque::<AllocationProfileNode>::front::<5>(&raw mut (*this).nodes)
        }
    }

    #[inline]
    pub unsafe fn get_samples(
        this: *mut Self,
    ) -> *const vector<AllocationProfileSample, allocator<AllocationProfileSample>> {
        &raw const (*this).samples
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
        type_info: std::ptr::null(),
        slots: AllocationProfileVtable {
            get_root_node: AllocationProfile::get_root_node,
            get_samples: AllocationProfile::get_samples,
            destroy: AllocationProfile::destroy,
            delete: |p0| unsafe {
                AllocationProfile::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfiler {
    pub isolate: *mut Isolate,
    pub heap: *mut Heap,
    pub last_sample_id: usize,
    pub last_node_id: u32,
    pub allocation_observer: SamplingHeapProfilerObserver,
    pub names: *mut StringsStorage,
    pub profile_root: AllocationNode,
    pub samples: UnorderedMapSamplingHeapProfilerSample,
    pub stack_depth: i32,
    pub interval: atomic<usize, AtomicBaseTrue<usize>>,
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
    pub parent: *mut AllocationNode,
    pub script_id: i32,
    pub script_position: i32,
    pub name: *const i8,
    pub id: u32,
    pub pinned: bool,
}

impl AllocationNode {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        parent: *mut Self,
        name: *const i8,
        script_id: i32,
        start_position: i32,
        id: u32,
    ) {
        MapU32UsizePair::construct(&raw mut (*this).allocations);
        MapAllocationNode::construct(&raw mut (*this).children);
        (*this).parent = parent;
        (*this).script_id = script_id;
        (*this).script_position = start_position;
        (*this).name = name;
        (*this).id = id;
        (*this).pinned = false;
    }

    #[inline]
    pub unsafe fn find_child_node(this: *mut Self, id: usize) -> *mut Self {
        let it = MapAllocationNode::find_mut_4(&raw mut (*this).children, &raw const id);
        if ne::<
            usize,
            unique_ptr<Self, default_delete<Self>>,
            __tree_node<ValueTypeAllocationNode, PairUsizeConstAllocationNode>,
        >(it, MapAllocationNode::end_mut(&raw mut (*this).children))
        {
            (*MapIteratorAllocationNode::arrow(&raw const it)).second.get()
        } else {
            std::ptr::null_mut::<Self>()
        }
    }

    #[inline]
    pub unsafe fn add_child_node(
        this: *mut Self,
        mut id: usize,
        mut node: unique_ptr<Self, default_delete<Self>>,
    ) -> *mut Self {
        let _node = rt::guard(&raw mut node);
        (*MapIteratorAllocationNode::arrow(
            &MapAllocationNode::emplace::<
                *mut usize,
                *mut unique_ptr<Self, default_delete<Self>>,
                __tree_node<ValueTypeAllocationNode, PairUsizeConstAllocationNode>,
                *mut usize,
                unique_ptr<Self, default_delete<Self>>,
                (),
            >(&raw mut (*this).children, &raw mut id, &raw mut node)
            .first,
        ))
        .second
        .get()
    }

    #[inline]
    pub unsafe fn function_id(script_id: i32, start_position: i32, name: *const i8) -> usize {
        // script_id == NO_SCRIPT_ID case:
        //   Use function name pointer as an id. Names derived from VM state
        //   must not collide with the builtin names. The least significant bit
        //   of the id is set to 1.
        if script_id == UnboundScript::NO_SCRIPT_ID {
            return name as usize | 1;
        }
        // script_id != NO_SCRIPT_ID case:
        //   Use script_id, start_position pair to uniquelly identify the node.
        //   The least significant bit of the id is set to 0.
        ((script_id as usize) << 32).wrapping_add((start_position << 1) as usize)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfilerSample {
    pub size: usize,
    pub owner: *mut AllocationNode,
    pub global: Global<Value>,
    pub profiler: *mut SamplingHeapProfiler,
    pub sample_id: usize,
    pub sample_interval: usize,
    pub context: *mut rt::c_void,
}

impl SamplingHeapProfilerSample {
    #[inline]
    pub unsafe fn new(
        size_: usize,
        owner_: *mut AllocationNode,
        local_: Local<Value>,
        profiler_: *mut SamplingHeapProfiler,
        sample_id_: usize,
        sample_interval_: usize,
        context_: *mut rt::c_void,
    ) -> Self {
        Self {
            size: size_,
            owner: owner_,
            global: Global::<Value>::with_isolate((*profiler_).isolate as *mut v8_isolate::Isolate, local_),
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
    pub profiler: *mut SamplingHeapProfiler,
    pub heap: *mut Heap,
    pub random: *mut RandomNumberGenerator,
}

impl SamplingHeapProfilerObserver {
    #[inline]
    pub unsafe fn new(
        heap: *mut Heap,
        step_size: isize,
        profiler: *mut SamplingHeapProfiler,
        random: *mut RandomNumberGenerator,
    ) -> Self {
        let mut this = Self { base: AllocationObserver::new(step_size), profiler, heap, random };
        this.base.vptr = rt::table!(SAMPLING_HEAP_PROFILER_OBSERVER_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn step(this: *mut Self, bytes_allocated: i32, soon_object: usize, size: usize) {
        if soon_object != 0 {
            // TODO(ofrobots): it would be better to sample the next object rather
            // than skipping this sample epoch if soon_object happens to be null.
            SamplingHeapProfiler::sample_object((*this).profiler, soon_object, size);
        }
    }

    #[inline]
    pub unsafe fn get_next_step_size(this: *mut Self) -> isize {
        Self::get_next_sample_interval(
            this,
            __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
                &raw const (*(*this).profiler).interval.base.base,
                MEMORY_ORDER_RELAXED,
            ),
        )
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
    pub unsafe fn destroy(this: *mut Self) {
        MapAllocationNode::destroy_8(&raw mut (*this).children);
        MapU32UsizePair::destroy_2::<allocator<TreeNodeU32UsizePair>>(&raw mut (*this).allocations);
    }
}

impl SamplingHeapProfilerSample {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Global::<Value>::destroy(&raw mut (*this).global); }
}

impl SamplingHeapProfiler {
    #[inline]
    pub unsafe fn names(this: *const Self) -> *mut StringsStorage { (*this).names }
}

impl SamplingHeapProfilerObserver {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AllocationObserver::destroy(this as *mut AllocationObserver); }
}

pub static SAMPLING_HEAP_PROFILER_OBSERVER_VTABLE: rt::Const<(rt::VTable<SamplingHeapProfilerObserverVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SamplingHeapProfilerObserverVtable {
            destroy: SamplingHeapProfilerObserver::destroy,
            delete: |p0| unsafe {
                SamplingHeapProfilerObserver::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            step: SamplingHeapProfilerObserver::step,
            get_next_step_size: SamplingHeapProfilerObserver::get_next_step_size,
        },
    },));

impl SamplingHeapProfiler {
    #[inline]
    pub unsafe fn next_node_id(this: *mut Self) -> u32 {
        (*this).last_node_id = (*this).last_node_id.wrapping_add(1);
        (*this).last_node_id
    }

    #[inline]
    pub unsafe fn next_sample_id(this: *mut Self) -> usize {
        (*this).last_sample_id = (*this).last_sample_id.wrapping_add(1);
        (*this).last_sample_id
    }
}

rt::forward!(AllocationNode as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);
rt::forward!(SamplingHeapProfilerSample as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl SamplingHeapProfilerObserver {
    /// We sample with a Poisson process, with constant average sampling interval.
    /// This follows the exponential probability distribution with parameter
    /// λ = 1/rate where rate is the average number of bytes between samples.
    ///
    /// Let u be a uniformly distributed random number between 0 and 1, then
    /// next_sample = (- ln u) / λ
    pub unsafe fn get_next_sample_interval(this: *mut Self, rate: usize) -> isize {
        if V8_FLAGS.sampling_heap_profiler_suppress_randomness.to_bool() {
            return rate as isize;
        }
        let u = RandomNumberGenerator::next_double((*this).random);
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
    pub unsafe fn scale_sample(
        this: *const Self,
        size: usize,
        count: u32,
        sample_interval: usize,
    ) -> AllocationProfileAllocation {
        let scale: f64 = 1.0 / (1.0 - exp(-(size as f64) / sample_interval as f64));
        // Round count instead of truncating.
        AllocationProfileAllocation { size, count: rt::f64_to_u32(count as f64 * scale + 0.5) }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn construct(
        this: *mut Self,
        heap: *mut Heap,
        names: *mut StringsStorage,
        rate: usize,
        stack_depth: i32,
        flags: SamplingFlags,
        sample_context_extractor: Option<unsafe fn(*mut v8_isolate::Isolate) -> *mut rt::c_void>,
    ) {
        (*this).isolate = Isolate::from_heap(heap);
        (*this).heap = heap;
        (*this).last_sample_id = 0;
        (*this).last_node_id = 0;
        (*this).allocation_observer = SamplingHeapProfilerObserver::new(
            (*this).heap,
            rate as isize,
            this,
            Isolate::random_number_generator((*this).isolate),
        );
        (*this).names = names;
        AllocationNode::construct(
            &raw mut (*this).profile_root,
            std::ptr::null_mut::<AllocationNode>(),
            c"(root)".as_ptr(),
            UnboundScript::NO_SCRIPT_ID,
            0,
            Self::next_node_id(this),
        );
        (*this).samples = UnorderedMapSamplingHeapProfilerSample::new();
        (*this).stack_depth = stack_depth;
        (*this).interval = atomic::<usize, AtomicBaseTrue<usize>>::from_d(rate);
        (*this).flags = flags;
        (*this).sample_context_extractor = sample_context_extractor;
        let _cmp = cmp_gt_impl_lhs_usize(
            __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
                &raw const (*this).interval.base.base,
                MEMORY_ORDER_RELAXED,
            ),
            0,
        );
        rt::check!(_cmp, v8_fatal, c"interval_.load(std::memory_order_relaxed) > 0u");
        Heap::add_allocation_observers_to_all_spaces(
            (*this).heap,
            &raw mut (*this).allocation_observer as *mut AllocationObserver,
            &raw mut (*this).allocation_observer as *mut AllocationObserver,
        );
    }

    pub unsafe fn destroy(this: *mut Self) {
        Heap::remove_allocation_observers_from_all_spaces(
            (*this).heap,
            &raw mut (*this).allocation_observer as *mut AllocationObserver,
            &raw mut (*this).allocation_observer as *mut AllocationObserver,
        );
        UnorderedMapSamplingHeapProfilerSample::destroy_4(&raw mut (*this).samples);
        AllocationNode::destroy(&raw mut (*this).profile_root);
        SamplingHeapProfilerObserver::destroy(&raw mut (*this).allocation_observer);
    }
}

rt::forward!(SamplingHeapProfiler as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl SamplingHeapProfiler {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn sample_object(this: *mut Self, soon_object: usize, size: usize) {
        // Check if the area is iterable by confirming that it starts with a map.
        let _scope = rt::scoped(HandleScope::new((*this).isolate));
        let heap_object = HeapObject::from_address(soon_object);
        let obj =
            Handle::<Object>::with_object_object(TaggedObject::from_tagged_impl(heap_object.base), (*this).isolate);
        // Since soon_object can be in code space or trusted space we can't use
        // v8::Utils::ToLocal.
        let loc = Local::<Value>::from_slot(obj.base.location());
        // Record the current sampling interval so that this sample is scaled
        // with the exact weight in effect at draw time.
        let interval_at_sample = __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
            &raw const (*this).interval.base.base,
            MEMORY_ORDER_RELAXED,
        );
        let mut context: *mut rt::c_void = std::ptr::null_mut::<rt::c_void>();
        if (*this).sample_context_extractor.is_some() {
            context = rt::known((*this).sample_context_extractor)((*this).isolate as *mut v8_isolate::Isolate);
        }
        let node = Self::add_stack(this);
        let mut t = pair::<usize, usize>::with_u1(size, interval_at_sample);
        let p = MapU32UsizePair::index(&raw mut (*node).allocations, &raw mut t);
        *p = (*p).wrapping_add(1);
        rt::scoped!(unique_ptr<SamplingHeapProfilerSample, default_delete<SamplingHeapProfilerSample>>, sample = make_unique::<SamplingHeapProfilerSample, unique_ptr<SamplingHeapProfilerSample, default_delete<SamplingHeapProfilerSample>>>(SamplingHeapProfilerSample::new(size, node, loc, this, Self::next_sample_id(this), interval_at_sample, context)));
        PersistentBase::<Value>::set_weak_with_parameter::<SamplingHeapProfilerSample>(
            &raw mut (*sample.arrow()).global.base,
            sample.get(),
            Some(Self::on_weak_callback),
            WeakCallbackType::Parameter,
        );
        UnorderedMapSamplingHeapProfilerSample::emplace::<
            *mut *mut SamplingHeapProfilerSample,
            *mut unique_ptr<SamplingHeapProfilerSample, default_delete<SamplingHeapProfilerSample>>,
            *mut SamplingHeapProfilerSample,
            unique_ptr<SamplingHeapProfilerSample, default_delete<SamplingHeapProfilerSample>>,
            *mut *mut SamplingHeapProfilerSample,
            *mut unique_ptr<SamplingHeapProfilerSample, default_delete<SamplingHeapProfilerSample>>,
        >(&raw mut (*this).samples, &mut sample.get(), &raw mut sample);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn on_weak_callback(data: *const WeakCallbackInfo<SamplingHeapProfilerSample>) {
        let sample = <WeakCallbackInfo<SamplingHeapProfilerSample>>::get_parameter(data);
        let heap = Isolate::heap_mut(<WeakCallbackInfo<SamplingHeapProfilerSample>>::get_isolate(data) as *mut Isolate);
        let is_minor_gc = Heap::is_young_generation_collector(Heap::current_or_last_garbage_collector(heap));
        let should_keep_sample = if is_minor_gc {
            ((*(*sample).profiler).flags & HeapProfiler::SAMPLING_INCLUDE_OBJECTS_COLLECTED_BY_MINOR_GC) as i32
        } else {
            ((*(*sample).profiler).flags & HeapProfiler::SAMPLING_INCLUDE_OBJECTS_COLLECTED_BY_MAJOR_GC) as i32
        } != 0;
        if should_keep_sample {
            PersistentBase::<Value>::reset(&raw mut (*sample).global.base);
            return;
        }
        let mut node = (*sample).owner;
        let key = make_pair_2::<usize, usize>((*sample).size, (*sample).sample_interval);
        let p = MapU32UsizePair::index_copy_2(&raw mut (*node).allocations, &raw const key);
        *p = (*p).wrapping_sub(1);
        if *MapU32UsizePair::index_copy_2(&raw mut (*node).allocations, &raw const key) == 0 {
            MapU32UsizePair::erase_k::<allocator<TreeNodeU32UsizePair>>(&raw mut (*node).allocations, &raw const key);
            while MapU32UsizePair::empty(&raw const (*node).allocations)
                && MapAllocationNode::empty(&raw const (*node).children)
                && !(*node).parent.is_null()
                && !(*(*node).parent).pinned
            {
                let parent = (*node).parent;
                let id = AllocationNode::function_id((*node).script_id, (*node).script_position, (*node).name);
                MapAllocationNode::erase_k_2(&raw mut (*parent).children, &raw const id);
                node = parent;
            }
        }
        UnorderedMapSamplingHeapProfilerSample::erase_k(&raw mut (*(*sample).profiler).samples, &raw const sample);
        // sample is deleted because its unique ptr was erased from samples.
    }

    pub unsafe fn find_or_add_child_node(
        this: *mut Self,
        parent: *mut AllocationNode,
        name: *const i8,
        script_id: i32,
        start_position: i32,
    ) -> *mut AllocationNode {
        let id = AllocationNode::function_id(script_id, start_position, name);
        let child = AllocationNode::find_child_node(parent, id);
        if !child.is_null() {
            // For script functions, the inferred debug name may change across bytecode
            // flushing and SFI reclamation, or synthetic functions (e.g. default class
            // constructors at offset 0) may share (script_id, start_position) with the
            // top-level script. Only NO_SCRIPT_ID nodes are keyed by name pointer.
            return child;
        }
        rt::scoped!(unique_ptr<AllocationNode, default_delete<AllocationNode>>, new_child = make_unique_allocation_node(parent, name, script_id, start_position, Self::next_node_id(this)));
        AllocationNode::add_child_node(
            parent,
            id,
            unique_ptr::<AllocationNode, default_delete<AllocationNode>>::new_move(&raw mut new_child),
        )
    }

    pub unsafe fn add_stack(this: *mut Self) -> *mut AllocationNode {
        let mut node = &raw mut (*this).profile_root;
        rt::scoped!(VectorSharedFunctionInfoTagged, stack = VectorSharedFunctionInfoTagged::new());
        rt::local!(frame_it = JavaScriptStackFrameIterator::construct((*this).isolate));
        let mut frames_captured: i32 = 0;
        let mut found_arguments_marker_frames = false;
        while !JavaScriptStackFrameIterator::done(frame_it) && frames_captured < (*this).stack_depth {
            let frame = JavaScriptStackFrameIterator::frame(frame_it);
            // If we are materializing objects during deoptimization, inlined
            // closures may not yet be materialized, and this includes the
            // closure on the stack. Skip over any such frames (they'll be
            // in the top frames of the stack). The allocations made in this
            // sensitive moment belong to the formerly optimized frame anyway.
            if is_js_function(JavaScriptFrame::unchecked_function(frame)) {
                let shared = JSFunction::shared(JavaScriptFrame::function(frame).arrow());
                VectorSharedFunctionInfoTagged::push_back_copy(&raw mut stack, shared);
                frames_captured += 1;
            } else {
                found_arguments_marker_frames = true;
            }
            JavaScriptStackFrameIterator::advance(frame_it);
        }
        if frames_captured == 0 {
            let name: *const i8 = match Isolate::current_vm_state((*this).isolate) {
                StateTag::GC => c"(GC)".as_ptr(),
                StateTag::PARSER => c"(PARSER)".as_ptr(),
                StateTag::COMPILER => c"(COMPILER)".as_ptr(),
                StateTag::BYTECODE_COMPILER => c"(BYTECODE_COMPILER)".as_ptr(),
                StateTag::OTHER => c"(V8 API)".as_ptr(),
                StateTag::EXTERNAL => c"(EXTERNAL)".as_ptr(),
                StateTag::LOGGING => c"(LOGGING)".as_ptr(),
                StateTag::IDLE_EXTERNAL => c"(IDLE_EXTERNAL)".as_ptr(),
                StateTag::IDLE => c"(IDLE)".as_ptr(),
                StateTag::ATOMICS_WAIT | StateTag::JS => c"(JS)".as_ptr(),
            };
            return Self::find_or_add_child_node(this, node, name, UnboundScript::NO_SCRIPT_ID, 0);
        }
        // We need to process the stack in reverse order as the top of the stack is
        // the first element in the list.
        let range = reversed::<
            *mut VectorSharedFunctionInfoTagged,
            reverse_iterator<__wrap_iter<*mut Tagged<SharedFunctionInfo>>>,
            VectorSharedFunctionInfoTagged,
        >(&raw mut stack);
        let mut begin = range.begin();
        let end = range.end();
        while ne_wrap_iter::<*mut Tagged<SharedFunctionInfo>>(begin, end) {
            let shared = *begin.deref();
            let name = StringsStorage::get_copy(
                Self::names(this),
                rt::scoped(SharedFunctionInfo::debug_name_c_str(shared.arrow())).0.get(),
            );
            let mut script_id = UnboundScript::NO_SCRIPT_ID;
            if is_script_heap_object(SharedFunctionInfo::script(shared.arrow())) {
                let script = cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
                    shared.arrow(),
                ));
                script_id = Script::id(script.arrow());
            }
            node = Self::find_or_add_child_node(
                this,
                node,
                name,
                script_id,
                SharedFunctionInfo::start_position(shared.arrow()),
            );
            reverse_iterator::<__wrap_iter<*mut Tagged<SharedFunctionInfo>>>::inc_2(&raw mut begin);
        }
        if found_arguments_marker_frames {
            node = Self::find_or_add_child_node(this, node, c"(deopt)".as_ptr(), UnboundScript::NO_SCRIPT_ID, 0);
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
        this: *mut Self,
        profile: *mut AllocationProfile,
        node: *mut AllocationNode,
        scripts: *const MapScript,
    ) -> *mut AllocationProfileNode {
        // By pinning the node we make sure its children won't get disposed if
        // a GC kicks in during the tree retrieval.
        (*node).pinned = true;
        let mut script_name = to_api_handle::<String>(DirectHandle::<Object>::from_handle_internalized_string(
            FactoryBase::<Factory>::empty_string(Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>),
        ));
        let mut line = v8_profiler::AllocationProfile::NO_LINE_NUMBER_INFO;
        let mut column = v8_profiler::AllocationProfile::NO_COLUMN_NUMBER_INFO;
        rt::scoped!(vector<AllocationProfileAllocation, allocator<AllocationProfileAllocation>>, allocations = vector::<AllocationProfileAllocation, allocator<AllocationProfileAllocation>>::new());
        vector::<AllocationProfileAllocation, allocator<AllocationProfileAllocation>>::reserve(
            &raw mut allocations,
            MapU32UsizePair::size(&raw const (*node).allocations),
        );
        if (*node).script_id != UnboundScript::NO_SCRIPT_ID {
            let script_iterator = MapScript::find(scripts, &raw const (*node).script_id);
            if ne_tree_const_iterator::<i32, Handle<Script>, TreeNodeScript>(script_iterator, MapScript::end(scripts)) {
                let script = DirectHandle::<Script>::from_handle(
                    (*__map_const_iterator::<TreeConstIteratorI32ValueTypeScript>::arrow(&raw const script_iterator))
                        .second,
                );
                if is_string(Script::name(script.arrow().arrow().arrow())) {
                    script_name = to_api_handle::<String>(DirectHandle::<Object>::from_direct_handle(
                        Factory::internalize_string_direct_handle_string(
                            Isolate::factory((*this).isolate),
                            direct_handle_tagged::<Tagged<string::String>, string::String>(
                                cast::<TaggedObject, Tagged<string::String>, string::String, Object>(Script::name(
                                    script.arrow().arrow().arrow(),
                                )),
                                (*this).isolate,
                            ),
                        ),
                    ));
                } else if is_symbol(Script::name(script.arrow().arrow().arrow())) {
                    let symbol = cast::<TaggedObject, Tagged<Symbol>, Symbol, Object>(Script::name(
                        script.arrow().arrow().arrow(),
                    ));
                    script_name = to_api_handle::<String>(DirectHandle::<Object>::from_handle_string(
                        Factory::internalize_utf8_string(
                            Isolate::factory((*this).isolate),
                            string_view::from_s(StringsStorage::get_name(
                                (*this).names,
                                <Tagged<Name>>::from_tagged::<Symbol>(symbol),
                            )),
                        ),
                    ));
                }
                let mut pos_info = ScriptPositionInfo::new();
                Script::get_position_info_script(
                    script,
                    (*node).script_position,
                    &raw mut pos_info,
                    OffsetFlag::WithOffset,
                );
                line = pos_info.line.wrapping_add(1);
                column = pos_info.column.wrapping_add(1);
            }
        }
        // Entries are keyed by (size, interval). Scale each with its own interval,
        // then merge by size for the public per-size Allocation output.
        rt::object!(per_size = MapU32UsizeAllocator::construct());
        let mut begin = MapU32UsizePair::begin_mut(&raw mut (*node).allocations);
        let end = MapU32UsizePair::end_mut(&raw mut (*node).allocations);
        while ne::<pair<usize, usize>, u32, TreeNodeU32UsizePair>(begin, end) {
            let parts =
                __map_iterator::<TreeIteratorU32>::deref(&raw const begin) as *const pair<pair<usize, usize>, u32>;
            let key = &raw const (*parts).first;
            let count = &raw const (*parts).second;
            let parts_2 = key;
            let size = &raw const (*parts_2).first;
            let interval = &raw const (*parts_2).second;
            let v = Self::scale_sample(this, *size, *count, *interval).count;
            let p = MapU32UsizeAllocator::index_copy_2(per_size, size);
            *p = (*p).wrapping_add(v);
            __map_iterator::<TreeIteratorU32>::inc(&raw mut begin);
        }
        let mut begin_2 = MapU32UsizeAllocator::begin_mut(per_size);
        let end_2 = MapU32UsizeAllocator::end_mut(per_size);
        while ne::<usize, u32, TreeNodeU32UsizeValueType>(begin_2, end_2) {
            let parts = MapIteratorU32Usize::deref(&raw const begin_2) as *const pair<usize, u32>;
            let size = &raw const (*parts).first;
            let count = &raw const (*parts).second;
            vector::<AllocationProfileAllocation, allocator<AllocationProfileAllocation>>::push_back_move(
                &raw mut allocations,
                AllocationProfileAllocation { size: *size, count: *count },
            );
            MapIteratorU32Usize::inc(&raw mut begin_2);
        }
        deque::<AllocationProfileNode>::push_back::<5>(
            &raw mut (*profile).nodes,
            &mut rt::scoped(AllocationProfileNode {
                name: to_api_handle::<String>(DirectHandle::<Object>::from_handle_string(
                    Factory::internalize_utf8_string(
                        Isolate::factory((*this).isolate),
                        string_view::from_s((*node).name),
                    ),
                )),
                script_name,
                script_id: (*node).script_id,
                start_position: (*node).script_position,
                line_number: line,
                column_number: column,
                node_id: (*node).id,
                children: vector::<*mut AllocationProfileNode, allocator<*mut AllocationProfileNode>>::new(),
                allocations: vector::<AllocationProfileAllocation, allocator<AllocationProfileAllocation>>::new_copy(
                    &raw const allocations,
                ),
            })
            .0,
        );
        let current = deque::<AllocationProfileNode>::back_mut::<5>(&raw mut (*profile).nodes);
        // The |children| map may have nodes inserted into it during translation
        // because the translation may allocate strings on the JS heap that have
        // the potential to be sampled. That's ok since map iterators are not
        // invalidated upon std::map insertion.
        let mut begin_3 = MapAllocationNode::begin_mut(&raw mut (*node).children);
        let end_3 = MapAllocationNode::end_mut(&raw mut (*node).children);
        while ne::<
            usize,
            unique_ptr<AllocationNode, default_delete<AllocationNode>>,
            __tree_node<ValueTypeAllocationNode, PairUsizeConstAllocationNode>,
        >(begin_3, end_3)
        {
            let it = MapIteratorAllocationNode::deref(&raw const begin_3) as *const PairUsizeConstAllocationNode;
            vector::<*mut AllocationProfileNode, allocator<*mut AllocationProfileNode>>::push_back_move(
                &raw mut (*current).children,
                Self::translate_allocation_node(this, profile, (*it).second.get(), scripts),
            );
            MapIteratorAllocationNode::inc(&raw mut begin_3);
        }
        (*node).pinned = false;
        current
    }

    pub unsafe fn get_allocation_profile(this: *mut Self) -> *mut v8_profiler::AllocationProfile {
        if ((*this).flags & HeapProfiler::SAMPLING_FORCE_GC) as i32 != 0 {
            Heap::collect_all_garbage(
                Isolate::heap_mut((*this).isolate),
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
            rt::local!(iterator = ScriptIterator::construct((*this).isolate));
            let mut script = ScriptIterator::next(iterator);
            while !script.base.is_null() {
                *MapScript::index(scripts, &mut Script::id(script.arrow())) =
                    handle::<Tagged<Script>, Script>(script, (*this).isolate);
                script = ScriptIterator::next(iterator);
            }
        }
        let profile = rt::new_at(
            rt::operator_new(size_of::<AllocationProfile>()) as *mut AllocationProfile,
            AllocationProfile::new(),
        );
        Self::translate_allocation_node(this, profile, &raw mut (*this).profile_root, scripts);
        {
            rt::temp!(t, vector<AllocationProfileSample, allocator<AllocationProfileSample>>);
            Self::build_samples(t.p(), this);
            vector::<AllocationProfileSample, allocator<AllocationProfileSample>>::assign_x(
                &raw mut (*profile).samples,
                t.live(),
            );
        }
        profile as *mut v8_profiler::AllocationProfile
    }

    pub unsafe fn build_samples(
        ret: *mut vector<AllocationProfileSample, allocator<AllocationProfileSample>>,
        this: *const Self,
    ) {
        *ret = vector::<AllocationProfileSample, allocator<AllocationProfileSample>>::new();
        let _samples = rt::guard(ret);
        vector::<AllocationProfileSample, allocator<AllocationProfileSample>>::reserve(
            ret,
            UnorderedMapSamplingHeapProfilerSample::size(&raw const (*this).samples),
        );
        let mut begin = UnorderedMapSamplingHeapProfilerSample::begin(&raw const (*this).samples);
        let end = UnorderedMapSamplingHeapProfilerSample::end(&raw const (*this).samples);
        while !eq_hash_const_iterator::<
            *mut SamplingHeapProfilerSample,
            unique_ptr<SamplingHeapProfilerSample, default_delete<SamplingHeapProfilerSample>>,
        >(begin, end)
        {
            let it = begin.deref();
            let sample = (*it).second.get() as *const SamplingHeapProfilerSample;
            let is_live = !(*sample).global.base.base.is_empty();
            vector::<AllocationProfileSample, allocator<AllocationProfileSample>>::emplace_back_move(
                ret,
                &mut AllocationProfileSample {
                    node_id: (*(*sample).owner).id,
                    size: (*sample).size,
                    count: Self::scale_sample(this, (*sample).size, 1, (*sample).sample_interval).count,
                    sample_id: (*sample).sample_id,
                    is_live,
                    sample_interval: (*sample).sample_interval,
                    context: (*sample).context,
                },
            );
            __hash_map_const_iterator::<
                __hash_const_iterator<
                    *mut __hash_node<HashValueTypeSamplingHeapProfilerSample, PairSamplingHeapProfilerSampleConst>,
                >,
            >::inc(&raw mut begin);
        }
        core::mem::forget(_samples);
    }

    pub unsafe fn get_samples(
        ret: *mut vector<AllocationProfileSample, allocator<AllocationProfileSample>>,
        this: *mut Self,
    ) {
        if ((*this).flags & HeapProfiler::SAMPLING_FORCE_GC) as i32 != 0 {
            Heap::collect_all_garbage(
                Isolate::heap_mut((*this).isolate),
                GCFlags::from_flag_gc_flag(GCFlag::NoFlags),
                GarbageCollectionReason::SamplingProfiler,
                NO_GC_CALLBACK_FLAGS,
                PerformHeapLimitCheck::new(true),
            );
        }
        Self::build_samples(ret, this);
    }

    pub unsafe fn set_sampling_interval(this: *mut Self, sample_interval: usize) {
        let _cmp = cmp_gt_impl_lhs_usize(sample_interval, 0);
        rt::check!(_cmp, v8_fatal, c"sample_interval > 0u");
        __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::store(
            &raw mut (*this).interval.base.base,
            sample_interval,
            MEMORY_ORDER_RELAXED,
        );
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/profiler/sampling_heap_profiler.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
