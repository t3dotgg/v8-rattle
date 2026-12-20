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

use crate::include::v8_internal::{KB, MB, NULL_ADDRESS};
use crate::include::v8_maybe::Destroy;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::forward_list::{__forward_list_iterator, __forward_list_node, forward_list};
use crate::lib::map::{MapI32I32Allocator, MapI32Vector, MapIteratorI32I32, MapJumpInfo, ne};
use crate::lib::memory::{Delete, NewWithSg, allocator, default_delete, make_unique, unique_ptr};
use crate::lib::ostream::ostream;
use crate::lib::string::{add_str, string};
use crate::lib::string_view::string_view;
use crate::lib::tree::{TreeNodeI32I32ValueType, TreeNodeJumpInfo, __tree_node};
use crate::lib::unordered_map::{UnorderedMapUsizeHeapObject, eq};
use crate::lib::utility::{PairLabelConst, pair};
use crate::lib::vector::{VectorCode, VectorHeapObjectHandle, VectorJSDispatchHandle, vector};
use crate::opaque::ValueTypeI32Vector;
use crate::src::base::enum_set::CpuFeatureSet;
use crate::src::base::logging::fatal;
use crate::src::base::macros::bit_cast;
use crate::src::base::strong_alias::JSDispatchHandle;
use crate::src::base::unique_array::UniqueArray;
use crate::src::codegen::code_comments::CodeCommentsWriter;
use crate::src::codegen::code_reference::CodeReference;
use crate::src::codegen::cpu_features::CpuFeature;
use crate::src::codegen::reloc_info::{RelocInfo, RelocInfoMode};
use crate::src::codegen::source_position::SourcePosition;
use crate::src::codegen::x64::assembler_x64::{Assembler, EnsureSpace};
use crate::src::copies::lib::memory::make_unique_external_assembler_buffer_impl;
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::diagnostics::disassembler::Disassembler;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::Handle;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::init::v8::{NO_OOM_DETAILS, V8};
use crate::src::objects::code::Code;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::sandbox::trusted_pointer_tag::{TRUSTED_POINTER_NULL_TAG, TrustedPointerTag};
use crate::src::utils::allocation::Malloced;
use crate::src::utils::ostreams::StdoutStream;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapHeapNumber, FlatHashMapPolicy};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetIteratorUsizeFlatHashMapPolicyHeapNumber, raw_hash_set_2,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;

// -----------------------------------------------------------------------------
// Optimization for far-jmp like instructions that can be replaced by shorter.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpOptimizationInfo {
    /// Used to verify the instruction sequence is always the same in two stages.
    pub stage: JumpOptimizationInfoEnum,
    pub hash_code: usize,
    /// {position: align_size}
    pub align_pos_size: MapI32I32Allocator,
    pub farjmp_num: i32,
    /// For collecting stage, should contains all far jump information after
    /// collecting.
    pub farjmps: vector<JumpInfo, allocator<JumpInfo>>,
    pub optimizable: bool,
    /// {index: JumpInfo}
    pub may_optimizable_farjmp: MapJumpInfo,
    /// For label binding.
    pub label_farjmp_maps: MapI32Vector,
}

impl JumpOptimizationInfo {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).stage = Self::COLLECTION;
        (*this).hash_code = 0;
        MapI32I32Allocator::construct(&raw mut (*this).align_pos_size);
        (*this).farjmp_num = 0;
        (*this).farjmps = vector::<JumpInfo, allocator<JumpInfo>>::new();
        (*this).optimizable = false;
        MapJumpInfo::construct(&raw mut (*this).may_optimizable_farjmp);
        MapI32Vector::construct(&raw mut (*this).label_farjmp_maps);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MapI32Vector::destroy::<__tree_node<ValueTypeI32Vector, PairLabelConst>, ()>(
            &raw mut (*this).label_farjmp_maps,
        );
        MapJumpInfo::destroy::<TreeNodeJumpInfo, ()>(&raw mut (*this).may_optimizable_farjmp);
        vector::<JumpInfo, allocator<JumpInfo>>::destroy(&raw mut (*this).farjmps);
        MapI32I32Allocator::destroy::<TreeNodeI32I32ValueType, ()>(&raw mut (*this).align_pos_size);
    }
}

rt::forward!(JumpOptimizationInfo as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpInfo {
    pub pos: i32,
    pub opcode_size: i32,
    /// target_address-address_after_jmp_instr, 0 when distance not bind.
    pub distance: i32,
}

/// Used to verify the instruction sequence is always the same in two stages.
pub type JumpOptimizationInfoEnum = u32;
impl JumpOptimizationInfo {
    pub const COLLECTION: JumpOptimizationInfoEnum = 0;
    pub const OPTIMIZATION: JumpOptimizationInfoEnum = 1;

    #[inline]
    pub unsafe fn is_collecting(this: *const Self) -> bool { (*this).stage == Self::COLLECTION }

    #[inline]
    pub unsafe fn is_optimizing(this: *const Self) -> bool { (*this).stage == Self::OPTIMIZATION }

    #[inline]
    pub unsafe fn set_optimizing(this: *mut Self) { (*this).stage = Self::OPTIMIZATION; }

    #[inline]
    pub unsafe fn is_optimizable(this: *const Self) -> bool { (*this).optimizable }

    #[inline]
    pub unsafe fn set_optimizable(this: *mut Self) { (*this).optimizable = true; }

    #[inline]
    pub unsafe fn max_align_in_range(this: *mut Self, from: i32, to: i32) -> i32 {
        let mut max_align: i32 = 0;
        let mut it = MapI32I32Allocator::upper_bound_mut::<TreeNodeI32I32ValueType, (), ()>(
            &raw mut (*this).align_pos_size,
            &raw const from,
        );
        while ne::<i32, i32, TreeNodeI32I32ValueType>(
            it,
            MapI32I32Allocator::end_mut_3(&raw mut (*this).align_pos_size),
        ) {
            if (*MapIteratorI32I32::arrow(&raw const it)).first <= to {
                max_align = max_align.max((*MapIteratorI32I32::arrow(&raw const it)).second);
                MapIteratorI32I32::post_inc(&raw mut it, 0);
            } else {
                break;
            }
        }
        max_align
    }
}

impl rt::Destroy for JumpOptimizationInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpOptimizationInfo) { JumpOptimizationInfo::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapNumberRequest {
    pub value: f64,
    pub offset: i32,
}

impl HeapNumberRequest {
    #[inline]
    pub unsafe fn heap_number(self) -> f64 { self.value }

    /// The code buffer offset at the time of the request.
    #[inline]
    pub unsafe fn offset(self) -> i32 { self.offset }

    #[inline]
    pub unsafe fn set_offset(this: *mut Self, offset: i32) { (*this).offset = offset; }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinCallJumpMode {
    /// The builtin entry point address is embedded into the instruction stream as
    /// an absolute address.
    Absolute,
    /// Generate builtin calls/jumps using PC-relative instructions. This mode
    /// assumes that the target is guaranteed to be within the
    /// MAX_PC_RELATIVE_CODE_RANGE_IN_MB distance.
    PCRelative,
    /// Generate builtin calls/jumps as an indirect instruction which loads the
    /// target address from the builtins entry point table.
    Indirect,
    /// Same as PCRelative but used only for generating embedded builtins.
    /// Currently we use RelocInfo::RUNTIME_ENTRY for generating PCRelative but
    /// it's not supported yet for mksnapshot yet because of various reasons:
    /// 1) we encode the target as an offset from the code range which is not
    /// always available (32-bit architectures don't have it),
    /// 2) serialization of RelocInfo::RUNTIME_ENTRY is not implemented yet.
    /// TODO(v8:11527): Address the reasons above and remove the ForMksnapshot in
    /// favor of PCRelative or Indirect.
    ForMksnapshot,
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
    /// TODO(v8:11527): remove once ForMksnapshot is removed.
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
            builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
            use_pc_relative_calls_and_jumps_for_mksnapshot: false,
            generating_embedded_builtin: false,
            code_range_base: 0,
            collect_win64_unwind_info: false,
            emit_code_comments: FlagValues::CODE_COMMENTS.to_bool(),
            is_wasm: false,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerBuffer {
    pub vptr: *const rt::Table,
}

impl AssemblerBuffer {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(ASSEMBLER_BUFFER_VTABLE) } }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const AssemblerBufferVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline(always)]
    pub unsafe fn start(this: *const Self) -> *mut u8 {
        ((**(this as *const *const AssemblerBufferVtable)).start)(this)
    }

    #[inline(always)]
    pub unsafe fn size(this: *const Self) -> i32 { ((**(this as *const *const AssemblerBufferVtable)).size)(this) }

    /// Return a grown copy of this buffer. The contained data is uninitialized.
    /// The data in {this} will still be read afterwards (until {this} is
    /// destructed), but not written.
    #[inline(always)]
    pub unsafe fn grow(this: *mut Self, new_size: i32) -> unique_ptr<Self, default_delete<Self>> {
        ((**(this as *const *const AssemblerBufferVtable)).grow)(this, new_size)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerBufferVtable {
    pub destroy: unsafe fn(*mut AssemblerBuffer),
    pub delete: unsafe fn(*mut AssemblerBuffer),
    pub start: unsafe fn(*const AssemblerBuffer) -> *mut u8,
    pub size: unsafe fn(*const AssemblerBuffer) -> i32,
    pub grow: unsafe fn(*mut AssemblerBuffer, i32) -> unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>,
}

pub static ASSEMBLER_BUFFER_VTABLE: rt::Const<(rt::VTable<AssemblerBufferVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AssemblerBufferVtable {
        destroy: AssemblerBuffer::destroy,
        delete: |p0| unsafe {
            AssemblerBuffer::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        start: |p0| rt::pure_virtual(),
        size: |p0| rt::pure_virtual(),
        grow: |p0, p1| rt::pure_virtual(),
    },
},));

rt::forward!(AssemblerBuffer as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

/// Describes a HeapObject slot containing a pointer to another HeapObject. Such
/// a slot can either contain a direct/tagged pointer, or an indirect pointer
/// (i.e. an index into a pointer table, which then contains the actual pointer
/// to the object) together with a specific TrustedPointerTag.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotDescriptor {
    /// If the tag is null, this object describes a direct pointer slot.
    pub trusted_pointer_tag: TrustedPointerTag,
}

impl SlotDescriptor {
    #[inline]
    pub unsafe fn contains_direct_pointer(self) -> bool { self.trusted_pointer_tag == TRUSTED_POINTER_NULL_TAG }

    #[inline]
    pub unsafe fn contains_trusted_pointer(self) -> bool { self.trusted_pointer_tag != TRUSTED_POINTER_NULL_TAG }

    #[inline]
    pub unsafe fn trusted_pointer_tag(self) -> TrustedPointerTag { self.trusted_pointer_tag }

    #[inline]
    pub unsafe fn for_direct_pointer_slot() -> Self { Self::new(TRUSTED_POINTER_NULL_TAG) }

    #[inline]
    pub unsafe fn new(tag: TrustedPointerTag) -> Self { Self { trusted_pointer_tag: tag } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerBase {
    pub vptr: *const rt::Table,
    /// The buffer into which code and relocation info are generated.
    pub buffer: unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>,
    /// Cached from {buffer->start()}, for faster access.
    pub buffer_start: *mut u8,
    pub heap_number_requests: forward_list<HeapNumberRequest>,
    /// The program counter, which points into the buffer above and moves forward.
    /// TODO(jkummerow): This should probably have type {Address}.
    pub pc: *mut u8,
    pub code_comments_writer: CodeCommentsWriter,
    /// Before we copy code into the code space, we sometimes cannot encode
    /// call/jump code targets as we normally would, as the difference between the
    /// instruction's location in the temporary buffer and the call target is not
    /// guaranteed to fit in the instruction's offset field. We keep track of the
    /// code handles we encounter in calls in this vector, and encode the index of
    /// the code handle in the vector instead.
    pub code_targets: VectorCode,
    /// If an assembler needs a small number to refer to a heap object handle
    /// (for example, because there are only 32bit available on a 64bit arch), the
    /// assembler adds the object into this vector using add_embedded_object, and
    /// may then refer to the heap object using the handle's index in this vector.
    pub embedded_objects: VectorHeapObjectHandle,
    /// Embedded objects are deduplicated based on handle location. This is a
    /// compromise that is almost as effective as deduplication based on actual
    /// heap object addresses maintains GC safety.
    pub embedded_objects_map: UnorderedMapUsizeHeapObject,
    pub js_dispatch_handles: VectorJSDispatchHandle,
    pub options: AssemblerOptions,
    pub enabled_cpu_features: usize,
    pub predictable_code_size: bool,
    /// Indicates whether the constant pool can be accessed, which is only possible
    /// if the pp register points to the current code object's constant pool.
    pub constant_pool_available: bool,
    pub jump_optimization_info: *mut JumpOptimizationInfo,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BufferGrowthStrategy {
    Double,
    DoubleCapped1MB,
}

impl AssemblerBase {
    pub const MAXIMAL_BUFFER_SIZE: i32 = 512 * MB;

    #[inline]
    pub unsafe fn options(this: *const Self) -> *const AssemblerOptions { &raw const (*this).options }

    #[inline]
    pub unsafe fn predictable_code_size(this: *const Self) -> bool { (*this).predictable_code_size }

    /// Features are usually enabled by CpuFeatureScope, which also asserts that
    /// the features are supported before they are enabled.
    /// IMPORTANT:  is_enabled() should only be used by DCHECKs. For real feature
    /// detection, use is_supported().
    #[inline]
    pub unsafe fn is_enabled(this: *mut Self, f: CpuFeature) -> bool {
        ((*this).enabled_cpu_features & 1usize.wrapping_shl(f as u32)) != 0
    }

    #[inline]
    pub unsafe fn enable_cpu_feature(this: *mut Self, f: CpuFeature) {
        (*this).enabled_cpu_features |= 1usize.wrapping_shl(f as u32);
    }

    #[inline]
    pub unsafe fn jump_optimization_info(this: *mut Self) -> *mut JumpOptimizationInfo {
        (*this).jump_optimization_info
    }

    #[inline]
    pub unsafe fn set_jump_optimization_info(this: *mut Self, jump_opt: *mut JumpOptimizationInfo) {
        (*this).jump_optimization_info = jump_opt;
    }

    #[inline]
    pub unsafe fn pc_offset(this: *const Self) -> i32 { rt::ptr_diff((*this).pc, (*this).buffer_start) as i32 }

    #[inline]
    pub unsafe fn current_pc(this: *const Self) -> usize { (*this).pc as usize }

    #[inline]
    pub unsafe fn skip_bytes(this: *mut Self, num_bytes: i32) { (*this).pc = (*this).pc.offset(num_bytes as isize); }

    #[inline]
    pub unsafe fn pc_offset_for_safepoint(this: *const Self) -> i32 { Self::pc_offset(this) }

    #[inline]
    pub unsafe fn buffer_start(this: *const Self) -> *mut u8 { AssemblerBuffer::start((*this).buffer.arrow()) }

    #[inline]
    pub unsafe fn buffer_size(this: *const Self) -> i32 { AssemblerBuffer::size((*this).buffer.arrow()) }

    #[inline]
    pub unsafe fn instruction_size(this: *const Self) -> i32 { Self::pc_offset(this) }

    #[inline]
    pub unsafe fn release_buffer(this: *mut Self) -> unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>> {
        let mut buffer =
            unique_ptr::<AssemblerBuffer, default_delete<AssemblerBuffer>>::new_move(&raw mut (*this).buffer);
        let _buffer = rt::guard(&raw mut buffer);
        // Reset fields to prevent accidental further modifications of the buffer.
        (*this).buffer_start = std::ptr::null_mut::<u8>();
        (*this).pc = std::ptr::null_mut::<u8>();
        core::mem::forget(_buffer);
        buffer
    }

    /// This function is called when code generation is aborted, so that
    /// the assembler could clean up internal data structures.
    #[inline]
    pub unsafe fn aborted_code_generation(this: *mut Self) {}

    /// Record an inline code comment that can be used by a disassembler.
    /// Use --code-comments to enable.
    #[inline(always)]
    pub unsafe fn record_comment(this: *mut Self, comment: string_view, loc: SourceLocation) {
        // Set explicit dependency on --code-comments for dead-code elimination in
        // release builds.
        if !FlagValues::CODE_COMMENTS.to_bool() {
            return;
        }
        if (*Self::options(this)).emit_code_comments {
            rt::scoped!(string, comment_str = string::with_t(comment, rt::zeroed!(allocator<i8>)));
            if loc.to_bool() {
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    add_str(t_2.p(), c" - ".as_ptr(), {
                        SourceLocation::to_string(t.p(), &raw const loc);
                        t.live()
                    });
                    string::add_assign(&raw mut comment_str, t_2.live());
                }
            }
            CodeCommentsWriter::add(
                &raw mut (*this).code_comments_writer,
                Self::pc_offset(this) as u32,
                &mut rt::scoped(string::new_move(&raw mut comment_str)).0,
            );
        }
    }

    #[inline(always)]
    pub unsafe fn record_cfi(this: *mut Self, comment: string_view) {
        // TODO(olivf): Have a dedicated table for CFI instead of putting it into
        // the code comments.
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            CodeCommentsWriter::add(&raw mut (*this).code_comments_writer, Self::pc_offset(this) as u32, {
                add_str(t_2.p(), c"CFI:".as_ptr(), {
                    *t.p() = string::with_t(comment, rt::zeroed!(allocator<i8>));
                    t.live()
                });
                t_2.live()
            });
        }
    }

    /// The minimum buffer size. Should be at least two times the platform-specific
    /// {Assembler::GAP}.
    pub const MINIMAL_BUFFER_SIZE: i32 = 128;

    /// The default buffer size used if we do not know the final size of the
    /// generated code.
    pub const DEFAULT_BUFFER_SIZE: i32 = 4 * KB;

    #[inline]
    pub unsafe fn js_dispatch_handles(this: *const Self) -> *const VectorJSDispatchHandle {
        &raw const (*this).js_dispatch_handles
    }

    #[inline]
    pub unsafe fn should_record_reloc_info(this: *const Self, rmode: RelocInfoMode) -> bool {
        // Don't record reloc info that will never be used. This applies to certain
        // reference types that are only needed for (de)serialization and are never
        // updated by the GC. Omitting reloc info in this cases reduce the amount of
        // memory used. This memory optimization is overriden when debug feature
        // that need to track all references are enabled.
        if RelocInfo::is_only_for_serializer(rmode)
            && !(*Self::options(this)).record_reloc_info_for_serialization
            && !FlagValues::DEBUG_CODE.to_bool()
            && !FlagValues::SLOW_DEBUG_CODE.to_bool()
            && !FlagValues::VALIDATE_GENERATED_CODE.to_bool()
        {
            return false;
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerBaseVtable {
    pub destroy: unsafe fn(*mut AssemblerBase),
    pub delete: unsafe fn(*mut AssemblerBase),
    pub aborted_code_generation: unsafe fn(*mut AssemblerBase),
    pub patch_in_heap_number_request: unsafe fn(*mut AssemblerBase, usize, usize),
}

pub static ASSEMBLER_BASE_VTABLE: rt::Const<(rt::VTable<AssemblerBaseVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AssemblerBaseVtable {
        destroy: AssemblerBase::destroy,
        delete: |p0| unsafe {
            AssemblerBase::destroy(p0);
            Malloced::operator_delete(p0 as *mut rt::c_void);
        },
        aborted_code_generation: AssemblerBase::aborted_code_generation,
        patch_in_heap_number_request: |p0, p1, p2| rt::pure_virtual(),
    },
},));

/// Enable a specified feature within a scope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuFeatureScope {
    pub _empty: u8,
}

impl CpuFeatureScope {
    #[inline]
    pub unsafe fn new(assembler: *mut AssemblerBase, f: CpuFeature) -> Self { Self { _empty: 0 } }
}

rt::forward!(CpuFeatureScope as NewWithSg<AssemblerBase, CpuFeature>: new(assembler: *mut AssemblerBase, f: CpuFeature) -> Self = Self::new);

impl AssemblerOptions {
    // The original source code covered by the above license above has been
    // modified significantly by Google Inc.
    // Copyright 2012 the V8 project authors. All rights reserved.

    pub unsafe fn default(isolate: *mut Isolate) -> Self {
        let mut options = Self::new();
        let serializer = Isolate::serializer_enabled(isolate);
        let generating_embedded_builtin = Isolate::is_generating_embedded_builtins(isolate);
        options.record_reloc_info_for_serialization = serializer;
        options.enable_root_relative_access = !serializer && !generating_embedded_builtin;
        options.generating_embedded_builtin = generating_embedded_builtin;
        options.code_range_base = Heap::code_range_base(Isolate::heap_mut(isolate));
        // Serialization of NEAR_BUILTIN_ENTRY reloc infos is not supported yet.
        let short_builtin_calls = Isolate::is_short_builtin_calls_enabled(isolate)
            && !generating_embedded_builtin
            && options.code_range_base != NULL_ADDRESS
            && !serializer;
        if short_builtin_calls {
            options.builtin_call_jump_mode = BuiltinCallJumpMode::PCRelative;
        }
        options
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultAssemblerBuffer {
    pub base: AssemblerBuffer,
    pub buffer: UniqueArray<u8>,
}

impl DefaultAssemblerBuffer {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const DefaultAssemblerBufferVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(DEFAULT_ASSEMBLER_BUFFER_VTABLE);
        <UniqueArray<u8>>::destroy(&raw mut (*this).buffer);
        AssemblerBuffer::destroy(this as *mut AssemblerBuffer);
    }
}

rt::forward!(DefaultAssemblerBuffer as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl DefaultAssemblerBuffer {
    #[inline]
    pub unsafe fn new(size: i32) -> Self {
        let mut this = Self { base: AssemblerBuffer::new(), buffer: rt::room!(UniqueArray<u8>) };
        this.base.vptr = rt::table!(DEFAULT_ASSEMBLER_BUFFER_VTABLE);
        <UniqueArray<u8>>::new_for_overwrite(
            &raw mut this.buffer,
            AssemblerBase::MINIMAL_BUFFER_SIZE.max(size) as usize,
        );
        this
    }

    #[inline]
    pub unsafe fn start(this: *const Self) -> *mut u8 { <UniqueArray<u8>>::begin(&raw const (*this).buffer) }

    #[inline]
    pub unsafe fn size(this: *const Self) -> i32 { <UniqueArray<u8>>::size(&raw const (*this).buffer) as i32 }

    #[inline]
    pub unsafe fn grow(this: *mut Self, new_size: i32) -> unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>> {
        unique_ptr::<AssemblerBuffer, default_delete<AssemblerBuffer>>::from_unique_ptr::<
            unique_ptr<Self, default_delete<Self>>,
            Self,
        >(&mut rt::scoped(make_unique::<Self, unique_ptr<Self, default_delete<Self>>>(Self::new(new_size))).0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultAssemblerBufferVtable {
    pub destroy: unsafe fn(*mut DefaultAssemblerBuffer),
    pub delete: unsafe fn(*mut DefaultAssemblerBuffer),
    pub start: unsafe fn(*const DefaultAssemblerBuffer) -> *mut u8,
    pub size: unsafe fn(*const DefaultAssemblerBuffer) -> i32,
    pub grow:
        unsafe fn(*mut DefaultAssemblerBuffer, i32) -> unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>,
}

pub static DEFAULT_ASSEMBLER_BUFFER_VTABLE: rt::Const<(rt::VTable<DefaultAssemblerBufferVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DefaultAssemblerBufferVtable {
            destroy: DefaultAssemblerBuffer::destroy,
            delete: |p0| unsafe {
                DefaultAssemblerBuffer::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            start: DefaultAssemblerBuffer::start,
            size: DefaultAssemblerBuffer::size,
            grow: DefaultAssemblerBuffer::grow,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalAssemblerBufferImpl {
    pub base: AssemblerBuffer,
    pub start: *mut u8,
    pub size: i32,
}

impl ExternalAssemblerBufferImpl {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const ExternalAssemblerBufferImplVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AssemblerBuffer::destroy(this as *mut AssemblerBuffer); }
}

rt::forward!(ExternalAssemblerBufferImpl as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl ExternalAssemblerBufferImpl {
    #[inline]
    pub unsafe fn new(start: *mut u8, size: i32) -> Self {
        let mut this = Self { base: AssemblerBuffer::new(), start, size };
        this.base.vptr = rt::table!(EXTERNAL_ASSEMBLER_BUFFER_IMPL_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn start(this: *const Self) -> *mut u8 { (*this).start }

    #[inline]
    pub unsafe fn size(this: *const Self) -> i32 { (*this).size }

    #[inline]
    pub unsafe fn grow(this: *mut Self, new_size: i32) -> unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>> {
        fatal!(c"Cannot grow external assembler buffer")
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalAssemblerBufferImplVtable {
    pub destroy: unsafe fn(*mut ExternalAssemblerBufferImpl),
    pub delete: unsafe fn(*mut ExternalAssemblerBufferImpl),
    pub start: unsafe fn(*const ExternalAssemblerBufferImpl) -> *mut u8,
    pub size: unsafe fn(*const ExternalAssemblerBufferImpl) -> i32,
    pub grow: unsafe fn(
        *mut ExternalAssemblerBufferImpl,
        i32,
    ) -> unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>,
}

pub static EXTERNAL_ASSEMBLER_BUFFER_IMPL_VTABLE: rt::Const<(rt::VTable<ExternalAssemblerBufferImplVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ExternalAssemblerBufferImplVtable {
            destroy: ExternalAssemblerBufferImpl::destroy,
            delete: |p0| unsafe {
                ExternalAssemblerBufferImpl::destroy(p0);
                ExternalAssemblerBufferImpl::operator_delete(p0 as *mut rt::c_void);
            },
            start: ExternalAssemblerBufferImpl::start,
            size: ExternalAssemblerBufferImpl::size,
            grow: ExternalAssemblerBufferImpl::grow,
        },
    },));

rt::thread_local! { pub static TLS_SINGLETON_STORAGE: [i8; size_of::<ExternalAssemblerBufferImpl>()]; }

rt::thread_local! { pub static TLS_SINGLETON_TAKEN: bool; }

impl ExternalAssemblerBufferImpl {
    pub unsafe fn operator_new(count: usize) -> *mut rt::c_void {
        if !*TLS_SINGLETON_TAKEN.p() {
            *TLS_SINGLETON_TAKEN.p() = true;
            return TLS_SINGLETON_STORAGE.p() as *mut rt::c_void;
        }
        rt::operator_new(count)
    }

    pub unsafe fn operator_delete(ptr: *mut rt::c_void) {
        if ptr == TLS_SINGLETON_STORAGE.p() as *mut rt::c_void {
            *TLS_SINGLETON_TAKEN.p() = false;
            return;
        }
        rt::operator_delete(ptr);
    }
}

pub unsafe fn external_assembler_buffer(
    start: *mut rt::c_void,
    size: i32,
) -> unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>> {
    unique_ptr::<AssemblerBuffer, default_delete<AssemblerBuffer>>::from_unique_ptr::<
        unique_ptr<ExternalAssemblerBufferImpl, default_delete<ExternalAssemblerBufferImpl>>,
        ExternalAssemblerBufferImpl,
    >(&mut rt::scoped(make_unique_external_assembler_buffer_impl(start as *mut u8, size)).0)
}

pub unsafe fn new_assembler_buffer(size: i32) -> unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>> {
    unique_ptr::<AssemblerBuffer, default_delete<AssemblerBuffer>>::from_unique_ptr::<
        unique_ptr<DefaultAssemblerBuffer, default_delete<DefaultAssemblerBuffer>>,
        DefaultAssemblerBuffer,
    >(
        &mut rt::scoped(make_unique::<
            DefaultAssemblerBuffer,
            unique_ptr<DefaultAssemblerBuffer, default_delete<DefaultAssemblerBuffer>>,
        >(DefaultAssemblerBuffer::new(size)))
        .0,
    )
}

impl AssemblerBase {
    pub unsafe fn construct(
        this: *mut Self,
        options: *const AssemblerOptions,
        mut buffer: unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>,
    ) {
        let _buffer = rt::guard(&raw mut buffer);
        (*this).vptr = rt::table!(ASSEMBLER_BASE_VTABLE);
        (*this).buffer = unique_ptr::<AssemblerBuffer, default_delete<AssemblerBuffer>>::new_move(&raw mut buffer);
        (*this).heap_number_requests = <forward_list<HeapNumberRequest>>::new();
        (*this).code_comments_writer = CodeCommentsWriter::new();
        (*this).code_targets = VectorCode::new();
        (*this).embedded_objects = VectorHeapObjectHandle::new();
        (*this).embedded_objects_map = UnorderedMapUsizeHeapObject::new();
        (*this).js_dispatch_handles = VectorJSDispatchHandle::new();
        (*this).options = *options;
        (*this).enabled_cpu_features = 0;
        (*this).predictable_code_size = false;
        (*this).constant_pool_available = false;
        (*this).jump_optimization_info = std::ptr::null_mut::<JumpOptimizationInfo>();
        if !(*this).buffer.to_bool() {
            unique_ptr::<AssemblerBuffer, default_delete<AssemblerBuffer>>::assign_move::<(), (), ()>(
                &raw mut (*this).buffer,
                &mut rt::scoped(new_assembler_buffer(Self::DEFAULT_BUFFER_SIZE)).0,
            );
        }
        (*this).buffer_start = AssemblerBuffer::start((*this).buffer.arrow());
        (*this).pc = (*this).buffer_start;
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = rt::table!(ASSEMBLER_BASE_VTABLE);
        VectorJSDispatchHandle::destroy(&raw mut (*this).js_dispatch_handles);
        UnorderedMapUsizeHeapObject::destroy(&raw mut (*this).embedded_objects_map);
        VectorHeapObjectHandle::destroy(&raw mut (*this).embedded_objects);
        VectorCode::destroy(&raw mut (*this).code_targets);
        CodeCommentsWriter::destroy(&raw mut (*this).code_comments_writer);
        <forward_list<HeapNumberRequest>>::destroy(&raw mut (*this).heap_number_requests);
        unique_ptr::<AssemblerBuffer, default_delete<AssemblerBuffer>>::destroy::<(), (), ()>(&raw mut (*this).buffer);
    }

    pub unsafe fn compute_new_buffer_size(this: *mut Self, strategy: BufferGrowthStrategy) -> i32 {
        let old_size = Self::buffer_size(this);
        let new_size_64: isize = if matches!(strategy, BufferGrowthStrategy::Double) {
            (2 * old_size as i64) as isize
        } else {
            ((2 * old_size as i64) as isize).min(old_size as isize + (1 * MB) as isize)
        };
        if new_size_64 > Self::MAXIMAL_BUFFER_SIZE as isize {
            V8::fatal_process_out_of_memory(
                std::ptr::null_mut::<Isolate>(),
                c"Assembler::GrowBuffer".as_ptr(),
                NO_OOM_DETAILS.p(),
            );
        }
        new_size_64 as i32
    }

    /// Debugging
    pub unsafe fn print(this: *mut Self, isolate: *mut Isolate) {
        rt::object!(os = StdoutStream::construct());
        Disassembler::decode(
            isolate,
            os as *mut ostream,
            (*this).buffer_start,
            (*this).pc,
            CodeReference::new(),
            NULL_ADDRESS,
            0,
        );
    }
}

pub static CPU_FEATURES_INITIALIZED: rt::Global<bool> = rt::Global::new(false);

pub static SUPPORTS_SIMD_128: rt::Global<bool> = rt::Global::new(false);

pub static SUPPORTS_CETSS: rt::Global<bool> = rt::Global::new(false);

pub static CPU_FEATURES_SUPPORTED: rt::Global<CpuFeatureSet> = rt::Global::zeroed();

pub static ICACHE_LINE_SIZE: rt::Global<u32> = rt::Global::new(0);

pub static DCACHE_LINE_SIZE: rt::Global<u32> = rt::Global::new(0);

pub static CPU_FEATURES_VLEN: rt::Global<u32> = rt::Global::new(0);

impl HeapNumberRequest {
    pub unsafe fn construct(this: *mut Self, heap_number: f64, offset: i32) {
        (*this).offset = offset;
        (*this).value = heap_number;
    }
}

impl Assembler {
    // Platform specific but identical code for all the platforms.

    /// Record a deoptimization reason that can be used by a log or cpu profiler.
    /// Use --trace-deopt to enable.
    pub unsafe fn record_deopt_reason(
        this: *mut Self,
        reason: DeoptimizeReason,
        node_id: u32,
        position: SourcePosition,
        id: i32,
    ) {
        if position.is_known() {
            EnsureSpace::new(this);
            Self::record_reloc_info(this, RelocInfoMode::DEOPT_SCRIPT_OFFSET, position.script_offset() as isize);
            Self::record_reloc_info(this, RelocInfoMode::DEOPT_INLINING_ID, position.inlining_id() as isize);
        }
        EnsureSpace::new(this);
        Self::record_reloc_info(this, RelocInfoMode::DEOPT_REASON, reason as isize);
        Self::record_reloc_info(this, RelocInfoMode::DEOPT_ID, id as isize);
    }

    /// Insert the smallest number of zero bytes possible to align the pc offset
    /// to a multiple of m. m must be a power of 2 (>= 2).
    pub unsafe fn data_align(this: *mut Self, m: i32) {
        while (AssemblerBase::pc_offset(this as *const AssemblerBase) & m.wrapping_sub(1)) != 0 {
            // Pad with 0xcc (= int3 on ia32 and x64); the primary motivation is that
            // the disassembler expects to find valid instructions, but this is also
            // nice from a security point of view.
            Self::db(this, 0xcc);
        }
    }
}

impl AssemblerBase {
    /// {request_heap_number} records the need for a future heap number allocation,
    /// code stub generation or string allocation. After code assembly, each
    /// platform's {Assembler::allocate_and_install_requested_heap_numbers} will
    /// allocate these objects and place them where they are expected (determined
    /// by the pc offset associated with each request).
    pub unsafe fn request_heap_number(this: *mut Self, mut request: HeapNumberRequest) {
        HeapNumberRequest::set_offset(&raw mut request, Self::pc_offset(this));
        <forward_list<HeapNumberRequest>>::push_front(&raw mut (*this).heap_number_requests, &raw const request);
    }

    pub unsafe fn allocate_and_install_requested_heap_numbers(this: *mut Self, isolate: *mut LocalIsolate) {
        // {previous_requests} is a cache of HeapNumbers that have already been
        // requested. It is keyed on uint64_t rather than doubles to avoid undefined
        // behavior when NaN is used as a key (where the uint64_t are just bitcasts
        // from the doubles).
        rt::scoped!(FlatHashMapHeapNumber, previous_requests = FlatHashMapHeapNumber::new());
        let mut begin = <forward_list<HeapNumberRequest>>::begin_mut(&raw mut (*this).heap_number_requests);
        let end = <forward_list<HeapNumberRequest>>::end_mut(&raw mut (*this).heap_number_requests);
        while crate::lib::forward_list::ne::<HeapNumberRequest>(begin, end) {
            let request =
                __forward_list_iterator::<*mut __forward_list_node<HeapNumberRequest>>::deref(&raw const begin);
            let object: Handle<HeapNumber>;
            if V8_FLAGS.deduplicate_heap_number_requests.to_bool() {
                let cache_key = bit_cast::<f64, usize>(&(*request).heap_number());
                let it = raw_hash_set_2::<FlatHashMapPolicy<usize, Handle<HeapNumber>>>::find_mut::<
                    usize,
                    map_slot_type<usize, Handle<HeapNumber>>,
                    (),
                    (),
                    Hash<usize>,
                >(&raw mut previous_requests.base.base, &raw const cache_key);
                if raw_hash_set::ne::<
                    FlatHashMapPolicy<usize, Handle<HeapNumber>>,
                    map_slot_type<usize, Handle<HeapNumber>>,
                >(
                    &raw const it,
                    &raw_hash_set_2::<FlatHashMapPolicy<usize, Handle<HeapNumber>>>::end_mut::<
                        map_slot_type<usize, Handle<HeapNumber>>,
                    >(&raw mut previous_requests.base.base),
                ) {
                    object = (*RawHashSetIteratorUsizeFlatHashMapPolicyHeapNumber::arrow(&raw const it)).second;
                } else {
                    object = FactoryBase::<LocalFactory>::new_heap_number_old(
                        LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
                        (*request).heap_number(),
                    );
                    raw_hash_set_2::<FlatHashMapPolicy<usize, Handle<HeapNumber>>>::insert(
                        &raw mut previous_requests.base.base,
                        pair::<usize, Handle<HeapNumber>>::with_u1(cache_key, object),
                    );
                }
            } else {
                object = FactoryBase::<LocalFactory>::new_heap_number_old(
                    LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
                    (*request).heap_number(),
                );
            }
            let pc = ((*this).buffer_start as usize).wrapping_add((*request).offset() as usize);
            Assembler::patch_in_heap_number_request(this as *mut Assembler, pc, object);
            __forward_list_iterator::<*mut __forward_list_node<HeapNumberRequest>>::inc(&raw mut begin);
        }
    }

    /// Add 'target' to the {code_targets} vector, if necessary, and return the
    /// offset at which it is stored.
    pub unsafe fn add_code_target(this: *mut Self, target: Handle<Code>) -> i32 {
        let current = VectorCode::size(&raw const (*this).code_targets) as i32;
        if current > 0
            && !target.base.is_null()
            && (*VectorCode::back_mut(&raw mut (*this).code_targets)).base.address() == target.base.address()
        {
            // Optimization if we keep jumping to the same code target.
            current - 1
        } else {
            VectorCode::push_back_copy(&raw mut (*this).code_targets, target);
            current
        }
    }

    pub unsafe fn get_code_target(this: *const Self, code_target_index: isize) -> Handle<Code> {
        *VectorCode::index(&raw const (*this).code_targets, code_target_index as usize)
    }

    pub unsafe fn add_embedded_object(this: *mut Self, object: Handle<HeapObject>) -> usize {
        let current = VectorHeapObjectHandle::size(&raw const (*this).embedded_objects);
        // Do not deduplicate invalid handles, they are to heap object requests.
        if !object.base.is_null() {
            let entry = UnorderedMapUsizeHeapObject::find_mut(&raw mut (*this).embedded_objects_map, &raw const object);
            if !eq::<Handle<HeapObject>, usize>(
                entry,
                UnorderedMapUsizeHeapObject::end_mut(&raw mut (*this).embedded_objects_map),
            ) {
                return (*entry.arrow()).second;
            }
            *UnorderedMapUsizeHeapObject::index_copy_4(&raw mut (*this).embedded_objects_map, &raw const object) =
                current;
        }
        VectorHeapObjectHandle::push_back_copy(&raw mut (*this).embedded_objects, object);
        current
    }

    pub unsafe fn get_embedded_object(this: *const Self, index: usize) -> Handle<HeapObject> {
        *VectorHeapObjectHandle::index(&raw const (*this).embedded_objects, index)
    }

    pub unsafe fn record_js_dispatch_handle(this: *mut Self, handle: JSDispatchHandle, argument_count: u16) {
        VectorJSDispatchHandle::push_back_move(
            &raw mut (*this).js_dispatch_handles,
            pair::<JSDispatchHandle, u16>::with_u1(handle, argument_count),
        );
    }
}

impl Assembler {
    pub unsafe fn write_code_comments(this: *mut Self) -> i32 {
        if CodeCommentsWriter::entry_count(&raw const (*this).base.code_comments_writer) == 0 {
            return 0;
        }
        let offset = AssemblerBase::pc_offset(this as *const AssemblerBase);
        CodeCommentsWriter::emit(&raw mut (*this).base.code_comments_writer, this);
        let size = AssemblerBase::pc_offset(this as *const AssemblerBase).wrapping_sub(offset);
        size
    }
}
