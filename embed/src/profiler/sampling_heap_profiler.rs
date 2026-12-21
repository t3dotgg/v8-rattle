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
    let p_ = (*p0).get_root_node();
    p_.raw()
}

unsafe extern "C" fn allocation_profile_vtable_get_samples(
    p0: *mut AllocationProfile,
) -> *const vector<AllocationProfileSample, allocator<AllocationProfileSample>> {
    let p_ = (*p0).get_samples();
    p_.raw()
}

unsafe extern "C" fn allocation_profile_vtable_destroy(p0: *mut AllocationProfile) { (*p0).destroy() }

unsafe extern "C" fn allocation_profile_vtable_delete(p0: *mut AllocationProfile) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

pub static ALLOCATION_PROFILE_VTABLE: rt::Const<(rt::VTable<AllocationProfileVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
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
    pub sample_context_extractor: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate) -> *mut rt::c_void>,
}

impl SamplingHeapProfiler {
    pub unsafe fn construct(
        &self,
        heap: Ptr<Heap>,
        names: Ptr<StringsStorage>,
        rate: usize,
        stack_depth: i32,
        flags: SamplingFlags,
        sample_context_extractor: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate) -> *mut rt::c_void>,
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

    pub unsafe fn sample_object(&self, soon_object: usize, size: usize) {
        // Check if the area is iterable by confirming that it starts with a map.
        let _scope = rt::scoped(HandleScope::new(self.isolate));
        let heap_object = HeapObject::from_address(soon_object);
        let obj = Handle::<Object>::with_object_object(TaggedObject::from_tagged_impl(heap_object.base), self.isolate);
        // Since soon_object can be in code space or trusted space we can't use
        // v8::Utils::ToLocal.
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
        sample.global.set_weak_with_parameter_sampling_heap_profiler_sample(
            sample.get(),
            Some(Self::on_weak_callback_plain),
            WeakCallbackType::Parameter,
        );
        self.samples.emplace_unique_ptr::<SamplingHeapProfilerSample>(Ptr::to(&mut sample.get()), sample.p());
    }
}
