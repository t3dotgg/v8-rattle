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

use std::ptr;
use crate::include::v8_internal::{KB, MB, NULL_ADDRESS};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::forward_list::forward_list;
use crate::lib::map::{MapI32I32Allocator, MapI32Vector, MapJumpInfo, ne};
use crate::lib::memory::{allocator, default_delete, make_unique, unique_ptr};
use crate::lib::string::{add_str, string};
use crate::lib::string_view::string_view;
use crate::lib::tree::TreeNodeI32I32ValueType;
use crate::lib::unordered_map::{UnorderedMapUsizeHeapObject, eq};
use crate::lib::utility::pair;
use crate::lib::vector::{VectorCode, VectorHeapObjectHandle, VectorJSDispatchHandle, vector};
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
use crate::src::copies::lib::memory::make_unique_with_args_external_assembler_buffer_impl;
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::diagnostics::disassembler::Disassembler;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::Handle_2;
use crate::src::init::v8::{NO_OOM_DETAILS, V8};
use crate::src::maglev::maglev_reducer::New;
use crate::src::objects::code::Code;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::sandbox::trusted_pointer_tag::{TRUSTED_POINTER_NULL_TAG, TrustedPointerTag};
use crate::src::utils::allocation::Malloced;
use crate::src::utils::ostreams::StdoutStream;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapHeapNumber, FlatHashMapPolicy};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{ne_2, raw_hash_set_2};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::base::bits::is_power_of_two_i32, src::common::globals::MAX_INT, src::numbers::conversions::is_smi_double};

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
    pub unsafe fn construct(&self) {
        self.m().stage = Self::COLLECTION;
        self.m().hash_code = 0;
        self.align_pos_size.construct();
        self.m().farjmp_num = 0;
        self.m().farjmps = vector::<JumpInfo, allocator<JumpInfo>>::new();
        self.m().optimizable = false;
        self.may_optimizable_farjmp.construct();
        self.label_farjmp_maps.construct();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.label_farjmp_maps.destroy();
        self.may_optimizable_farjmp.destroy_4();
        self.farjmps.destroy();
        self.align_pos_size.destroy_5();
    }
}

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
    pub unsafe fn is_collecting(&self) -> bool { self.stage == Self::COLLECTION }

    #[inline]
    pub unsafe fn is_optimizing(&self) -> bool { self.stage == Self::OPTIMIZATION }

    #[inline]
    pub unsafe fn set_optimizing(&self) {
        rt::dcheck!(self.is_optimizable());
        self.m().stage = Self::OPTIMIZATION;
    }

    #[inline]
    pub unsafe fn is_optimizable(&self) -> bool { self.optimizable }

    #[inline]
    pub unsafe fn set_optimizable(&self) {
        rt::dcheck!(self.is_collecting());
        self.m().optimizable = true;
    }

    #[inline]
    pub unsafe fn max_align_in_range(&self, from: i32, to: i32) -> i32 {
        let mut max_align: i32 = 0;
        let it = self.align_pos_size.upper_bound_mut::<TreeNodeI32I32ValueType>(from.p());
        while ne(it, self.align_pos_size.end_mut_3()) {
            if it.arrow().first <= to {
                max_align = max_align.max(it.arrow().second);
                it.post_inc(0);
            } else {
                break;
            }
        }
        max_align
    }
}

impl rt::Destroy for JumpOptimizationInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpOptimizationInfo) { JumpOptimizationInfo::destroy(&*this) }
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
    // DCHECK_GE(offset, 0);
    pub unsafe fn offset(self) -> i32 { self.offset }

    #[inline]
    pub unsafe fn set_offset(&self, offset: i32) {
        rt::dcheck!(self.offset < 0);
        self.m().offset = offset;
        rt::dcheck!(self.offset >= 0);
    }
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
            emit_code_comments: FlagValues::CODE_COMMENTS.to_value(),
            is_wasm: false,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerBuffer {
    pub vptr: Ptr<rt::Table>,
}

impl AssemblerBuffer {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(ASSEMBLER_BUFFER_VTABLE)) } }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<AssemblerBufferVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline(always)]
    pub unsafe fn start(&self) -> Ptr<u8> {
        Ptr::new(((*self.p().cast::<Ptr<AssemblerBufferVtable>>()).start)(self.p().raw()))
    }

    #[inline(always)]
    pub unsafe fn size(&self) -> i32 { ((*self.p().cast::<Ptr<AssemblerBufferVtable>>()).size)(self.p().raw()) }

    /// Return a grown copy of this buffer. The contained data is uninitialized.
    /// The data in {this} will still be read afterwards (until {this} is
    /// destructed), but not written.
    #[inline(always)]
    pub unsafe fn grow(&self, new_size: i32) -> unique_ptr<Self, default_delete<Self>> {
        ((*self.p().cast::<Ptr<AssemblerBufferVtable>>()).grow)(self.p().raw(), new_size)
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
    type_info: ptr::null(),
    slots: AssemblerBufferVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        start: |p0| rt::pure_virtual(),
        size: |p0| rt::pure_virtual(),
        grow: |p0, p1| rt::pure_virtual(),
    },
},));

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
    // DCHECK(contains_trusted_pointer());
    pub unsafe fn trusted_pointer_tag(self) -> TrustedPointerTag { self.trusted_pointer_tag }

    #[inline]
    pub unsafe fn for_direct_pointer_slot() -> Self { Self::new(TRUSTED_POINTER_NULL_TAG) }

    #[inline]
    pub unsafe fn new(tag: TrustedPointerTag) -> Self { Self { trusted_pointer_tag: tag } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerBase {
    pub vptr: Ptr<rt::Table>,
    /// The buffer into which code and relocation info are generated.
    pub buffer: unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>,
    /// Cached from {buffer->start()}, for faster access.
    pub buffer_start: Ptr<u8>,
    pub heap_number_requests: forward_list<HeapNumberRequest>,
    /// The program counter, which points into the buffer above and moves forward.
    /// TODO(jkummerow): This should probably have type {Address}.
    pub pc: Ptr<u8>,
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
    pub jump_optimization_info: Ptr<JumpOptimizationInfo>,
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
    pub unsafe fn options(&self) -> Ptr<AssemblerOptions> { self.options.p() }

    #[inline]
    pub unsafe fn predictable_code_size(&self) -> bool { self.predictable_code_size }

    /// Features are usually enabled by CpuFeatureScope, which also asserts that
    /// the features are supported before they are enabled.
    /// IMPORTANT:  is_enabled() should only be used by DCHECKs. For real feature
    /// detection, use is_supported().
    #[inline]
    pub unsafe fn is_enabled(&self, f: CpuFeature) -> bool {
        (self.enabled_cpu_features & 1usize.wrapping_shl(f as u32)) != 0
    }

    #[inline]
    pub unsafe fn enable_cpu_feature(&self, f: CpuFeature) {
        self.m().enabled_cpu_features |= 1usize.wrapping_shl(f as u32);
    }

    #[inline]
    pub unsafe fn jump_optimization_info(&self) -> Ptr<JumpOptimizationInfo> { self.jump_optimization_info }

    #[inline]
    pub unsafe fn set_jump_optimization_info(&self, jump_opt: Ptr<JumpOptimizationInfo>) {
        self.m().jump_optimization_info = jump_opt;
    }

    #[inline]
    pub unsafe fn pc_offset(&self) -> i32 { rt::ptr_diff(self.pc, self.buffer_start) as i32 }

    #[inline]
    pub unsafe fn pc_offset_for_safepoint(&self) -> i32 { self.pc_offset() }

    #[inline]
    pub unsafe fn buffer_start(&self) -> Ptr<u8> { self.buffer.start() }

    #[inline]
    pub unsafe fn buffer_size(&self) -> i32 { self.buffer.size() }

    #[inline]
    pub unsafe fn instruction_size(&self) -> i32 { self.pc_offset() }

    #[inline]
    pub unsafe fn release_buffer(&self) -> unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>> {
        let mut buffer = unique_ptr::new_move(self.buffer.p());
        let _buffer = rt::guard(buffer.p());
        // DCHECK_NULL(buffer);
        // Reset fields to prevent accidental further modifications of the buffer.
        self.m().buffer_start = Ptr::null();
        self.m().pc = Ptr::null();
        core::mem::forget(_buffer);
        buffer
    }

    /// This function is called when code generation is aborted, so that
    /// the assembler could clean up internal data structures.
    #[inline]
    pub unsafe fn aborted_code_generation(&self) {}

    /// Record an inline code comment that can be used by a disassembler.
    /// Use --code-comments to enable.
    #[inline(always)]
    pub unsafe fn record_comment(&self, comment: string_view, loc: SourceLocation) {
        // Set explicit dependency on --code-comments for dead-code elimination in
        // release builds.
        if !FlagValues::CODE_COMMENTS.to_value() {
            return;
        }
        if self.options().emit_code_comments {
            rt::scoped!(string, comment_str = string::with_string_view(comment, rt::zeroed!(allocator<i8>)));
            if loc.to_bool() {
                rt::object!(string, t = loc.to_string());
                rt::object!(string, t_2 = add_str(c" - ".p(), t));
                comment_str.add_assign(t_2);
            }
            self.code_comments_writer
                .add(self.pc_offset() as u32, Ptr::to(&mut rt::scoped(string::new_move(comment_str.p())).0));
        }
    }

    #[inline(always)]
    pub unsafe fn record_cfi(&self, comment: string_view) {
        // TODO(olivf): Have a dedicated table for CFI instead of putting it into
        // the code comments.
        let a = self.pc_offset() as u32;
        rt::scoped!(string, t = string::with_string_view(comment, rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = add_str(c"CFI:".p(), t.p()));
        self.code_comments_writer.add(a, t_2);
    }

    /// The minimum buffer size. Should be at least two times the platform-specific
    /// {Assembler::GAP}.
    pub const MINIMAL_BUFFER_SIZE: i32 = 128;

    /// The default buffer size used if we do not know the final size of the
    /// generated code.
    pub const DEFAULT_BUFFER_SIZE: i32 = 4 * KB;

    #[inline]
    pub unsafe fn js_dispatch_handles(&self) -> Ptr<VectorJSDispatchHandle> { self.js_dispatch_handles.p() }

    #[inline]
    pub unsafe fn should_record_reloc_info(&self, rmode: RelocInfoMode) -> bool {
        rt::dcheck!(!RelocInfo::is_no_info(rmode));
        // Don't record reloc info that will never be used. This applies to certain
        // reference types that are only needed for (de)serialization and are never
        // updated by the GC. Omitting reloc info in this cases reduce the amount of
        // memory used. This memory optimization is overriden when debug feature
        // that need to track all references are enabled.
        if RelocInfo::is_only_for_serializer(rmode)
            && !self.options().record_reloc_info_for_serialization
            && !FlagValues::DEBUG_CODE.to_value()
            && !FlagValues::SLOW_DEBUG_CODE.to_value()
            && !FlagValues::VALIDATE_GENERATED_CODE.to_value()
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
    type_info: ptr::null(),
    slots: AssemblerBaseVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            Malloced::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        aborted_code_generation: |p0| unsafe { (*p0).aborted_code_generation() },
        patch_in_heap_number_request: |p0, p1, p2| rt::pure_virtual(),
    },
},));

rt::derives!(AssemblerBase as Malloced);

/// Enable a specified feature within a scope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuFeatureScope {
    pub _empty: u8,
}

impl CpuFeatureScope {
    #[inline]
    pub unsafe fn new(assembler: Ptr<AssemblerBase>, f: CpuFeature) -> Self { Self { _empty: 0 } }
}

rt::forward!(CpuFeatureScope as New<AssemblerBase, CpuFeature>: new(assembler: Ptr<AssemblerBase>, f: CpuFeature) -> Self = Self::new);

impl AssemblerOptions {
    // The original source code covered by the above license above has been
    // modified significantly by Google Inc.
    // Copyright 2012 the V8 project authors. All rights reserved.

    pub unsafe fn default(isolate: Ptr<Isolate>) -> Self {
        let mut options = Self::new();
        let serializer = isolate.serializer_enabled();
        let generating_embedded_builtin = isolate.is_generating_embedded_builtins();
        options.record_reloc_info_for_serialization = serializer;
        options.enable_root_relative_access = !serializer && !generating_embedded_builtin;
        options.generating_embedded_builtin = generating_embedded_builtin;
        options.code_range_base = isolate.heap_mut().code_range_base();
        // Serialization of NEAR_BUILTIN_ENTRY reloc infos is not supported yet.
        let short_builtin_calls = isolate.is_short_builtin_calls_enabled()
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

rt::derives!(DefaultAssemblerBuffer, base: AssemblerBuffer);

impl DefaultAssemblerBuffer {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<DefaultAssemblerBufferVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(DEFAULT_ASSEMBLER_BUFFER_VTABLE));
        self.buffer.destroy();
        AssemblerBuffer::destroy(self);
    }

    #[inline]
    pub unsafe fn new(size: i32) -> Self {
        let mut this = Self { base: AssemblerBuffer::new(), buffer: rt::room!(UniqueArray<u8>) };
        this.vptr = Ptr::new(rt::table!(DEFAULT_ASSEMBLER_BUFFER_VTABLE));
        UniqueArray::new_for_overwrite(this.buffer.p(), AssemblerBase::MINIMAL_BUFFER_SIZE.max(size) as usize);
        this
    }

    #[inline]
    pub unsafe fn start(&self) -> Ptr<u8> { self.buffer.begin() }

    #[inline]
    pub unsafe fn size(&self) -> i32 { self.buffer.size() as i32 }

    #[inline]
    // DCHECK_LT(size(), new_size);
    pub unsafe fn grow(&self, new_size: i32) -> unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>> {
        unique_ptr::<AssemblerBuffer, default_delete<AssemblerBuffer>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique::<_, unique_ptr<Self, default_delete<Self>>>(Self::new(new_size))).0,
        ))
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
        type_info: ptr::null(),
        slots: DefaultAssemblerBufferVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            start: |p0| unsafe { (*p0).start().raw() },
            size: |p0| unsafe { (*p0).size() },
            grow: |p0, p1| unsafe { (*p0).grow(p1) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalAssemblerBufferImpl {
    pub base: AssemblerBuffer,
    pub start: Ptr<u8>,
    pub size: i32,
}

rt::derives!(ExternalAssemblerBufferImpl, base: AssemblerBuffer);

impl ExternalAssemblerBufferImpl {
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<ExternalAssemblerBufferImplVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { AssemblerBuffer::destroy(self); }

    #[inline]
    pub unsafe fn new(start: Ptr<u8>, size: i32) -> Self {
        let mut this = Self { base: AssemblerBuffer::new(), start, size };
        this.vptr = Ptr::new(rt::table!(EXTERNAL_ASSEMBLER_BUFFER_IMPL_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn start(&self) -> Ptr<u8> { self.start }

    #[inline]
    pub unsafe fn size(&self) -> i32 { self.size }

    #[inline]
    pub unsafe fn grow(&self, new_size: i32) -> unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>> {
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
        type_info: ptr::null(),
        slots: ExternalAssemblerBufferImplVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ExternalAssemblerBufferImpl::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            start: |p0| unsafe { (*p0).start().raw() },
            size: |p0| unsafe { (*p0).size() },
            grow: |p0, p1| unsafe { (*p0).grow(p1) },
        },
    },));

rt::thread_local! { pub static TLS_SINGLETON_STORAGE: [i8; size_of::<ExternalAssemblerBufferImpl>()]; }

rt::thread_local! { pub static TLS_SINGLETON_TAKEN: bool; }

impl ExternalAssemblerBufferImpl {
    pub unsafe fn operator_new(count: usize) -> Ptr<rt::c_void> {
        rt::dcheck!(count == size_of::<Self>());
        if !*TLS_SINGLETON_TAKEN.p() {
            *TLS_SINGLETON_TAKEN.p().m() = true;
            return TLS_SINGLETON_STORAGE.p().cast();
        }
        rt::operator_new(count)
    }

    pub unsafe fn operator_delete(ptr: Ptr<rt::c_void>) {
        if ptr == TLS_SINGLETON_STORAGE.p().cast() {
            rt::dcheck!(*TLS_SINGLETON_TAKEN.p());
            *TLS_SINGLETON_TAKEN.p().m() = false;
            return;
        }
        rt::operator_delete(ptr);
    }
}

pub unsafe fn external_assembler_buffer(
    start: Ptr<rt::c_void>,
    size: i32,
) -> unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>> {
    unique_ptr::<AssemblerBuffer, default_delete<AssemblerBuffer>>::from_unique_ptr(Ptr::to(
        &mut rt::scoped(make_unique_with_args_external_assembler_buffer_impl(start.cast(), size)).0,
    ))
}

pub unsafe fn new_assembler_buffer(size: i32) -> unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>> {
    unique_ptr::<AssemblerBuffer, default_delete<AssemblerBuffer>>::from_unique_ptr(Ptr::to(
        &mut rt::scoped(make_unique::<_, unique_ptr<DefaultAssemblerBuffer, default_delete<DefaultAssemblerBuffer>>>(
            DefaultAssemblerBuffer::new(size),
        ))
        .0,
    ))
}

impl AssemblerBase {
    pub unsafe fn construct(
        &self,
        options: Ptr<AssemblerOptions>,
        mut buffer: unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>,
    ) {
        let _buffer = rt::guard(buffer.p());
        self.m().vptr = Ptr::new(rt::table!(ASSEMBLER_BASE_VTABLE));
        self.m().buffer = unique_ptr::new_move(buffer.p());
        self.m().heap_number_requests = <forward_list<HeapNumberRequest>>::new();
        self.m().code_comments_writer = CodeCommentsWriter::new();
        self.m().code_targets = VectorCode::new();
        self.m().embedded_objects = VectorHeapObjectHandle::new();
        self.m().embedded_objects_map = UnorderedMapUsizeHeapObject::new();
        self.m().js_dispatch_handles = VectorJSDispatchHandle::new();
        self.m().options = *options;
        self.m().enabled_cpu_features = 0;
        self.m().predictable_code_size = false;
        self.m().constant_pool_available = false;
        self.m().jump_optimization_info = Ptr::null();
        if !self.buffer.to_bool() {
            self.buffer
                .assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(new_assembler_buffer(Self::DEFAULT_BUFFER_SIZE)).0));
        }
        self.m().buffer_start = self.buffer.start();
        self.m().pc = self.buffer_start;
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(ASSEMBLER_BASE_VTABLE));
        self.js_dispatch_handles.destroy();
        self.embedded_objects_map.destroy_2();
        self.embedded_objects.destroy();
        self.code_targets.destroy();
        self.code_comments_writer.destroy();
        self.heap_number_requests.destroy();
        self.buffer.destroy::<(), (), (), ()>();
    }

    pub unsafe fn compute_new_buffer_size(&self, strategy: BufferGrowthStrategy) -> i32 {
        let old_size = self.buffer_size();
        let new_size_64: isize = if matches!(strategy, BufferGrowthStrategy::Double) {
            (2 * old_size as i64) as isize
        } else {
            ((2 * old_size as i64) as isize).min(old_size as isize + (1 * MB) as isize)
        };
        if new_size_64 > Self::MAXIMAL_BUFFER_SIZE as isize {
            V8::fatal_process_out_of_memory(Ptr::null(), c"Assembler::GrowBuffer".p(), NO_OOM_DETAILS.p());
        }
        rt::dcheck!(new_size_64 <= MAX_INT as isize);
        new_size_64 as i32
    }

    /// Debugging
    pub unsafe fn print(&self, isolate: Ptr<Isolate>) {
        rt::object!(os = StdoutStream::construct());
        Disassembler::decode(isolate, os.cast(), self.buffer_start, self.pc, CodeReference::new(), NULL_ADDRESS, 0);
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
    pub unsafe fn construct(&self, heap_number: f64, offset: i32) {
        self.m().offset = offset;
        self.m().value = heap_number;
        rt::dcheck!(!is_smi_double(self.value));
    }
}

impl Assembler {
    // Platform specific but identical code for all the platforms.

    /// Record a deoptimization reason that can be used by a log or cpu profiler.
    /// Use --trace-deopt to enable.
    pub unsafe fn record_deopt_reason(
        &self,
        reason: DeoptimizeReason,
        node_id: u32,
        position: SourcePosition,
        id: i32,
    ) {
        if position.is_known() {
            EnsureSpace::new(self.p());
            self.record_reloc_info(RelocInfoMode::DEOPT_SCRIPT_OFFSET, position.script_offset() as isize);
            self.record_reloc_info(RelocInfoMode::DEOPT_INLINING_ID, position.inlining_id() as isize);
        }
        EnsureSpace::new(self.p());
        self.record_reloc_info(RelocInfoMode::DEOPT_REASON, reason as isize);
        self.record_reloc_info(RelocInfoMode::DEOPT_ID, id as isize);
    }

    /// Insert the smallest number of zero bytes possible to align the pc offset
    /// to a multiple of m. m must be a power of 2 (>= 2).
    pub unsafe fn data_align(&self, m: i32) {
        rt::dcheck!(m >= 2 && is_power_of_two_i32(m));
        while (self.pc_offset() & m.wrapping_sub(1)) != 0 {
            // Pad with 0xcc (= int3 on ia32 and x64); the primary motivation is that
            // the disassembler expects to find valid instructions, but this is also
            // nice from a security point of view.
            self.db(0xcc);
        }
    }
}

impl AssemblerBase {
    /// {request_heap_number} records the need for a future heap number allocation,
    /// code stub generation or string allocation. After code assembly, each
    /// platform's {Assembler::allocate_and_install_requested_heap_numbers} will
    /// allocate these objects and place them where they are expected (determined
    /// by the pc offset associated with each request).
    pub unsafe fn request_heap_number(&self, request: HeapNumberRequest) {
        request.set_offset(self.pc_offset());
        self.heap_number_requests.push_front(request.p());
    }

    pub unsafe fn allocate_and_install_requested_heap_numbers(&self, isolate: Ptr<LocalIsolate>) {
        // DCHECK_IMPLIES(isolate == nullptr, heap_number_requests.empty());
        // {previous_requests} is a cache of HeapNumbers that have already been
        // requested. It is keyed on uint64_t rather than doubles to avoid undefined
        // behavior when NaN is used as a key (where the uint64_t are just bitcasts
        // from the doubles).
        rt::scoped!(FlatHashMapHeapNumber, previous_requests = FlatHashMapHeapNumber::new());
        let begin = self.heap_number_requests.begin_mut();
        let end = self.heap_number_requests.end_mut();
        while crate::lib::forward_list::ne(begin, end) {
            let request = begin.deref();
            let object: Handle_2<HeapNumber>;
            if V8_FLAGS.deduplicate_heap_number_requests.to_value() {
                let cache_key = bit_cast::<usize, _>(Ptr::to(&mut request.heap_number()));
                let it = raw_hash_set_2::<FlatHashMapPolicy<usize, Handle_2<HeapNumber>>>::find_mut::<
                    usize,
                    map_slot_type<usize, Handle_2<HeapNumber>>,
                    Hash<usize>,
                >(&previous_requests, cache_key.p());
                if ne_2(
                    it.p(),
                    Ptr::to(&mut raw_hash_set_2::<FlatHashMapPolicy<usize, Handle_2<HeapNumber>>>::end_mut::<
                        map_slot_type<usize, Handle_2<HeapNumber>>,
                    >(&previous_requests)),
                ) {
                    object = it.arrow().second;
                } else {
                    object = isolate.factory().new_heap_number_old(request.heap_number());
                    raw_hash_set_2::<FlatHashMapPolicy<usize, Handle_2<HeapNumber>>>::insert::<
                        pair<usize, Handle_2<HeapNumber>>,
                        map_slot_type<usize, Handle_2<HeapNumber>>,
                        Hash<usize>,
                    >(&previous_requests, pair::with_u1(cache_key, object));
                }
            } else {
                object = isolate.factory().new_heap_number_old(request.heap_number());
            }
            let pc = (self.buffer_start.raw() as usize).wrapping_add((*request).offset() as usize);
            self.p().cast::<Assembler>().patch_in_heap_number_request(pc, object);
            begin.inc();
        }
    }

    /// Add 'target' to the {code_targets} vector, if necessary, and return the
    /// offset at which it is stored.
    pub unsafe fn add_code_target(&self, target: Handle_2<Code>) -> i32 {
        let current = self.code_targets.size() as i32;
        if current > 0 && !target.base.is_null() && self.code_targets.back_mut().base.address() == target.base.address()
        {
            // Optimization if we keep jumping to the same code target.
            current - 1
        } else {
            self.code_targets.push_back_copy(target);
            current
        }
    }

    // DCHECK_LT(static_cast<size_t>(code_target_index), code_targets.size());
    pub unsafe fn get_code_target(&self, code_target_index: isize) -> Handle_2<Code> {
        *self.code_targets.index(code_target_index as usize)
    }

    pub unsafe fn add_embedded_object(&self, object: Handle_2<HeapObject>) -> usize {
        let current = self.embedded_objects.size();
        // Do not deduplicate invalid handles, they are to heap object requests.
        if !object.base.is_null() {
            let entry = self.embedded_objects_map.find_mut_2(object.p());
            if !eq(entry, self.embedded_objects_map.end_mut()) {
                return entry.second;
            }
            *self.embedded_objects_map.index_copy_2(object.p()).m() = current;
        }
        self.embedded_objects.push_back_copy(object);
        current
    }

    // DCHECK_LT(index, embedded_objects.size());
    pub unsafe fn get_embedded_object(&self, index: usize) -> Handle_2<HeapObject> {
        *self.embedded_objects.index(index)
    }

    pub unsafe fn record_js_dispatch_handle(&self, handle: JSDispatchHandle, argument_count: u16) {
        self.js_dispatch_handles.push_back_move(pair::with_u1(handle, argument_count));
    }
}

impl Assembler {
    pub unsafe fn write_code_comments(&self) -> i32 {
        if self.code_comments_writer.entry_count() == 0 {
            return 0;
        }
        let offset = self.pc_offset();
        self.code_comments_writer.emit(self.p());
        let size = self.pc_offset().wrapping_sub(offset);
        rt::dcheck!(size as i128 == self.code_comments_writer.section_size() as i128);
        size
    }
}
