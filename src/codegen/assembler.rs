// Copyright (c) 1994-2006 Sun Microsystems Inc.
// All Rights Reserved.
//
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
// - Redistributions of source code must retain the above copyright notice,
// this list of conditions and the following disclaimer.
//
// - Redistribution in binary form must reproduce the above copyright
// notice, this list of conditions and the following disclaimer in the
// documentation and/or other materials provided with the distribution.
//
// - Neither the name of Sun Microsystems or the names of contributors may
// be used to endorse or promote products derived from this software without
// specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS
// IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO,
// THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR
// PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT OWNER OR
// CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL,
// EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO,
// PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR
// PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF
// LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING
// NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS
// SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// The original source code covered by the above license above has been
// modified significantly by Google Inc.
// Copyright 2012 the V8 project authors. All rights reserved.
//
// From src/codegen/assembler.cc, src/codegen/assembler.h

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::include::v8_internal::{KB, MB, kNullAddress};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_AssemblerBuffer};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{__tree_iterator_730f, __tree_node___value_type_i32_i32_void_ptr};
use crate::lib::__utility::pair::{pair_JSDispatchHandle_u16, pair_const_usize_Handle_HeapNumber};
use crate::lib::__vector::vector::{
    vector_Handle_Code, vector_Handle_HeapObject, vector_JumpInfo, vector_pair_JSDispatchHandle_u16,
};
use crate::lib::forward_list::{__forward_list_iterator, __forward_list_node, forward_list, op_ne};
use crate::lib::map::{__Cr_op_ne_T_T_c0603, __map_iterator, map_Label_ptr_vector_i32, map_i32_JumpInfo, map_i32_i32};
use crate::lib::string::{basic_string, op_add_i8_char_traits_i8_allocator_i8_3740};
use crate::lib::string_view::basic_string_view;
use crate::lib::unordered_map::{__Cr_op_eq_T_T_95895, unordered_map_0420};
use crate::opaque::JSDispatchHandleAliasTag;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::base_bit_cast_T_144_2b5b3;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::unique_array::UniqueArray;
use crate::src::codegen::code_comments::CodeCommentsWriter;
use crate::src::codegen::code_reference::CodeReference;
use crate::src::codegen::cpu_features::CpuFeature;
use crate::src::codegen::reloc_info::{RelocInfo, RelocInfo_Mode};
use crate::src::codegen::source_position::SourcePosition;
use crate::src::codegen::x64::assembler_x64::{Assembler, EnsureSpace};
use crate::src::copies::lib::__memory::unique_ptr::make_unique_3972;
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::diagnostics::disassembler::Disassembler;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handles::Handle;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::init::v8::{V8, V8_kNoOOMDetails};
use crate::src::objects::code::Code;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::sandbox::trusted_pointer_tag::{TrustedPointerTag, kTrustedPointerNullTag};
use crate::src::utils::allocation::Malloced;
use crate::src::utils::ostreams::StdoutStream;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapPolicy_usize_Handle_HeapNumber, flat_hash_map_usize_46d1,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type_usize_Handle_HeapNumber;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_ne_iterator_ref_iterator_ref_2bc3d, container_internal_raw_hash_set_60269,
    container_internal_raw_hash_set_iterator_4711d,
};

impl AssemblerOptions {
    // The original source code covered by the above license above has been
    // modified significantly by Google Inc.
    // Copyright 2012 the V8 project authors. All rights reserved.

    pub unsafe fn Default_(isolate: *mut Isolate) -> Self {
        let mut options = Self::new();
        let serializer = Isolate::serializer_enabled(isolate);
        let generating_embedded_builtin = Isolate::IsGeneratingEmbeddedBuiltins(isolate);
        options.record_reloc_info_for_serialization = serializer;
        options.enable_root_relative_access = !serializer && !generating_embedded_builtin;
        options.generating_embedded_builtin = generating_embedded_builtin;
        options.code_range_base = Heap::code_range_base(Isolate::heap(isolate));
        // Serialization of NEAR_BUILTIN_ENTRY reloc infos is not supported yet.
        let short_builtin_calls = Isolate::is_short_builtin_calls_enabled(isolate)
            && !generating_embedded_builtin
            && options.code_range_base != kNullAddress
            && !serializer;
        if short_builtin_calls {
            options.builtin_call_jump_mode = builtin_call_jump_mode::kPCRelative;
        }
        options
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultAssemblerBuffer {
    pub base: AssemblerBuffer,
    pub buffer_: UniqueArray<u8>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultAssemblerBuffer_vtable {
    pub destroy: unsafe fn(*mut DefaultAssemblerBuffer),
    pub delete: unsafe fn(*mut DefaultAssemblerBuffer),
    pub start: unsafe fn(*const DefaultAssemblerBuffer) -> *mut u8,
    pub size: unsafe fn(*const DefaultAssemblerBuffer) -> i32,
    pub Grow: unsafe fn(*mut DefaultAssemblerBuffer, i32) -> unique_ptr_AssemblerBuffer,
}

pub static DefaultAssemblerBuffer_VTABLE: rt::Const<(rt::VTable<DefaultAssemblerBuffer_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DefaultAssemblerBuffer_vtable {
            destroy: DefaultAssemblerBuffer::dtor,
            delete: |p0| unsafe {
                DefaultAssemblerBuffer::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            start: DefaultAssemblerBuffer::start,
            size: DefaultAssemblerBuffer::size,
            Grow: DefaultAssemblerBuffer::Grow,
        },
    },));

impl DefaultAssemblerBuffer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const DefaultAssemblerBuffer_VTABLE.0.0.slots as *const rt::Table;
        <UniqueArray<u8>>::base_dtor_4cf7b(&raw mut (*this).buffer_);
        AssemblerBuffer::dtor(this as *mut AssemblerBuffer);
    }

    #[inline]
    pub unsafe fn new(size: i32) -> Self {
        let mut this = Self { base: AssemblerBuffer::new(), buffer_: rt::room!(UniqueArray<u8>) };
        this.base.vptr = &raw const DefaultAssemblerBuffer_VTABLE.0.0.slots as *const rt::Table;
        <UniqueArray<u8>>::base_NewForOverwrite_usize_e4919(
            &raw mut this.buffer_,
            AssemblerBase::kMinimalBufferSize.max(size) as usize,
        );
        this
    }

    #[inline]
    pub unsafe fn start(this: *const Self) -> *mut u8 { <UniqueArray<u8>>::begin(&raw const (*this).buffer_) }

    #[inline]
    pub unsafe fn size(this: *const Self) -> i32 { <UniqueArray<u8>>::size(&raw const (*this).buffer_) as i32 }

    #[inline]
    pub unsafe fn Grow(this: *mut Self, new_size: i32) -> unique_ptr_AssemblerBuffer {
        unique_ptr_AssemblerBuffer::__Cr_new_T_192_5224d::<Self>(
            &mut rt::scoped(make_unique_T_712::<Self>(Self::new(new_size))).0,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalAssemblerBufferImpl {
    pub base: AssemblerBuffer,
    pub start_: *mut u8,
    pub size_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalAssemblerBufferImpl_vtable {
    pub destroy: unsafe fn(*mut ExternalAssemblerBufferImpl),
    pub delete: unsafe fn(*mut ExternalAssemblerBufferImpl),
    pub start: unsafe fn(*const ExternalAssemblerBufferImpl) -> *mut u8,
    pub size: unsafe fn(*const ExternalAssemblerBufferImpl) -> i32,
    pub Grow: unsafe fn(*mut ExternalAssemblerBufferImpl, i32) -> unique_ptr_AssemblerBuffer,
}

pub static ExternalAssemblerBufferImpl_VTABLE: rt::Const<(rt::VTable<ExternalAssemblerBufferImpl_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ExternalAssemblerBufferImpl_vtable {
            destroy: ExternalAssemblerBufferImpl::dtor,
            delete: |p0| unsafe {
                ExternalAssemblerBufferImpl::dtor(p0);
                ExternalAssemblerBufferImpl::op_delete(p0 as *mut rt::c_void);
            },
            start: ExternalAssemblerBufferImpl::start,
            size: ExternalAssemblerBufferImpl::size,
            Grow: ExternalAssemblerBufferImpl::Grow,
        },
    },));

impl ExternalAssemblerBufferImpl {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AssemblerBuffer::dtor(this as *mut AssemblerBuffer); }

    #[inline]
    pub unsafe fn new(start: *mut u8, size: i32) -> Self {
        let mut this = Self { base: AssemblerBuffer::new(), start_: start, size_: size };
        this.base.vptr = &raw const ExternalAssemblerBufferImpl_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn start(this: *const Self) -> *mut u8 { (*this).start_ }

    #[inline]
    pub unsafe fn size(this: *const Self) -> i32 { (*this).size_ }

    #[inline]
    pub unsafe fn Grow(this: *mut Self, new_size: i32) -> unique_ptr_AssemblerBuffer {
        rt::fatal!(V8_Fatal, c"Cannot grow external assembler buffer")
    }
}

rt::thread_local! { pub static tls_singleton_storage: [i8; size_of::<ExternalAssemblerBufferImpl>()]; }

rt::thread_local! { pub static tls_singleton_taken: bool; }

impl ExternalAssemblerBufferImpl {
    pub unsafe fn op_new(count: usize) -> *mut rt::c_void {
        if !*tls_singleton_taken.p() {
            *tls_singleton_taken.p() = true;
            return tls_singleton_storage.p() as *mut rt::c_void;
        }
        rt::operator_new(count)
    }

    pub unsafe fn op_delete(ptr: *mut rt::c_void) {
        if ptr == tls_singleton_storage.p() as *mut rt::c_void {
            *tls_singleton_taken.p() = false;
            return;
        }
        rt::operator_delete(ptr);
    }
}

pub unsafe fn ExternalAssemblerBuffer(start: *mut rt::c_void, size: i32) -> unique_ptr_AssemblerBuffer {
    unique_ptr_AssemblerBuffer::__Cr_new_T_192_5224d::<ExternalAssemblerBufferImpl>(
        &mut rt::scoped(make_unique_3972(start as *mut u8, size)).0,
    )
}

pub unsafe fn NewAssemblerBuffer(size: i32) -> unique_ptr_AssemblerBuffer {
    unique_ptr_AssemblerBuffer::__Cr_new_T_192_5224d::<DefaultAssemblerBuffer>(
        &mut rt::scoped(make_unique_T_712::<DefaultAssemblerBuffer>(DefaultAssemblerBuffer::new(size))).0,
    )
}

impl AssemblerBase {
    pub unsafe fn ctor(this: *mut Self, options: *const AssemblerOptions, mut buffer: unique_ptr_AssemblerBuffer) {
        let _buffer = rt::guard(&raw mut buffer);
        (*this).vptr = &raw const AssemblerBase_VTABLE.0.0.slots as *const rt::Table;
        (*this).buffer_ = unique_ptr_AssemblerBuffer::new(&raw mut buffer);
        (*this).heap_number_requests_ = <forward_list<HeapNumberRequest>>::new();
        (*this).code_comments_writer_ = CodeCommentsWriter::new();
        (*this).code_targets_ = vector_Handle_Code::new();
        (*this).embedded_objects_ = vector_Handle_HeapObject::new();
        (*this).embedded_objects_map_ = unordered_map_0420::new();
        (*this).js_dispatch_handles_ = vector_pair_JSDispatchHandle_u16::new();
        (*this).options_ = *options;
        (*this).enabled_cpu_features_ = 0;
        (*this).predictable_code_size_ = false;
        (*this).constant_pool_available_ = false;
        (*this).jump_optimization_info_ = std::ptr::null_mut::<JumpOptimizationInfo>();
        if !(*this).buffer_.to_bool() {
            unique_ptr_AssemblerBuffer::op_assign_unique_ptr_AssemblerBuffer_ref(
                &raw mut (*this).buffer_,
                &mut rt::scoped(NewAssemblerBuffer(Self::kDefaultBufferSize)).0,
            );
        }
        let this_1 = (*this).buffer_.op_arrow() as *const AssemblerBuffer;
        (*this).buffer_start_ = ((**(this_1 as *const *const AssemblerBuffer_vtable)).start)(this_1);
        (*this).pc_ = (*this).buffer_start_;
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const AssemblerBase_VTABLE.0.0.slots as *const rt::Table;
        vector_pair_JSDispatchHandle_u16::__Cr_dtor_6810b(&raw mut (*this).js_dispatch_handles_);
        unordered_map_0420::__Cr_dtor_0fbf7(&raw mut (*this).embedded_objects_map_);
        vector_Handle_HeapObject::__Cr_dtor_6810b(&raw mut (*this).embedded_objects_);
        vector_Handle_Code::__Cr_dtor_6810b(&raw mut (*this).code_targets_);
        CodeCommentsWriter::dtor(&raw mut (*this).code_comments_writer_);
        <forward_list<HeapNumberRequest>>::__Cr_dtor_10cd7(&raw mut (*this).heap_number_requests_);
        unique_ptr_AssemblerBuffer::__Cr_dtor_7168a(&raw mut (*this).buffer_);
    }

    pub unsafe fn ComputeNewBufferSize(this: *mut Self, strategy: AssemblerBase_BufferGrowthStrategy) -> i32 {
        let old_size = Self::buffer_size(this);
        let new_size_64: isize = if strategy == assembler_base_buffer_growth_strategy::kDouble {
            2i64.wrapping_mul(old_size as i64) as isize
        } else {
            (2i64.wrapping_mul(old_size as i64) as isize).min((old_size as isize).wrapping_add((1 * MB) as isize))
        };
        if new_size_64 > Self::kMaximalBufferSize as isize {
            V8::FatalProcessOutOfMemory(
                std::ptr::null_mut::<Isolate>(),
                c"Assembler::GrowBuffer".as_ptr(),
                V8_kNoOOMDetails.p(),
            );
        }
        new_size_64 as i32
    }

    /// Debugging
    pub unsafe fn Print(this: *mut Self, isolate: *mut Isolate) {
        rt::local!(os, StdoutStream);
        StdoutStream::ctor(os);
        let _os = rt::guard(os);
        Disassembler::Decode(
            isolate,
            os as *mut ostream,
            (*this).buffer_start_,
            (*this).pc_,
            CodeReference::new(),
            kNullAddress,
            0,
        );
    }
}

pub static CpuFeatures_initialized_: rt::Global<bool> = rt::Global::new(false);

pub static CpuFeatures_supports_simd_128_: rt::Global<bool> = rt::Global::new(false);

pub static CpuFeatures_supports_cetss_: rt::Global<bool> = rt::Global::new(false);

pub static CpuFeatures_supported_: rt::Global<EnumSet<u32>> = rt::Global::zeroed();

pub static CpuFeatures_icache_line_size_: rt::Global<u32> = rt::Global::new(0);

pub static CpuFeatures_dcache_line_size_: rt::Global<u32> = rt::Global::new(0);

pub static CpuFeatures_vlen_: rt::Global<u32> = rt::Global::new(0);

impl HeapNumberRequest {
    pub unsafe fn ctor(this: *mut Self, heap_number: f64, offset: i32) {
        (*this).offset_ = offset;
        (*this).value_ = heap_number;
    }
}

impl Assembler {
    // Platform specific but identical code for all the platforms.

    /// Record a deoptimization reason that can be used by a log or cpu profiler.
    /// Use --trace-deopt to enable.
    pub unsafe fn RecordDeoptReason(
        this: *mut Self,
        reason: DeoptimizeReason,
        node_id: u32,
        position: SourcePosition,
        id: i32,
    ) {
        if position.IsKnown() {
            EnsureSpace::new(this);
            Self::RecordRelocInfo(this, RelocInfo::DEOPT_SCRIPT_OFFSET, position.ScriptOffset() as isize);
            Self::RecordRelocInfo(this, RelocInfo::DEOPT_INLINING_ID, position.InliningId() as isize);
        }
        EnsureSpace::new(this);
        Self::RecordRelocInfo(this, RelocInfo::DEOPT_REASON, reason as isize);
        Self::RecordRelocInfo(this, RelocInfo::DEOPT_ID, id as isize);
    }

    /// Insert the smallest number of zero bytes possible to align the pc offset
    /// to a multiple of m. m must be a power of 2 (>= 2).
    pub unsafe fn DataAlign(this: *mut Self, m: i32) {
        while (AssemblerBase::pc_offset(this as *const AssemblerBase) & m.wrapping_sub(1)) != 0 {
            // Pad with 0xcc (= int3 on ia32 and x64); the primary motivation is that
            // the disassembler expects to find valid instructions, but this is also
            // nice from a security point of view.
            Self::db(this, 0xcc);
        }
    }
}

impl AssemblerBase {
    /// {RequestHeapNumber} records the need for a future heap number allocation,
    /// code stub generation or string allocation. After code assembly, each
    /// platform's {Assembler::AllocateAndInstallRequestedHeapNumbers} will
    /// allocate these objects and place them where they are expected (determined
    /// by the pc offset associated with each request).
    pub unsafe fn RequestHeapNumber(this: *mut Self, mut request: HeapNumberRequest) {
        HeapNumberRequest::set_offset(&raw mut request, Self::pc_offset(this));
        <forward_list<HeapNumberRequest>>::push_front_HeapNumberRequest_ref(
            &raw mut (*this).heap_number_requests_,
            &raw const request,
        );
    }

    pub unsafe fn AllocateAndInstallRequestedHeapNumbers(this: *mut Self, isolate: *mut LocalIsolate) {
        // {previous_requests} is a cache of HeapNumbers that have already been
        // requested. It is keyed on uint64_t rather than doubles to avoid undefined
        // behavior when NaN is used as a key (where the uint64_t are just bitcasts
        // from the doubles).
        let mut previous_requests = flat_hash_map_usize_46d1::absl_new_62f29();
        let _previous_requests = rt::guard(&raw mut previous_requests);
        let mut begin_1 = <forward_list<HeapNumberRequest>>::__Cr_begin_88b69(&raw mut (*this).heap_number_requests_);
        let end_1 = <forward_list<HeapNumberRequest>>::end(&raw mut (*this).heap_number_requests_);
        while op_ne::<HeapNumberRequest>(begin_1, end_1) {
            let request =
                __forward_list_iterator::<*mut __forward_list_node<HeapNumberRequest>>::op_deref(&raw const begin_1);
            let object: Handle<HeapNumber>;
            if (*v8_flags.p()).deduplicate_heap_number_requests.to_bool() {
                let cache_key = base_bit_cast_T_144_2b5b3::<f64, usize>(&(*request).heap_number());
                let it =
                    container_internal_raw_hash_set_60269::<FlatHashMapPolicy_usize_Handle_HeapNumber>::find_usize_ref(
                        &raw mut previous_requests.base.base,
                        &raw const cache_key,
                    );
                if container_internal_op_ne_iterator_ref_iterator_ref_2bc3d::<
                    FlatHashMapPolicy_usize_Handle_HeapNumber,
                    map_slot_type_usize_Handle_HeapNumber,
                >(
                    &raw const it,
                    &container_internal_raw_hash_set_60269::<FlatHashMapPolicy_usize_Handle_HeapNumber>::end::<
                        map_slot_type_usize_Handle_HeapNumber,
                    >(&raw mut previous_requests.base.base),
                ) {
                    object = (*container_internal_raw_hash_set_iterator_4711d::<
                        FlatHashMapPolicy_usize_Handle_HeapNumber,
                        map_slot_type_usize_Handle_HeapNumber,
                    >::op_arrow(&raw const it))
                    .second;
                } else {
                    object = FactoryBase::<LocalFactory>::NewHeapNumber_1(
                        LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
                        (*request).heap_number(),
                    );
                    container_internal_raw_hash_set_60269::<FlatHashMapPolicy_usize_Handle_HeapNumber>::insert_pair_usize_Handle_HeapNumber(&raw mut previous_requests.base.base, pair_const_usize_Handle_HeapNumber::__Cr_new_T_T_155_a811d(cache_key, object));
                }
            } else {
                object = FactoryBase::<LocalFactory>::NewHeapNumber_1(
                    LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
                    (*request).heap_number(),
                );
            }
            let pc = ((*this).buffer_start_ as usize).wrapping_add((*request).offset() as usize);
            Assembler::PatchInHeapNumberRequest(this as *mut Assembler, pc, object);
            __forward_list_iterator::<*mut __forward_list_node<HeapNumberRequest>>::op_inc(&raw mut begin_1);
        }
    }

    /// Add 'target' to the {code_targets_} vector, if necessary, and return the
    /// offset at which it is stored.
    pub unsafe fn AddCodeTarget(this: *mut Self, target: Handle<Code>) -> i32 {
        let current = vector_Handle_Code::size(&raw const (*this).code_targets_) as i32;
        if current > 0
            && !target.base.is_null()
            && (*vector_Handle_Code::back(&raw mut (*this).code_targets_)).base.address() == target.base.address()
        {
            // Optimization if we keep jumping to the same code target.
            current.wrapping_sub(1)
        } else {
            vector_Handle_Code::__Cr_push_back_T_7444b(&raw mut (*this).code_targets_, target);
            current
        }
    }

    pub unsafe fn GetCodeTarget(this: *const Self, code_target_index: isize) -> Handle<Code> {
        *vector_Handle_Code::op_index_const(&raw const (*this).code_targets_, code_target_index as usize)
    }

    pub unsafe fn AddEmbeddedObject(this: *mut Self, object: Handle<HeapObject>) -> usize {
        let current = vector_Handle_HeapObject::size(&raw const (*this).embedded_objects_);
        // Do not deduplicate invalid handles, they are to heap object requests.
        if !object.base.is_null() {
            let entry = unordered_map_0420::find_Handle_HeapObject_ref(
                &raw mut (*this).embedded_objects_map_,
                &raw const object,
            );
            if !__Cr_op_eq_T_T_95895::<Handle<HeapObject>, usize>(
                entry,
                unordered_map_0420::end(&raw mut (*this).embedded_objects_map_),
            ) {
                return (*entry.op_arrow()).second;
            }
            *unordered_map_0420::op_index_Handle_HeapObject_ref(
                &raw mut (*this).embedded_objects_map_,
                &raw const object,
            ) = current;
        }
        vector_Handle_HeapObject::__Cr_push_back_T_7444b(&raw mut (*this).embedded_objects_, object);
        current
    }

    pub unsafe fn GetEmbeddedObject(this: *const Self, index: usize) -> Handle<HeapObject> {
        *vector_Handle_HeapObject::op_index_const(&raw const (*this).embedded_objects_, index)
    }

    pub unsafe fn RecordJSDispatchHandle(
        this: *mut Self,
        handle: StrongAlias<JSDispatchHandleAliasTag, u32>,
        argument_count: u16,
    ) {
        vector_pair_JSDispatchHandle_u16::__Cr_push_back_T_780bf(
            &raw mut (*this).js_dispatch_handles_,
            pair_JSDispatchHandle_u16::__Cr_new_T_T_155_a811d(handle, argument_count),
        );
    }
}

impl Assembler {
    pub unsafe fn WriteCodeComments(this: *mut Self) -> i32 {
        if CodeCommentsWriter::entry_count(&raw const (*this).base.code_comments_writer_) == 0 {
            return 0;
        }
        let offset = AssemblerBase::pc_offset(this as *const AssemblerBase);
        CodeCommentsWriter::Emit(&raw mut (*this).base.code_comments_writer_, this);
        let size = AssemblerBase::pc_offset(this as *const AssemblerBase).wrapping_sub(offset);
        size
    }
}

// -----------------------------------------------------------------------------
// Optimization for far-jmp like instructions that can be replaced by shorter.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpOptimizationInfo {
    /// Used to verify the instruction sequence is always the same in two stages.
    pub stage: JumpOptimizationInfo_Enum,
    pub hash_code: usize,
    /// {position: align_size}
    pub align_pos_size: map_i32_i32,
    pub farjmp_num: i32,
    /// For collecting stage, should contains all far jump information after
    /// collecting.
    pub farjmps: vector_JumpInfo,
    pub optimizable: bool,
    /// {index: JumpInfo}
    pub may_optimizable_farjmp: map_i32_JumpInfo,
    /// For label binding.
    pub label_farjmp_maps: map_Label_ptr_vector_i32,
}

impl rt::Destroy for JumpOptimizationInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpOptimizationInfo) { JumpOptimizationInfo::dtor(this) }
}

impl JumpOptimizationInfo {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).stage = Self::kCollection;
        (*this).hash_code = 0;
        map_i32_i32::ctor(&raw mut (*this).align_pos_size);
        (*this).farjmp_num = 0;
        (*this).farjmps = vector_JumpInfo::new();
        (*this).optimizable = false;
        map_i32_JumpInfo::ctor(&raw mut (*this).may_optimizable_farjmp);
        map_Label_ptr_vector_i32::ctor(&raw mut (*this).label_farjmp_maps);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        map_Label_ptr_vector_i32::__Cr_dtor_9490b(&raw mut (*this).label_farjmp_maps);
        map_i32_JumpInfo::__Cr_dtor_d26fd(&raw mut (*this).may_optimizable_farjmp);
        vector_JumpInfo::__Cr_dtor_6810b(&raw mut (*this).farjmps);
        map_i32_i32::__Cr_dtor_d26fd(&raw mut (*this).align_pos_size);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpOptimizationInfo_JumpInfo {
    pub pos: i32,
    pub opcode_size: i32,
    /// target_address-address_after_jmp_instr, 0 when distance not bind.
    pub distance: i32,
}

impl JumpOptimizationInfo {
    #[inline]
    pub unsafe fn is_collecting(this: *const Self) -> bool { (*this).stage == Self::kCollection }

    #[inline]
    pub unsafe fn is_optimizing(this: *const Self) -> bool { (*this).stage == Self::kOptimization }

    #[inline]
    pub unsafe fn set_optimizing(this: *mut Self) { (*this).stage = Self::kOptimization; }

    #[inline]
    pub unsafe fn is_optimizable(this: *const Self) -> bool { (*this).optimizable }

    #[inline]
    pub unsafe fn set_optimizable(this: *mut Self) { (*this).optimizable = true; }

    #[inline]
    pub unsafe fn MaxAlignInRange(this: *mut Self, from: i32, to: i32) -> i32 {
        let mut max_align: i32 = 0;
        let mut it = map_i32_i32::upper_bound(&raw mut (*this).align_pos_size, &raw const from);
        while __Cr_op_ne_T_T_c0603::<i32, i32, __tree_node___value_type_i32_i32_void_ptr>(
            it,
            map_i32_i32::end::<__tree_node___value_type_i32_i32_void_ptr>(&raw mut (*this).align_pos_size),
        ) {
            if (*__map_iterator::<__tree_iterator_730f>::__Cr_op_arrow_const_d543d(&raw const it)).first <= to {
                max_align = max_align
                    .max((*__map_iterator::<__tree_iterator_730f>::__Cr_op_arrow_const_d543d(&raw const it)).second);
                __map_iterator::<__tree_iterator_730f>::op_post_inc(&raw mut it, 0);
            } else {
                break;
            }
        }
        max_align
    }
}

/// Used to verify the instruction sequence is always the same in two stages.
pub type JumpOptimizationInfo_Enum = u32;
impl JumpOptimizationInfo {
    pub const kCollection: JumpOptimizationInfo_Enum = 0;
    pub const kOptimization: JumpOptimizationInfo_Enum = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapNumberRequest {
    pub value_: f64,
    pub offset_: i32,
}

impl HeapNumberRequest {
    #[inline]
    pub unsafe fn heap_number(self) -> f64 { self.value_ }

    /// The code buffer offset at the time of the request.
    #[inline]
    pub unsafe fn offset(self) -> i32 { self.offset_ }

    #[inline]
    pub unsafe fn set_offset(this: *mut Self, offset: i32) { (*this).offset_ = offset; }
}

pub type BuiltinCallJumpMode = i32;
pub mod builtin_call_jump_mode {
    /// The builtin entry point address is embedded into the instruction stream as
    /// an absolute address.
    pub const kAbsolute: i32 = 0;
    /// Generate builtin calls/jumps using PC-relative instructions. This mode
    /// assumes that the target is guaranteed to be within the
    /// kMaxPCRelativeCodeRangeInMB distance.
    pub const kPCRelative: i32 = 1;
    /// Generate builtin calls/jumps as an indirect instruction which loads the
    /// target address from the builtins entry point table.
    pub const kIndirect: i32 = 2;
    /// Same as kPCRelative but used only for generating embedded builtins.
    /// Currently we use RelocInfo::RUNTIME_ENTRY for generating kPCRelative but
    /// it's not supported yet for mksnapshot yet because of various reasons:
    /// 1) we encode the target as an offset from the code range which is not
    /// always available (32-bit architectures don't have it),
    /// 2) serialization of RelocInfo::RUNTIME_ENTRY is not implemented yet.
    /// TODO(v8:11527): Address the reasons above and remove the kForMksnapshot in
    /// favor of kPCRelative or kIndirect.
    pub const kForMksnapshot: i32 = 3;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerOptions {
    /// Recording reloc info for external references and off-heap targets is
    /// needed whenever code is serialized, e.g. into the snapshot or as a Wasm
    /// module. This flag allows this reloc info to be disabled for code that
    /// will not survive process destruction.
    pub record_reloc_info_for_serialization: bool,
    /// Enables root-relative access to arbitrary untagged addresses (usually
    /// external references). Only valid if code will not survive the process.
    pub enable_root_relative_access: bool,
    /// Enables specific assembler sequences only used for the simulator.
    pub enable_simulator_code: bool,
    /// Enables use of isolate-independent constants, indirected through the
    /// root array.
    /// (macro assembler feature).
    pub isolate_independent_code: bool,
    /// Defines how builtin calls and tail calls should be generated.
    pub builtin_call_jump_mode: BuiltinCallJumpMode,
    /// Mksnapshot ensures that the code range is small enough to guarantee that
    /// PC-relative call/jump instructions can be used for builtin to builtin
    /// calls/tail calls. The embedded builtins blob generator also ensures that.
    /// However, there are serializer tests, where we force isolate creation at
    /// runtime and at this point, Code space isn't restricted to a size s.t.
    /// PC-relative calls may be used. So, we fall back to an indirect mode.
    /// TODO(v8:11527): remove once kForMksnapshot is removed.
    pub use_pc_relative_calls_and_jumps_for_mksnapshot: bool,
    /// Generating builtins with mksnapshot, this option can be used when the
    /// isolate isn't available.
    pub generating_embedded_builtin: bool,
    /// On some platforms, all code is created within a certain address range in
    /// the process, and the base of this code range is configured here.
    pub code_range_base: usize,
    /// Enables the collection of information useful for the generation of unwind
    /// info. This is useful in some platform (Win64) where the unwind info depends
    /// on a function prologue/epilogue.
    pub collect_win64_unwind_info: bool,
    /// Whether to emit code comments.
    pub emit_code_comments: bool,
    pub is_wasm: bool,
}

impl AssemblerOptions {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            record_reloc_info_for_serialization: true,
            enable_root_relative_access: false,
            enable_simulator_code: false,
            isolate_independent_code: false,
            builtin_call_jump_mode: builtin_call_jump_mode::kAbsolute,
            use_pc_relative_calls_and_jumps_for_mksnapshot: false,
            generating_embedded_builtin: false,
            code_range_base: 0,
            collect_win64_unwind_info: false,
            emit_code_comments: FlagValues::code_comments.to_bool(),
            is_wasm: false,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerBuffer_vtable {
    pub destroy: unsafe fn(*mut AssemblerBuffer),
    pub delete: unsafe fn(*mut AssemblerBuffer),
    pub start: unsafe fn(*const AssemblerBuffer) -> *mut u8,
    pub size: unsafe fn(*const AssemblerBuffer) -> i32,
    pub Grow: unsafe fn(*mut AssemblerBuffer, i32) -> unique_ptr_AssemblerBuffer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerBuffer {
    pub vptr: *const rt::Table,
}

pub static AssemblerBuffer_VTABLE: rt::Const<(rt::VTable<AssemblerBuffer_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AssemblerBuffer_vtable {
        destroy: AssemblerBuffer::dtor,
        delete: |p0| unsafe {
            AssemblerBuffer::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        start: |p0| rt::pure_virtual(),
        size: |p0| rt::pure_virtual(),
        Grow: |p0, p1| rt::pure_virtual(),
    },
},));

impl AssemblerBuffer {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const AssemblerBuffer_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

/// Describes a HeapObject slot containing a pointer to another HeapObject. Such
/// a slot can either contain a direct/tagged pointer, or an indirect pointer
/// (i.e. an index into a pointer table, which then contains the actual pointer
/// to the object) together with a specific TrustedPointerTag.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotDescriptor {
    /// If the tag is null, this object describes a direct pointer slot.
    pub trusted_pointer_tag_: TrustedPointerTag,
}

impl SlotDescriptor {
    #[inline]
    pub unsafe fn contains_direct_pointer(self) -> bool { self.trusted_pointer_tag_ == kTrustedPointerNullTag }

    #[inline]
    pub unsafe fn contains_trusted_pointer(self) -> bool { self.trusted_pointer_tag_ != kTrustedPointerNullTag }

    #[inline]
    pub unsafe fn trusted_pointer_tag(self) -> TrustedPointerTag { self.trusted_pointer_tag_ }

    #[inline]
    pub unsafe fn ForDirectPointerSlot() -> Self { Self::new(kTrustedPointerNullTag) }

    #[inline]
    pub unsafe fn new(tag: TrustedPointerTag) -> Self { Self { trusted_pointer_tag_: tag } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerBase_vtable {
    pub destroy: unsafe fn(*mut AssemblerBase),
    pub delete: unsafe fn(*mut AssemblerBase),
    pub AbortedCodeGeneration: unsafe fn(*mut AssemblerBase),
    pub PatchInHeapNumberRequest: unsafe fn(*mut AssemblerBase, usize, usize),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerBase {
    pub vptr: *const rt::Table,
    /// The buffer into which code and relocation info are generated.
    pub buffer_: unique_ptr_AssemblerBuffer,
    /// Cached from {buffer_->start()}, for faster access.
    pub buffer_start_: *mut u8,
    pub heap_number_requests_: forward_list<HeapNumberRequest>,
    /// The program counter, which points into the buffer above and moves forward.
    /// TODO(jkummerow): This should probably have type {Address}.
    pub pc_: *mut u8,
    pub code_comments_writer_: CodeCommentsWriter,
    /// Before we copy code into the code space, we sometimes cannot encode
    /// call/jump code targets as we normally would, as the difference between the
    /// instruction's location in the temporary buffer and the call target is not
    /// guaranteed to fit in the instruction's offset field. We keep track of the
    /// code handles we encounter in calls in this vector, and encode the index of
    /// the code handle in the vector instead.
    pub code_targets_: vector_Handle_Code,
    /// If an assembler needs a small number to refer to a heap object handle
    /// (for example, because there are only 32bit available on a 64bit arch), the
    /// assembler adds the object into this vector using AddEmbeddedObject, and
    /// may then refer to the heap object using the handle's index in this vector.
    pub embedded_objects_: vector_Handle_HeapObject,
    /// Embedded objects are deduplicated based on handle location. This is a
    /// compromise that is almost as effective as deduplication based on actual
    /// heap object addresses maintains GC safety.
    pub embedded_objects_map_: unordered_map_0420,
    pub js_dispatch_handles_: vector_pair_JSDispatchHandle_u16,
    pub options_: AssemblerOptions,
    pub enabled_cpu_features_: usize,
    pub predictable_code_size_: bool,
    /// Indicates whether the constant pool can be accessed, which is only possible
    /// if the pp register points to the current code object's constant pool.
    pub constant_pool_available_: bool,
    pub jump_optimization_info_: *mut JumpOptimizationInfo,
}

pub static AssemblerBase_VTABLE: rt::Const<(rt::VTable<AssemblerBase_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AssemblerBase_vtable {
        destroy: AssemblerBase::dtor,
        delete: |p0| unsafe {
            AssemblerBase::dtor(p0);
            Malloced::op_delete(p0 as *mut rt::c_void);
        },
        AbortedCodeGeneration: AssemblerBase::AbortedCodeGeneration,
        PatchInHeapNumberRequest: |p0, p1, p2| rt::pure_virtual(),
    },
},));

impl AssemblerBase {
    pub const kMaximalBufferSize: i32 = 512 * MB;
}

pub type AssemblerBase_BufferGrowthStrategy = i32;
pub mod assembler_base_buffer_growth_strategy {
    pub const kDouble: i32 = 0;
    pub const kDoubleCapped1MB: i32 = 1;
}

impl AssemblerBase {
    #[inline]
    pub unsafe fn options(this: *const Self) -> *const AssemblerOptions { &raw const (*this).options_ }

    #[inline]
    pub unsafe fn predictable_code_size(this: *const Self) -> bool { (*this).predictable_code_size_ }

    /// Features are usually enabled by CpuFeatureScope, which also asserts that
    /// the features are supported before they are enabled.
    /// IMPORTANT:  IsEnabled() should only be used by DCHECKs. For real feature
    /// detection, use IsSupported().
    #[inline]
    pub unsafe fn IsEnabled(this: *mut Self, f: CpuFeature) -> bool {
        ((*this).enabled_cpu_features_ & 1usize.wrapping_shl(f)) != 0
    }

    #[inline]
    pub unsafe fn EnableCpuFeature(this: *mut Self, f: CpuFeature) {
        (*this).enabled_cpu_features_ |= 1usize.wrapping_shl(f);
    }

    #[inline]
    pub unsafe fn jump_optimization_info(this: *mut Self) -> *mut JumpOptimizationInfo {
        (*this).jump_optimization_info_
    }

    #[inline]
    pub unsafe fn set_jump_optimization_info(this: *mut Self, jump_opt: *mut JumpOptimizationInfo) {
        (*this).jump_optimization_info_ = jump_opt;
    }

    #[inline]
    pub unsafe fn pc_offset(this: *const Self) -> i32 { rt::ptr_diff((*this).pc_, (*this).buffer_start_) as i32 }

    #[inline]
    pub unsafe fn current_pc(this: *const Self) -> usize { (*this).pc_ as usize }

    #[inline]
    pub unsafe fn skip_bytes(this: *mut Self, num_bytes: i32) { (*this).pc_ = (*this).pc_.offset(num_bytes as isize); }

    #[inline]
    pub unsafe fn pc_offset_for_safepoint(this: *const Self) -> i32 { Self::pc_offset(this) }

    #[inline]
    pub unsafe fn buffer_start(this: *const Self) -> *mut u8 {
        let this_1 = (*this).buffer_.op_arrow() as *const AssemblerBuffer;
        ((**(this_1 as *const *const AssemblerBuffer_vtable)).start)(this_1)
    }

    #[inline]
    pub unsafe fn buffer_size(this: *const Self) -> i32 {
        let this_1 = (*this).buffer_.op_arrow() as *const AssemblerBuffer;
        ((**(this_1 as *const *const AssemblerBuffer_vtable)).size)(this_1)
    }

    #[inline]
    pub unsafe fn instruction_size(this: *const Self) -> i32 { Self::pc_offset(this) }

    #[inline]
    pub unsafe fn ReleaseBuffer(this: *mut Self) -> unique_ptr_AssemblerBuffer {
        let mut buffer = unique_ptr_AssemblerBuffer::new(&raw mut (*this).buffer_);
        let _buffer = rt::guard(&raw mut buffer);
        // Reset fields to prevent accidental further modifications of the buffer.
        (*this).buffer_start_ = std::ptr::null_mut::<u8>();
        (*this).pc_ = std::ptr::null_mut::<u8>();
        core::mem::forget(_buffer);
        buffer
    }

    /// This function is called when code generation is aborted, so that
    /// the assembler could clean up internal data structures.
    #[inline]
    pub unsafe fn AbortedCodeGeneration(this: *mut Self) {}

    /// Record an inline code comment that can be used by a disassembler.
    /// Use --code-comments to enable.
    #[inline(always)]
    pub unsafe fn RecordComment(this: *mut Self, comment: basic_string_view<i8, char_traits_i8>, loc: SourceLocation) {
        // Set explicit dependency on --code-comments for dead-code elimination in
        // release builds.
        if !FlagValues::code_comments.to_bool() {
            return;
        }
        if (*Self::options(this)).emit_code_comments {
            rt::local!(comment_str, basic_string<i8>);
            <basic_string<i8>>::ctor_string_view_0(comment_str, comment, rt::zeroed!(allocator<i8>));
            let _comment_str = rt::guard(comment_str);
            if loc.to_bool() {
                {
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_1, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c" - ".as_ptr(), {
                        SourceLocation::ToString(t_2.p(), &raw const loc);
                        t_2.live()
                    });
                    <basic_string<i8>>::op_add_assign_string_ref(comment_str, t_1.live());
                }
            }
            {
                rt::temp!(t_3, basic_string<i8>);
                CodeCommentsWriter::Add(&raw mut (*this).code_comments_writer_, Self::pc_offset(this) as u32, {
                    <basic_string<i8>>::__Cr_ctor_string_ref_c350e(t_3.p(), comment_str);
                    t_3.live()
                });
            }
        }
    }

    #[inline(always)]
    pub unsafe fn RecordCfi(this: *mut Self, comment: basic_string_view<i8, char_traits_i8>) {
        // TODO(olivf): Have a dedicated table for CFI instead of putting it into
        // the code comments.
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            CodeCommentsWriter::Add(&raw mut (*this).code_comments_writer_, Self::pc_offset(this) as u32, {
                op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"CFI:".as_ptr(), {
                    <basic_string<i8>>::ctor_string_view_0(t_2.p(), comment, rt::zeroed!(allocator<i8>));
                    t_2.live()
                });
                t_1.live()
            });
        }
    }

    /// The minimum buffer size. Should be at least two times the platform-specific
    /// {Assembler::kGap}.
    pub const kMinimalBufferSize: i32 = 128;

    /// The default buffer size used if we do not know the final size of the
    /// generated code.
    pub const kDefaultBufferSize: i32 = 4 * KB;

    #[inline]
    pub unsafe fn js_dispatch_handles(this: *const Self) -> *const vector_pair_JSDispatchHandle_u16 {
        &raw const (*this).js_dispatch_handles_
    }

    #[inline]
    pub unsafe fn ShouldRecordRelocInfo(this: *const Self, rmode: RelocInfo_Mode) -> bool {
        // Don't record reloc info that will never be used. This applies to certain
        // reference types that are only needed for (de)serialization and are never
        // updated by the GC. Omitting reloc info in this cases reduce the amount of
        // memory used. This memory optimization is overriden when debug feature
        // that need to track all references are enabled.
        if RelocInfo::IsOnlyForSerializer(rmode)
            && !(*Self::options(this)).record_reloc_info_for_serialization
            && !FlagValues::debug_code.to_bool()
            && !FlagValues::slow_debug_code.to_bool()
            && !FlagValues::validate_generated_code.to_bool()
        {
            return false;
        }
        true
    }
}

/// Enable a specified feature within a scope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuFeatureScope {
    pub _empty: u8,
}

pub type CpuFeatureScope_CheckPolicy = u32;
impl CpuFeatureScope {
    pub const kCheckSupported: CpuFeatureScope_CheckPolicy = 0;
    pub const kDontCheckSupported: CpuFeatureScope_CheckPolicy = 1;

    #[inline]
    pub unsafe fn new(assembler: *mut AssemblerBase, f: CpuFeature, check: CpuFeatureScope_CheckPolicy) -> Self {
        Self { _empty: 0 }
    }
}
