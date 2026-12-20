// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/sampling-heap-profiler.cc, src/profiler/sampling-heap-profiler.h
// What libv8.so has in another form than src/profiler/sampling_heap_profiler.rs, or alone.

use super::*;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationProfileVtable {
    pub get_root_node: unsafe extern "C" fn(*mut AllocationProfile) -> *mut AllocationProfileNode,
    pub get_samples: unsafe extern "C" fn(
        *mut AllocationProfile,
    )
        -> *const vector<AllocationProfileSample, allocator<AllocationProfileSample>>,
    pub destroy: unsafe extern "C" fn(*mut AllocationProfile),
    pub delete: unsafe extern "C" fn(*mut AllocationProfile),
}

unsafe extern "C" fn allocation_profile_vtable_get_root_node(p0: *mut AllocationProfile) -> *mut AllocationProfileNode {
    AllocationProfile::get_root_node(p0)
}

unsafe extern "C" fn allocation_profile_vtable_get_samples(
    p0: *mut AllocationProfile,
) -> *const vector<AllocationProfileSample, allocator<AllocationProfileSample>> {
    AllocationProfile::get_samples(p0)
}

unsafe extern "C" fn allocation_profile_vtable_destroy(p0: *mut AllocationProfile) { AllocationProfile::destroy(p0) }

unsafe extern "C" fn allocation_profile_vtable_delete(p0: *mut AllocationProfile) {
    AllocationProfile::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

pub static ALLOCATION_PROFILE_VTABLE: rt::Const<(rt::VTable<AllocationProfileVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AllocationProfileVtable {
            get_root_node: allocation_profile_vtable_get_root_node,
            get_samples: allocation_profile_vtable_get_samples,
            destroy: allocation_profile_vtable_destroy,
            delete: allocation_profile_vtable_delete,
        },
    },));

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
    pub sample_context_extractor: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate) -> *mut rt::c_void>,
}

impl SamplingHeapProfiler {
    pub unsafe fn construct(
        this: *mut Self,
        heap: *mut Heap,
        names: *mut StringsStorage,
        rate: usize,
        stack_depth: i32,
        flags: SamplingFlags,
        sample_context_extractor: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate) -> *mut rt::c_void>,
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
}

impl SamplingHeapProfiler {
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
        PersistentBase::<Value>::set_weak_with_parameter_sampling_heap_profiler_sample(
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

    pub unsafe fn on_weak_callback(data: *const WeakCallbackInfo<SamplingHeapProfilerSample>) {
        let sample = WeakCallbackInfo::<SamplingHeapProfilerSample>::get_parameter(data);
        let heap = Isolate::heap_mut(WeakCallbackInfo::<SamplingHeapProfilerSample>::get_isolate(data) as *mut Isolate);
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
}
