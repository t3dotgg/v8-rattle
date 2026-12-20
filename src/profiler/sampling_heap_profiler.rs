// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/sampling-heap-profiler.cc, src/profiler/sampling-heap-profiler.h

use crate::imports::exp;
use crate::include::v8_callbacks::kNoGCCallbackFlags;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_primitive::String_;
use crate::include::v8_profiler::{
    AllocationProfile_Allocation, AllocationProfile_Node, AllocationProfile_Sample, HeapProfiler,
    HeapProfiler_SamplingFlags,
};
use crate::include::v8_script::UnboundScript;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_unwinder::{
    ATOMICS_WAIT, BYTECODE_COMPILER, COMPILER, EXTERNAL, GC, IDLE, IDLE_EXTERNAL, JS, LOGGING, OTHER, PARSER,
};
use crate::include::v8_value::Value;
use crate::include::v8_weak_callback_info::{WeakCallbackInfo, weak_callback_type};
use crate::lib::__atomic::atomic::{__Cr___atomic_base_b8bb1, __Cr_atomic_d82f7, __atomic_base_usize_0};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__hash_table::{__hash_const_iterator, __hash_node_0605};
use crate::lib::__iterator::reverse_iterator::{__Cr_op_ne_T_T_222_5f9c1, reverse_iterator};
use crate::lib::__iterator::wrap_iter::__wrap_iter_Tagged_SharedFunctionInfo_ptr;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_AllocationNode, unique_ptr_Sample};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{
    __Cr___tree_node_c55ed, __tree_const_iterator_c797, __tree_iterator_5a2f, __tree_iterator_a2d6,
    __tree_iterator_e9f8, __tree_node_43a7, __tree_node___value_type_usize_u32_void_ptr,
};
use crate::lib::__utility::pair::{
    __Cr_get_T_604_94f2d, __Cr_get_T_604_b0417, __Cr_make_pair_T_T_525_a8df9, pair, pair_const_i32_Handle_Script,
    pair_const_pair_usize_usize_u32,
};
use crate::lib::__vector::vector::{
    __Cr_vector_Allocation_53012, __Cr_vector_Node_ptr_71f02, vector_Sample, vector_Tagged_SharedFunctionInfo,
};
use crate::lib::deque::__Cr_deque_04573;
use crate::lib::map::{
    __Cr_op_ne_T_T_02a41, __Cr_op_ne_T_T_c0603, __map_const_iterator, __map_iterator, map_i32_Handle_Script,
    map_pair_usize_usize_u32, map_usize_u32, map_usize_unique_ptr_AllocationNode,
};
use crate::lib::string_view::basic_string_view;
use crate::lib::unordered_map::{
    __Cr_op_eq_T_T_7a4cb, __hash_map_const_iterator, unordered_map_Sample_ptr_unique_ptr_Sample,
};
use crate::opaque::{PerformHeapLimitCheckTag, __value_type_i32_Handle_Script, __value_type_pair_usize_usize_u32};
use crate::src::api::api::ToApiHandle;
use crate::src::base::flags::Flags;
use crate::src::base::ieee754::log;
use crate::src::base::iterator::base_Reversed_T_104_3096f;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::common::globals::{garbage_collection_reason, kTaggedSize};
use crate::src::copies::base::logging::CmpGTImpl_usize_u32;
use crate::src::copies::lib::__memory::unique_ptr::make_unique_AllocationNode_0;
use crate::src::execution::frames::{JavaScriptFrame, JavaScriptStackFrameIterator};
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle, Handle, HandleScope, internal_direct_handle_T_Isolate_ptr_140_6c2a3,
    internal_handle_T_Isolate_ptr_72_3c72b,
};
use crate::src::heap::allocation_observer::AllocationObserver;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::{Heap, gc_flag};
use crate::src::objects::casting::{
    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15, internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::heap_object::{HeapObject, IsJSFunction, IsScript_Tagged_HeapObject, IsString, IsSymbol};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::objects::Object;
use crate::src::objects::script::{Script, Script_Iterator_, Script_PositionInfo, script_offset_flag};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::InternalizedString;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::profiler::strings_storage::StringsStorage;

impl SamplingHeapProfiler_Observer {
    /// We sample with a Poisson process, with constant average sampling interval.
    /// This follows the exponential probability distribution with parameter
    /// λ = 1/rate where rate is the average number of bytes between samples.
    ///
    /// Let u be a uniformly distributed random number between 0 and 1, then
    /// next_sample = (- ln u) / λ
    pub unsafe fn GetNextSampleInterval(this: *mut Self, rate: usize) -> isize {
        if (*v8_flags.p()).sampling_heap_profiler_suppress_randomness.to_bool() {
            return rate as isize;
        }
        let u = RandomNumberGenerator::NextDouble((*this).random_);
        let next = -log(u) * rate as f64;
        if next < kTaggedSize as f64 {
            kTaggedSize as isize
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
    pub unsafe fn ScaleSample(
        this: *const Self,
        size: usize,
        count: u32,
        sample_interval: usize,
    ) -> AllocationProfile_Allocation {
        let scale: f64 = 1.0 / (1.0 - exp(-(size as f64) / sample_interval as f64));
        // Round count instead of truncating.
        AllocationProfile_Allocation { size, count: rt::f64_to_u32(count as f64 * scale + 0.5) }
    }

    pub unsafe fn ctor(
        this: *mut Self,
        heap: *mut Heap,
        names: *mut StringsStorage,
        rate: usize,
        stack_depth: i32,
        flags: HeapProfiler_SamplingFlags,
        sample_context_extractor: Option<unsafe fn(*mut Isolate) -> *mut rt::c_void>,
    ) {
        (*this).isolate_ = crate::src::execution::isolate::Isolate::FromHeap(heap);
        (*this).heap_ = heap;
        (*this).last_sample_id_ = 0;
        (*this).last_node_id_ = 0;
        (*this).allocation_observer_ = SamplingHeapProfiler_Observer::new(
            (*this).heap_,
            rate as isize,
            this,
            crate::src::execution::isolate::Isolate::random_number_generator((*this).isolate_),
        );
        (*this).names_ = names;
        SamplingHeapProfiler_AllocationNode::ctor(
            &raw mut (*this).profile_root_,
            std::ptr::null_mut::<SamplingHeapProfiler_AllocationNode>(),
            c"(root)".as_ptr(),
            UnboundScript::kNoScriptId,
            0,
            Self::next_node_id(this),
        );
        (*this).samples_ = unordered_map_Sample_ptr_unique_ptr_Sample::new();
        (*this).stack_depth_ = stack_depth;
        (*this).interval_ = __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(rate);
        (*this).flags_ = flags;
        (*this).sample_context_extractor_ = sample_context_extractor;
        let _cmp = CmpGTImpl_usize_u32(
            __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).interval_.base.base,
                memory_order_relaxed,
            ),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"interval_.load(std::memory_order_relaxed) > 0u");
        Heap::AddAllocationObserversToAllSpaces(
            (*this).heap_,
            &raw mut (*this).allocation_observer_ as *mut AllocationObserver,
            &raw mut (*this).allocation_observer_ as *mut AllocationObserver,
        );
    }

    pub unsafe fn dtor(this: *mut Self) {
        Heap::RemoveAllocationObserversFromAllSpaces(
            (*this).heap_,
            &raw mut (*this).allocation_observer_ as *mut AllocationObserver,
            &raw mut (*this).allocation_observer_ as *mut AllocationObserver,
        );
        unordered_map_Sample_ptr_unique_ptr_Sample::__Cr_dtor_343bc(&raw mut (*this).samples_);
        SamplingHeapProfiler_AllocationNode::dtor(&raw mut (*this).profile_root_);
        SamplingHeapProfiler_Observer::dtor(&raw mut (*this).allocation_observer_);
    }

    pub unsafe fn SampleObject(this: *mut Self, soon_object: usize, size: usize) {
        // Check if the area is iterable by confirming that it starts with a map.
        let _scope = rt::scoped(HandleScope::new((*this).isolate_));
        let heap_object = HeapObject::FromAddress(soon_object);
        let obj = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(heap_object.base),
            (*this).isolate_,
        );
        // Since soon_object can be in code space or trusted space we can't use
        // v8::Utils::ToLocal.
        let loc = Local::<Value>::FromSlot(obj.base.location());
        // Record the current sampling interval so that this sample is scaled
        // with the exact weight in effect at draw time.
        let interval_at_sample = __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).interval_.base.base,
            memory_order_relaxed,
        );
        let mut context: *mut rt::c_void = std::ptr::null_mut::<rt::c_void>();
        if !(*this).sample_context_extractor_.is_none() {
            context = rt::known((*this).sample_context_extractor_)((*this).isolate_ as *mut Isolate);
        }
        let node = Self::AddStack(this);
        let mut t_2 = pair::<usize, usize>::__Cr_new_T_T_155_a811d(size, interval_at_sample);
        let p_1 = map_pair_usize_usize_u32::__Cr_op_index_pair_usize_usize_ref_39a35(
            &raw mut (*node).allocations_,
            &raw mut t_2,
        );
        *p_1 = (*p_1).wrapping_add(1);
        let mut sample = make_unique_T_712::<SamplingHeapProfiler_Sample>(SamplingHeapProfiler_Sample::new(
            size,
            node,
            loc,
            this,
            Self::next_sample_id(this),
            interval_at_sample,
            context,
        ));
        let _sample = rt::guard(&raw mut sample);
        PersistentBase::<Value>::SetWeak_T::<SamplingHeapProfiler_Sample>(
            &raw mut (*sample.op_arrow()).global.base,
            sample.get(),
            Some(Self::OnWeakCallback),
            weak_callback_type::kParameter,
        );
        unordered_map_Sample_ptr_unique_ptr_Sample::__Cr_emplace_T_T_1090_7eeb5::<SamplingHeapProfiler_Sample>(
            &raw mut (*this).samples_,
            &mut sample.get(),
            &raw mut sample,
        );
    }

    pub unsafe fn OnWeakCallback(
        data: *const WeakCallbackInfo<SamplingHeapProfiler_Sample, SamplingHeapProfiler_Sample>,
    ) {
        let sample = WeakCallbackInfo::<SamplingHeapProfiler_Sample, SamplingHeapProfiler_Sample>::GetParameter(data);
        let heap = crate::src::execution::isolate::Isolate::heap(WeakCallbackInfo::<
            SamplingHeapProfiler_Sample,
            SamplingHeapProfiler_Sample,
        >::GetIsolate(data)
            as *mut crate::src::execution::isolate::Isolate);
        let is_minor_gc = Heap::IsYoungGenerationCollector(Heap::current_or_last_garbage_collector(heap));
        let should_keep_sample = if is_minor_gc {
            ((*(*sample).profiler).flags_ & HeapProfiler::kSamplingIncludeObjectsCollectedByMinorGC) as i32
        } else {
            ((*(*sample).profiler).flags_ & HeapProfiler::kSamplingIncludeObjectsCollectedByMajorGC) as i32
        } != 0;
        if should_keep_sample {
            PersistentBase::<Value>::Reset(&raw mut (*sample).global.base);
            return;
        }
        let mut node = (*sample).owner;
        let key = __Cr_make_pair_T_T_525_a8df9::<usize, usize>((*sample).size, (*sample).sample_interval);
        let p_1 = map_pair_usize_usize_u32::__Cr_op_index_pair_usize_usize_ref_98668(
            &raw mut (*node).allocations_,
            &raw const key,
        );
        *p_1 = (*p_1).wrapping_sub(1);
        if *map_pair_usize_usize_u32::__Cr_op_index_pair_usize_usize_ref_98668(
            &raw mut (*node).allocations_,
            &raw const key,
        ) == 0
        {
            map_pair_usize_usize_u32::erase_pair_usize_usize_ref(&raw mut (*node).allocations_, &raw const key);
            while map_pair_usize_usize_u32::empty(&raw const (*node).allocations_)
                && map_usize_unique_ptr_AllocationNode::empty(&raw const (*node).children_)
                && !(*node).parent_.is_null()
                && !(*(*node).parent_).pinned_
            {
                let parent = (*node).parent_;
                let id = SamplingHeapProfiler_AllocationNode::function_id(
                    (*node).script_id_,
                    (*node).script_position_,
                    (*node).name_,
                );
                map_usize_unique_ptr_AllocationNode::__Cr_erase_usize_ref_35071(
                    &raw mut (*parent).children_,
                    &raw const id,
                );
                node = parent;
            }
        }
        unordered_map_Sample_ptr_unique_ptr_Sample::__Cr_erase_T_053dd(
            &raw mut (*(*sample).profiler).samples_,
            &raw const sample,
        );
        // sample is deleted because its unique ptr was erased from samples_.
    }

    pub unsafe fn FindOrAddChildNode(
        this: *mut Self,
        parent: *mut SamplingHeapProfiler_AllocationNode,
        name: *const i8,
        script_id: i32,
        start_position: i32,
    ) -> *mut SamplingHeapProfiler_AllocationNode {
        let id = SamplingHeapProfiler_AllocationNode::function_id(script_id, start_position, name);
        let child = SamplingHeapProfiler_AllocationNode::FindChildNode(parent, id);
        if !child.is_null() {
            // For script functions, the inferred debug name may change across bytecode
            // flushing and SFI reclamation, or synthetic functions (e.g. default class
            // constructors at offset 0) may share (script_id, start_position) with the
            // top-level script. Only kNoScriptId nodes are keyed by name pointer.
            return child;
        }
        let mut new_child =
            make_unique_AllocationNode_0(parent, name, script_id, start_position, Self::next_node_id(this));
        let _new_child = rt::guard(&raw mut new_child);
        SamplingHeapProfiler_AllocationNode::AddChildNode(
            parent,
            id,
            unique_ptr_AllocationNode::new(&raw mut new_child),
        )
    }

    pub unsafe fn AddStack(this: *mut Self) -> *mut SamplingHeapProfiler_AllocationNode {
        let mut node = &raw mut (*this).profile_root_;
        let mut stack = vector_Tagged_SharedFunctionInfo::new();
        let _stack = rt::guard(&raw mut stack);
        rt::local!(frame_it, JavaScriptStackFrameIterator);
        JavaScriptStackFrameIterator::ctor(frame_it, (*this).isolate_);
        let mut frames_captured: i32 = 0;
        let mut found_arguments_marker_frames = false;
        while !JavaScriptStackFrameIterator::done(frame_it) && frames_captured < (*this).stack_depth_ {
            let frame = JavaScriptStackFrameIterator::frame(frame_it);
            // If we are materializing objects during deoptimization, inlined
            // closures may not yet be materialized, and this includes the
            // closure on the stack. Skip over any such frames (they'll be
            // in the top frames of the stack). The allocations made in this
            // sensitive moment belong to the formerly optimized frame anyway.
            if IsJSFunction(JavaScriptFrame::unchecked_function(frame)) {
                let shared = JSFunction::shared(JavaScriptFrame::function(frame).op_arrow());
                vector_Tagged_SharedFunctionInfo::__Cr_push_back_T_7444b(&raw mut stack, shared);
                frames_captured = frames_captured.wrapping_add(1);
            } else {
                found_arguments_marker_frames = true;
            }
            JavaScriptStackFrameIterator::Advance(frame_it);
        }
        if frames_captured == 0 {
            let mut name: *const i8 = std::ptr::null::<i8>();
            match crate::src::execution::isolate::Isolate::current_vm_state((*this).isolate_) {
                GC => {
                    name = c"(GC)".as_ptr();
                }
                PARSER => {
                    name = c"(PARSER)".as_ptr();
                }
                COMPILER => {
                    name = c"(COMPILER)".as_ptr();
                }
                BYTECODE_COMPILER => {
                    name = c"(BYTECODE_COMPILER)".as_ptr();
                }
                OTHER => {
                    name = c"(V8 API)".as_ptr();
                }
                EXTERNAL => {
                    name = c"(EXTERNAL)".as_ptr();
                }
                LOGGING => {
                    name = c"(LOGGING)".as_ptr();
                }
                IDLE_EXTERNAL => {
                    name = c"(IDLE_EXTERNAL)".as_ptr();
                }
                IDLE => {
                    name = c"(IDLE)".as_ptr();
                }
                // Treat atomics wait as a normal JS event; we don't care about the
                // difference for allocations.
                ATOMICS_WAIT | JS => {
                    name = c"(JS)".as_ptr();
                }
                _ => {}
            }
            return Self::FindOrAddChildNode(this, node, name, UnboundScript::kNoScriptId, 0);
        }
        // We need to process the stack in reverse order as the top of the stack is
        // the first element in the list.
        let range_1 =
            base_Reversed_T_104_3096f::<internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>>(&raw mut stack);
        let mut begin_1 = range_1.base_begin_const_9c209();
        let end_1 = range_1.base_end_const_3780d();
        while __Cr_op_ne_T_T_222_5f9c1::<internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>>(begin_1, end_1) {
            let shared = *begin_1.__Cr_op_deref_const_390b9();
            let mut name = StringsStorage::GetCopy(
                Self::names(this),
                rt::scoped(SharedFunctionInfo::DebugNameCStr(shared.op_arrow())).0.get(),
            );
            let mut script_id = UnboundScript::kNoScriptId;
            if IsScript_Tagged_HeapObject(SharedFunctionInfo::script(shared.op_arrow())) {
                let script = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                    SharedFunctionInfo::script(shared.op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                );
                script_id = Script::id(script.op_arrow());
            }
            node = Self::FindOrAddChildNode(
                this,
                node,
                name,
                script_id,
                SharedFunctionInfo::StartPosition(shared.op_arrow()),
            );
            reverse_iterator::<__wrap_iter_Tagged_SharedFunctionInfo_ptr>::__Cr_op_inc_993af(&raw mut begin_1);
        }
        if found_arguments_marker_frames {
            node = Self::FindOrAddChildNode(this, node, c"(deopt)".as_ptr(), UnboundScript::kNoScriptId, 0);
        }
        node
    }

    // Methods that construct v8::AllocationProfile.

    /// Translates the provided AllocationNode *node* returning an equivalent
    /// AllocationProfile::Node. The newly created AllocationProfile::Node is added
    /// to the provided AllocationProfile *profile*. Line numbers, column numbers,
    /// and script names are resolved using *scripts* which maps all currently
    /// loaded scripts keyed by their script id.
    pub unsafe fn TranslateAllocationNode(
        this: *mut Self,
        profile: *mut AllocationProfile,
        node: *mut SamplingHeapProfiler_AllocationNode,
        scripts: *const map_i32_Handle_Script,
    ) -> *mut AllocationProfile_Node {
        // By pinning the node we make sure its children won't get disposed if
        // a GC kicks in during the tree retrieval.
        (*node).pinned_ = true;
        let mut script_name = ToApiHandle::<String_>(DirectHandle::<Object>::internal_new_T_674_84c5b::<
            InternalizedString,
        >(FactoryBase::<Factory>::internal_empty_string_2ea47(
            crate::src::execution::isolate::Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>,
        )));
        let mut line = crate::include::v8_profiler::AllocationProfile::kNoLineNumberInfo;
        let mut column = crate::include::v8_profiler::AllocationProfile::kNoColumnNumberInfo;
        let mut allocations = __Cr_vector_Allocation_53012::new();
        let _allocations = rt::guard(&raw mut allocations);
        __Cr_vector_Allocation_53012::__Cr_reserve_usize_4df19(
            &raw mut allocations,
            map_pair_usize_usize_u32::size(&raw const (*node).allocations_),
        );
        if (*node).script_id_ != UnboundScript::kNoScriptId {
            let script_iterator =
                map_i32_Handle_Script::__Cr_find_i32_ref_const_dff29(scripts, &raw const (*node).script_id_);
            if __Cr_op_ne_T_T_02a41::<
                i32,
                Handle<Script>,
                __Cr___tree_node_c55ed<__value_type_i32_Handle_Script, pair_const_i32_Handle_Script>,
            >(
                script_iterator,
                map_i32_Handle_Script::end_const::<
                    __Cr___tree_node_c55ed<__value_type_i32_Handle_Script, pair_const_i32_Handle_Script>,
                >(scripts),
            ) {
                let script = DirectHandle::<Script>::internal_new_T_674_f08ef(
                    (*__map_const_iterator::<__tree_const_iterator_c797>::__Cr_op_arrow_const_d574b(
                        &raw const script_iterator,
                    ))
                    .second,
                );
                if IsString(Script::name(script.op_arrow().internal_op_arrow_const_e867b().op_arrow())) {
                    script_name = ToApiHandle::<String_>(DirectHandle::<Object>::new_T_669::<
                        crate::src::objects::string::String_,
                    >(
                        Factory::InternalizeString_String__DirectHandle_String_(
                            crate::src::execution::isolate::Isolate::factory((*this).isolate_),
                            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<crate::src::objects::string::String_>(
                                internal_Cast_Tagged_Object_SourceLocation_520_19179::<
                                    crate::src::objects::string::String_,
                                >(
                                    Script::name(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                                    SourceLocation::CurrentIfDebug(),
                                ),
                                (*this).isolate_,
                            ),
                        ),
                    ));
                } else if IsSymbol(Script::name(script.op_arrow().internal_op_arrow_const_e867b().op_arrow())) {
                    let symbol = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Symbol>(
                        Script::name(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    );
                    script_name = ToApiHandle::<String_>(DirectHandle::<Object>::internal_new_T_674_84c5b::<
                        crate::src::objects::string::String_,
                    >(Factory::InternalizeUtf8String(
                        crate::src::execution::isolate::Isolate::factory((*this).isolate_),
                        basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
                            StringsStorage::GetName_Tagged_Name(
                                (*this).names_,
                                internal_Tagged_c3d49::<Name, Tagged_HeapObject>::internal_new_T_768_2b277::<Symbol>(
                                    symbol,
                                ),
                            ),
                        ),
                    )));
                }
                let mut pos_info = Script_PositionInfo::new();
                Script::GetPositionInfo_DirectHandle_Script(
                    script,
                    (*node).script_position_,
                    &raw mut pos_info,
                    script_offset_flag::kWithOffset,
                );
                line = pos_info.line.wrapping_add(1);
                column = pos_info.column.wrapping_add(1);
            }
        }
        // Entries are keyed by (size, interval). Scale each with its own interval,
        // then merge by size for the public per-size Allocation output.
        rt::local!(per_size, map_usize_u32);
        map_usize_u32::ctor(per_size);
        let _per_size = rt::guard(per_size);
        let mut begin_1 = map_pair_usize_usize_u32::begin::<
            __Cr___tree_node_c55ed<__value_type_pair_usize_usize_u32, pair_const_pair_usize_usize_u32>,
        >(&raw mut (*node).allocations_);
        let end_1 = map_pair_usize_usize_u32::end::<
            __Cr___tree_node_c55ed<__value_type_pair_usize_usize_u32, pair_const_pair_usize_usize_u32>,
        >(&raw mut (*node).allocations_);
        while __Cr_op_ne_T_T_c0603::<
            pair<usize, usize>,
            u32,
            __Cr___tree_node_c55ed<__value_type_pair_usize_usize_u32, pair_const_pair_usize_usize_u32>,
        >(begin_1, end_1)
        {
            let parts = __map_iterator::<__tree_iterator_a2d6>::__Cr_op_deref_const_c8ca7(&raw const begin_1)
                as *const pair_const_pair_usize_usize_u32;
            let key = __Cr_get_T_604_b0417::<pair<usize, usize>, u32>(parts);
            let count = __Cr_get_T_604_94f2d::<pair<usize, usize>, u32>(parts);
            let parts_2 = key;
            let size = __Cr_get_T_604_b0417::<usize, usize>(parts_2);
            let interval = __Cr_get_T_604_94f2d::<usize, usize>(parts_2);
            let v_1 = Self::ScaleSample(this, *size, *count, *interval).count;
            let p_2 = map_usize_u32::__Cr_op_index_usize_ref_1294f(per_size, size);
            *p_2 = (*p_2).wrapping_add(v_1);
            __map_iterator::<__tree_iterator_a2d6>::op_inc(&raw mut begin_1);
        }
        let mut begin_2 = map_usize_u32::begin::<__tree_node___value_type_usize_u32_void_ptr>(per_size);
        let end_2 = map_usize_u32::end::<__tree_node___value_type_usize_u32_void_ptr>(per_size);
        while __Cr_op_ne_T_T_c0603::<usize, u32, __tree_node___value_type_usize_u32_void_ptr>(begin_2, end_2) {
            let parts_3 = __map_iterator::<__tree_iterator_e9f8>::__Cr_op_deref_const_c8ca7(&raw const begin_2)
                as *const pair<usize, u32>;
            let size = __Cr_get_T_604_b0417::<usize, u32>(parts_3);
            let count = __Cr_get_T_604_94f2d::<usize, u32>(parts_3);
            __Cr_vector_Allocation_53012::__Cr_push_back_T_780bf(
                &raw mut allocations,
                AllocationProfile_Allocation { size: *size, count: *count },
            );
            __map_iterator::<__tree_iterator_e9f8>::op_inc(&raw mut begin_2);
        }
        {
            rt::temp!(t_3, AllocationProfile_Node);
            let v_4 = t_3.p();
            (*v_4).name = ToApiHandle::<String_>(DirectHandle::<Object>::internal_new_T_674_84c5b::<
                crate::src::objects::string::String_,
            >(Factory::InternalizeUtf8String(
                crate::src::execution::isolate::Isolate::factory((*this).isolate_),
                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49((*node).name_),
            )));
            (*v_4).script_name = script_name;
            (*v_4).script_id = (*node).script_id_;
            (*v_4).start_position = (*node).script_position_;
            (*v_4).line_number = line;
            (*v_4).column_number = column;
            (*v_4).node_id = (*node).id_;
            (*v_4).children = __Cr_vector_Node_ptr_71f02::new();
            __Cr_vector_Allocation_53012::__Cr_ctor_T_b7b0f(&raw mut (*v_4).allocations, &raw const allocations);
            __Cr_deque_04573::<AllocationProfile_Node>::push_back_Node_ref(&raw mut (*profile).nodes_, t_3.live());
        }
        let current = __Cr_deque_04573::<AllocationProfile_Node>::__Cr_back_9931f::<5>(&raw mut (*profile).nodes_);
        // The |children_| map may have nodes inserted into it during translation
        // because the translation may allocate strings on the JS heap that have
        // the potential to be sampled. That's ok since map iterators are not
        // invalidated upon std::map insertion.
        let mut begin_3 = map_usize_unique_ptr_AllocationNode::begin::<__tree_node_43a7>(&raw mut (*node).children_);
        let end_3 = map_usize_unique_ptr_AllocationNode::end::<__tree_node_43a7>(&raw mut (*node).children_);
        while __Cr_op_ne_T_T_c0603::<usize, unique_ptr_AllocationNode, __tree_node_43a7>(begin_3, end_3) {
            let it = __map_iterator::<__tree_iterator_5a2f>::__Cr_op_deref_const_c8ca7(&raw const begin_3)
                as *const pair<usize, unique_ptr_AllocationNode>;
            __Cr_vector_Node_ptr_71f02::__Cr_push_back_T_780bf(
                &raw mut (*current).children,
                Self::TranslateAllocationNode(this, profile, (*it).second.get(), scripts),
            );
            __map_iterator::<__tree_iterator_5a2f>::op_inc(&raw mut begin_3);
        }
        (*node).pinned_ = false;
        current
    }

    pub unsafe fn GetAllocationProfile(this: *mut Self) -> *mut crate::include::v8_profiler::AllocationProfile {
        if ((*this).flags_ & HeapProfiler::kSamplingForceGC) as i32 != 0 {
            Heap::CollectAllGarbage(
                crate::src::execution::isolate::Isolate::heap((*this).isolate_),
                Flags::<u8, u8>::base_new_T_a7beb(gc_flag::kNoFlags),
                garbage_collection_reason::kSamplingProfiler,
                kNoGCCallbackFlags,
                StrongAlias::<PerformHeapLimitCheckTag, bool>::base_new_T_68e01(true),
            );
        }
        // To resolve positions to line/column numbers, we will need to look up
        // scripts. Build a map to allow fast mapping from script id to script.
        rt::local!(scripts, map_i32_Handle_Script);
        map_i32_Handle_Script::ctor(scripts);
        let _scripts = rt::guard(scripts);
        {
            rt::local!(iterator, Script_Iterator_);
            Script_Iterator_::ctor(iterator, (*this).isolate_);
            let mut script = Script_Iterator_::Next(iterator);
            while !script.base.is_null() {
                *map_i32_Handle_Script::__Cr_op_index_i32_ref_373f4(scripts, &mut Script::id(script.op_arrow())) =
                    internal_handle_T_Isolate_ptr_72_3c72b::<Script>(script, (*this).isolate_);
                script = Script_Iterator_::Next(iterator);
            }
        }
        let profile = rt::new_at(
            rt::operator_new(size_of::<AllocationProfile>()) as *mut AllocationProfile,
            AllocationProfile::new(),
        );
        Self::TranslateAllocationNode(this, profile, &raw mut (*this).profile_root_, scripts);
        {
            rt::temp!(t_2, vector_Sample);
            Self::BuildSamples(t_2.p(), this);
            vector_Sample::__Cr_op_assign_T_d372b(&raw mut (*profile).samples_, t_2.live());
        }
        profile as *mut crate::include::v8_profiler::AllocationProfile
    }

    pub unsafe fn BuildSamples(ret: *mut vector_Sample, this: *const Self) {
        *ret = vector_Sample::new();
        let _samples = rt::guard(ret);
        vector_Sample::__Cr_reserve_usize_4df19(
            ret,
            unordered_map_Sample_ptr_unique_ptr_Sample::size(&raw const (*this).samples_),
        );
        let mut begin_1 = unordered_map_Sample_ptr_unique_ptr_Sample::begin_const(&raw const (*this).samples_);
        let end_1 = unordered_map_Sample_ptr_unique_ptr_Sample::end_const(&raw const (*this).samples_);
        while !__Cr_op_eq_T_T_7a4cb::<*mut SamplingHeapProfiler_Sample, unique_ptr_Sample>(begin_1, end_1) {
            let it = begin_1.op_deref();
            let sample = (*it).second.get() as *const SamplingHeapProfiler_Sample;
            let is_live = !(*sample).global.base.base.IsEmpty();
            vector_Sample::__Cr_emplace_back_T_1091_6fb65(
                ret,
                &mut AllocationProfile_Sample {
                    node_id: (*(*sample).owner).id_,
                    size: (*sample).size,
                    count: Self::ScaleSample(this, (*sample).size, 1, (*sample).sample_interval).count,
                    sample_id: (*sample).sample_id,
                    is_live,
                    sample_interval: (*sample).sample_interval,
                    context: (*sample).context,
                },
            );
            __hash_map_const_iterator::<__hash_const_iterator<*mut __hash_node_0605>>::op_inc(&raw mut begin_1);
        }
        core::mem::forget(_samples);
    }

    pub unsafe fn GetSamples(ret: *mut vector_Sample, this: *mut Self) {
        if ((*this).flags_ & HeapProfiler::kSamplingForceGC) as i32 != 0 {
            Heap::CollectAllGarbage(
                crate::src::execution::isolate::Isolate::heap((*this).isolate_),
                Flags::<u8, u8>::base_new_T_a7beb(gc_flag::kNoFlags),
                garbage_collection_reason::kSamplingProfiler,
                kNoGCCallbackFlags,
                StrongAlias::<PerformHeapLimitCheckTag, bool>::base_new_T_68e01(true),
            );
        }
        Self::BuildSamples(ret, this);
    }

    pub unsafe fn SetSamplingInterval(this: *mut Self, sample_interval: usize) {
        let _cmp = CmpGTImpl_usize_u32(sample_interval, 0);
        rt::check!(_cmp, V8_Fatal, c"sample_interval > 0u");
        __atomic_base_usize_0::store(&raw mut (*this).interval_.base.base, sample_interval, memory_order_relaxed);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationProfile_vtable {
    pub GetRootNode: unsafe fn(*mut AllocationProfile) -> *mut AllocationProfile_Node,
    pub GetSamples: unsafe fn(*mut AllocationProfile) -> *const vector_Sample,
    pub destroy: unsafe fn(*mut AllocationProfile),
    pub delete: unsafe fn(*mut AllocationProfile),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationProfile {
    pub base: crate::include::v8_profiler::AllocationProfile,
    pub nodes_: __Cr_deque_04573<AllocationProfile_Node>,
    pub samples_: vector_Sample,
}

pub static AllocationProfile_VTABLE: rt::Const<(rt::VTable<AllocationProfile_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AllocationProfile_vtable {
            GetRootNode: AllocationProfile::GetRootNode,
            GetSamples: AllocationProfile::GetSamples,
            destroy: AllocationProfile::dtor,
            delete: |p0| unsafe {
                AllocationProfile::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl AllocationProfile {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const AllocationProfile_VTABLE.0.0.slots as *const rt::Table;
        vector_Sample::__Cr_dtor_6810b(&raw mut (*this).samples_);
        __Cr_deque_04573::<AllocationProfile_Node>::__Cr_dtor_e7082(&raw mut (*this).nodes_);
        crate::include::v8_profiler::AllocationProfile::dtor(
            this as *mut crate::include::v8_profiler::AllocationProfile,
        );
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: crate::include::v8_profiler::AllocationProfile::new(),
            nodes_: __Cr_deque_04573::<AllocationProfile_Node>::new(),
            samples_: vector_Sample::new(),
        };
        this.base.vptr = &raw const AllocationProfile_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn GetRootNode(this: *mut Self) -> *mut AllocationProfile_Node {
        if __Cr_deque_04573::<AllocationProfile_Node>::size(&raw const (*this).nodes_) == 0 {
            std::ptr::null_mut::<AllocationProfile_Node>()
        } else {
            __Cr_deque_04573::<AllocationProfile_Node>::front::<5>(&raw mut (*this).nodes_)
        }
    }

    #[inline]
    pub unsafe fn GetSamples(this: *mut Self) -> *const vector_Sample { &raw const (*this).samples_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfiler {
    pub isolate_: *mut crate::src::execution::isolate::Isolate,
    pub heap_: *mut Heap,
    pub last_sample_id_: usize,
    pub last_node_id_: u32,
    pub allocation_observer_: SamplingHeapProfiler_Observer,
    pub names_: *mut StringsStorage,
    pub profile_root_: SamplingHeapProfiler_AllocationNode,
    pub samples_: unordered_map_Sample_ptr_unique_ptr_Sample,
    pub stack_depth_: i32,
    pub interval_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    pub flags_: HeapProfiler_SamplingFlags,
    pub sample_context_extractor_: Option<unsafe fn(*mut Isolate) -> *mut rt::c_void>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfiler_AllocationNode {
    /// Keyed by (allocation size, sampling interval at draw time) so that
    /// samples drawn under different intervals are scaled with the correct
    /// weight when the tree is translated.
    /// TODO(alph): make use of unordered_map's here. Pay attention to
    /// iterator invalidation during TranslateAllocationNode.
    pub allocations_: map_pair_usize_usize_u32,
    pub children_: map_usize_unique_ptr_AllocationNode,
    pub parent_: *mut SamplingHeapProfiler_AllocationNode,
    pub script_id_: i32,
    pub script_position_: i32,
    pub name_: *const i8,
    pub id_: u32,
    pub pinned_: bool,
}

impl SamplingHeapProfiler_AllocationNode {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        map_usize_unique_ptr_AllocationNode::__Cr_dtor_19055(&raw mut (*this).children_);
        map_pair_usize_usize_u32::__Cr_dtor_d75ed(&raw mut (*this).allocations_);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        parent: *mut Self,
        name: *const i8,
        script_id: i32,
        start_position: i32,
        id: u32,
    ) {
        map_pair_usize_usize_u32::ctor(&raw mut (*this).allocations_);
        map_usize_unique_ptr_AllocationNode::ctor(&raw mut (*this).children_);
        (*this).parent_ = parent;
        (*this).script_id_ = script_id;
        (*this).script_position_ = start_position;
        (*this).name_ = name;
        (*this).id_ = id;
        (*this).pinned_ = false;
    }

    #[inline]
    pub unsafe fn FindChildNode(this: *mut Self, id: usize) -> *mut Self {
        let it =
            map_usize_unique_ptr_AllocationNode::__Cr_find_usize_ref_61bb7(&raw mut (*this).children_, &raw const id);
        if __Cr_op_ne_T_T_c0603::<usize, unique_ptr_AllocationNode, __tree_node_43a7>(
            it,
            map_usize_unique_ptr_AllocationNode::end::<__tree_node_43a7>(&raw mut (*this).children_),
        ) {
            (*__map_iterator::<__tree_iterator_5a2f>::__Cr_op_arrow_const_f7497(&raw const it)).second.get()
        } else {
            std::ptr::null_mut::<Self>()
        }
    }

    #[inline]
    pub unsafe fn AddChildNode(this: *mut Self, mut id: usize, mut node: unique_ptr_AllocationNode) -> *mut Self {
        let _node = rt::guard(&raw mut node);
        (*__map_iterator::<__tree_iterator_5a2f>::__Cr_op_arrow_const_f7497(
            &map_usize_unique_ptr_AllocationNode::emplace_usize_ref_e9fa(
                &raw mut (*this).children_,
                &raw mut id,
                &raw mut node,
            )
            .first,
        ))
        .second
        .get()
    }

    #[inline]
    pub unsafe fn function_id(script_id: i32, start_position: i32, name: *const i8) -> usize {
        // script_id == kNoScriptId case:
        //   Use function name pointer as an id. Names derived from VM state
        //   must not collide with the builtin names. The least significant bit
        //   of the id is set to 1.
        if script_id == UnboundScript::kNoScriptId {
            return name as usize | 1;
        }
        // script_id != kNoScriptId case:
        //   Use script_id, start_position pair to uniquelly identify the node.
        //   The least significant bit of the id is set to 0.
        ((script_id as usize) << 32).wrapping_add((start_position << 1) as usize)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfiler_Sample {
    pub size: usize,
    pub owner: *mut SamplingHeapProfiler_AllocationNode,
    pub global: Global<Value>,
    pub profiler: *mut SamplingHeapProfiler,
    pub sample_id: usize,
    pub sample_interval: usize,
    pub context: *mut rt::c_void,
}

impl SamplingHeapProfiler_Sample {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Global::<Value>::dtor(&raw mut (*this).global); }

    #[inline]
    pub unsafe fn new(
        size_: usize,
        owner_: *mut SamplingHeapProfiler_AllocationNode,
        local_: Local<Value>,
        profiler_: *mut SamplingHeapProfiler,
        sample_id_: usize,
        sample_interval_: usize,
        context_: *mut rt::c_void,
    ) -> Self {
        Self {
            size: size_,
            owner: owner_,
            global: Global::<Value>::new_Isolate_ptr_T_367((*profiler_).isolate_ as *mut Isolate, local_),
            profiler: profiler_,
            sample_id: sample_id_,
            sample_interval: sample_interval_,
            context: context_,
        }
    }
}

impl SamplingHeapProfiler {
    #[inline]
    pub unsafe fn names(this: *const Self) -> *mut StringsStorage { (*this).names_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfiler_Observer {
    pub base: AllocationObserver,
    pub profiler_: *mut SamplingHeapProfiler,
    pub heap_: *mut Heap,
    pub random_: *mut RandomNumberGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfiler_Observer_vtable {
    pub destroy: unsafe fn(*mut SamplingHeapProfiler_Observer),
    pub delete: unsafe fn(*mut SamplingHeapProfiler_Observer),
    pub Step: unsafe fn(*mut SamplingHeapProfiler_Observer, i32, usize, usize),
    pub GetNextStepSize: unsafe fn(*mut SamplingHeapProfiler_Observer) -> isize,
}

pub static SamplingHeapProfiler_Observer_VTABLE: rt::Const<(rt::VTable<SamplingHeapProfiler_Observer_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SamplingHeapProfiler_Observer_vtable {
            destroy: SamplingHeapProfiler_Observer::dtor,
            delete: |p0| unsafe {
                SamplingHeapProfiler_Observer::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Step: SamplingHeapProfiler_Observer::Step,
            GetNextStepSize: SamplingHeapProfiler_Observer::GetNextStepSize,
        },
    },));

impl SamplingHeapProfiler_Observer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AllocationObserver::dtor(this as *mut AllocationObserver); }

    #[inline]
    pub unsafe fn new(
        heap: *mut Heap,
        step_size: isize,
        profiler: *mut SamplingHeapProfiler,
        random: *mut RandomNumberGenerator,
    ) -> Self {
        let mut this =
            Self { base: AllocationObserver::new(step_size), profiler_: profiler, heap_: heap, random_: random };
        this.base.vptr = &raw const SamplingHeapProfiler_Observer_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Step(this: *mut Self, bytes_allocated: i32, soon_object: usize, size: usize) {
        if soon_object != 0 {
            // TODO(ofrobots): it would be better to sample the next object rather
            // than skipping this sample epoch if soon_object happens to be null.
            SamplingHeapProfiler::SampleObject((*this).profiler_, soon_object, size);
        }
    }

    #[inline]
    pub unsafe fn GetNextStepSize(this: *mut Self) -> isize {
        Self::GetNextSampleInterval(
            this,
            __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
                &raw const (*(*this).profiler_).interval_.base.base,
                memory_order_relaxed,
            ),
        )
    }
}

impl SamplingHeapProfiler {
    #[inline]
    pub unsafe fn next_node_id(this: *mut Self) -> u32 {
        (*this).last_node_id_ = (*this).last_node_id_.wrapping_add(1);
        (*this).last_node_id_
    }

    #[inline]
    pub unsafe fn next_sample_id(this: *mut Self) -> usize {
        (*this).last_sample_id_ = (*this).last_sample_id_.wrapping_add(1);
        (*this).last_sample_id_
    }
}
