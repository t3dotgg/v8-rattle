// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/frames-inl.h, src/execution/frames.cc, src/execution/frames.h

use crate::builtin_definitions::builtin;
use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::include::v8_internal::{kHeapObjectTag, kHeapObjectTagMask, kNullAddress, kSmiTag, kSmiTagMask, kSmiTagSize};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::{__Cr_get_T_610_df36d, pair_Tagged_Code_i32, pair_Tagged_GcSafeCode_i32};
use crate::lib::__vector::vector::{
    vector_Handle_SharedFunctionInfo, vector_Tagged_SharedFunctionInfo, vector_WasmFunction,
};
use crate::lib::sstream::ostringstream;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{
    tuple_SourcePosition_i32, tuple_Tagged_AbstractCode_i32, tuple_Tagged_AbstractCode_ref_i32_ref,
    tuple_Tagged_Code_ref_i32_ref, tuple_Tagged_GcSafeCode_ref_i32_ref,
};
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::_IO_FILE;
use crate::opaque::AllowAllocationTag;
use crate::src::api::api_natives::ApiNatives;
use crate::src::base::bounds::base_IsInRange_T_T_T_20_3e54d;
use crate::src::base::flags::base_op_and_T_T_26ac5;
use crate::src::base::hashing::hash32;
use crate::src::base::logging::{
    CmpLEImpl_i32_i32, CmpNEImpl_usize_i32, V8_Fatal, base_CmpEQImpl_T_T_424_a50cb, base_CmpEQImpl_T_T_424_f7a63,
};
use crate::src::base::macros::base_bit_cast_T_144_2b5b3;
use crate::src::base::memory::Memory;
use crate::src::base::small_vector::{SmallVector_FrameSummary_3, base_kInlineSize_c63ae};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::handler_table::{HandlerTable, HandlerTable_CatchPrediction};
use crate::src::codegen::interface_descriptors::{CallInterfaceDescriptor, CallInterfaceDescriptorData};
use crate::src::codegen::machine_type::{IsAnyTagged, machine_representation};
use crate::src::codegen::maglev_safepoint_table::{MaglevSafepointEntry, MaglevSafepointTable};
use crate::src::codegen::register_configuration::RegisterConfiguration;
use crate::src::codegen::safepoint_table::{SafepointEntry, SafepointTable};
use crate::src::codegen::safepoint_table_base::SafepointEntryBase;
use crate::src::codegen::signature::Signature;
use crate::src::codegen::x64::register_x64::{ArgumentPaddingSlots, Register};
use crate::src::common::assert_scope::{AllowSideEffectsInInterruptHandler, internal_PerThreadAssertScopeEmpty_a2f5d};
use crate::src::common::code_memory_access::{ThreadIsolation, thread_isolation_jit_allocation_type};
use crate::src::common::globals::{
    CODE_SPACE, DeoptimizeKind, StackFrameId, allocation_type, deoptimize_kind, kAcquireLoad, kBitsPerByte,
    kDontAdaptArgumentsSentinel, kDoubleSize, kFunctionEntryBytecodeOffset, kJSArgcReceiverSlots, kNoSourcePosition,
    kPCOnStackSize, kRelaxedLoad, kSystemPointerSize,
};
use crate::src::common::ptr_compr::{MainCage, V8HeapCompressionSchemeImpl};
use crate::src::copies::base::bits::{CountTrailingZeros_u32_32, CountTrailingZeros_u8_8};
use crate::src::copies::base::logging::{CmpEQImpl_5af9, CmpEQImpl_6c20, CmpNEImpl_u16_u16};
use crate::src::copies::base::macros::IsAligned_usize_i32;
use crate::src::copies::lib::__algorithm::reverse::reverse_FrameSummary_ptr;
use crate::src::copies::lib::tuple::{
    get_0_SourcePosition_i32, get_0_i32_bool_SourcePosition_1102, get_0_i32_bool_SourcePosition_1110,
    get_1_SourcePosition_i32, get_1_i32_bool_SourcePosition_1110, get_2_i32_bool_SourcePosition_1110,
    tie_Tagged_AbstractCode_i32, tie_Tagged_Code_i32, tie_Tagged_GcSafeCode_i32,
};
use crate::src::debug::debug_wasm_objects::GetWasmFunctionDebugName;
use crate::src::deoptimizer::deoptimize_reason::lazy_deoptimize_reason;
use crate::src::deoptimizer::deoptimizer::Deoptimizer;
use crate::src::deoptimizer::translated_state::{
    TranslatedFrame, TranslatedFrame_iterator, TranslatedState, TranslatedValue,
};
use crate::src::deoptimizer::translation_opcode::{
    IsTranslationInterpreterFrameOpcode, IsTranslationJsFrameOpcode, TranslationOpcodeOperandCount, translation_opcode,
};
use crate::src::execution::frame_constants::{
    ApiAccessorExitFrameConstants, ApiCallbackExitFrameConstants, ApiConstructExitFrameConstants,
    BuiltinContinuationFrameConstants, BuiltinExitFrameConstants, BuiltinFrameConstants, CWasmEntryFrameConstants,
    CommonFrameConstants, ConstructFrameConstants, ExitFrameConstants, FastConstructFrameConstants,
    InterpreterFrameConstants, StandardFrameConstants, TypedFrameConstants, UnoptimizedFrameConstants,
    WasmFrameConstants, WasmJspiFrameConstants, WasmToJSWrapperConstants,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::execution::pointer_authentication::PointerAuthentication;
use crate::src::execution::thread_local_top::ThreadLocalTop;
use crate::src::execution::vm_state::ExternalCallbackScope;
use crate::src::execution::x64::frame_constants_x64::{
    EntryFrameConstants, WasmDebugBreakFrameConstants, WasmLiftoffSetupFrameConstants,
    WasmLiftoffSetupFrameConstants_kParameterSpillsOffset,
};
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle, DirectHandle_Union_SharedFunctionInfo_Script, Handle, direct_handle_Object, handle_HeapObject,
    internal_direct_handle_T_Isolate_ptr_140_6c2a3, internal_handle_T_Isolate_ptr_72_3c72b,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::ic::ic_stats::ICStats;
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{
    Cast_HeapObject_Object_Tagged, internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d1ea1,
    internal_Cast_T_SourceLocation_520_d4b93, internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15,
    internal_Cast_Tagged_Object_SourceLocation_520_19179, internal_TrustedCast_T_SourceLocation_390_8b37f,
    internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb, internal_UncheckedCast_Tagged_HeapObject_244_eea31,
};
use crate::src::objects::code::{Code, GcSafeCode};
use crate::src::objects::code_kind::{CodeKindCanDeoptimize, CodeKindToMarker, code_kind};
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::debug_objects::StackFrameInfo;
use crate::src::objects::deoptimization_data::{
    DeoptTranslationIterator, DeoptimizationData, DeoptimizationFrameTranslation_Iterator_, DeoptimizationLiteralArray,
};
use crate::src::objects::heap_object::{
    HeapObject, IsContext, IsJSFunction, IsJSFunction_Tagged_HeapObject, IsScript, IsString,
};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSGlobalProxy;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::objects::{Object, ObjectAddressForHashing, ShortPrint__IO_FILE_ptr};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::IsUndefined;
use crate::src::objects::scope_info::{ScopeInfo, ScopeInfo_LocalNamesRange, ScopeInfo_LocalNamesRange_Iterator_, op_ne};
use crate::src::objects::script::{Script, Script_PositionInfo, script_offset_flag};
use crate::src::objects::shared_function_info::{SharedFunctionInfo, SourceCodeOf, op_shl_SourceCodeOf_ref};
use crate::src::objects::slots::{FullObjectSlot, SlotBase_FullObjectSlot_usize_8, internal_kSlotDataSize_e5c4a};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, Tagged_Smi, internal_Tagged_c3d49};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::visitors::{RootVisitor, RootVisitor_vtable, root};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::snapshot::embedded::embedded_data::{EmbeddedData, OffHeapInstructionStream};
use crate::src::strings::string_stream::StringStream;
use crate::src::utils::utils::{BytecodeOffset, PrintF__IO_FILE_ptr};
use crate::src::wasm::stacks::{JumpBuffer, StackMemory, StackMemory_StackSwitchInfo};
use crate::src::wasm::value_type::{CanonicalSig, CanonicalValueType, ValueType, kWasmI32, kWasmI64};
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode, WasmCodeManager, WasmCodeRefScope};
use crate::src::wasm::wasm_constants::kAnonymousFuncIndex;
use crate::src::wasm::wasm_engine::{GetWasmCodeManager, GetWasmStackEntryWrapperCache};
use crate::src::wasm::wasm_linkage::{
    LinkageLocationAllocator, kFpParamRegisters, kGpParamRegisters, kSimd128ParamRegisters,
};
use crate::src::wasm::wasm_module::GetSourcePosition;
use crate::src::wasm::wasm_objects::{
    WasmExportedFunctionData, WasmImportData, WasmInstanceObject, WasmModuleObject, WasmTrustedInstanceData,
};
use crate::src::wasm::wasm_stack_wrapper_cache::{StackEntryWrapperCacheKey, StackEntryWrapperCacheKey_Hash};
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperCache;

// Include the non-inl header before the rest of the headers.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerToCodeCache {
    pub isolate_: *mut Isolate,
    pub cache_: [InnerPointerToCodeCache_Entry; InnerPointerToCodeCache::kInnerPointerToCodeCacheSize as usize],
}

impl InnerPointerToCodeCache {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        rt::destroy_array(
            &raw mut (*this).cache_ as *mut InnerPointerToCodeCache_Entry,
            rt::len(&raw const (*this).cache_),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InnerPointerToCodeCache_Entry {
    pub inner_pointer: usize,
    /// TODO(jkummerow): The std::optional needs 8 bytes to store presence of
    /// the value; we could just use Smi::zero() as sentinel instead.
    pub code: __Cr_optional_15d95<internal_Tagged_c3d49<GcSafeCode>>,
    pub safepoint_kind: InnerPointerToCodeCache_Entry_Kind,
    pub safepoint_entry: SafepointEntry,
}

impl InnerPointerToCodeCache_Entry {
    #[inline(always)]
    pub unsafe fn maglev_safepoint_entry(&self) -> *mut MaglevSafepointEntry {
        (&raw const *self as *mut u8).add(32) as *mut MaglevSafepointEntry
    }
}

impl rt::Destroy for InnerPointerToCodeCache_Entry {
    #[inline(always)]
    unsafe fn destroy(this: *mut InnerPointerToCodeCache_Entry) { InnerPointerToCodeCache_Entry::dtor(this) }
}

pub type InnerPointerToCodeCache_Entry_Kind = u32;
impl InnerPointerToCodeCache_Entry {
    pub const kSafepoint: InnerPointerToCodeCache_Entry_Kind = 0;
    pub const kMaglevSafepoint: InnerPointerToCodeCache_Entry_Kind = 1;

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            inner_pointer: kNullAddress,
            code: __Cr_optional_15d95::<internal_Tagged_c3d49<GcSafeCode>>::__Cr_new_0c043(),
            safepoint_kind: Self::kSafepoint,
            safepoint_entry: SafepointEntry::new(),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).safepoint_kind == Self::kSafepoint {
            SafepointEntry::dtor(&raw mut (*this).safepoint_entry);
        }
    }

    #[inline]
    pub unsafe fn safepoint_is_initialized(this: *const Self) -> bool {
        if (*this).safepoint_kind == Self::kSafepoint {
            (*this).safepoint_entry.base.is_initialized()
        } else {
            (*(*this).maglev_safepoint_entry()).base.is_initialized()
        }
    }

    #[inline]
    pub unsafe fn ToSafepoint(this: *mut Self) {
        if (*this).safepoint_kind == Self::kSafepoint {
            return;
        }
        rt::new_at(&raw mut (*this).safepoint_entry, SafepointEntry::new());
        (*this).safepoint_kind = Self::kSafepoint;
    }

    #[inline]
    pub unsafe fn ToMaglevSafepoint(this: *mut Self) {
        if (*this).safepoint_kind == Self::kMaglevSafepoint {
            return;
        }
        SafepointEntry::dtor(&raw mut (*this).safepoint_entry);
        rt::new_at((*this).maglev_safepoint_entry(), MaglevSafepointEntry::new());
        (*this).safepoint_kind = Self::kMaglevSafepoint;
    }

    #[inline]
    pub unsafe fn ResetSafepoint(this: *mut Self) {
        if (*this).safepoint_kind == Self::kSafepoint {
            SafepointEntryBase::Reset(&raw mut (*this).safepoint_entry.base);
        } else {
            SafepointEntryBase::Reset((*this).maglev_safepoint_entry() as *mut SafepointEntryBase);
        }
    }
}

impl InnerPointerToCodeCache {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate;
        rt::construct_array(
            &raw mut (*this).cache_ as *mut InnerPointerToCodeCache_Entry,
            rt::len(&raw const (*this).cache_),
            |e_1| *e_1 = InnerPointerToCodeCache_Entry::new(),
        );
    }

    #[inline]
    pub unsafe fn Flush(this: *mut Self) {
        for slot in rt::each_in(&raw mut (*this).cache_) {
            if (*slot).safepoint_kind == InnerPointerToCodeCache_Entry::kSafepoint {
                SafepointEntry::ReleaseData(&raw mut (*slot).safepoint_entry);
                SafepointEntryBase::Reset(&raw mut (*slot).safepoint_entry.base);
            } else {
                SafepointEntryBase::Reset((*slot).maglev_safepoint_entry() as *mut SafepointEntryBase);
            }
            (*slot).inner_pointer = kNullAddress;
        }
    }

    #[inline]
    pub unsafe fn cache(this: *mut Self, index: i32) -> *mut InnerPointerToCodeCache_Entry {
        (&raw mut (*this).cache_ as *mut InnerPointerToCodeCache_Entry).offset(index as isize)
    }

    pub const kInnerPointerToCodeCacheSize: i32 = 1024;
}

impl StackHandler {
    /// Get the address of this stack handler.
    #[inline]
    pub unsafe fn address(this: *const Self) -> usize { this as *mut Self as usize }

    /// Get the next stack handler in the chain.
    #[inline]
    pub unsafe fn next(this: *const Self) -> *mut Self {
        let offset = StackHandlerConstants::kNextOffset;
        Self::FromAddress(*Memory::<usize>(Self::address(this).wrapping_add(offset as usize)))
    }

    /// Get the next stack handler, as an Address. This is safe to use even
    /// when the next handler is null.
    #[inline]
    pub unsafe fn next_address(this: *const Self) -> usize {
        *Memory::<usize>(Self::address(this).wrapping_add(StackHandlerConstants::kNextOffset as usize))
    }

    /// Conversion support.
    #[inline]
    pub unsafe fn FromAddress(address: usize) -> *mut Self { address as *mut Self }
}

impl StackFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self {
            vptr: &raw const StackFrame_VTABLE.0.0.slots as *const rt::Table,
            iterator_: iterator,
            isolate_: std::ptr::null_mut::<Isolate>(),
            state_: rt::room!(StackFrame_State),
        };
        this.isolate_ = StackFrameIteratorBase::isolate(this.iterator_);
        this.state_ = StackFrame_State::new();
        this
    }

    /// Get the top handler from the current stack iterator.
    #[inline]
    pub unsafe fn top_handler(this: *const Self) -> *mut StackHandler {
        StackFrameIteratorBase::handler((*this).iterator_)
    }

    #[inline]
    pub unsafe fn pc(this: *const Self) -> usize { Self::ReadPC(Self::pc_address(this)) }

    /// Skip authentication of the PC, when using CFI. Used in the profiler, where
    /// in certain corner-cases we do not use an address on the stack, which would
    /// be signed, as the PC of the frame.
    #[inline]
    pub unsafe fn unauthenticated_pc(this: *const Self) -> usize {
        Self::unauthenticated_pc_usize_ptr(Self::pc_address(this))
    }

    #[inline]
    pub unsafe fn unauthenticated_pc_usize_ptr(pc_address: *mut usize) -> usize { *pc_address }

    /// Conditionally calls either pc() or unauthenticated_pc() based on whether
    /// this is fast C call stack frame.
    #[inline]
    pub unsafe fn maybe_unauthenticated_pc(this: *const Self) -> usize {
        if !Self::InFastCCall(this) && !Self::is_profiler_entry_frame(this) && !Self::is_stack_exit_frame(this) {
            // Here the pc_address() is on the stack and properly authenticated.
            Self::pc(this)
        } else {
            // For fast C calls pc_address() points into IsolateData and the pc in there
            // is unauthenticated. For the profiler, the pc_address of the first visited
            // frame is also not written by a call instruction.
            // For wasm stacks, the exit frame's pc is stored in the jump buffer
            // unsigned.
            Self::unauthenticated_pc_usize_ptr(Self::pc_address(this))
        }
    }

    #[inline]
    pub unsafe fn ReadPC(pc_address: *mut usize) -> usize {
        PointerAuthentication::AuthenticatePC(pc_address, kSystemPointerSize as u32)
    }

    /// Resolves pc_address through the resolution address function if one is set.
    #[inline]
    pub unsafe fn ResolveReturnAddressLocation(pc_address: *mut usize) -> *mut usize {
        if (*StackFrame_return_address_location_resolver_.p()).is_none() {
            pc_address
        } else {
            rt::known(*StackFrame_return_address_location_resolver_.p())(pc_address as usize) as *mut usize
        }
    }
}

impl TypedFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: CommonFrame::new(iterator) };
        this.base.base.vptr = &raw const TypedFrame_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl CommonFrameWithJSLinkage {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: CommonFrame::new(iterator) };
        this.base.base.vptr = &raw const CommonFrameWithJSLinkage_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl TypedFrameWithJSLinkage {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: CommonFrameWithJSLinkage::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const TypedFrameWithJSLinkage_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl NativeFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: TypedFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) = &raw const NativeFrame_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl EntryFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: TypedFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) = &raw const EntryFrame_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ConstructEntryFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: EntryFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) = &raw const ConstructEntryFrame_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ExitFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: TypedFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) = &raw const ExitFrame_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl BuiltinExitFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: ExitFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) = &raw const BuiltinExitFrame_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn receiver_slot_object(this: *const Self) -> Tagged_Object {
        Tagged_Object::new_usize(*Memory::<usize>(
            StackFrame::fp(this as *const StackFrame).wrapping_add(BuiltinExitFrameConstants::kReceiverOffset as usize),
        ))
    }

    #[inline]
    pub unsafe fn argc_slot_object(this: *const Self) -> Tagged_Object {
        Tagged_Object::new_usize(*Memory::<usize>(
            StackFrame::fp(this as *const StackFrame).wrapping_add(BuiltinExitFrameConstants::kArgcOffset as usize),
        ))
    }

    #[inline]
    pub unsafe fn target_slot_object(this: *const Self) -> Tagged_Object {
        Tagged_Object::new_usize(*Memory::<usize>(
            StackFrame::fp(this as *const StackFrame).wrapping_add(BuiltinExitFrameConstants::kTargetOffset as usize),
        ))
    }

    #[inline]
    pub unsafe fn new_target_slot_object(this: *const Self) -> Tagged_Object {
        Tagged_Object::new_usize(*Memory::<usize>(
            StackFrame::fp(this as *const StackFrame)
                .wrapping_add(BuiltinExitFrameConstants::kNewTargetOffset as usize),
        ))
    }
}

impl ApiCallbackExitFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: ExitFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const ApiCallbackExitFrame_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn context(this: *const Self) -> Tagged_Object {
        Tagged_Object::new_usize(*Memory::<usize>(
            StackFrame::fp(this as *const StackFrame)
                .wrapping_add(ApiCallbackExitFrameConstants::kContextOffset as usize),
        ))
    }

    #[inline]
    pub unsafe fn target_slot(this: *const Self) -> FullObjectSlot {
        FullObjectSlot::new_usize(
            StackFrame::fp(this as *const StackFrame)
                .wrapping_add(ApiCallbackExitFrameConstants::kTargetOffset as usize),
        )
    }

    #[inline]
    pub unsafe fn receiver(this: *const Self) -> Tagged_Object {
        Tagged_Object::new_usize(*Memory::<usize>(
            StackFrame::fp(this as *const StackFrame)
                .wrapping_add(ApiCallbackExitFrameConstants::kReceiverOffset as usize),
        ))
    }

    /// ApiCallbackExitFrame might contain either FunctionTemplateInfo or
    /// JSFunction in the function slot.
    #[inline]
    pub unsafe fn target(this: *const Self) -> Tagged_HeapObject {
        let function = Self::target_slot(this).op_deref();
        Cast_HeapObject_Object_Tagged(function, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn set_target(this: *const Self, function: Tagged_HeapObject) {
        Self::target_slot(this).store(Tagged_Object::new_TaggedImpl_1_usize(function.base));
    }

    #[inline]
    pub unsafe fn ComputeParametersCount(this: *const Self) -> u32 {
        let argc = *Memory::<usize>(
            StackFrame::fp(this as *const StackFrame)
                .wrapping_add(ApiCallbackExitFrameConstants::kFCIArgcOffset as usize),
        ) as i32;
        argc as u32
    }

    #[inline]
    pub unsafe fn GetParameter(this: *const Self, i: i32) -> Tagged_Object {
        let offset =
            ApiCallbackExitFrameConstants::kFirstJSArgumentOffset.wrapping_add(i.wrapping_mul(kSystemPointerSize));
        Tagged_Object::new_usize(*Memory::<usize>(
            StackFrame::fp(this as *const StackFrame).wrapping_add(offset as usize),
        ))
    }
}

impl ApiConstructExitFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: ApiCallbackExitFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const ApiConstructExitFrame_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn new_target_slot(this: *const Self) -> FullObjectSlot {
        FullObjectSlot::new_usize(
            StackFrame::fp(this as *const StackFrame)
                .wrapping_add(ApiConstructExitFrameConstants::kFCINewTargetOffset as usize),
        )
    }
}

impl ApiAccessorExitFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: ExitFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const ApiAccessorExitFrame_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn property_key_slot(this: *const Self) -> FullObjectSlot {
        FullObjectSlot::new_usize(
            StackFrame::fp(this as *const StackFrame)
                .wrapping_add(ApiAccessorExitFrameConstants::kPropertyKeyOffset as usize),
        )
    }

    #[inline]
    pub unsafe fn holder_slot(this: *const Self) -> FullObjectSlot {
        FullObjectSlot::new_usize(
            StackFrame::fp(this as *const StackFrame)
                .wrapping_add(ApiAccessorExitFrameConstants::kHolderOffset as usize),
        )
    }

    #[inline]
    pub unsafe fn holder(this: *const Self) -> Tagged_Object { Self::holder_slot(this).op_deref() }
}

impl ApiNamedAccessorExitFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: ApiAccessorExitFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const ApiNamedAccessorExitFrame_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn property_name(this: *const Self) -> internal_Tagged_c3d49<Name> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Name>(
            ApiAccessorExitFrame::property_key_slot(this as *const ApiAccessorExitFrame).op_deref(),
            SourceLocation::CurrentIfDebug(),
        )
    }
}

impl ApiIndexedAccessorExitFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: ApiAccessorExitFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const ApiIndexedAccessorExitFrame_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl CommonFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: StackFrame::new(iterator) };
        this.base.vptr = &raw const CommonFrame_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    /// Access the expressions in the stack frame including locals.
    #[inline]
    pub unsafe fn GetExpression(this: *const Self, index: i32) -> Tagged_Object {
        Tagged_Object::new_usize(*Memory::<usize>(
            ((**(this as *const *const CommonFrame_vtable)).GetExpressionAddress)(this, index)
        ))
    }

    #[inline]
    pub unsafe fn SetExpression(this: *mut Self, index: i32, value: Tagged_Object) {
        *Memory::<usize>(((**(this as *const *const CommonFrame_vtable)).GetExpressionAddress)(this, index)) =
            value.base.ptr();
    }

    /// Accessors.
    #[inline]
    pub unsafe fn caller_fp(this: *const Self) -> usize {
        *Memory::<usize>(
            StackFrame::fp(this as *const StackFrame).wrapping_add(CommonFrameConstants::kCallerFPOffset as usize),
        )
    }

    #[inline]
    pub unsafe fn caller_pc(this: *const Self) -> usize {
        StackFrame::ReadPC(
            StackFrame::fp(this as *const StackFrame).wrapping_add(CommonFrameConstants::kCallerPCOffset as usize)
                as *mut usize,
        )
    }
}

impl CommonFrameWithJSLinkage {
    /// Determines if the standard frame for the given frame pointer is a
    /// construct frame.
    #[inline]
    pub unsafe fn IsConstructFrame(fp: usize) -> bool {
        let frame_type = *Memory::<isize>(fp.wrapping_add(TypedFrameConstants::kFrameTypeOffset as usize));
        frame_type == StackFrame::TypeToMarker(StackFrame::CONSTRUCT) as isize
            || frame_type == StackFrame::TypeToMarker(StackFrame::FAST_CONSTRUCT) as isize
    }
}

impl JavaScriptFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: CommonFrameWithJSLinkage::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) = &raw const JavaScriptFrame_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl CommonFrameWithJSLinkage {
    #[inline]
    pub unsafe fn GetParameterSlot(this: *const Self, index: i32) -> usize {
        let parameter_offset = index.wrapping_add(1).wrapping_mul(kSystemPointerSize);
        StackFrame::caller_sp(this as *const StackFrame).wrapping_add(parameter_offset as usize)
    }

    #[inline]
    pub unsafe fn GetActualArgumentCount(this: *const Self) -> u32 { 0 }
}

impl JavaScriptFrame {
    #[inline]
    pub unsafe fn function_slot_object(this: *const Self) -> Tagged_Object {
        let offset = StandardFrameConstants::kFunctionOffset;
        Tagged_Object::new_usize(*Memory::<usize>(
            StackFrame::fp(this as *const StackFrame).wrapping_add(offset as usize),
        ))
    }
}

impl TurbofanStubWithContextFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: CommonFrame::new(iterator) };
        this.base.base.vptr = &raw const TurbofanStubWithContextFrame_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl StubFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: TypedFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) = &raw const StubFrame_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl OptimizedJSFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: JavaScriptFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) = &raw const OptimizedJSFrame_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl UnoptimizedJSFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: JavaScriptFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) = &raw const UnoptimizedJSFrame_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl InterpretedFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: UnoptimizedJSFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) = &raw const InterpretedFrame_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl BaselineFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: UnoptimizedJSFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) = &raw const BaselineFrame_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl MaglevFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: OptimizedJSFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) = &raw const MaglevFrame_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl TurbofanJSFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: OptimizedJSFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) = &raw const TurbofanJSFrame_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl BuiltinFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: TypedFrameWithJSLinkage::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) = &raw const BuiltinFrame_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl WasmFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: TypedFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) = &raw const WasmFrame_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl WasmExitFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: WasmFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) = &raw const WasmExitFrame_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl WasmDebugBreakFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: TypedFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) = &raw const WasmDebugBreakFrame_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl WasmToJsFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: WasmFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) = &raw const WasmToJsFrame_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl JsToWasmFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: StubFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) = &raw const JsToWasmFrame_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl WasmJspiFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: ExitFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) = &raw const WasmJspiFrame_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl WasmStackEntryFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: TypedFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) = &raw const WasmStackEntryFrame_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl WasmStackExitFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: TypedFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) = &raw const WasmStackExitFrame_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl CWasmEntryFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: StubFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) = &raw const CWasmEntryFrame_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl WasmLiftoffSetupFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: TypedFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const WasmLiftoffSetupFrame_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl InternalFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: TypedFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) = &raw const InternalFrame_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ConstructFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: InternalFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) = &raw const ConstructFrame_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl FastConstructFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: InternalFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) = &raw const FastConstructFrame_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl BuiltinContinuationFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: InternalFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const BuiltinContinuationFrame_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl JavaScriptBuiltinContinuationFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: TypedFrameWithJSLinkage::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const JavaScriptBuiltinContinuationFrame_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl JavaScriptBuiltinContinuationWithCatchFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: JavaScriptBuiltinContinuationFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const JavaScriptBuiltinContinuationWithCatchFrame_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl IrregexpFrame {
    #[inline]
    pub unsafe fn new(iterator: *mut StackFrameIteratorBase) -> Self {
        let mut this = Self { base: TypedFrame::new(iterator) };
        *(&raw mut this as *mut *const rt::Table) = &raw const IrregexpFrame_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl DebuggableStackFrameIterator {
    #[inline]
    pub unsafe fn frame(this: *const Self) -> *mut CommonFrame {
        let frame = StackFrameIterator::frame(&raw const (*this).iterator_);
        frame as *mut CommonFrame
    }

    #[inline]
    pub unsafe fn Reframe(this: *mut Self) -> *mut CommonFrame {
        StackFrameIterator::Reframe(&raw mut (*this).iterator_);
        Self::frame(this)
    }

    #[inline]
    pub unsafe fn is_javascript(this: *const Self) -> bool {
        StackFrame::is_javascript(Self::frame(this) as *const StackFrame)
    }

    #[inline]
    pub unsafe fn is_wasm(this: *const Self) -> bool { StackFrame::is_wasm(Self::frame(this) as *const StackFrame) }

    #[inline]
    pub unsafe fn javascript_frame(this: *const Self) -> *mut JavaScriptFrame {
        JavaScriptFrame::cast(Self::frame(this) as *mut StackFrame)
    }
}

impl StackFrameIteratorForProfiler {
    #[inline]
    pub unsafe fn IsValidFrameType(type_: StackFrame_Type) -> bool {
        // V8_ENABLE_DRUMBRAKE
        // V8_ENABLE_WEBASSEMBLY
        StackFrame::IsJavaScript(type_)
            || type_ == StackFrame::EXIT
            || type_ == StackFrame::BUILTIN_EXIT
            || type_ == StackFrame::API_NAMED_ACCESSOR_EXIT
            || type_ == StackFrame::API_CALLBACK_EXIT
            || type_ == StackFrame::WASM
            || type_ == StackFrame::WASM_TO_JS
            || type_ == StackFrame::JS_TO_WASM
    }

    #[inline]
    pub unsafe fn frame(this: *const Self) -> *mut StackFrame { (*this).base.frame_ }
}

pub static StackFrame_return_address_location_resolver_: rt::Global<Option<unsafe fn(usize) -> usize>> =
    rt::Global::new(None);

pub unsafe fn AddressOf(handler: *const StackHandler) -> usize {
    let raw = StackHandler::address(handler);
    raw
}

pub unsafe fn IsWasmToJsWrapperCSA(pc: usize) -> bool {
    // The WasmToJsWrapper can also be called from the embedded data directly.
    let builtin_size = EmbeddedData::InstructionSizeOf(&EmbeddedData::FromBlob(), builtin::WasmToJsWrapperCSA) as usize;
    let wrapper_addr = Builtins::EmbeddedEntryOf(builtin::WasmToJsWrapperCSA);
    if pc >= wrapper_addr && pc < wrapper_addr.wrapping_add(builtin_size) {
        return true;
    }
    false
}

/// Iterator that supports traversing the stack handlers of a
/// particular frame. Needs to know the top of the handler chain.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackHandlerIterator {
    pub limit_: usize,
    pub handler_: *mut StackHandler,
}

impl StackHandlerIterator {
    #[inline]
    pub unsafe fn new(frame: *const StackFrame, handler: *mut StackHandler) -> Self {
        let mut this = Self { limit_: StackFrame::fp(frame), handler_: handler };
        // Make sure the handler has already been unwound to this frame. With stack
        // switching this is not equivalent to the inequality below, because the
        // frame and the handler could be in different stacks.
        // For CWasmEntry frames, the handler was registered by the last C++
        // frame (Execution::CallWasm), so even though its address is already
        // beyond the limit, we know we always want to unwind one handler.
        if StackFrame::is_c_wasm_entry(frame) {
            this.handler_ = StackHandler::next(this.handler_);
        }
        this
    }

    #[inline]
    pub unsafe fn handler(self) -> *mut StackHandler { self.handler_ }

    #[inline]
    pub unsafe fn done(this: *mut Self) -> bool {
        (*this).handler_.is_null() || AddressOf((*this).handler_) > (*this).limit_
    }

    #[inline]
    pub unsafe fn Advance(this: *mut Self) { (*this).handler_ = StackHandler::next((*this).handler_); }
}

impl StackFrameIteratorBase {
    // -------------------------------------------------------------------------

    /// An iterator that iterates over a given thread's stack.
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        (*this).vptr = &raw const StackFrameIteratorBase_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).frame_ = std::ptr::null_mut::<StackFrame>();
        (*this).handler_ = std::ptr::null_mut::<StackHandler>();
        (*this).first_stack_only_ = false;
        (*this).wasm_stack_ = IsolateData::active_stack(Isolate::isolate_data(isolate));
    }
}

impl StackFrameIterator {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        Self::ctor_Isolate_ptr_ThreadLocalTop_ptr(this, isolate, Isolate::thread_local_top(isolate));
    }

    pub unsafe fn ctor_Isolate_ptr_ThreadLocalTop_ptr(this: *mut Self, isolate: *mut Isolate, t: *mut ThreadLocalTop) {
        StackFrameIteratorBase::ctor(this as *mut StackFrameIteratorBase, isolate);
        (*this).base.vptr = &raw const StackFrameIterator_VTABLE.0.0.slots as *const rt::Table;
        Self::Reset(this, t);
    }

    pub unsafe fn ctor_Isolate_ptr_ThreadLocalTop_ptr_FirstStackOnly(
        this: *mut Self,
        isolate: *mut Isolate,
        t: *mut ThreadLocalTop,
        p3: StackFrameIterator_FirstStackOnly,
    ) {
        StackFrameIteratorBase::ctor(this as *mut StackFrameIteratorBase, isolate);
        (*this).base.vptr = &raw const StackFrameIterator_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.first_stack_only_ = true;
        Self::Reset(this, t);
    }

    pub unsafe fn ctor_StackMemory_ptr(this: *mut Self, isolate: *mut Isolate, stack: *mut StackMemory) {
        StackFrameIteratorBase::ctor(this as *mut StackFrameIteratorBase, isolate);
        (*this).base.vptr = &raw const StackFrameIterator_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.first_stack_only_ = true;
        Self::Reset_StackMemory_ptr(this, Isolate::thread_local_top(isolate), stack);
    }

    pub unsafe fn Advance(this: *mut Self) {
        // Compute the state of the calling frame before restoring
        // callee-saved registers and unwinding handlers. This allows the
        // frame code that computes the caller state to access the top
        // handler and the value of any callee-saved register if needed.
        let mut state = StackFrame_State::new();
        let mut type_: StackFrame_Type = 0;
        state.iteration_depth = StackFrame::iteration_depth((*this).base.frame_).wrapping_add(1);
        if ((((**((*this).base.frame_ as *const *const StackFrame_vtable)).type_)((*this).base.frame_)
            == StackFrame::WASM_JSPI
            && *Memory::<usize>(
                StackFrame::fp((*this).base.frame_).wrapping_add(CommonFrameConstants::kCallerFPOffset as usize),
            ) == kNullAddress)
            || ((**((*this).base.frame_ as *const *const StackFrame_vtable)).type_)((*this).base.frame_)
                == StackFrame::WASM_STACK_ENTRY)
            && !(*this).base.first_stack_only_
        {
            // Handle stack switches here.
            // For JSPI, both the parent stack exit frame and child stack entry frame
            // have type WASM_JSPI. We only want to process the child frame here, so
            // filter it based on the caller FP.
            (*this).base.wasm_stack_ =
                (*StackMemory::jmpbuf(StackFrameIteratorBase::wasm_stack(this as *const StackFrameIteratorBase)))
                    .parent;
            rt::check!(!(*this).base.wasm_stack_.is_null(), V8_Fatal, c"(wasm_stack_) != nullptr");
            let _cmp = base_CmpEQImpl_T_T_424_a50cb(
                (*StackMemory::jmpbuf((*this).base.wasm_stack_)).state,
                JumpBuffer::Inactive,
            );
            rt::check!(_cmp, V8_Fatal, c"wasm_stack_->jmpbuf()->state == wasm::JumpBuffer::Inactive");
            WasmJspiFrame::GetStateForJumpBuffer(StackMemory::jmpbuf((*this).base.wasm_stack_), &raw mut state);
            type_ = StackFrame::MarkerToType(*Memory::<isize>(
                (*StackMemory::jmpbuf((*this).base.wasm_stack_))
                    .fp
                    .wrapping_add(CommonFrameConstants::kContextOrFrameTypeOffset as usize),
            ));
            StackFrameIteratorBase::SetNewFrame_State_ptr(this as *mut StackFrameIteratorBase, type_, &raw mut state);
            return;
        }
        type_ = ((**((*this).base.frame_ as *const *const StackFrame_vtable)).GetCallerState)(
            (*this).base.frame_,
            &raw mut state,
        );
        // {StackHandlerIterator} assumes that frame pointers strictly go from lower
        // to higher addresses as we iterate the stack. This breaks with
        // stack-switching, so only unwind the stack handlers for frames that are
        // known to use them.
        if ((**((*this).base.frame_ as *const *const StackFrame_vtable)).type_)((*this).base.frame_)
            == StackFrame::ENTRY
            || ((**((*this).base.frame_ as *const *const StackFrame_vtable)).type_)((*this).base.frame_)
                == StackFrame::CONSTRUCT_ENTRY
            || ((**((*this).base.frame_ as *const *const StackFrame_vtable)).type_)((*this).base.frame_)
                == StackFrame::C_WASM_ENTRY
        {
            let mut it = StackHandlerIterator::new((*this).base.frame_, (*this).base.handler_);
            while !StackHandlerIterator::done(&raw mut it) {
                StackHandlerIterator::Advance(&raw mut it);
            }
            (*this).base.handler_ = it.handler();
        }
        // Advance to the calling frame.
        StackFrameIteratorBase::SetNewFrame_State_ptr(this as *mut StackFrameIteratorBase, type_, &raw mut state);
        // When we're done iterating over the stack frames, the handler
        // chain must have been completely unwound. Except if we are only iterating
        // the first stack of the chain for wasm stack-switching.
    }

    pub unsafe fn Reframe(this: *mut Self) -> *mut StackFrame {
        let mut state = (*(*this).base.frame_).state_;
        let type_: StackFrame_Type = Self::ComputeStackFrameType(this, &raw mut state);
        StackFrameIteratorBase::SetNewFrame_State_ptr(this as *mut StackFrameIteratorBase, type_, &raw mut state);
        Self::frame(this)
    }
}

pub unsafe fn GetStateForFastCCallCallerFP(
    frame_iter: *const StackFrameIteratorBase,
    fp: usize,
    pc_address: usize,
    state: *mut StackFrame_State,
) -> StackFrame_Type {
    // 'Fast C calls' are a special type of C call where we call directly from
    // JS to C without an exit frame in between. The CEntryStub is responsible
    // for setting Isolate::c_entry_fp, meaning that it won't be set for fast C
    // calls. To keep the stack iterable, we store the FP and PC of the caller
    // of the fast C call on the isolate.
    // We start iterating the stack from this topmost JS frame.
    (*state).fp = fp;
    (*state).sp = kNullAddress;
    (*state).pc_address = pc_address as *mut usize;
    (*state).callee_pc = kNullAddress;
    (*state).constant_pool_address = std::ptr::null_mut::<usize>();
    ((**(frame_iter as *const *const StackFrameIteratorBase_vtable)).ComputeStackFrameType)(frame_iter, state)
}

impl StackFrameIterator {
    /// Go back to the first frame.
    pub unsafe fn Reset(this: *mut Self, top: *mut ThreadLocalTop) {
        let mut state = StackFrame_State::new();
        let fast_c_call_caller_fp = IsolateData::fast_c_call_caller_fp(Isolate::isolate_data((*this).base.isolate_));
        let type_: StackFrame_Type = if fast_c_call_caller_fp != kNullAddress {
            let caller_pc_address =
                IsolateData::fast_c_call_caller_pc_address(Isolate::isolate_data((*this).base.isolate_));
            GetStateForFastCCallCallerFP(
                this as *const StackFrameIteratorBase,
                fast_c_call_caller_fp,
                caller_pc_address,
                &raw mut state,
            )
        } else {
            ExitFrame::GetStateForFramePointer(Isolate::c_entry_fp(top), &raw mut state)
        };
        (*this).base.wasm_stack_ = IsolateData::active_stack(Isolate::isolate_data((*this).base.isolate_));
        (*this).base.handler_ = StackHandler::FromAddress(Isolate::handler(top));
        StackFrameIteratorBase::SetNewFrame_State_ptr(this as *mut StackFrameIteratorBase, type_, &raw mut state);
    }

    /// Go to the first frame of this stack.
    pub unsafe fn Reset_StackMemory_ptr(this: *mut Self, top: *mut ThreadLocalTop, stack: *mut StackMemory) {
        if !StackMemory::has_frames(stack) {
            // The stack has not been started yet or has already retired.
            return;
        }
        let mut state = StackFrame_State::new();
        WasmJspiFrame::GetStateForJumpBuffer(StackMemory::jmpbuf(stack), &raw mut state);
        (*this).base.handler_ = StackHandler::FromAddress(Isolate::handler(top));
        (*this).base.wasm_stack_ = stack;
        let type_ = StackFrame::MarkerToType(*Memory::<isize>(
            (*StackMemory::jmpbuf((*this).base.wasm_stack_))
                .fp
                .wrapping_add(CommonFrameConstants::kContextOrFrameTypeOffset as usize),
        ));
        StackFrameIteratorBase::SetNewFrame_State_ptr(this as *mut StackFrameIteratorBase, type_, &raw mut state);
    }
}

impl StackFrameIteratorBase {
    /// Update the current frame to the given state.
    pub unsafe fn SetNewFrame_State_ptr(this: *mut Self, type_: StackFrame_Type, state: *mut StackFrame_State) {
        Self::SetNewFrame(this, type_);
        if !(*this).frame_.is_null() {
            (*(*this).frame_).state_ = *state;
        }
    }

    /// A helper function, can set the frame to nullptr.
    pub unsafe fn SetNewFrame(this: *mut Self, type_: StackFrame_Type) {
        match type_ {
            StackFrame::ENTRY => {
                (*this).frame_ = rt::new_at(&raw mut (*this).EntryFrame_, EntryFrame::new(this)) as *mut StackFrame;
                return;
            }
            StackFrame::CONSTRUCT_ENTRY => {
                (*this).frame_ =
                    rt::new_at((*this).ConstructEntryFrame_(), ConstructEntryFrame::new(this)) as *mut StackFrame;
                return;
            }
            StackFrame::EXIT => {
                (*this).frame_ = rt::new_at((*this).ExitFrame_(), ExitFrame::new(this)) as *mut StackFrame;
                return;
            }
            StackFrame::INTERPRETED => {
                (*this).frame_ =
                    rt::new_at((*this).InterpretedFrame_(), InterpretedFrame::new(this)) as *mut StackFrame;
                return;
            }
            StackFrame::BASELINE => {
                (*this).frame_ = rt::new_at((*this).BaselineFrame_(), BaselineFrame::new(this)) as *mut StackFrame;
                return;
            }
            StackFrame::MAGLEV => {
                (*this).frame_ = rt::new_at((*this).MaglevFrame_(), MaglevFrame::new(this)) as *mut StackFrame;
                return;
            }
            StackFrame::TURBOFAN_JS => {
                (*this).frame_ = rt::new_at((*this).TurbofanJSFrame_(), TurbofanJSFrame::new(this)) as *mut StackFrame;
                return;
            }
            StackFrame::STUB => {
                (*this).frame_ = rt::new_at((*this).StubFrame_(), StubFrame::new(this)) as *mut StackFrame;
                return;
            }
            StackFrame::TURBOFAN_STUB_WITH_CONTEXT => {
                (*this).frame_ =
                    rt::new_at((*this).TurbofanStubWithContextFrame_(), TurbofanStubWithContextFrame::new(this))
                        as *mut StackFrame;
                return;
            }
            StackFrame::BUILTIN_CONTINUATION => {
                (*this).frame_ = rt::new_at((*this).BuiltinContinuationFrame_(), BuiltinContinuationFrame::new(this))
                    as *mut StackFrame;
                return;
            }
            StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION => {
                (*this).frame_ = rt::new_at(
                    (*this).JavaScriptBuiltinContinuationFrame_(),
                    JavaScriptBuiltinContinuationFrame::new(this),
                ) as *mut StackFrame;
                return;
            }
            StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH => {
                (*this).frame_ = rt::new_at(
                    (*this).JavaScriptBuiltinContinuationWithCatchFrame_(),
                    JavaScriptBuiltinContinuationWithCatchFrame::new(this),
                ) as *mut StackFrame;
                return;
            }
            StackFrame::INTERNAL => {
                (*this).frame_ = rt::new_at((*this).InternalFrame_(), InternalFrame::new(this)) as *mut StackFrame;
                return;
            }
            StackFrame::CONSTRUCT => {
                (*this).frame_ = rt::new_at((*this).ConstructFrame_(), ConstructFrame::new(this)) as *mut StackFrame;
                return;
            }
            StackFrame::FAST_CONSTRUCT => {
                (*this).frame_ =
                    rt::new_at((*this).FastConstructFrame_(), FastConstructFrame::new(this)) as *mut StackFrame;
                return;
            }
            StackFrame::BUILTIN => {
                (*this).frame_ = rt::new_at((*this).BuiltinFrame_(), BuiltinFrame::new(this)) as *mut StackFrame;
                return;
            }
            StackFrame::BUILTIN_EXIT => {
                (*this).frame_ =
                    rt::new_at((*this).BuiltinExitFrame_(), BuiltinExitFrame::new(this)) as *mut StackFrame;
                return;
            }
            StackFrame::API_CALLBACK_EXIT => {
                (*this).frame_ =
                    rt::new_at((*this).ApiCallbackExitFrame_(), ApiCallbackExitFrame::new(this)) as *mut StackFrame;
                return;
            }
            StackFrame::API_CONSTRUCT_EXIT => {
                (*this).frame_ =
                    rt::new_at((*this).ApiConstructExitFrame_(), ApiConstructExitFrame::new(this)) as *mut StackFrame;
                return;
            }
            StackFrame::API_NAMED_ACCESSOR_EXIT => {
                (*this).frame_ = rt::new_at((*this).ApiNamedAccessorExitFrame_(), ApiNamedAccessorExitFrame::new(this))
                    as *mut StackFrame;
                return;
            }
            StackFrame::API_INDEXED_ACCESSOR_EXIT => {
                (*this).frame_ =
                    rt::new_at((*this).ApiIndexedAccessorExitFrame_(), ApiIndexedAccessorExitFrame::new(this))
                        as *mut StackFrame;
                return;
            }
            StackFrame::NATIVE => {
                (*this).frame_ = rt::new_at((*this).NativeFrame_(), NativeFrame::new(this)) as *mut StackFrame;
                return;
            }
            StackFrame::IRREGEXP => {
                (*this).frame_ = rt::new_at((*this).IrregexpFrame_(), IrregexpFrame::new(this)) as *mut StackFrame;
                return;
            }
            StackFrame::WASM => {
                (*this).frame_ = rt::new_at((*this).WasmFrame_(), WasmFrame::new(this)) as *mut StackFrame;
                return;
            }
            StackFrame::WASM_TO_JS => {
                (*this).frame_ = rt::new_at((*this).WasmToJsFrame_(), WasmToJsFrame::new(this)) as *mut StackFrame;
                return;
            }
            StackFrame::JS_TO_WASM => {
                (*this).frame_ = rt::new_at((*this).JsToWasmFrame_(), JsToWasmFrame::new(this)) as *mut StackFrame;
                return;
            }
            StackFrame::WASM_JSPI => {
                (*this).frame_ = rt::new_at((*this).WasmJspiFrame_(), WasmJspiFrame::new(this)) as *mut StackFrame;
                return;
            }
            StackFrame::WASM_DEBUG_BREAK => {
                (*this).frame_ =
                    rt::new_at((*this).WasmDebugBreakFrame_(), WasmDebugBreakFrame::new(this)) as *mut StackFrame;
                return;
            }
            StackFrame::C_WASM_ENTRY => {
                (*this).frame_ = rt::new_at((*this).CWasmEntryFrame_(), CWasmEntryFrame::new(this)) as *mut StackFrame;
                return;
            }
            StackFrame::WASM_STACK_ENTRY => {
                (*this).frame_ =
                    rt::new_at((*this).WasmStackEntryFrame_(), WasmStackEntryFrame::new(this)) as *mut StackFrame;
                return;
            }
            StackFrame::WASM_STACK_EXIT => {
                (*this).frame_ =
                    rt::new_at((*this).WasmStackExitFrame_(), WasmStackExitFrame::new(this)) as *mut StackFrame;
                return;
            }
            StackFrame::WASM_EXIT => {
                (*this).frame_ = rt::new_at((*this).WasmExitFrame_(), WasmExitFrame::new(this)) as *mut StackFrame;
                return;
            }
            StackFrame::WASM_LIFTOFF_SETUP => {
                (*this).frame_ =
                    rt::new_at((*this).WasmLiftoffSetupFrame_(), WasmLiftoffSetupFrame::new(this)) as *mut StackFrame;
                return;
            }
            // We don't expect to see NUMBER_OF_TYPES or MANUAL, but stay robust against
            // them rather than being UNREACHABLE in case stack frame iteration gets
            // wonky.
            StackFrame::NO_FRAME_TYPE | StackFrame::NUMBER_OF_TYPES | StackFrame::MANUAL => {}
            _ => {}
        }
        (*this).frame_ = std::ptr::null_mut::<StackFrame>();
    }
}

impl TypedFrameWithJSLinkage {
    // -------------------------------------------------------------------------

    pub unsafe fn Iterate(this: *const Self, v: *mut RootVisitor) {
        CommonFrame::IterateExpressions(this as *const CommonFrame, v);
        StackFrame::IteratePc(
            this as *const StackFrame,
            v,
            StackFrame::constant_pool_address(this as *const StackFrame),
            StackFrame::GcSafeLookupCode(this as *const StackFrame),
        );
    }
}

impl ConstructFrame {
    // -------------------------------------------------------------------------

    pub unsafe fn Iterate(this: *const Self, v: *mut RootVisitor) {
        // The frame contains the actual argument count (intptr) that should not
        // be visited.
        let argc = FullObjectSlot::new_usize_ptr(Memory::<usize>(
            StackFrame::fp(this as *const StackFrame).wrapping_add(ConstructFrameConstants::kLengthOffset as usize),
        ));
        let last_object_offset = ConstructFrameConstants::kLastObjectOffset;
        let base = FullObjectSlot::new_usize_ptr(Memory::<usize>(StackFrame::sp(this as *const StackFrame)));
        let limit = FullObjectSlot::new_usize_ptr(
            Memory::<usize>(StackFrame::fp(this as *const StackFrame).wrapping_add(last_object_offset as usize)).add(1),
        );
        ((**(v as *const *const RootVisitor_vtable)).VisitRootPointers)(
            v,
            root::kStackRoots,
            std::ptr::null::<i8>(),
            rt::same_bytes(base),
            rt::same_bytes(argc),
        );
        ((**(v as *const *const RootVisitor_vtable)).VisitRootPointers)(
            v,
            root::kStackRoots,
            std::ptr::null::<i8>(),
            rt::same_bytes(argc.base.internal_op_add_u32_const_8235e(1)),
            rt::same_bytes(limit),
        );
        StackFrame::IteratePc(
            this as *const StackFrame,
            v,
            StackFrame::constant_pool_address(this as *const StackFrame),
            StackFrame::GcSafeLookupCode(this as *const StackFrame),
        );
    }
}

impl JavaScriptStackFrameIterator {
    // -------------------------------------------------------------------------

    pub unsafe fn Advance(this: *mut Self) {
        loop {
            StackFrameIterator::Advance(&raw mut (*this).iterator_);
            if !(!StackFrameIteratorBase::done(&raw const (*this).iterator_.base)
                && !StackFrame::is_javascript(StackFrameIterator::frame(&raw const (*this).iterator_)))
            {
                break;
            }
        }
    }
}

impl DebuggableStackFrameIterator {
    // -------------------------------------------------------------------------

    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        StackFrameIterator::ctor(&raw mut (*this).iterator_, isolate);
        if !Self::done(this) && !Self::IsValidFrame(StackFrameIterator::frame(&raw const (*this).iterator_)) {
            Self::Advance(this);
        }
    }

    /// Skip frames until the frame with the given id is reached.
    pub unsafe fn ctor_StackFrameId(this: *mut Self, isolate: *mut Isolate, id: StackFrameId) {
        Self::ctor(this, isolate);
        while !Self::done(this) && StackFrame::id(Self::frame(this) as *const StackFrame) != id {
            Self::Advance(this);
        }
    }

    pub unsafe fn Advance(this: *mut Self) {
        loop {
            StackFrameIterator::Advance(&raw mut (*this).iterator_);
            if !(!Self::done(this) && !Self::IsValidFrame(StackFrameIterator::frame(&raw const (*this).iterator_))) {
                break;
            }
        }
    }

    pub unsafe fn FrameFunctionCount(this: *const Self) -> i32 {
        if !StackFrame::is_optimized_js(StackFrameIterator::frame(&raw const (*this).iterator_)) {
            return 1;
        }
        let mut infos = vector_Tagged_SharedFunctionInfo::new();
        let _infos = rt::guard(&raw mut infos);
        let this_1 =
            JavaScriptFrame::cast(StackFrameIterator::frame(&raw const (*this).iterator_)) as *const JavaScriptFrame;
        ((**(this_1 as *const *const JavaScriptFrame_vtable)).GetFunctions)(this_1, &raw mut infos);
        vector_Tagged_SharedFunctionInfo::size(&raw const infos) as i32
    }

    /// Use this instead of FrameSummary::GetInnermost(javascript_frame) to keep
    /// filtering behavior consistent with the rest of
    /// DebuggableStackFrameIterator.
    pub unsafe fn GetTopValidFrame(ret: *mut FrameSummary, this: *const Self) {
        // Like FrameSummary::GetInnermost, but additionally observes
        // DebuggableStackFrameIterator filtering semantics.
        rt::local!(summaries, FrameSummaries);
        let this_1 = Self::frame(this) as *const CommonFrame;
        ((**(this_1 as *const *const CommonFrame_vtable)).Summarize)(
            summaries,
            this_1,
            rt::same_bytes(StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true)),
        );
        let _summaries = rt::guard(summaries);
        if Self::is_javascript(this) {
            let mut i = FrameSummaries::size(summaries).wrapping_sub(1);
            while i >= 0 {
                let summary = SmallVector_FrameSummary_3::op_index(&raw mut (*summaries).frames, i as usize)
                    as *const FrameSummary;
                if FrameSummary::is_subject_to_debugging(summary) {
                    *ret = *summary;
                    return;
                }
                i = i.wrapping_sub(1);
            }
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        if Self::is_wasm(this) {
            *ret = *SmallVector_FrameSummary_3::back(&raw mut (*summaries).frames);
            return;
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn IsValidFrame(frame: *mut StackFrame) -> bool {
        if StackFrame::is_javascript(frame) {
            let function: internal_Tagged_c3d49<JSFunction> =
                JavaScriptFrame::function(frame as *const JavaScriptFrame);
            return SharedFunctionInfo::IsSubjectToDebugging(JSFunction::shared(function.op_arrow()).op_arrow());
        }
        if StackFrame::is_wasm(frame) {
            return true;
        }
        false
    }
}

// -------------------------------------------------------------------------

pub unsafe fn IsInterpreterFramePc(
    isolate: *mut Isolate,
    pc: usize,
    state: *mut StackFrame_State,
) -> __Cr_optional_15d95<bool> {
    let builtin = OffHeapInstructionStream::TryLookupCode(isolate, pc);
    if builtin != builtin::NoBuiltinId
        && (builtin == builtin::InterpreterEntryTrampoline
            || builtin == builtin::InterpreterEnterAtBytecode
            || builtin == builtin::InterpreterEnterAtNextBytecode)
    {
        __Cr_optional_15d95::<bool>::__Cr_new_T_389_124fd(true)
    } else if Isolate::interpreted_frames_native_stack(isolate) {
        let marker =
            *Memory::<isize>((*state).fp.wrapping_add(CommonFrameConstants::kContextOrFrameTypeOffset as usize));
        let maybe_function = Tagged_Object::new_usize(*Memory::<usize>(
            (*state).fp.wrapping_add(StandardFrameConstants::kFunctionOffset as usize),
        ));
        // There's no need to run a full ContainsSlow if we know the frame can't be
        // an InterpretedFrame,  so we do these fast checks first
        if StackFrame::IsTypeMarker(marker as usize) || IsSmi_Tagged_Object(maybe_function) {
            return __Cr_optional_15d95::<bool>::__Cr_new_T_389_124fd(false);
        } else if !Heap::InSpaceSlow(Isolate::heap(isolate), pc, CODE_SPACE) {
            return __Cr_optional_15d95::<bool>::__Cr_new_T_389_124fd(false);
        }
        let mut istream_address = ThreadIsolation::TryLookupStartOfJitAllocationAt(
            pc,
            thread_isolation_jit_allocation_type::kInstructionStream,
        );
        if !istream_address.base.base.base.base.base.__Cr_has_value_const_bef97() {
            return __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
        }
        let istream = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<InstructionStream>(HeapObject::FromAddress(
            *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut istream_address),
        ));
        let mut interpreter_entry_trampoline = <internal_Tagged_c3d49<Code>>::new();
        if !InstructionStream::TryGetCodeUnchecked(
            istream.op_arrow(),
            &raw mut interpreter_entry_trampoline,
            kAcquireLoad,
        ) {
            return __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
        }
        __Cr_optional_15d95::<bool>::__Cr_new_T_389_124fd(Code::is_interpreter_trampoline_builtin(
            interpreter_entry_trampoline.op_arrow(),
        ))
    } else {
        __Cr_optional_15d95::<bool>::__Cr_new_T_389_124fd(false)
    }
}

impl StackFrameIteratorForProfiler {
    /// Returns true if the pc points to a bytecode handler and the frame pointer
    /// doesn't seem to be a bytecode handler's frame, which implies that the
    /// bytecode handler has an elided frame. This is not precise and might give
    /// false negatives since it relies on checks to the frame's type marker,
    /// which might be uninitialized.
    pub unsafe fn IsNoFrameBytecodeHandlerPc(this: *const Self, isolate: *mut Isolate, pc: usize, fp: usize) -> bool {
        let d = EmbeddedData::FromBlob_Isolate_ptr(isolate);
        if pc < EmbeddedData::InstructionStartOfBytecodeHandlers(&raw const d)
            || pc >= EmbeddedData::InstructionEndOfBytecodeHandlers(&raw const d)
        {
            return false;
        }
        let frame_type_address = fp.wrapping_add(CommonFrameConstants::kContextOrFrameTypeOffset as usize);
        if !Self::IsValidStackAddress(this, frame_type_address) {
            return false;
        }
        // Check if top stack frame is a bytecode handler stub frame.
        let marker = *Memory::<isize>(frame_type_address);
        if StackFrame::IsTypeMarker(marker as usize) && StackFrame::MarkerToType(marker) == StackFrame::STUB {
            // Bytecode handler built a frame.
            return false;
        }
        true
    }

    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        pc: usize,
        fp: usize,
        sp: usize,
        lr: usize,
        js_entry_sp: usize,
    ) {
        StackFrameIteratorBase::ctor(this as *mut StackFrameIteratorBase, isolate);
        (*this).base.vptr = &raw const StackFrameIteratorForProfiler_VTABLE.0.0.slots as *const rt::Table;
        (*this).low_bound_ = sp;
        (*this).high_bound_ = js_entry_sp;
        (*this).top_frame_type_ = StackFrame::NO_FRAME_TYPE;
        (*this).external_callback_scope_ = Isolate::external_callback_scope(isolate);
        (*this).top_link_register_ = lr;
        if !IsolateData::stack_is_iterable(Isolate::isolate_data(isolate)) {
            // The stack is not iterable in a short time interval during deoptimization.
            // See also: ExternalReference::stack_is_iterable_address.
            return;
        }
        // For Advance below, we need frame_ to be set; and that only happens if the
        // type is not NO_FRAME_TYPE.
        // TODO(jgruber): Clean this up.
        let mut state = StackFrame_State::new();
        state.is_profiler_entry_frame = true;
        let top = Isolate::thread_local_top(isolate);
        let mut advance_frame = true;
        let fast_c_fp = IsolateData::fast_c_call_caller_fp(Isolate::isolate_data(isolate));
        let type_: StackFrame_Type;
        if fast_c_fp != kNullAddress {
            // 'Fast C calls' are a special type of C call where we call directly from
            // JS to C without an exit frame in between. The CEntryStub is responsible
            // for setting Isolate::c_entry_fp, meaning that it won't be set for fast C
            // calls. To keep the stack iterable, we store the FP and PC of the caller
            // of the fast C call on the isolate. This is guaranteed to be the topmost
            // JS frame, because fast C calls cannot call back into JS. We start
            // iterating the stack from this topmost JS frame.
            state.fp = fast_c_fp;
            state.sp = sp;
            state.pc_address = IsolateData::fast_c_call_caller_pc_address(Isolate::isolate_data(isolate)) as *mut usize;
            // ComputeStackFrameType will read both kContextOffset and
            // kFunctionOffset, we check only that kFunctionOffset is within the stack
            // bounds and do a compile time check that kContextOffset slot is pushed on
            // the stack before kFunctionOffset.
            const { assert!(StandardFrameConstants::kFunctionOffset < StandardFrameConstants::kContextOffset) };
            if Self::IsValidFramePointer(this, state.fp)
                && Self::IsValidStackAddress(
                    this,
                    state.fp.wrapping_add(StandardFrameConstants::kFunctionOffset as usize),
                )
            {
                type_ = Self::ComputeStackFrameType(this, &raw mut state);
                if Self::IsValidFrameType(type_) {
                    (*this).top_frame_type_ = type_;
                    advance_frame = false;
                }
            } else {
                // Cannot determine the actual type; the frame will be skipped below.
                type_ = StackFrameIteratorForProfiler_ctor_kTypeForAdvance;
            }
        } else if Self::IsValidTop(this, top) {
            type_ = ExitFrame::GetStateForFramePointer(Isolate::c_entry_fp(top), &raw mut state);
            (*this).top_frame_type_ = type_;
        } else if Self::IsValidFramePointer(this, fp) {
            state.fp = fp;
            state.sp = sp;
            state.pc_address = StackFrame::ResolveReturnAddressLocation(
                fp.wrapping_add(CommonFrameConstants::kCallerPCOffset as usize) as *mut usize,
            );
            // Ensure frame structure is not broken, otherwise it doesn't make
            // sense to try to detect a frame type.
            // Ensure there is a context/frame type value in the frame.
            let mut can_lookup_frame_type =
                sp < fp && fp.wrapping_sub(sp) >= TypedFrameConstants::kFixedFrameSizeFromFp as usize;
            // If the current PC is in a bytecode handler, the top stack frame isn't
            // the bytecode handler's frame and the top of stack or link register is a
            // return address into the interpreter entry trampoline, then we are likely
            // in a bytecode handler with elided frame. In that case, set the PC
            // properly and make sure we do not drop the frame.
            let mut is_no_frame_bytecode_handler = false;
            if can_lookup_frame_type && Self::IsNoFrameBytecodeHandlerPc(this, isolate, pc, fp) {
                let mut top_location: *mut usize = std::ptr::null_mut::<usize>();
                if (*this).top_link_register_ != 0 {
                    top_location = &raw mut (*this).top_link_register_;
                } else if Self::IsValidStackAddress(this, sp) && IsAligned_usize_i32(sp, kSystemPointerSize) {
                    top_location = sp as *mut usize;
                }
                let mut is_interpreter_frame_pc: __Cr_optional_15d95<bool> = if top_location.is_null() {
                    __Cr_optional_15d95::<bool>::__Cr_new_nullopt_t_a7b26(nullopt)
                } else {
                    IsInterpreterFramePc(isolate, *top_location, &raw mut state)
                };
                // Since we're in a signal handler, the pc lookup might not be possible
                // since the required locks are taken by the same thread.
                if !is_interpreter_frame_pc.base.base.base.base.base.__Cr_has_value_const_bef97() {
                    can_lookup_frame_type = false;
                } else if *__Cr_optional_15d95::<bool>::__Cr_value_f7c19(&raw mut is_interpreter_frame_pc) {
                    state.pc_address = top_location;
                    is_no_frame_bytecode_handler = true;
                    advance_frame = false;
                }
            }
            // ComputeStackFrameType will read both kContextOffset and
            // kFunctionOffset, we check only that kFunctionOffset is within the stack
            // bounds and do a compile time check that kContextOffset slot is pushed on
            // the stack before kFunctionOffset.
            const { assert!(StandardFrameConstants::kFunctionOffset < StandardFrameConstants::kContextOffset) };
            let function_slot = fp.wrapping_add(StandardFrameConstants::kFunctionOffset as usize);
            if !can_lookup_frame_type {
                type_ = StackFrame::NO_FRAME_TYPE;
            } else if Self::IsValidStackAddress(this, function_slot) {
                if is_no_frame_bytecode_handler {
                    type_ = StackFrame::INTERPRETED;
                } else {
                    type_ = Self::ComputeStackFrameType(this, &raw mut state);
                }
                (*this).top_frame_type_ = type_;
            } else {
                // Cannot determine the actual type; the frame will be skipped below.
                type_ = StackFrameIteratorForProfiler_ctor_kTypeForAdvance;
            }
        } else {
            // Not iterable.
            return;
        }
        StackFrameIteratorBase::SetNewFrame_State_ptr(this as *mut StackFrameIteratorBase, type_, &raw mut state);
        if advance_frame && !StackFrameIteratorBase::done(this as *const StackFrameIteratorBase) {
            Self::Advance(this);
        }
    }
}

/// For Advance below, we need frame_ to be set; and that only happens if the
/// type is not NO_FRAME_TYPE.
/// TODO(jgruber): Clean this up.
pub const StackFrameIteratorForProfiler_ctor_kTypeForAdvance: StackFrame_Type = StackFrame::TURBOFAN_JS;

impl StackFrameIteratorForProfiler {
    pub unsafe fn IsValidTop(this: *const Self, top: *mut ThreadLocalTop) -> bool {
        let c_entry_fp = Isolate::c_entry_fp(top);
        Self::IsValidExitFrame(this, c_entry_fp)
    }

    pub unsafe fn AdvanceOneFrame(this: *mut Self) {
        let last_frame = (*this).base.frame_;
        let last_sp = StackFrame::sp(last_frame);
        let last_fp = StackFrame::fp(last_frame);
        // Before advancing to the next stack frame, perform pointer validity tests.
        if !Self::IsValidState(this, &raw const (*last_frame).state_)
            || !Self::HasValidExitIfEntryFrame(this, last_frame)
        {
            (*this).base.frame_ = std::ptr::null_mut::<StackFrame>();
            return;
        }
        // Advance to the previous frame, and perform pointer validity tests there
        // too.
        let mut state = StackFrame_State::new();
        ((**(last_frame as *const *const StackFrame_vtable)).ComputeCallerState)(last_frame, &raw mut state);
        if !Self::IsValidState(this, &raw const state) {
            (*this).base.frame_ = std::ptr::null_mut::<StackFrame>();
            return;
        }
        let type_: StackFrame_Type = Self::ComputeStackFrameType(this, &raw mut state);
        StackFrameIteratorBase::SetNewFrame_State_ptr(this as *mut StackFrameIteratorBase, type_, &raw mut state);
        if (*this).base.frame_.is_null() {
            return;
        }
        // Check that we have actually moved to the previous frame in the stack.
        if StackFrame::sp((*this).base.frame_) <= last_sp || StackFrame::fp((*this).base.frame_) <= last_fp {
            (*this).base.frame_ = std::ptr::null_mut::<StackFrame>();
        }
    }

    pub unsafe fn IsValidFramePointer(this: *const Self, fp: usize) -> bool {
        IsAligned_usize_i32(fp, kSystemPointerSize) && Self::IsValidStackAddress(this, fp)
    }

    pub unsafe fn IsValidState(this: *const Self, state: *const StackFrame_State) -> bool {
        Self::IsValidStackAddress(this, (*state).sp) && Self::IsValidFramePointer(this, (*state).fp)
    }

    pub unsafe fn HasValidExitIfEntryFrame(this: *const Self, frame: *const StackFrame) -> bool {
        if !StackFrame::is_entry(frame) && !StackFrame::is_construct_entry(frame) {
            return true;
        }
        // See EntryFrame::GetCallerState. It checks the fast C call caller FP
        // and if it's not null, it uses it. We need to be sure that caller FP
        // address is valid to avoid an unaligned read in
        // GetStateForFastCCallCallerFP.
        let next_fast_c_call_fp_address =
            StackFrame::fp(frame).wrapping_add(EntryFrameConstants::kNextFastCallFrameFPOffset as usize);
        let next_fast_c_call_fp = *Memory::<usize>(next_fast_c_call_fp_address);
        if next_fast_c_call_fp != kNullAddress {
            if !Self::IsValidFramePointer(this, next_fast_c_call_fp) {
                return false;
            }
            // EntryFrame::GetCallerState will use this FP and won't read the
            // next_exit_frame_fp, so we don't need to validate it.
            return true;
        }
        // See EntryFrame::GetCallerState. It computes the caller FP address
        // and calls ExitFrame::GetStateForFramePointer on it. We need to be
        // sure that caller FP address is valid.
        let next_exit_frame_fp_address =
            StackFrame::fp(frame).wrapping_add(EntryFrameConstants::kNextExitFrameFPOffset as usize);
        // Profiling tick might be triggered in the middle of JSEntry builtin
        // before the next_exit_frame_fp value is initialized. IsValidExitFrame()
        // is able to deal with such a case, so just suppress the MSan warning.
        let next_exit_frame_fp = *Memory::<usize>(next_exit_frame_fp_address);
        Self::IsValidExitFrame(this, next_exit_frame_fp)
    }

    pub unsafe fn IsValidExitFrame(this: *const Self, fp: usize) -> bool {
        if !Self::IsValidFramePointer(this, fp) {
            return false;
        }
        let sp = ExitFrame::ComputeStackPointer(fp);
        if !IsAligned_usize_i32(sp, kSystemPointerSize) || !Self::IsValidStackAddress(this, sp) {
            return false;
        }
        let mut state = StackFrame_State::new();
        ExitFrame::FillState(fp, sp, &raw mut state);
        *state.pc_address != kNullAddress
    }

    pub unsafe fn Advance(this: *mut Self) {
        loop {
            Self::AdvanceOneFrame(this);
            if StackFrameIteratorBase::done(this as *const StackFrameIteratorBase) {
                break;
            }
            let mut last_callback_scope: *mut ExternalCallbackScope = std::ptr::null_mut::<ExternalCallbackScope>();
            while !(*this).external_callback_scope_.is_null()
                && ExternalCallbackScope::JSStackComparableAddress((*this).external_callback_scope_)
                    < StackFrame::fp((*this).base.frame_)
            {
                // As long as the setup of a frame is not atomic, we may happen to be
                // in an interval where an ExternalCallbackScope is already created,
                // but the frame is not yet entered. So we are actually observing
                // the previous frame.
                // Skip all the ExternalCallbackScope's that are below the current fp.
                last_callback_scope = (*this).external_callback_scope_;
                (*this).external_callback_scope_ = ExternalCallbackScope::previous((*this).external_callback_scope_);
            }
            if StackFrame::is_javascript((*this).base.frame_) {
                break;
            }
            if StackFrame::is_wasm((*this).base.frame_)
                || StackFrame::is_wasm_to_js((*this).base.frame_)
                || StackFrame::is_js_to_wasm((*this).base.frame_)
            {
                break;
            }
            if StackFrame::is_exit((*this).base.frame_)
                || StackFrame::is_builtin_exit((*this).base.frame_)
                || StackFrame::is_api_named_accessor_exit((*this).base.frame_)
                || StackFrame::is_api_indexed_accessor_exit((*this).base.frame_)
                || StackFrame::is_api_callback_exit((*this).base.frame_)
            {
                // Some of the EXIT frames may have ExternalCallbackScope allocated on
                // top of them. In that case the scope corresponds to the first EXIT
                // frame beneath it. There may be other EXIT frames on top of the
                // ExternalCallbackScope, just skip them as we cannot collect any useful
                // information about them.
                if !last_callback_scope.is_null() {
                    (*(*this).base.frame_).state_.pc_address =
                        ExternalCallbackScope::callback_entrypoint_address(last_callback_scope);
                }
                break;
            }
        }
    }
}

impl StackFrameIteratorForProfilerForTesting {
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        pc: usize,
        fp: usize,
        sp: usize,
        lr: usize,
        js_entry_sp: usize,
    ) {
        StackFrameIteratorForProfiler::ctor(
            this as *mut StackFrameIteratorForProfiler,
            isolate,
            pc,
            fp,
            sp,
            lr,
            js_entry_sp,
        );
        (*this).base.base.vptr =
            &raw const StackFrameIteratorForProfilerForTesting_VTABLE.0.0.slots as *const rt::Table;
    }

    /// Redeclare methods needed by the test. Otherwise we'd have to
    /// export individual methods on the base class (which we don't want to risk).
    pub unsafe fn Advance(this: *mut Self) {
        StackFrameIteratorForProfiler::Advance(this as *mut StackFrameIteratorForProfiler);
    }
}

// -------------------------------------------------------------------------

pub unsafe fn GetContainingCode(
    isolate: *mut Isolate,
    pc: usize,
) -> __Cr_optional_15d95<internal_Tagged_c3d49<GcSafeCode>> {
    (*InnerPointerToCodeCache::GetCacheEntry(Isolate::inner_pointer_to_code_cache(isolate), pc)).code
}

impl StackFrame {
    pub unsafe fn GcSafeLookupCode(this: *const Self) -> internal_Tagged_c3d49<GcSafeCode> {
        Self::GcSafeLookupCodeAndOffset(this).first
    }

    pub unsafe fn GcSafeLookupCodeAndOffset(this: *const Self) -> pair_Tagged_GcSafeCode_i32 {
        let pc = Self::maybe_unauthenticated_pc(this);
        let mut result = GetContainingCode(Self::isolate(this), pc);
        let p_1 = __Cr_optional_15d95::<internal_Tagged_c3d49<GcSafeCode>>::__Cr_value_f7c19(&raw mut result);
        let a_2 = GcSafeCode::GetOffsetFromInstructionStart(
            (*__Cr_optional_15d95::<internal_Tagged_c3d49<GcSafeCode>>::__Cr_value_f7c19(&raw mut result)).op_arrow(),
            Self::isolate(this),
            pc,
        );
        pair_Tagged_GcSafeCode_i32::__Cr_new_T_T_155_a811d(*p_1, a_2)
    }

    pub unsafe fn LookupCode(this: *const Self) -> internal_Tagged_c3d49<Code> {
        internal_TrustedCast_T_SourceLocation_390_8b37f::<GcSafeCode, Code>(
            Self::GcSafeLookupCode(this),
            SourceLocation::CurrentIfDebug(),
        )
    }

    pub unsafe fn LookupCodeAndOffset(this: *const Self) -> pair_Tagged_Code_i32 {
        let gc_safe_pair = Self::GcSafeLookupCodeAndOffset(this);
        pair_Tagged_Code_i32::__Cr_new_T_T_155_a811d(
            internal_TrustedCast_T_SourceLocation_390_8b37f::<GcSafeCode, Code>(
                gc_safe_pair.first,
                SourceLocation::CurrentIfDebug(),
            ),
            gc_safe_pair.second,
        )
    }

    pub unsafe fn IteratePc(
        this: *const Self,
        v: *mut RootVisitor,
        constant_pool_address: *mut usize,
        holder: internal_Tagged_c3d49<GcSafeCode>,
    ) {
        // Visit.
        let mut visited_holder = holder;
        let old_istream = GcSafeCode::raw_instruction_stream(holder.op_arrow());
        let mut visited_istream = old_istream;
        ((**(v as *const *const RootVisitor_vtable)).VisitRunningCode)(
            v,
            rt::same_bytes(FullObjectSlot::new_TaggedImpl_1_usize_ptr(&raw mut visited_holder.base.base)),
            rt::same_bytes(FullObjectSlot::new_TaggedImpl_1_usize_ptr(
                &raw mut visited_istream as *mut TaggedImpl<1, usize>,
            )),
        );
        // Note this covers two important cases:
        // 1. the associated InstructionStream object did not move, and
        // 2. `holder` is an embedded builtin and has no InstructionStream.
        let _cmp = CmpEQImpl_5af9(visited_istream, old_istream);
        rt::check!(_cmp, V8_Fatal, c"visited_istream == old_istream");
    }

    /// Sets a callback function for return-address rewriting profilers
    /// to resolve the location of a return address to the location of the
    /// profiler's stashed return address.
    pub unsafe fn SetReturnAddressLocationResolver(resolver: Option<unsafe fn(usize) -> usize>) {
        *StackFrame_return_address_location_resolver_.p() = resolver;
    }
}

pub unsafe fn ComputeBuiltinFrameType(code: internal_Tagged_c3d49<GcSafeCode>) -> StackFrame_Type {
    if GcSafeCode::is_interpreter_trampoline_builtin(code.op_arrow())
        || GcSafeCode::is_baseline_trampoline_builtin(code.op_arrow())
    {
        // Frames for baseline entry trampolines on the stack are still interpreted
        // frames.
        return StackFrame::INTERPRETED;
    } else if GcSafeCode::is_baseline_leave_frame_builtin(code.op_arrow()) {
        return StackFrame::BASELINE;
    } else if GcSafeCode::is_turbofanned(code.op_arrow()) {
        // TODO(bmeurer): We treat frames for BUILTIN Code objects as
        // OptimizedJSFrame for now (all the builtins with JavaScript linkage are
        // actually generated with TurboFan currently, so this is sound).
        return StackFrame::TURBOFAN_JS;
    }
    StackFrame::BUILTIN
}

pub unsafe fn SafeStackFrameType(candidate: StackFrame_Type) -> StackFrame_Type {
    match candidate {
        StackFrame::API_NAMED_ACCESSOR_EXIT
        | StackFrame::API_INDEXED_ACCESSOR_EXIT
        | StackFrame::API_CALLBACK_EXIT
        | StackFrame::API_CONSTRUCT_EXIT
        | StackFrame::BUILTIN_CONTINUATION
        | StackFrame::BUILTIN_EXIT
        | StackFrame::CONSTRUCT
        | StackFrame::FAST_CONSTRUCT
        | StackFrame::CONSTRUCT_ENTRY
        | StackFrame::ENTRY
        | StackFrame::EXIT
        | StackFrame::INTERNAL
        | StackFrame::IRREGEXP
        | StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION
        | StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH
        | StackFrame::STUB => return candidate,
        StackFrame::JS_TO_WASM
        | StackFrame::WASM_JSPI
        | StackFrame::WASM
        | StackFrame::WASM_DEBUG_BREAK
        | StackFrame::WASM_EXIT
        | StackFrame::WASM_LIFTOFF_SETUP
        | StackFrame::WASM_TO_JS
        | StackFrame::WASM_STACK_ENTRY
        | StackFrame::WASM_STACK_EXIT => return candidate,
        // Any other marker value is likely to be a bogus stack frame when being
        // called from the profiler (in particular, JavaScript frames, including
        // interpreted frames, should never have a StackFrame::Type marker).
        // Consider these frames "native".
        // TODO(jgruber): For the StackFrameIterator, I'm not sure this fallback
        // makes sense. Shouldn't we know how to handle all frames we encounter
        // there?
        StackFrame::BASELINE
        | StackFrame::BUILTIN
        | StackFrame::INTERPRETED
        | StackFrame::MAGLEV
        | StackFrame::MANUAL
        | StackFrame::NATIVE
        | StackFrame::NO_FRAME_TYPE
        | StackFrame::NUMBER_OF_TYPES
        | StackFrame::TURBOFAN_JS
        | StackFrame::TURBOFAN_STUB_WITH_CONTEXT
        | StackFrame::C_WASM_ENTRY => return StackFrame::NATIVE,
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl StackFrameIterator {
    pub unsafe fn ComputeStackFrameType(this: *const Self, state: *mut StackFrame_State) -> StackFrame_Type {
        if (*state).fp == kNullAddress && (*this).base.first_stack_only_ {
            return StackFrame::NO_FRAME_TYPE;
        }
        // We use unauthenticated_pc because it may come from
        // fast_c_call_caller_pc_address, for which authentication does not work.
        let pc = StackFrame::unauthenticated_pc_usize_ptr((*state).pc_address);
        // If the {pc} does not point into WebAssembly code we can rely on the
        // returned {wasm_code} to be null and fall back to {GetContainingCode}.
        let wasm_code = WasmCodeManager::LookupCode_Isolate_ptr(
            GetWasmCodeManager(),
            StackFrameIteratorBase::isolate(this as *const StackFrameIteratorBase),
            pc,
        );
        if !wasm_code.is_null() {
            match WasmCode::kind(wasm_code) {
                WasmCode::kWasmFunction => return StackFrame::WASM,
                WasmCode::kWasmToCapiWrapper => return StackFrame::WASM_EXIT,
                WasmCode::kWasmToJsWrapper => return StackFrame::WASM_TO_JS,
                WasmCode::kWasmStackEntryWrapper => return StackFrame::WASM_STACK_ENTRY,
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
        }
        // Look up the code object to figure out the type of the stack frame.
        let mut lookup_result =
            GetContainingCode(StackFrameIteratorBase::isolate(this as *const StackFrameIteratorBase), pc);
        if !lookup_result.base.base.base.base.base.__Cr_has_value_const_bef97() {
            return StackFrame::NATIVE;
        }
        let marker =
            *Memory::<isize>((*state).fp.wrapping_add(CommonFrameConstants::kContextOrFrameTypeOffset as usize));
        match GcSafeCode::kind(
            (*__Cr_optional_15d95::<internal_Tagged_c3d49<GcSafeCode>>::__Cr_value_f7c19(&raw mut lookup_result))
                .op_arrow(),
        ) {
            code_kind::BUILTIN | code_kind::FOR_TESTING | code_kind::FOR_TESTING_JS => 'switch: {
                if StackFrame::IsTypeMarker(marker as usize) {
                    break 'switch;
                }
                return ComputeBuiltinFrameType(
                    *__Cr_optional_15d95::<internal_Tagged_c3d49<GcSafeCode>>::__Cr_value_f7c19(&raw mut lookup_result),
                );
            }
            code_kind::BASELINE => {
                // Baseline code can be deoptimized by DiscardBaselineCodeVisitor.
                if GcSafeCode::marked_for_deoptimization(
                    (*__Cr_optional_15d95::<internal_Tagged_c3d49<GcSafeCode>>::__Cr_value_f7c19(
                        &raw mut lookup_result,
                    ))
                    .op_arrow(),
                ) {
                    return StackFrame::INTERPRETED;
                }
                return StackFrame::BASELINE;
            }
            code_kind::MAGLEV => {
                if StackFrame::IsTypeMarker(marker as usize) {
                    // An INTERNAL frame can be set up with an associated Maglev code
                    // object when calling into runtime to handle tiering. In this case,
                    // all stack slots are tagged pointers and should be visited through
                    // the usual logic.
                    return StackFrame::INTERNAL;
                }
                return StackFrame::MAGLEV;
            }
            code_kind::TURBOFAN_JS => return StackFrame::TURBOFAN_JS,
            code_kind::JS_TO_WASM_FUNCTION => {
                if GcSafeCode::builtin_id(
                    (*__Cr_optional_15d95::<internal_Tagged_c3d49<GcSafeCode>>::__Cr_value_f7c19(
                        &raw mut lookup_result,
                    ))
                    .op_arrow(),
                ) == builtin::JSToWasmWrapperAsm
                {
                    return StackFrame::JS_TO_WASM;
                }
                return StackFrame::TURBOFAN_STUB_WITH_CONTEXT;
            }
            code_kind::C_WASM_ENTRY => return StackFrame::C_WASM_ENTRY,
            code_kind::WASM_TO_JS_FUNCTION | code_kind::WASM_STACK_ENTRY => {
                // Should have been found by the WasmCode lookup above.
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            code_kind::WASM_FUNCTION | code_kind::WASM_TO_CAPI_FUNCTION => {
                // These never appear as on-heap Code objects.
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            code_kind::BYTECODE_HANDLER | code_kind::REGEXP | code_kind::INTERPRETED_FUNCTION => {
                // Fall back to the marker.
            }
            _ => {}
        }
        SafeStackFrameType(StackFrame::MarkerToType(marker))
    }
}

impl StackFrameIteratorForProfiler {
    pub unsafe fn ComputeStackFrameType(this: *const Self, state: *mut StackFrame_State) -> StackFrame_Type {
        if (*state).fp == kNullAddress {
            return StackFrame::NO_FRAME_TYPE;
        }
        // We use unauthenticated_pc because it may come from
        // fast_c_call_caller_pc_address, for which authentication does not work.
        let pc = StackFrame::unauthenticated_pc_usize_ptr((*state).pc_address);
        if IsWasmToJsWrapperCSA(pc) {
            return StackFrame::WASM_TO_JS;
        }
        let marker =
            *Memory::<isize>((*state).fp.wrapping_add(CommonFrameConstants::kContextOrFrameTypeOffset as usize));
        if StackFrame::IsTypeMarker(marker as usize) {
            return SafeStackFrameType(StackFrame::MarkerToType(marker));
        }
        let maybe_function = Tagged_Object::new_usize(*Memory::<usize>(
            (*state).fp.wrapping_add(StandardFrameConstants::kFunctionOffset as usize),
        ));
        if IsSmi_Tagged_Object(maybe_function) {
            return StackFrame::NATIVE;
        }
        let mut is_interpreter_frame =
            IsInterpreterFramePc(StackFrameIteratorBase::isolate(this as *const StackFrameIteratorBase), pc, state);
        // We might not be able to lookup the frame type since we're inside a signal
        // handler and the required locks are taken.
        if !is_interpreter_frame.base.base.base.base.base.__Cr_has_value_const_bef97() {
            return StackFrame::NO_FRAME_TYPE;
        }
        if *__Cr_optional_15d95::<bool>::__Cr_value_f7c19(&raw mut is_interpreter_frame) {
            return StackFrame::INTERPRETED;
        }
        StackFrame::TURBOFAN_JS
    }
}

impl StackFrame {
    /// Get the type and the state of the calling frame.
    pub unsafe fn GetCallerState(this: *const Self, state: *mut StackFrame_State) -> StackFrame_Type {
        ((**(this as *const *const StackFrame_vtable)).ComputeCallerState)(this, state);
        ((**((*this).iterator_ as *const *const StackFrameIteratorBase_vtable)).ComputeStackFrameType)(
            (*this).iterator_,
            state,
        )
    }
}

impl CommonFrame {
    pub unsafe fn GetCallerStackPointer(this: *const Self) -> usize {
        StackFrame::fp(this as *const StackFrame).wrapping_add(CommonFrameConstants::kCallerSPOffset as usize)
    }
}

impl NativeFrame {
    pub unsafe fn ComputeCallerState(this: *const Self, state: *mut StackFrame_State) {
        (*state).sp = StackFrame::caller_sp(this as *const StackFrame);
        (*state).fp = *Memory::<usize>(
            StackFrame::fp(this as *const StackFrame).wrapping_add(CommonFrameConstants::kCallerFPOffset as usize),
        );
        (*state).pc_address = StackFrame::ResolveReturnAddressLocation(
            StackFrame::fp(this as *const StackFrame).wrapping_add(CommonFrameConstants::kCallerPCOffset as usize)
                as *mut usize,
        );
        (*state).callee_pc = kNullAddress;
        (*state).constant_pool_address = std::ptr::null_mut::<usize>();
    }
}

impl EntryFrame {
    pub unsafe fn unchecked_code(this: *const Self) -> Tagged_HeapObject {
        Builtins::code(Isolate::builtins(StackFrame::isolate(this as *const StackFrame)), builtin::JSEntry).base
    }

    pub unsafe fn ComputeCallerState(this: *const Self, state: *mut StackFrame_State) {
        Self::GetCallerState(this, state);
    }

    pub unsafe fn GetCallerState(this: *const Self, state: *mut StackFrame_State) -> StackFrame_Type {
        let fast_c_call_caller_fp = *Memory::<usize>(
            StackFrame::fp(this as *const StackFrame)
                .wrapping_add(EntryFrameConstants::kNextFastCallFrameFPOffset as usize),
        );
        if fast_c_call_caller_fp != kNullAddress {
            let caller_pc_address = StackFrame::fp(this as *const StackFrame)
                .wrapping_add(EntryFrameConstants::kNextFastCallFramePCOffset as usize);
            return GetStateForFastCCallCallerFP(
                (*(this as *const StackFrame)).iterator_,
                fast_c_call_caller_fp,
                caller_pc_address,
                state,
            );
        }
        let next_exit_frame_fp = *Memory::<usize>(
            StackFrame::fp(this as *const StackFrame)
                .wrapping_add(EntryFrameConstants::kNextExitFrameFPOffset as usize),
        );
        ExitFrame::GetStateForFramePointer(next_exit_frame_fp, state)
    }
}

impl CWasmEntryFrame {
    pub unsafe fn GetCallerState(this: *const Self, state: *mut StackFrame_State) -> StackFrame_Type {
        let offset = CWasmEntryFrameConstants::kCEntryFPOffset;
        let fp = *Memory::<usize>(StackFrame::fp(this as *const StackFrame).wrapping_add(offset as usize));
        ExitFrame::GetStateForFramePointer(fp, state)
    }
}

impl ConstructEntryFrame {
    pub unsafe fn unchecked_code(this: *const Self) -> Tagged_HeapObject {
        Builtins::code(Isolate::builtins(StackFrame::isolate(this as *const StackFrame)), builtin::JSConstructEntry)
            .base
    }
}

impl ExitFrame {
    pub unsafe fn ComputeCallerState(this: *const Self, state: *mut StackFrame_State) {
        // Set up the caller state.
        (*state).sp = StackFrame::caller_sp(this as *const StackFrame);
        (*state).fp = *Memory::<usize>(
            StackFrame::fp(this as *const StackFrame).wrapping_add(CommonFrameConstants::kCallerFPOffset as usize),
        );
        (*state).pc_address = StackFrame::ResolveReturnAddressLocation(
            StackFrame::fp(this as *const StackFrame).wrapping_add(CommonFrameConstants::kCallerPCOffset as usize)
                as *mut usize,
        );
        (*state).callee_pc = kNullAddress;
    }

    /// Garbage collection support.
    pub unsafe fn Iterate(this: *const Self, v: *mut RootVisitor) {
        // The arguments are traversed as part of the expression stack of
        // the calling frame.
        StackFrame::IteratePc(
            this as *const StackFrame,
            v,
            StackFrame::constant_pool_address(this as *const StackFrame),
            StackFrame::GcSafeLookupCode(this as *const StackFrame),
        );
    }
}

impl ApiNamedAccessorExitFrame {
    /// GC support.
    pub unsafe fn Iterate(this: *const Self, v: *mut RootVisitor) {
        ((**(v as *const *const RootVisitor_vtable)).VisitRootPointer)(
            v,
            root::kStackRoots,
            std::ptr::null::<i8>(),
            rt::same_bytes(ApiAccessorExitFrame::property_key_slot(this as *const ApiAccessorExitFrame)),
        );
        ExitFrame::Iterate(this as *const ExitFrame, v);
    }
}

impl ExitFrame {
    /// Compute the state and type of an exit frame given a frame
    /// pointer. Used when constructing the first stack frame seen by an
    /// iterator and the frames following entry frames.
    pub unsafe fn GetStateForFramePointer(fp: usize, state: *mut StackFrame_State) -> StackFrame_Type {
        if fp == 0 {
            return StackFrame::NO_FRAME_TYPE;
        }
        let type_ = Self::ComputeFrameType(fp);
        let sp: usize = if type_ == StackFrame::WASM_EXIT {
            WasmExitFrame::ComputeStackPointer(fp)
        } else {
            Self::ComputeStackPointer(fp)
        };
        Self::FillState(fp, sp, state);
        type_
    }

    pub unsafe fn ComputeFrameType(fp: usize) -> StackFrame_Type {
        // Distinguish between different exit frame types.
        // Default to EXIT in all hairy cases (e.g., when called from profiler).
        let offset = TypedFrameConstants::kFrameTypeOffset;
        let marker = Tagged_Object::new_usize(*Memory::<usize>(fp.wrapping_add(offset as usize)));
        if !IsSmi_Tagged_Object(marker) {
            return StackFrame::EXIT;
        }
        let marker_int = base_bit_cast_T_144_2b5b3::<Tagged_Object, isize>(&raw const marker);
        let frame_type = (marker_int >> 1) as StackFrame_Type;
        match frame_type {
            StackFrame::BUILTIN_EXIT
            | StackFrame::API_NAMED_ACCESSOR_EXIT
            | StackFrame::API_INDEXED_ACCESSOR_EXIT
            | StackFrame::API_CALLBACK_EXIT
            | StackFrame::WASM_EXIT
            | StackFrame::WASM_JSPI
            | StackFrame::WASM_STACK_EXIT => frame_type,
            _ => StackFrame::EXIT,
        }
    }

    pub unsafe fn ComputeStackPointer(fp: usize) -> usize {
        *Memory::<usize>(fp.wrapping_add(ExitFrameConstants::kSPOffset as usize))
    }
}

impl WasmExitFrame {
    pub unsafe fn ComputeStackPointer(fp: usize) -> usize {
        // For WASM_EXIT frames, {sp} is only needed for finding the PC slot,
        // everything else is handled via safepoint information.
        let sp = fp.wrapping_add(WasmFrameConstants::kWasmInstanceDataOffset as usize);
        sp
    }
}

impl ExitFrame {
    pub unsafe fn FillState(fp: usize, sp: usize, state: *mut StackFrame_State) {
        (*state).sp = sp;
        (*state).fp = fp;
        (*state).pc_address =
            StackFrame::ResolveReturnAddressLocation(sp.wrapping_sub((1 * kPCOnStackSize) as usize) as *mut usize);
        (*state).callee_pc = kNullAddress;
        // The constant pool recorded in the exit frame is not associated
        // with the pc in this state (the return address into a C entry
        // stub).  ComputeCallerState will retrieve the constant pool
        // together with the associated caller pc.
        (*state).constant_pool_address = std::ptr::null_mut::<usize>();
    }
}

impl BuiltinExitFrame {
    /// Summarize Frame
    pub unsafe fn Summarize(
        ret: *mut FrameSummaries,
        this: *const Self,
        allow_allocation: StrongAlias<AllowAllocationTag, bool>,
    ) {
        let mut code = <internal_Tagged_c3d49<Code>>::new();
        let mut code_offset: i32 = -1;
        let mut t_2 = StackFrame::LookupCodeAndOffset(this as *const StackFrame);
        tuple_Tagged_Code_ref_i32_ref::op_assign_Tagged_Code_i32_0(
            &mut tie_Tagged_Code_i32(&raw mut code, &raw mut code_offset),
            &raw mut t_2,
        );
        rt::local!(summary, FrameSummary_JavaScriptFrameSummary);
        FrameSummary_JavaScriptFrameSummary::ctor(
            summary,
            StackFrame::isolate(this as *const StackFrame),
            Self::receiver(this),
            Self::function(this),
            internal_Cast_T_SourceLocation_520_d1ea1::<Code, AbstractCode>(code, SourceLocation::CurrentIfDebug()),
            code_offset,
            Self::IsConstructor(this),
        );
        FrameSummaries::ctor_FrameSummary(ret, &mut rt::scoped(FrameSummary::new_JavaScriptFrameSummary(*summary)).0);
    }

    pub unsafe fn function(this: *const Self) -> internal_Tagged_c3d49<JSFunction> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::target_slot_object(this),
            SourceLocation::CurrentIfDebug(),
        )
    }

    pub unsafe fn receiver(this: *const Self) -> Tagged_Object { Self::receiver_slot_object(this) }

    pub unsafe fn GetParameter(this: *const Self, i: i32) -> Tagged_Object {
        let offset = BuiltinExitFrameConstants::kFirstArgumentOffset.wrapping_add(i.wrapping_mul(kSystemPointerSize));
        Tagged_Object::new_usize(*Memory::<usize>(
            StackFrame::fp(this as *const StackFrame).wrapping_add(offset as usize),
        ))
    }

    pub unsafe fn ComputeParametersCount(this: *const Self) -> u32 {
        let argc_slot = Self::argc_slot_object(this);
        // Argc also counts the receiver and extra arguments for BuiltinExitFrame
        // (target, new target and argc itself), therefore the real argument count
        // has to be adjusted.
        let argc = Smi::ToUInt(argc_slot);
        argc.wrapping_sub(BuiltinExitFrameConstants::kNumExtraArgsWithReceiver as u32)
    }

    /// Check if this frame is a constructor frame invoked through 'new'.
    pub unsafe fn IsConstructor(this: *const Self) -> bool { !IsUndefined(Self::new_target_slot_object(this)) }
}

impl ApiCallbackExitFrame {
    /// In case function slot contains FunctionTemplateInfo, instantiate the
    /// function, stores it in the function slot and returns JSFunction handle.
    /// Returns an empty handle if instantiation would be required and either
    /// allow_allocation is false or interrupt-handler side effects are disallowed.
    pub unsafe fn GetFunction(
        this: *const Self,
        allow_allocation: StrongAlias<AllowAllocationTag, bool>,
    ) -> DirectHandle<JSFunction> {
        let maybe_function = Self::target(this);
        if IsJSFunction_Tagged_HeapObject(maybe_function) {
            return DirectHandle::<JSFunction>::FromSlot(Self::target_slot(this).base.location());
        }
        if !*StrongAlias::<AllowAllocationTag, bool>::to_bool_ref(&raw const allow_allocation)
            || !AllowSideEffectsInInterruptHandler::IsAllowed(StackFrame::isolate(this as *const StackFrame))
        {
            // Instantiation would allocate and mutate JSObjects, return empty handle.
            return DirectHandle::<JSFunction>::new();
        }
        let function_template_info = DirectHandle::<FunctionTemplateInfo>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<FunctionTemplateInfo>(
                maybe_function,
                SourceLocation::CurrentIfDebug(),
            ),
            StackFrame::isolate(this as *const StackFrame),
        );
        // Instantiate function for the correct context.
        let native_context = DirectHandle::<NativeContext>::internal_new_T_Isolate_ptr_439a9(
            Context::native_context(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<Context>(
                    Self::context(this),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            ),
            StackFrame::isolate(this as *const StackFrame),
        );
        let function = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(
            ApiNatives::InstantiateFunction_DirectHandle_NativeContext(
                StackFrame::isolate(this as *const StackFrame),
                native_context,
                function_template_info,
                MaybeDirectHandle::<Name>::new(),
            )
            .ToHandleChecked(),
        );
        Self::set_target(this, function.internal_op_deref_const_6bcd5().base);
        function
    }

    pub unsafe fn GetFunctionTemplateInfo(this: *const Self) -> DirectHandle<FunctionTemplateInfo> {
        let maybe_function = Self::target(this);
        if IsJSFunction_Tagged_HeapObject(maybe_function) {
            let shared_info = JSFunction::shared(
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<JSFunction>(
                    maybe_function,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            );
            return internal_direct_handle_T_Isolate_ptr_140_6c2a3::<FunctionTemplateInfo>(
                SharedFunctionInfo::api_func_data(shared_info.op_arrow()),
                StackFrame::isolate(this as *const StackFrame),
            );
        }
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<FunctionTemplateInfo>(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<FunctionTemplateInfo>(
                maybe_function,
                SourceLocation::CurrentIfDebug(),
            ),
            StackFrame::isolate(this as *const StackFrame),
        )
    }

    pub unsafe fn SummarizeApiFrame(
        ret: *mut FrameSummaries,
        this: *const Self,
        is_constructor: bool,
        allow_allocation: StrongAlias<AllowAllocationTag, bool>,
    ) {
        let function = Self::GetFunction(this, allow_allocation);
        if function.is_null() {
            // GetFunction() would need to instantiate the function, skip this frame.
            *ret = rt::zeroed!(FrameSummaries);
            FrameSummaries::ctor(ret);
            return;
        }
        let mut code = <internal_Tagged_c3d49<Code>>::new();
        let mut code_offset: i32 = -1;
        let mut t_2 = StackFrame::LookupCodeAndOffset(this as *const StackFrame);
        tuple_Tagged_Code_ref_i32_ref::op_assign_Tagged_Code_i32_0(
            &mut tie_Tagged_Code_i32(&raw mut code, &raw mut code_offset),
            &raw mut t_2,
        );
        rt::local!(summary, FrameSummary_JavaScriptFrameSummary);
        FrameSummary_JavaScriptFrameSummary::ctor(
            summary,
            StackFrame::isolate(this as *const StackFrame),
            Self::receiver(this),
            function.internal_op_deref_const_6bcd5(),
            internal_Cast_T_SourceLocation_520_d1ea1::<Code, AbstractCode>(code, SourceLocation::CurrentIfDebug()),
            code_offset,
            is_constructor,
        );
        FrameSummaries::ctor_FrameSummary(ret, &mut rt::scoped(FrameSummary::new_JavaScriptFrameSummary(*summary)).0);
    }
}

impl ApiConstructExitFrame {
    /// Garbage collection support.
    pub unsafe fn Iterate(this: *const Self, v: *mut RootVisitor) {
        // New.target slot is located in the frame, so it has to be visited
        // explicitly.
        ((**(v as *const *const RootVisitor_vtable)).VisitRootPointer)(
            v,
            root::kStackRoots,
            std::ptr::null::<i8>(),
            rt::same_bytes(Self::new_target_slot(this)),
        );
        ExitFrame::Iterate(this as *const ExitFrame, v);
    }
}

impl ApiAccessorExitFrame {
    /// Summarize Frame
    pub unsafe fn Summarize(
        ret: *mut FrameSummaries,
        this: *const Self,
        allow_allocation: StrongAlias<AllowAllocationTag, bool>,
    ) {
        // Theses kinds of frames are not supposed to appear in exception stack
        // traces.
        *ret = rt::zeroed!(FrameSummaries);
        FrameSummaries::ctor(ret);
    }
}

pub unsafe fn PrintIndex(accumulator: *mut StringStream, mode: StackFrame_PrintMode, index: i32) {
    StringStream::Add_i32(
        accumulator,
        if mode == StackFrame::OVERVIEW {
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"%5d: ".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            }
        } else {
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"[%d]: ".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            }
        },
        index,
    );
}

pub unsafe fn StringForStackFrameType(type_: StackFrame_Type) -> *const i8 {
    match type_ {
        StackFrame::ENTRY => c"EntryFrame".as_ptr(),
        StackFrame::CONSTRUCT_ENTRY => c"ConstructEntryFrame".as_ptr(),
        StackFrame::EXIT => c"ExitFrame".as_ptr(),
        StackFrame::INTERPRETED => c"InterpretedFrame".as_ptr(),
        StackFrame::BASELINE => c"BaselineFrame".as_ptr(),
        StackFrame::MAGLEV => c"MaglevFrame".as_ptr(),
        StackFrame::TURBOFAN_JS => c"TurbofanJSFrame".as_ptr(),
        StackFrame::STUB => c"StubFrame".as_ptr(),
        StackFrame::TURBOFAN_STUB_WITH_CONTEXT => c"TurbofanStubWithContextFrame".as_ptr(),
        StackFrame::BUILTIN_CONTINUATION => c"BuiltinContinuationFrame".as_ptr(),
        StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION => c"JavaScriptBuiltinContinuationFrame".as_ptr(),
        StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH => {
            c"JavaScriptBuiltinContinuationWithCatchFrame".as_ptr()
        }
        StackFrame::INTERNAL => c"InternalFrame".as_ptr(),
        StackFrame::CONSTRUCT => c"ConstructFrame".as_ptr(),
        StackFrame::FAST_CONSTRUCT => c"FastConstructFrame".as_ptr(),
        StackFrame::BUILTIN => c"BuiltinFrame".as_ptr(),
        StackFrame::BUILTIN_EXIT => c"BuiltinExitFrame".as_ptr(),
        StackFrame::API_CALLBACK_EXIT => c"ApiCallbackExitFrame".as_ptr(),
        StackFrame::API_CONSTRUCT_EXIT => c"ApiConstructExitFrame".as_ptr(),
        StackFrame::API_NAMED_ACCESSOR_EXIT => c"ApiNamedAccessorExitFrame".as_ptr(),
        StackFrame::API_INDEXED_ACCESSOR_EXIT => c"ApiIndexedAccessorExitFrame".as_ptr(),
        StackFrame::NATIVE => c"NativeFrame".as_ptr(),
        StackFrame::IRREGEXP => c"IrregexpFrame".as_ptr(),
        StackFrame::WASM => c"WasmFrame".as_ptr(),
        StackFrame::WASM_TO_JS => c"WasmToJsFrame".as_ptr(),
        StackFrame::JS_TO_WASM => c"JsToWasmFrame".as_ptr(),
        StackFrame::WASM_JSPI => c"WasmJspiFrame".as_ptr(),
        StackFrame::WASM_DEBUG_BREAK => c"WasmDebugBreakFrame".as_ptr(),
        StackFrame::C_WASM_ENTRY => c"CWasmEntryFrame".as_ptr(),
        StackFrame::WASM_STACK_ENTRY => c"WasmStackEntryFrame".as_ptr(),
        StackFrame::WASM_STACK_EXIT => c"WasmStackExitFrame".as_ptr(),
        StackFrame::WASM_EXIT => c"WasmExitFrame".as_ptr(),
        StackFrame::WASM_LIFTOFF_SETUP => c"WasmLiftoffSetupFrame".as_ptr(),
        StackFrame::NO_FRAME_TYPE => c"NoFrameType".as_ptr(),
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

impl StackFrame {
    pub unsafe fn Print(
        this: *const Self,
        accumulator: *mut StringStream,
        mode: StackFrame_PrintMode,
        index: i32,
        allow_allocation: StrongAlias<AllowAllocationTag, bool>,
    ) {
        PrintIndex(accumulator, mode, index);
        StringStream::Add(
            accumulator,
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(StringForStackFrameType(((**(this
                as *const *const StackFrame_vtable))
                .type_)(
                this
            ))),
        );
        StringStream::Add_void_ptr(
            accumulator,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c" [pc: %p]\n".as_ptr(),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
            Self::maybe_unauthenticated_pc(this) as *mut rt::c_void,
        );
    }
}

impl BuiltinExitFrame {
    pub unsafe fn Print(
        this: *const Self,
        accumulator: *mut StringStream,
        mode: StackFrame_PrintMode,
        index: i32,
        allow_allocation: StrongAlias<AllowAllocationTag, bool>,
    ) {
        let receiver = Self::receiver(this);
        let function = Self::function(this);
        let sfi = JSFunction::shared(function.op_arrow());
        StringStream::PrintSecurityTokenIfChanged(
            accumulator,
            StackFrame::isolate(this as *const StackFrame),
            function,
        );
        PrintIndex(accumulator, mode, index);
        StringStream::Add(
            accumulator,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"BuiltinExitFrame ".as_ptr(),
                __size_: 17,
                _of: std::marker::PhantomData,
            },
        );
        if SharedFunctionInfo::HasBuiltinId(sfi.op_arrow()) {
            // API functions have builtin code but not builtin SFIs, so don't print the
            // builtins for those.
            StringStream::Add_const_i8_ptr(
                accumulator,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"[builtin: %s] ".as_ptr(),
                    __size_: 14,
                    _of: std::marker::PhantomData,
                },
                Builtins::name(SharedFunctionInfo::builtin_id(sfi.op_arrow())),
            );
        }
        if Self::IsConstructor(this) {
            StringStream::Add(
                accumulator,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"new ".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
            );
        }
        StringStream::PrintFunction(accumulator, StackFrame::isolate(this as *const StackFrame), function, receiver);
        StringStream::Add_Tagged_Object(
            accumulator,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(this=%o".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
            receiver,
        );
        // Print the parameters.
        let parameters_count = Self::ComputeParametersCount(this);
        for i in 0..parameters_count {
            StringStream::Add_Tagged_Object(
                accumulator,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c",%o".as_ptr(),
                    __size_: 3,
                    _of: std::marker::PhantomData,
                },
                Self::GetParameter(this, i as i32),
            );
        }
        StringStream::Add(
            accumulator,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c")\n".as_ptr(),
                __size_: 2,
                _of: std::marker::PhantomData,
            },
        );
    }
}

impl ApiCallbackExitFrame {
    pub unsafe fn PrintApiFrame(
        this: *const Self,
        accumulator: *mut StringStream,
        mode: StackFrame_PrintMode,
        index: i32,
        is_constructor: bool,
        allow_allocation: StrongAlias<AllowAllocationTag, bool>,
    ) {
        let function = Self::GetFunction(this, allow_allocation);
        if !function.is_null() {
            StringStream::PrintSecurityTokenIfChanged(
                accumulator,
                StackFrame::isolate(this as *const StackFrame),
                function.internal_op_deref_const_6bcd5(),
            );
        }
        PrintIndex(accumulator, mode, index);
        StringStream::Add(
            accumulator,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"ApiCallbackExitFrame ".as_ptr(),
                __size_: 21,
                _of: std::marker::PhantomData,
            },
        );
        if is_constructor {
            StringStream::Add(
                accumulator,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"new ".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
            );
        }
        let receiver = Self::receiver(this);
        if function.is_null() {
            let ft_info = Self::GetFunctionTemplateInfo(this);
            StringStream::Add_void_ptr(
                accumulator,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"<uninstantiated FunctionTemplateInfo: %p".as_ptr(),
                    __size_: 40,
                    _of: std::marker::PhantomData,
                },
                HeapObject::ptr(ft_info.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    as *mut rt::c_void,
            );
            let class_name = Tagged_Object::new_TaggedImpl_1_usize(
                FunctionTemplateInfo::class_name(ft_info.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                    .base
                    .base,
            );
            if IsString(class_name) {
                StringStream::Add(
                    accumulator,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c" class_name=".as_ptr(),
                        __size_: 12,
                        _of: std::marker::PhantomData,
                    },
                );
                StringStream::PrintName(accumulator, class_name);
            }
            StringStream::Add(
                accumulator,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c">".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            );
        } else {
            StringStream::PrintFunction(
                accumulator,
                StackFrame::isolate(this as *const StackFrame),
                function.internal_op_deref_const_6bcd5(),
                receiver,
            );
        }
        StringStream::Add_Tagged_Object(
            accumulator,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(this=%o".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
            receiver,
        );
        // Print the parameters.
        let parameters_count = Self::ComputeParametersCount(this);
        for i in 0..parameters_count {
            StringStream::Add_Tagged_Object(
                accumulator,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c",%o".as_ptr(),
                    __size_: 3,
                    _of: std::marker::PhantomData,
                },
                Self::GetParameter(this, i as i32),
            );
        }
        StringStream::Add(
            accumulator,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c")\n\n".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        );
    }

    pub unsafe fn Print(
        this: *const Self,
        accumulator: *mut StringStream,
        mode: StackFrame_PrintMode,
        index: i32,
        allow_allocation: StrongAlias<AllowAllocationTag, bool>,
    ) {
        Self::PrintApiFrame(this, accumulator, mode, index, false, allow_allocation);
    }
}

impl ApiConstructExitFrame {
    pub unsafe fn Print(
        this: *const Self,
        accumulator: *mut StringStream,
        mode: StackFrame_PrintMode,
        index: i32,
        allow_allocation: StrongAlias<AllowAllocationTag, bool>,
    ) {
        ApiCallbackExitFrame::PrintApiFrame(
            this as *const ApiCallbackExitFrame,
            accumulator,
            mode,
            index,
            true,
            allow_allocation,
        );
    }
}

impl ApiNamedAccessorExitFrame {
    pub unsafe fn Print(
        this: *const Self,
        accumulator: *mut StringStream,
        mode: StackFrame_PrintMode,
        index: i32,
        allow_allocation: StrongAlias<AllowAllocationTag, bool>,
    ) {
        PrintIndex(accumulator, mode, index);
        StringStream::Add(
            accumulator,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"api accessor exit frame: ".as_ptr(),
                __size_: 25,
                _of: std::marker::PhantomData,
            },
        );
        let name = Self::property_name(this);
        let holder = ApiAccessorExitFrame::holder(this as *const ApiAccessorExitFrame);
        StringStream::Add_Tagged_Object_Tagged_Name(
            accumulator,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(holder=%o, name=%o)\n".as_ptr(),
                __size_: 21,
                _of: std::marker::PhantomData,
            },
            holder,
            name,
        );
    }
}

impl ApiIndexedAccessorExitFrame {
    pub unsafe fn Print(
        this: *const Self,
        accumulator: *mut StringStream,
        mode: StackFrame_PrintMode,
        index: i32,
        allow_allocation: StrongAlias<AllowAllocationTag, bool>,
    ) {
        // These frames are not created yet.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl CommonFrame {
    /// Returns the address of the n'th expression stack element.
    pub unsafe fn GetExpressionAddress(this: *const Self, n: i32) -> usize {
        let offset = StandardFrameConstants::kExpressionsOffset;
        StackFrame::fp(this as *const StackFrame)
            .wrapping_add(offset as usize)
            .wrapping_sub(n.wrapping_mul(kSystemPointerSize) as usize)
    }
}

impl UnoptimizedJSFrame {
    pub unsafe fn GetExpressionAddress(this: *const Self, n: i32) -> usize {
        let offset = UnoptimizedFrameConstants::kExpressionsOffset;
        StackFrame::fp(this as *const StackFrame)
            .wrapping_add(offset as usize)
            .wrapping_sub(n.wrapping_mul(kSystemPointerSize) as usize)
    }
}

impl CommonFrame {
    /// Accessors.
    /// TODO(victorgomes): CommonFrames don't have context.
    pub unsafe fn context(this: *const Self) -> Tagged_Object {
        Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(StackFrame::isolate(this as *const StackFrame))
                .undefined_value()
                .base
                .base
                .base,
        )
    }

    pub unsafe fn position(this: *const Self) -> i32 {
        let mut code = <internal_Tagged_c3d49<Code>>::new();
        let mut code_offset: i32 = -1;
        let mut t_2 = StackFrame::LookupCodeAndOffset(this as *const StackFrame);
        tuple_Tagged_Code_ref_i32_ref::op_assign_Tagged_Code_i32_0(
            &mut tie_Tagged_Code_i32(&raw mut code, &raw mut code_offset),
            &raw mut t_2,
        );
        Code::SourcePosition(code.op_arrow(), code_offset)
    }

    pub unsafe fn ComputeExpressionsCount(this: *const Self) -> i32 {
        let base: usize = ((**(this as *const *const CommonFrame_vtable)).GetExpressionAddress)(this, 0);
        let limit = StackFrame::sp(this as *const StackFrame).wrapping_sub(kSystemPointerSize as usize);
        // Include register-allocated locals in number of expressions.
        (base.wrapping_sub(limit) / kSystemPointerSize as usize) as i32
    }

    pub unsafe fn ComputeCallerState(this: *const Self, state: *mut StackFrame_State) {
        (*state).fp = Self::caller_fp(this);
        if (*state).fp == kNullAddress {
            // An empty FP signals the first frame of a stack segment. The caller is
            // on a different stack, or is unbound (suspended stack).
            // DCHECK(isolate_->wasm_stacks() != nullptr); // I.e., JSPI active
            return;
        }
        (*state).sp = StackFrame::caller_sp(this as *const StackFrame);
        (*state).pc_address = StackFrame::ResolveReturnAddressLocation(
            StackFrame::fp(this as *const StackFrame).wrapping_add(CommonFrameConstants::kCallerPCOffset as usize)
                as *mut usize,
        );
        (*state).callee_fp = StackFrame::fp(this as *const StackFrame);
        (*state).callee_pc = StackFrame::maybe_unauthenticated_pc(this as *const StackFrame);
        (*state).constant_pool_address = StackFrame::fp(this as *const StackFrame)
            .wrapping_add(CommonFrameConstants::kConstantPoolOffset as usize)
            as *mut usize;
    }

    /// Build a list with summaries for this frame including all inlined frames.
    /// The functions are ordered bottom-to-top (i.e. summaries.last() is the
    /// top-most activation; caller comes before callee).
    pub unsafe fn Summarize(
        ret: *mut FrameSummaries,
        this: *const Self,
        allow_allocation: StrongAlias<AllowAllocationTag, bool>,
    ) {
        // This should only be called on frames which override this method.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

pub unsafe fn VisitSpillSlot(isolate: *mut Isolate, v: *mut RootVisitor, spill_slot: FullObjectSlot) {
    // Spill slots may contain compressed values in which case the upper
    // 32-bits will contain zeros. In order to simplify handling of such
    // slots in GC we decompress into a local variable, let the visitor
    // update it, and then compress back into the stack slot.
    //
    // When external code space is enabled the spill slot could contain both
    // InstructionStream and non-InstructionStream references, which have
    // different cage bases. So unconditional decompression of the value might
    // corrupt InstructionStream pointers. However, given that 1) the
    // InstructionStream pointers are never compressed by design (because
    //    otherwise we wouldn't know which cage base to apply for
    //    decompression, see respective DCHECKs in
    //    RelocInfo::target_object()),
    // 2) there's no need to update the upper part of the full pointer
    //    because if it was there then it'll stay the same,
    // we can avoid updating upper part of the spill slot if it already
    // contains full value.
    // TODO(v8:11880): Remove this special handling by enforcing builtins
    // to use CodeTs instead of InstructionStream objects.
    let value = *spill_slot.base.location();
    let compressed_value = value as u32;
    let is_compressed = value <= 0xFFFF_FFFF;
    if (compressed_value as isize & kSmiTagMask) != kSmiTag as isize && is_compressed {
        let decompressed =
            V8HeapCompressionSchemeImpl::<MainCage>::internal_DecompressTagged_u32_2e3ea(compressed_value);
        let local_slot = FullObjectSlot::new_usize_ptr(&raw const decompressed);
        ((**(v as *const *const RootVisitor_vtable)).VisitRootPointer)(
            v,
            root::kStackRoots,
            std::ptr::null::<i8>(),
            rt::same_bytes(local_slot),
        );
        // Restore compression. Generated code should be able to trust that
        // compressed spill slots remain compressed.
        *spill_slot.base.location() = V8HeapCompressionSchemeImpl::<MainCage>::CompressObject(decompressed) as usize;
        return;
    }
    ((**(v as *const *const RootVisitor_vtable)).VisitRootPointer)(
        v,
        root::kStackRoots,
        std::ptr::null::<i8>(),
        rt::same_bytes(spill_slot),
    );
}

pub unsafe fn VisitSpillSlots(
    isolate: *mut Isolate,
    v: *mut RootVisitor,
    first_slot_offset: FullObjectSlot,
    tagged_slots: base_Vector_d161b<u8>,
) {
    let mut slot_offset = first_slot_offset;
    for mut bits in rt::values(tagged_slots.begin(), tagged_slots.end()) {
        while bits != 0 {
            let bit = CountTrailingZeros_u8_8(bits) as i32;
            bits &= !1i32.wrapping_shl(bit as u32) as u8;
            let spill_slot = slot_offset.base.internal_op_add_u32_const_8235e(bit as u32);
            VisitSpillSlot(isolate, v, spill_slot);
        }
        SlotBase_FullObjectSlot_usize_8::op_add_assign::<{ internal_kSlotDataSize_e5c4a }>(
            &raw mut slot_offset.base,
            kBitsPerByte as u32,
        );
    }
}

pub unsafe fn VisitWasmParameterSlot(v: *mut RootVisitor, param_slot: FullObjectSlot) {
    // Incoming Wasm parameter slots on the stack (or spilled by
    // WasmLiftoffSetupFrame / GenericWasmToJSWrapper before parameter processing)
    // may contain arbitrary upper 32 bits if an attacker redirected an indirect
    // call or passed an untagged value. Unconditionally treat the lower 32 bits
    // as a compressed tagged value and write back the sanitized 64-bit value.
    let compressed_value = *param_slot.base.location() as u32;
    if (compressed_value as isize & kSmiTagMask) == kSmiTag as isize {
        *param_slot.base.location() = compressed_value as usize;
        return;
    }
    let decompressed = V8HeapCompressionSchemeImpl::<MainCage>::internal_DecompressTagged_u32_2e3ea(compressed_value);
    let local_slot = FullObjectSlot::new_usize_ptr(&raw const decompressed);
    ((**(v as *const *const RootVisitor_vtable)).VisitRootPointer)(
        v,
        root::kStackRoots,
        std::ptr::null::<i8>(),
        rt::same_bytes(local_slot),
    );
    *param_slot.base.location() = decompressed;
}

pub unsafe fn VisitWasmParameterSlots(v: *mut RootVisitor, start: FullObjectSlot, end: FullObjectSlot) {
    let mut slot = start;
    while slot.base.op_lt(end.base) {
        VisitWasmParameterSlot(v, slot);
        SlotBase_FullObjectSlot_usize_8::op_inc::<{ internal_kSlotDataSize_e5c4a }>(&raw mut slot.base);
    }
}

pub unsafe fn GetSafepointEntryFromCodeCache(
    isolate: *mut Isolate,
    inner_pointer: usize,
    entry: *mut InnerPointerToCodeCache_Entry,
) -> *mut SafepointEntry {
    if !InnerPointerToCodeCache_Entry::safepoint_is_initialized(entry) {
        rt::local!(table, SafepointTable);
        SafepointTable::ctor_Isolate_ptr_usize_Tagged_GcSafeCode(
            table,
            isolate,
            inner_pointer,
            *__Cr_optional_15d95::<internal_Tagged_c3d49<GcSafeCode>>::__Cr_value_f7c19(&raw mut (*entry).code),
        );
        let _table = rt::guard(table);
        InnerPointerToCodeCache_Entry::ToSafepoint(entry);
        SafepointEntry::CopyFrom(&raw mut (*entry).safepoint_entry, SafepointTable::FindEntry(table, inner_pointer));
    }
    &raw mut (*entry).safepoint_entry
}

pub unsafe fn GetMaglevSafepointEntryFromCodeCache(
    isolate: *mut Isolate,
    inner_pointer: usize,
    entry: *mut InnerPointerToCodeCache_Entry,
) -> *mut MaglevSafepointEntry {
    if !InnerPointerToCodeCache_Entry::safepoint_is_initialized(entry) {
        InnerPointerToCodeCache_Entry::ToMaglevSafepoint(entry);
        *(*entry).maglev_safepoint_entry() = MaglevSafepointTable::FindEntry_Isolate_ptr(
            isolate,
            *__Cr_optional_15d95::<internal_Tagged_c3d49<GcSafeCode>>::__Cr_value_f7c19(&raw mut (*entry).code),
            inner_pointer,
        );
    }
    (*entry).maglev_safepoint_entry()
}

impl WasmFrame {
    pub unsafe fn Iterate(this: *const Self, v: *mut RootVisitor) {
        //  ===  WasmFrame ===
        //  +-------------------------+-----------------------------------------
        //  |   out_param n           |  <-- parameters_base / sp
        //  |       ...               |
        //  |   out_param 0           |  (these can be tagged or untagged)
        //  +-------------------------+-----------------------------------------
        //  |   spill_slot n          |  <-- parameters_limit                  ^
        //  |       ...               |                               spill_slot_space
        //  |   spill_slot 0          |                                        v
        //  +-------------------------+-----------------------------------------
        //  | WasmFeedback(*)         |  <-- frame_header_base                 ^
        //  |- - - - - - - - - - - - -|                                        |
        //  | WasmTrustedInstanceData |                                        |
        //  |- - - - - - - - - - - - -|                                        |
        //  |   Type Marker           |                                        |
        //  |- - - - - - - - - - - - -|                              frame_header_size
        //  | [Constant Pool]         |                                        |
        //  |- - - - - - - - - - - - -|                                        |
        //  | saved frame ptr         |  <-- fp                                |
        //  |- - - - - - - - - - - - -|                                        |
        //  |  return addr            |  <-- tagged_parameter_limit            v
        //  +-------------------------+-----------------------------------------
        //  |    in_param n           |
        //  |       ...               |
        //  |    in_param 0           |  <-- first_tagged_parameter_slot
        //  +-------------------------+-----------------------------------------
        //
        // (*) Only if compiled by Liftoff and with --wasm-inlining.

        let pair = WasmCodeManager::LookupCodeAndSafepoint(
            GetWasmCodeManager(),
            StackFrame::isolate(this as *const StackFrame),
            StackFrame::maybe_unauthenticated_pc(this as *const StackFrame),
        );
        let wasm_code = pair.first;
        let safepoint_entry = pair.second;
        // Determine the fixed header and spill slot area size.
        // The last value in the frame header is the calling PC, which should
        // not be visited.
        let mut frame_header_size = WasmFrameConstants::kFixedFrameSizeFromFp;
        if WasmCode::is_liftoff(wasm_code) && WasmCode::frame_has_feedback_slot(wasm_code) {
            // Frame has Wasm feedback slot.
            frame_header_size = frame_header_size.wrapping_add(kSystemPointerSize);
        }
        let spill_slot_space = WasmCode::stack_slots(wasm_code)
            .wrapping_mul(kSystemPointerSize)
            .wrapping_sub(frame_header_size.wrapping_add(CommonFrameConstants::kFixedFrameSizeAboveFp));
        // Fixed frame slots.
        let frame_header_base = FullObjectSlot::new_usize_ptr(Memory::<usize>(
            StackFrame::fp(this as *const StackFrame).wrapping_sub(frame_header_size as usize),
        ));
        let frame_header_limit = FullObjectSlot::new_usize_ptr(Memory::<usize>(
            StackFrame::fp(this as *const StackFrame).wrapping_sub(CommonFrameConstants::kCPSlotSize as usize),
        ));
        // Visit parameters passed to the callee.
        // Frame layout without stack switching (stack grows upwards):
        //
        //         | callee      |
        //         | frame       |
        //         |-------------| <- sp()
        //         | out params  |
        //         |-------------| <- frame_header_base - spill_slot_space
        //         | spill slots |
        //         |-------------| <- frame_header_base
        //         | frame header|
        //         |-------------| <- fp()
        //
        // With stack-switching:
        //
        //        Secondary stack:      Central stack:
        //
        //                              | callee     |
        //                              | frame      |
        //                              |------------| <- sp()
        //                              | out params |
        //        |-------------|       |------------| <- maybe_stack_switch.target_sp
        //        | spill slots |
        //        |-------------| <- frame_header_base
        //        | frame header|
        //        |-------------| <- fp()
        //
        // The base (lowest address) of the outgoing stack parameters area is always
        // sp(), and the limit (highest address) is either {frame_header_base -
        // spill_slot_space} or {maybe_stack_switch.target_sp} depending on
        // stack-switching.
        let mut maybe_stack_switch = StackMemory_StackSwitchInfo::new();
        if !StackFrameIteratorBase::wasm_stack((*(this as *const StackFrame)).iterator_).is_null() {
            maybe_stack_switch = *StackMemory::stack_switch_info(StackFrameIteratorBase::wasm_stack(
                (*(this as *const StackFrame)).iterator_,
            ));
        }
        let parameters_limit = FullObjectSlot::new_usize(
            if maybe_stack_switch.has_value()
                && maybe_stack_switch.source_fp == StackFrame::fp(this as *const StackFrame)
            {
                maybe_stack_switch.target_sp
            } else {
                frame_header_base.base.address().wrapping_sub(spill_slot_space as usize)
            },
        );
        let spill_space_end =
            FullObjectSlot::new_usize(frame_header_base.base.address().wrapping_sub(spill_slot_space as usize));
        // Visit the rest of the parameters if they are tagged.
        let has_tagged_outgoing_params = WasmCode::kind(wasm_code) != WasmCode::kWasmFunction
            && WasmCode::kind(wasm_code) != WasmCode::kWasmToCapiWrapper;
        if !StackFrame::InFastCCall(this as *const StackFrame) {
            if has_tagged_outgoing_params {
                let parameters_base =
                    FullObjectSlot::new_usize_ptr(Memory::<usize>(StackFrame::sp(this as *const StackFrame)));
                ((**(v as *const *const RootVisitor_vtable)).VisitRootPointers)(
                    v,
                    root::kStackRoots,
                    std::ptr::null::<i8>(),
                    rt::same_bytes(parameters_base),
                    rt::same_bytes(parameters_limit),
                );
            } else if WasmCode::kind(wasm_code) == WasmCode::kWasmFunction
                && StackFrame::callee_pc(this as *const StackFrame) != kNullAddress
            {
                // If a Wasm function calls a builtin with tagged stack parameters,
                // visit those parameters. (Calls to other Wasm functions or to
                // WasmToJsWrapperCSA have their tagged stack parameters visited by the
                // callee frame instead.)
                let builtin = OffHeapInstructionStream::TryLookupCode(
                    StackFrame::isolate(this as *const StackFrame),
                    StackFrame::callee_pc(this as *const StackFrame),
                );
                if Builtins::IsBuiltinId_Builtin(builtin) {
                    let descriptor = Builtins::CallInterfaceDescriptorFor(builtin);
                    if base_op_and_T_T_26ac5(descriptor.flags(), CallInterfaceDescriptorData::kNoStackScan)
                        .base_op_lnot_const_bdfd3()
                    {
                        let stack_params = descriptor.GetStackParameterCount();
                        if stack_params > 0 {
                            let parameters_base = FullObjectSlot::new_usize_ptr(Memory::<usize>(StackFrame::sp(
                                this as *const StackFrame,
                            )));
                            ((**(v as *const *const RootVisitor_vtable)).VisitRootPointers)(
                                v,
                                root::kStackRoots,
                                std::ptr::null::<i8>(),
                                rt::same_bytes(parameters_base),
                                rt::same_bytes(
                                    parameters_base.base.internal_op_add_u32_const_8235e(stack_params as u32),
                                ),
                            );
                        }
                    }
                }
            }
        }
        // Visit pointer spill slots and locals.
        if (*safepoint_entry).base.is_initialized() {
            VisitSpillSlots(
                StackFrame::isolate(this as *const StackFrame),
                v,
                spill_space_end,
                SafepointEntry::tagged_slots(safepoint_entry),
            );
        }
        // Visit tagged parameters that have been passed to the function of this
        // frame. Conceptionally these parameters belong to the parent frame. However,
        // the exact count is only known by this frame (in the presence of tail calls,
        // this information cannot be derived from the call site).
        if WasmCode::num_tagged_parameter_slots(wasm_code) > 0 {
            let mut tagged_parameter_base =
                FullObjectSlot::new_usize_ptr(Memory::<usize>(StackFrame::caller_sp(this as *const StackFrame)));
            SlotBase_FullObjectSlot_usize_8::op_add_assign::<{ internal_kSlotDataSize_e5c4a }>(
                &raw mut tagged_parameter_base.base,
                WasmCode::first_tagged_parameter_slot(wasm_code) as u32,
            );
            let tagged_parameter_limit = tagged_parameter_base
                .base
                .internal_op_add_u32_const_8235e(WasmCode::num_tagged_parameter_slots(wasm_code) as u32);
            VisitWasmParameterSlots(v, tagged_parameter_base, tagged_parameter_limit);
        }
        // Visit the instance object.
        ((**(v as *const *const RootVisitor_vtable)).VisitRootPointers)(
            v,
            root::kStackRoots,
            std::ptr::null::<i8>(),
            rt::same_bytes(frame_header_base),
            rt::same_bytes(frame_header_limit),
        );
    }
}

impl TypedFrame {
    pub unsafe fn IterateParamsOfGenericWasmToJSWrapper(this: *const Self, v: *mut RootVisitor) {
        let maybe_sig = *Memory::<usize>(
            StackFrame::fp(this as *const StackFrame).wrapping_add(WasmToJSWrapperConstants::kSignatureOffset),
        );
        if maybe_sig == 0 || maybe_sig == usize::MAX {
            // The signature slot was reset after processing all incoming parameters.
            // We don't have to keep them alive anymore.
            return;
        }
        let sig = maybe_sig as *mut CanonicalSig as *const CanonicalSig;
        let mut allocator = LinkageLocationAllocator::new::<6, 6>(
            kGpParamRegisters.p(),
            kFpParamRegisters.p(),
            *kSimd128ParamRegisters.p(),
            0,
        );
        // The first parameter is the instance data, which we don't have to scan. We
        // have to tell the LinkageLocationAllocator about it though.
        LinkageLocationAllocator::Next(&raw mut allocator, machine_representation::kTaggedPointer);
        // Parameters are separated into two groups (first all untagged, then all
        // tagged parameters). Therefore we first have to iterate over the signature
        // first to process all untagged parameters, and afterwards we can scan the
        // tagged parameters.
        let mut has_tagged_param = false;
        let range_1 = Signature::<CanonicalValueType>::parameters(sig as *const Signature<CanonicalValueType>);
        for type_ in rt::values(range_1.begin(), range_1.end()) {
            let param = type_.base.machine_representation();
            // Skip tagged parameters (e.g. any-ref).
            if IsAnyTagged(param) {
                has_tagged_param = true;
                continue;
            }
            if kSystemPointerSize == 8 || param != machine_representation::kWord64 {
                LinkageLocationAllocator::Next(&raw mut allocator, param);
            } else {
                LinkageLocationAllocator::Next(&raw mut allocator, machine_representation::kWord32);
                LinkageLocationAllocator::Next(&raw mut allocator, machine_representation::kWord32);
            }
        }
        // End the untagged area, so tagged slots come after. This means, especially,
        // that tagged parameters should not fill holes in the untagged area.
        LinkageLocationAllocator::EndSlotArea(&raw mut allocator);
        if !has_tagged_param {
            return;
        }
        let size_of_sig: usize = 1;
        let range_2 = Signature::<CanonicalValueType>::parameters(sig as *const Signature<CanonicalValueType>);
        for type_ in rt::values(range_2.begin(), range_2.end()) {
            let param = type_.base.machine_representation();
            // Skip untagged parameters.
            if !IsAnyTagged(param) {
                continue;
            }
            let l = LinkageLocationAllocator::Next(&raw mut allocator, param);
            if l.IsRegister() {
                // Calculate the slot offset.
                let mut slot_offset: i32 = 0;
                // We have to do a reverse lookup in the kGPParamRegisters array. This
                // can be optimized if necessary.
                for i in 1..rt::len(kGpParamRegisters.p()) {
                    if (*(kGpParamRegisters.p() as *const Register).add(i)).base.code() as i32 == l.AsRegister() {
                        // The first register (the instance) does not get spilled.
                        slot_offset = (i as i32).wrapping_sub(1);
                        break;
                    }
                }
                // Caller FP + return address + signature.
                let mut param_start_offset: usize = 2 + 1;
                let param_start = FullObjectSlot::new_usize(
                    StackFrame::fp(this as *const StackFrame)
                        .wrapping_add(param_start_offset.wrapping_mul(kSystemPointerSize as usize)),
                );
                let tagged_slot = param_start.base.internal_op_add_u32_const_8235e(slot_offset as u32);
                VisitWasmParameterSlot(v, tagged_slot);
            } else {
                // Caller frame slots have negative indices and start at -1. Flip it
                // back to a positive offset (to be added to the frame's FP to find the
                // slot).
                let mut slot_offset = l.GetLocation().wrapping_neg().wrapping_sub(1);
                // Caller FP + return address + signature + spilled registers (without the
                // instance register).
                let slots_per_float64 = (kDoubleSize / kSystemPointerSize) as usize;
                let mut param_start_offset: usize = (rt::len(kGpParamRegisters.p()) - 1)
                    .wrapping_add(rt::len(kFpParamRegisters.p()).wrapping_mul(slots_per_float64))
                    .wrapping_add(2)
                    .wrapping_add(size_of_sig);
                // The wasm-to-js wrapper pushes all but the first gp parameter register
                // on the stack, so if the number of gp parameter registers is even, this
                // means that the wrapper pushed an odd number. In that case, and when the
                // size of a double on the stack is two words, then there is an alignment
                // word between the pushed gp registers and the pushed fp registers, so
                // that the whole spill area is double-size aligned.
                if rt::len(kGpParamRegisters.p()) % 2 == 0 && kSystemPointerSize != kDoubleSize {
                    param_start_offset = param_start_offset.wrapping_add(1);
                }
                let param_start = FullObjectSlot::new_usize(
                    StackFrame::fp(this as *const StackFrame)
                        .wrapping_add(param_start_offset.wrapping_mul(kSystemPointerSize as usize)),
                );
                let tagged_slot = param_start.base.internal_op_add_u32_const_8235e(slot_offset as u32);
                VisitWasmParameterSlot(v, tagged_slot);
            }
        }
    }

    pub unsafe fn Iterate(this: *const Self, v: *mut RootVisitor) {
        //  ===  TypedFrame ===
        //  +-----------------+-----------------------------------------
        //  |   out_param n   |  <-- parameters_base / sp
        //  |       ...       |
        //  |   out_param 0   |
        //  +-----------------+-----------------------------------------
        //  |   spill_slot n  |  <-- parameters_limit          ^
        //  |       ...       |                          spill_slot_count
        //  |   spill_slot 0  |                                v
        //  +-----------------+-----------------------------------------
        //  |   Type Marker   |  <-- frame_header_base         ^
        //  |- - - - - - - - -|                                |
        //  | [Constant Pool] |                                |
        //  |- - - - - - - - -|                           kFixedSlotCount
        //  | saved frame ptr |  <-- fp                        |
        //  |- - - - - - - - -|                                |
        //  |  return addr    |                                v
        //  +-----------------+-----------------------------------------

        // Find the code and compute the safepoint information. The pc is
        // unauthenticated when it comes from IsolateData, i.e. during a fast C call.
        let inner_pointer = StackFrame::maybe_unauthenticated_pc(this as *const StackFrame);
        let entry = InnerPointerToCodeCache::GetCacheEntry(
            Isolate::inner_pointer_to_code_cache(StackFrame::isolate(this as *const StackFrame)),
            inner_pointer,
        );
        rt::check!(
            (*entry).code.base.base.base.base.base.__Cr_has_value_const_bef97(),
            V8_Fatal,
            c"entry->code.has_value()"
        );
        let code = *__Cr_optional_15d95::<internal_Tagged_c3d49<GcSafeCode>>::__Cr_value_f7c19(&raw mut (*entry).code);
        let is_generic_wasm_to_js = GcSafeCode::is_builtin(code.op_arrow())
            && GcSafeCode::builtin_id(code.op_arrow()) == builtin::WasmToJsWrapperCSA;
        // Optimized wasm-to-js frames map to the WasmFrame type.
        if is_generic_wasm_to_js {
            Self::IterateParamsOfGenericWasmToJSWrapper(this, v);
        }
        let safepoint_entry =
            GetSafepointEntryFromCodeCache(StackFrame::isolate(this as *const StackFrame), inner_pointer, entry);
        // Determine the fixed header and spill slot area size.
        let frame_header_size = TypedFrameConstants::kFixedFrameSizeFromFp;
        let spill_slots_size = (GcSafeCode::stack_slots(code.op_arrow()) as i32)
            .wrapping_mul(kSystemPointerSize)
            .wrapping_sub(frame_header_size.wrapping_add(CommonFrameConstants::kFixedFrameSizeAboveFp));
        // Fixed frame slots.
        let frame_header_base = FullObjectSlot::new_usize_ptr(Memory::<usize>(
            StackFrame::fp(this as *const StackFrame).wrapping_sub(frame_header_size as usize),
        ));
        let frame_header_limit = FullObjectSlot::new_usize_ptr(Memory::<usize>(
            StackFrame::fp(this as *const StackFrame).wrapping_sub(CommonFrameConstants::kCPSlotSize as usize),
        ));
        let spill_slots_end =
            FullObjectSlot::new_usize(frame_header_base.base.address().wrapping_sub(spill_slots_size as usize));
        // Visit the rest of the parameters. A fast C call has no outgoing parameters
        // to visit, and its sp() is unknown.
        if !StackFrame::InFastCCall(this as *const StackFrame)
            && CommonFrame::HasTaggedOutgoingParams(this as *const CommonFrame, code)
        {
            // Parameters passed to the callee.

            // Frame layout without stack switching (stack grows upwards):
            //
            //         | callee      |
            //         | frame       |
            //         |-------------| <- sp()
            //         | out params  |
            //         |-------------| <- frame_header_base - spill_slot_space
            //         | spill slots |
            //         |-------------| <- frame_header_base
            //         | frame header|
            //         |-------------| <- fp()
            //
            // With stack-switching:
            //
            //        Secondary stack:      Central stack:
            //
            //                              | callee     |
            //                              | frame      |
            //                              |------------| <- sp()
            //                              | out params |
            //        |-------------|       |------------|
            //        | spill slots |       ^ maybe_stack_switch.target_sp
            //        |-------------| <- frame_header_base
            //        | frame header|
            //        |-------------| <- fp()
            //
            // The base (lowest address) of the outgoing stack parameters area is always
            // sp(), and the limit (highest address) is either {frame_header_base -
            // spill_slot_size} or {maybe_stack_switch.target_sp} depending on
            // stack-switching.
            let mut maybe_stack_switch = StackMemory_StackSwitchInfo::new();
            if !StackFrameIteratorBase::wasm_stack((*this).base.base.iterator_).is_null() {
                maybe_stack_switch =
                    *StackMemory::stack_switch_info(StackFrameIteratorBase::wasm_stack((*this).base.base.iterator_));
            }
            let parameters_limit = FullObjectSlot::new_usize(
                if maybe_stack_switch.has_value()
                    && maybe_stack_switch.source_fp == StackFrame::fp(this as *const StackFrame)
                {
                    maybe_stack_switch.target_sp
                } else {
                    frame_header_base.base.address().wrapping_sub(spill_slots_size as usize)
                },
            );
            let parameters_base =
                FullObjectSlot::new_usize_ptr(Memory::<usize>(StackFrame::sp(this as *const StackFrame)));
            ((**(v as *const *const RootVisitor_vtable)).VisitRootPointers)(
                v,
                root::kStackRoots,
                std::ptr::null::<i8>(),
                rt::same_bytes(parameters_base),
                rt::same_bytes(parameters_limit),
            );
        }
        // Visit pointer spill slots and locals.
        VisitSpillSlots(
            StackFrame::isolate(this as *const StackFrame),
            v,
            spill_slots_end,
            SafepointEntry::tagged_slots(safepoint_entry),
        );
        // Visit fixed header region.
        ((**(v as *const *const RootVisitor_vtable)).VisitRootPointers)(
            v,
            root::kStackRoots,
            std::ptr::null::<i8>(),
            rt::same_bytes(frame_header_base),
            rt::same_bytes(frame_header_limit),
        );
        // Visit the return address in the callee and incoming arguments.
        StackFrame::IteratePc(
            this as *const StackFrame,
            v,
            StackFrame::constant_pool_address(this as *const StackFrame),
            code,
        );
    }
}

impl MaglevFrame {
    pub unsafe fn Iterate(this: *const Self, v: *mut RootVisitor) {
        //  ===  MaglevFrame ===
        //  +-----------------+-----------------------------------------
        //  |   out_param n   |  <-- parameters_base / sp
        //  |       ...       |
        //  |   out_param 0   |
        //  +-----------------+-----------------------------------------
        //  | pushed_double n |  <-- parameters_limit          ^
        //  |       ...       |                                |
        //  | pushed_double 0 |                                |
        //  +- - - - - - - - -+                     num_extra_spill_slots
        //  |   pushed_reg n  |                                |
        //  |       ...       |                                |
        //  |   pushed_reg 0  |  <-- pushed_register_base      v
        //  +-----------------+-----------------------------------------
        //  | untagged_slot n |                                ^
        //  |       ...       |                                |
        //  | untagged_slot 0 |                                |
        //  +- - - - - - - - -+                         spill_slot_count
        //  |  tagged_slot n  |                                |
        //  |       ...       |                                |
        //  |  tagged_slot 0  |                                v
        //  +-----------------+-----------------------------------------
        //  |      argc       |  <-- frame_header_base         ^
        //  |- - - - - - - - -|                                |
        //  |   JSFunction    |                                |
        //  |- - - - - - - - -|                                |
        //  |    Context      |                                |
        //  |- - - - - - - - -|                          kFixedSlotCount
        //  | [Constant Pool] |                                |
        //  |- - - - - - - - -|                                |
        //  | saved frame ptr |  <-- fp                        |
        //  |- - - - - - - - -|                                |
        //  |  return addr    |                                v
        //  +-----------------+-----------------------------------------

        // Find the code and compute the safepoint information.
        let inner_pointer = StackFrame::pc(this as *const StackFrame);
        let entry = InnerPointerToCodeCache::GetCacheEntry(
            Isolate::inner_pointer_to_code_cache(StackFrame::isolate(this as *const StackFrame)),
            inner_pointer,
        );
        rt::check!(
            (*entry).code.base.base.base.base.base.__Cr_has_value_const_bef97(),
            V8_Fatal,
            c"entry->code.has_value()"
        );
        let code = *__Cr_optional_15d95::<internal_Tagged_c3d49<GcSafeCode>>::__Cr_value_f7c19(&raw mut (*entry).code);
        let maglev_safepoint_entry =
            *GetMaglevSafepointEntryFromCodeCache(StackFrame::isolate(this as *const StackFrame), inner_pointer, entry);
        // Fixed frame slots.
        let mut frame_header_base = FullObjectSlot::new_usize_ptr(Memory::<usize>(
            StackFrame::fp(this as *const StackFrame)
                .wrapping_sub(StandardFrameConstants::kFixedFrameSizeFromFp as usize),
        ));
        let frame_header_limit = FullObjectSlot::new_usize_ptr(Memory::<usize>(
            StackFrame::fp(this as *const StackFrame).wrapping_sub(CommonFrameConstants::kCPSlotSize as usize),
        ));
        // Determine spill slot area count.
        let tagged_slot_count = MaglevSafepointEntry::num_tagged_slots(&raw const maglev_safepoint_entry);
        let spill_slot_count =
            GcSafeCode::stack_slots(code.op_arrow()).wrapping_sub(StandardFrameConstants::kFixedSlotCount as u32);
        // Visit the outgoing parameters if they are tagged.
        let parameters_base = FullObjectSlot::new_usize_ptr(Memory::<usize>(StackFrame::sp(this as *const StackFrame)));
        let parameters_limit = SlotBase_FullObjectSlot_usize_8::internal_op_sub_u32_1a78f(
            &mut SlotBase_FullObjectSlot_usize_8::internal_op_sub_u32_1a78f(
                &raw mut frame_header_base.base,
                spill_slot_count,
            ) as *mut FullObjectSlot as *mut SlotBase_FullObjectSlot_usize_8,
            MaglevSafepointEntry::num_extra_spill_slots(&raw const maglev_safepoint_entry) as u32,
        );
        ((**(v as *const *const RootVisitor_vtable)).VisitRootPointers)(
            v,
            root::kStackRoots,
            std::ptr::null::<i8>(),
            rt::same_bytes(parameters_base),
            rt::same_bytes(parameters_limit),
        );
        // Maglev can also spill registers, tagged and untagged, just before making
        // a call. These are distinct from normal spill slots and live between the
        // normal spill slots and the pushed parameters. Some of these are tagged,
        // as indicated by the tagged register indexes, and should be visited too.
        if MaglevSafepointEntry::num_extra_spill_slots(&raw const maglev_safepoint_entry) > 0 {
            let mut pushed_register_base = SlotBase_FullObjectSlot_usize_8::internal_op_sub_u32_1a78f(
                &mut SlotBase_FullObjectSlot_usize_8::internal_op_sub_u32_1a78f(
                    &raw mut frame_header_base.base,
                    spill_slot_count,
                ) as *mut FullObjectSlot as *mut SlotBase_FullObjectSlot_usize_8,
                1,
            );
            let mut tagged_register_indexes =
                MaglevSafepointEntry::tagged_register_indexes(&raw const maglev_safepoint_entry);
            while tagged_register_indexes != 0 {
                let index = CountTrailingZeros_u32_32(tagged_register_indexes) as i32;
                tagged_register_indexes &= !1i32.wrapping_shl(index as u32) as u32;
                let spill_slot = SlotBase_FullObjectSlot_usize_8::internal_op_sub_u32_1a78f(
                    &raw mut pushed_register_base.base,
                    index as u32,
                );
                VisitSpillSlot(StackFrame::isolate(this as *const StackFrame), v, spill_slot);
            }
        }
        // Visit tagged spill slots.
        for i in 0..tagged_slot_count {
            let spill_slot = SlotBase_FullObjectSlot_usize_8::internal_op_sub_u32_1a78f(
                &mut SlotBase_FullObjectSlot_usize_8::internal_op_sub_u32_1a78f(&raw mut frame_header_base.base, 1)
                    as *mut FullObjectSlot as *mut SlotBase_FullObjectSlot_usize_8,
                i,
            );
            VisitSpillSlot(StackFrame::isolate(this as *const StackFrame), v, spill_slot);
        }
        // Visit fixed header region (the context and JSFunction), skipping the
        // argument count since it is stored untagged.
        ((**(v as *const *const RootVisitor_vtable)).VisitRootPointers)(
            v,
            root::kStackRoots,
            std::ptr::null::<i8>(),
            rt::same_bytes(frame_header_base.base.internal_op_add_u32_const_8235e(1)),
            rt::same_bytes(frame_header_limit),
        );
        // Visit the return address in the callee and incoming arguments.
        StackFrame::IteratePc(
            this as *const StackFrame,
            v,
            StackFrame::constant_pool_address(this as *const StackFrame),
            code,
        );
    }

    pub unsafe fn GetInnermostFunction(this: *const Self) -> DirectHandle<JSFunction> {
        rt::temp!(t_1, FrameSummaries);
        OptimizedJSFrame::Summarize(
            t_1.p(),
            this as *const OptimizedJSFrame,
            StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true),
        );
        DirectHandle::<JSFunction>::internal_new_T_674_f08ef(FrameSummary_JavaScriptFrameSummary::function(
            FrameSummary::AsJavaScript(SmallVector_FrameSummary_3::back(&raw mut (*t_1.live()).frames)),
        ))
    }

    pub unsafe fn GetBytecodeOffsetForOSR(this: *const Self) -> BytecodeOffset {
        let mut deopt_index = SafepointEntryBase::kNoDeoptIndex;
        let code = StackFrame::LookupCode(this as *const StackFrame);
        let data = OptimizedJSFrame::GetDeoptimizationData(this as *const OptimizedJSFrame, code, &raw mut deopt_index);
        if deopt_index == SafepointEntryBase::kNoDeoptIndex {
            rt::check!(data.base.is_null(), V8_Fatal, c"data.is_null()");
            rt::fatal!(V8_Fatal, c"Missing deoptimization information for OptimizedJSFrame::Summarize.");
        }
        rt::local!(it, DeoptimizationFrameTranslation_Iterator_);
        DeoptimizationFrameTranslation_Iterator_::ctor(
            it,
            DeoptimizationData::FrameTranslation(data.op_arrow()),
            DeoptimizationData::TranslationIndex(data.op_arrow(), deopt_index).value(),
        );
        // Search the innermost interpreter frame and get its bailout id. The
        // translation stores frames bottom up.
        let mut js_frames =
            DeoptTranslationIterator::EnterBeginOpcode(it as *mut DeoptTranslationIterator).js_frame_count;
        let mut offset = BytecodeOffset::None_();
        while js_frames > 0 {
            let frame = DeoptTranslationIterator::SeekNextJSFrame(it as *mut DeoptTranslationIterator);
            js_frames = js_frames.wrapping_sub(1);
            if IsTranslationInterpreterFrameOpcode(frame) {
                offset =
                    BytecodeOffset::new(DeoptTranslationIterator::NextOperand(it as *mut DeoptTranslationIterator));
                DeoptTranslationIterator::SkipOperands(
                    it as *mut DeoptTranslationIterator,
                    TranslationOpcodeOperandCount(frame).wrapping_sub(1),
                );
            } else {
                DeoptTranslationIterator::SkipOperands(
                    it as *mut DeoptTranslationIterator,
                    TranslationOpcodeOperandCount(frame),
                );
            }
        }
        offset
    }
}

impl CommonFrame {
    pub unsafe fn HasTaggedOutgoingParams(this: *const Self, code_lookup: internal_Tagged_c3d49<GcSafeCode>) -> bool {
        // With inlined JS-to-Wasm calls, we can be in an OptimizedJSFrame and
        // directly call a Wasm function from JavaScript. In this case the Wasm frame
        // is responsible for visiting incoming potentially tagged parameters.
        // (This is required for tail-call support: If the direct callee tail-called
        // another function which then caused a GC, the caller would not be able to
        // determine where there might be tagged parameters.)
        let wasm_callee = WasmCodeManager::LookupCode_Isolate_ptr(
            GetWasmCodeManager(),
            StackFrame::isolate(this as *const StackFrame),
            StackFrame::callee_pc(this as *const StackFrame),
        );
        if !wasm_callee.is_null() {
            return false;
        }
        if IsWasmToJsWrapperCSA(StackFrame::callee_pc(this as *const StackFrame)) {
            return false;
        }
        GcSafeCode::has_tagged_outgoing_params(code_lookup.op_arrow())
    }
}

impl TurbofanStubWithContextFrame {
    pub unsafe fn unchecked_code(this: *const Self) -> Tagged_HeapObject {
        let mut code_lookup = Heap::GcSafeTryFindCodeForInnerPointer(
            Isolate::heap(StackFrame::isolate(this as *const StackFrame)),
            StackFrame::pc(this as *const StackFrame),
        );
        if !code_lookup.base.base.base.base.base.__Cr_has_value_const_bef97() {
            return Tagged_HeapObject::new();
        }
        (*__Cr_optional_15d95::<internal_Tagged_c3d49<GcSafeCode>>::__Cr_value_f7c19(&raw mut code_lookup)).base
    }
}

impl CommonFrame {
    pub unsafe fn IterateTurbofanJSOptimizedFrame(this: *const Self, v: *mut RootVisitor) {
        //  ===  TurbofanJSFrame ===
        //  +-----------------+-----------------------------------------
        //  |   out_param n   |  <-- parameters_base / sp
        //  |       ...       |
        //  |   out_param 0   |
        //  +-----------------+-----------------------------------------
        //  |   spill_slot n  | <-- parameters_limit           ^
        //  |       ...       |                          spill_slot_count
        //  |   spill_slot 0  |                                v
        //  +-----------------+-----------------------------------------
        //  |      argc       |  <-- frame_header_base         ^
        //  |- - - - - - - - -|                                |
        //  |   JSFunction    |                                |
        //  |- - - - - - - - -|                                |
        //  |    Context      |                                |
        //  |- - - - - - - - -|                           kFixedSlotCount
        //  | [Constant Pool] |                                |
        //  |- - - - - - - - -|                                |
        //  | saved frame ptr |  <-- fp                        |
        //  |- - - - - - - - -|                                |
        //  |  return addr    |                                v
        //  +-----------------+-----------------------------------------

        // Find the code and compute the safepoint information.
        let inner_pointer = StackFrame::maybe_unauthenticated_pc(this as *const StackFrame);
        let entry = InnerPointerToCodeCache::GetCacheEntry(
            Isolate::inner_pointer_to_code_cache(StackFrame::isolate(this as *const StackFrame)),
            inner_pointer,
        );
        rt::check!(
            (*entry).code.base.base.base.base.base.__Cr_has_value_const_bef97(),
            V8_Fatal,
            c"entry->code.has_value()"
        );
        let code = *__Cr_optional_15d95::<internal_Tagged_c3d49<GcSafeCode>>::__Cr_value_f7c19(&raw mut (*entry).code);
        let safepoint_entry =
            GetSafepointEntryFromCodeCache(StackFrame::isolate(this as *const StackFrame), inner_pointer, entry);
        // Determine the fixed header and spill slot area size.
        let frame_header_size = StandardFrameConstants::kFixedFrameSizeFromFp;
        let spill_slot_count =
            (GcSafeCode::stack_slots(code.op_arrow()) as i32).wrapping_sub(StandardFrameConstants::kFixedSlotCount);
        // Fixed frame slots.
        let mut frame_header_base = FullObjectSlot::new_usize_ptr(Memory::<usize>(
            StackFrame::fp(this as *const StackFrame).wrapping_sub(frame_header_size as usize),
        ));
        let frame_header_limit = FullObjectSlot::new_usize_ptr(Memory::<usize>(
            StackFrame::fp(this as *const StackFrame).wrapping_sub(CommonFrameConstants::kCPSlotSize as usize),
        ));
        let parameters_limit = SlotBase_FullObjectSlot_usize_8::internal_op_sub_u32_1a78f(
            &raw mut frame_header_base.base,
            spill_slot_count as u32,
        );
        if !StackFrame::InFastCCall(this as *const StackFrame) {
            // Parameters passed to the callee.
            let parameters_base =
                FullObjectSlot::new_usize_ptr(Memory::<usize>(StackFrame::sp(this as *const StackFrame)));
            // Visit the outgoing parameters if they are tagged.
            if Self::HasTaggedOutgoingParams(this, code) {
                ((**(v as *const *const RootVisitor_vtable)).VisitRootPointers)(
                    v,
                    root::kStackRoots,
                    std::ptr::null::<i8>(),
                    rt::same_bytes(parameters_base),
                    rt::same_bytes(parameters_limit),
                );
            }
        } else {
            // There are no outgoing parameters to visit for fast C calls.
        }
        // Spill slots are in the region ]frame_header_base, parameters_limit];
        // Visit pointer spill slots and locals.
        VisitSpillSlots(
            StackFrame::isolate(this as *const StackFrame),
            v,
            parameters_limit,
            SafepointEntry::tagged_slots(safepoint_entry),
        );
        // Visit fixed header region (the context and JSFunction), skipping the
        // argument count since it is stored untagged.
        ((**(v as *const *const RootVisitor_vtable)).VisitRootPointers)(
            v,
            root::kStackRoots,
            std::ptr::null::<i8>(),
            rt::same_bytes(frame_header_base.base.internal_op_add_u32_const_8235e(1)),
            rt::same_bytes(frame_header_limit),
        );
        // Visit the return address in the callee and incoming arguments.
        StackFrame::IteratePc(
            this as *const StackFrame,
            v,
            StackFrame::constant_pool_address(this as *const StackFrame),
            code,
        );
    }
}

impl TurbofanStubWithContextFrame {
    pub unsafe fn Iterate(this: *const Self, v: *mut RootVisitor) {
        CommonFrame::IterateTurbofanJSOptimizedFrame(this as *const CommonFrame, v);
    }
}

impl TurbofanJSFrame {
    pub unsafe fn Iterate(this: *const Self, v: *mut RootVisitor) {
        CommonFrame::IterateTurbofanJSOptimizedFrame(this as *const CommonFrame, v);
    }
}

impl StubFrame {
    pub unsafe fn unchecked_code(this: *const Self) -> Tagged_HeapObject {
        let mut code_lookup = Heap::GcSafeTryFindCodeForInnerPointer(
            Isolate::heap(StackFrame::isolate(this as *const StackFrame)),
            StackFrame::pc(this as *const StackFrame),
        );
        if !code_lookup.base.base.base.base.base.__Cr_has_value_const_bef97() {
            return Tagged_HeapObject::new();
        }
        (*__Cr_optional_15d95::<internal_Tagged_c3d49<GcSafeCode>>::__Cr_value_f7c19(&raw mut code_lookup)).base
    }

    /// Lookup exception handler for current {pc}, returns -1 if none found. Only
    /// TurboFan stub frames are supported.
    pub unsafe fn LookupExceptionHandlerInTable(this: *mut Self) -> i32 {
        let mut code = <internal_Tagged_c3d49<Code>>::new();
        let mut pc_offset: i32 = -1;
        let mut t_2 = StackFrame::LookupCodeAndOffset(this as *const StackFrame);
        tuple_Tagged_Code_ref_i32_ref::op_assign_Tagged_Code_i32_0(
            &mut tie_Tagged_Code_i32(&raw mut code, &raw mut pc_offset),
            &raw mut t_2,
        );
        rt::local!(table, HandlerTable);
        HandlerTable::ctor(table, code);
        HandlerTable::LookupReturn(table, pc_offset)
    }

    pub unsafe fn Summarize(
        ret: *mut FrameSummaries,
        this: *const Self,
        allow_allocation: StrongAlias<AllowAllocationTag, bool>,
    ) {
        FrameSummaries::ctor(ret);
        let _summaries = rt::guard(ret);
        let code = StackFrame::LookupCode(this as *const StackFrame);
        if Code::kind(code.op_arrow()) != code_kind::BUILTIN {
            core::mem::forget(_summaries);
            return;
        }
        // We skip most stub frames from stack traces, but a few builtins
        // specifically exist to pretend to be another builtin throwing an
        // exception.
        match Code::builtin_id(code.op_arrow()) {
            builtin::ThrowDataViewTypeError
            | builtin::ThrowDataViewDetachedError
            | builtin::ThrowDataViewOutOfBounds
            | builtin::ThrowIndexOfCalledOnNull
            | builtin::ThrowToLowerCaseCalledOnNull
            | builtin::WasmIntToString => {
                // When adding builtins here, also implement naming support for them.
                rt::local!(summary, FrameSummary_BuiltinFrameSummary);
                FrameSummary_BuiltinFrameSummary::ctor(
                    summary,
                    StackFrame::isolate(this as *const StackFrame),
                    Code::builtin_id(code.op_arrow()),
                );
                SmallVector_FrameSummary_3::push_back_FrameSummary(
                    &raw mut (*ret).frames,
                    &mut rt::scoped(FrameSummary::new_BuiltinFrameSummary(*summary)).0,
                );
            }
            _ => {}
        }
        core::mem::forget(_summaries);
    }
}

impl JavaScriptFrame {
    /// Debugger access.
    pub unsafe fn SetParameterValue(this: *const Self, index: i32, value: Tagged_Object) {
        let _cmp = CmpLEImpl_i32_i32(-1, index);
        rt::check!(_cmp, V8_Fatal, c"-1 <= index");
        rt::check!(index == -1 || (index as u32) < Self::GetActualArgumentCount(this).max(((**(this as *const *const CommonFrameWithJSLinkage_vtable)).ComputeParametersCount)(this as *const CommonFrameWithJSLinkage)), V8_Fatal, c"index == -1 || static_cast<uint32_t>(index) < std::max(GetActualArgumentCount(), ComputeParametersCount())");
        *Memory::<usize>(CommonFrameWithJSLinkage::GetParameterSlot(this as *const CommonFrameWithJSLinkage, index)) =
            value.base.ptr();
    }

    /// Check if this frame is a constructor frame invoked through 'new'.
    pub unsafe fn IsConstructor(this: *const Self) -> bool {
        CommonFrameWithJSLinkage::IsConstructFrame(CommonFrame::caller_fp(this as *const CommonFrame))
    }
}

impl CommonFrameWithJSLinkage {
    pub unsafe fn unchecked_code(this: *const Self) -> Tagged_HeapObject {
        JSFunction::code(
            ((**(this as *const *const CommonFrameWithJSLinkage_vtable)).function)(this).op_arrow(),
            IsolateForSandbox::new_Isolate(StackFrame::isolate(this as *const StackFrame)),
        )
        .base
    }
}

impl TurbofanJSFrame {
    pub unsafe fn ComputeParametersCount(this: *const Self) -> u32 {
        if GcSafeCode::kind(StackFrame::GcSafeLookupCode(this as *const StackFrame).op_arrow()) == code_kind::BUILTIN {
            let argc = *Memory::<isize>(
                StackFrame::fp(this as *const StackFrame).wrapping_add(StandardFrameConstants::kArgCOffset as usize),
            ) as u32;
            argc.wrapping_sub(kJSArgcReceiverSlots as u32)
        } else {
            CommonFrameWithJSLinkage::ComputeParametersCount(this as *const CommonFrameWithJSLinkage)
        }
    }
}

impl JavaScriptFrame {
    pub unsafe fn GetCallerStackPointer(this: *const Self) -> usize {
        StackFrame::fp(this as *const StackFrame).wrapping_add(CommonFrameConstants::kCallerSPOffset as usize)
    }

    /// Return a list with {SharedFunctionInfo} objects of this frame.
    pub unsafe fn GetFunctions_vector_Tagged_SharedFunctionInfo_ptr(
        this: *const Self,
        functions: *mut vector_Tagged_SharedFunctionInfo,
    ) {
        vector_Tagged_SharedFunctionInfo::__Cr_push_back_T_780bf(
            functions,
            JSFunction::shared(Self::function(this).op_arrow()),
        );
    }

    pub unsafe fn GetFunctions(this: *const Self, functions: *mut vector_Handle_SharedFunctionInfo) {
        let mut raw_functions = vector_Tagged_SharedFunctionInfo::new();
        let _raw_functions = rt::guard(&raw mut raw_functions);
        ((**(this as *const *const JavaScriptFrame_vtable)).GetFunctions)(this, &raw mut raw_functions);
        let isolate = Isolate::Current();
        for raw_function in rt::each(
            vector_Tagged_SharedFunctionInfo::begin(&raw mut raw_functions).__i_,
            vector_Tagged_SharedFunctionInfo::end(&raw mut raw_functions).__i_,
        ) {
            vector_Handle_SharedFunctionInfo::__Cr_push_back_T_780bf(
                functions,
                Handle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_8d6f3(*raw_function, isolate),
            );
        }
    }

    /// Returns {AbstractCode, code offset} pair for this frame's PC value.
    pub unsafe fn GetActiveCodeAndOffset(this: *const Self) -> tuple_Tagged_AbstractCode_i32 {
        let mut code_offset: i32 = 0;
        let abstract_code: internal_Tagged_c3d49<AbstractCode> =
            if StackFrame::is_interpreted(this as *const StackFrame) {
                let iframe = InterpretedFrame::internal_cast_StackFrame_ptr_fd9ee(this as *const StackFrame);
                code_offset = InterpretedFrame::GetBytecodeOffset(iframe);
                internal_Cast_T_SourceLocation_520_d1ea1::<BytecodeArray, AbstractCode>(
                    UnoptimizedJSFrame::GetBytecodeArray(iframe as *const UnoptimizedJSFrame),
                    SourceLocation::CurrentIfDebug(),
                )
            } else if StackFrame::is_baseline(this as *const StackFrame) {
                // TODO(pthier): AbstractCode should fully support Baseline code.
                let baseline_frame = BaselineFrame::internal_cast_StackFrame_ptr_15629(this as *const StackFrame);
                code_offset = BaselineFrame::GetBytecodeOffset(baseline_frame);
                internal_Cast_T_SourceLocation_520_d1ea1::<BytecodeArray, AbstractCode>(
                    UnoptimizedJSFrame::GetBytecodeArray(baseline_frame as *const UnoptimizedJSFrame),
                    SourceLocation::CurrentIfDebug(),
                )
            } else {
                let mut code = <internal_Tagged_c3d49<Code>>::new();
                let mut pc_offset: i32 = -1;
                let mut t_2 = StackFrame::LookupCodeAndOffset(this as *const StackFrame);
                tuple_Tagged_Code_ref_i32_ref::op_assign_Tagged_Code_i32_0(
                    &mut tie_Tagged_Code_i32(&raw mut code, &raw mut pc_offset),
                    &raw mut t_2,
                );
                internal_Cast_T_SourceLocation_520_d1ea1::<Code, AbstractCode>(code, SourceLocation::CurrentIfDebug())
            };
        tuple_Tagged_AbstractCode_i32::new_7bfd(abstract_code, code_offset)
    }
}

impl CommonFrameWithJSLinkage {
    /// Check if this frame is a constructor frame invoked through 'new'.
    pub unsafe fn IsConstructor(this: *const Self) -> bool {
        Self::IsConstructFrame(CommonFrame::caller_fp(this as *const CommonFrame))
    }

    /// Summarize Frame
    pub unsafe fn Summarize(
        ret: *mut FrameSummaries,
        this: *const Self,
        allow_allocation: StrongAlias<AllowAllocationTag, bool>,
    ) {
        let mut gcsafe_code = <internal_Tagged_c3d49<GcSafeCode>>::new();
        let mut offset: i32 = -1;
        let mut t_2 = StackFrame::GcSafeLookupCodeAndOffset(this as *const StackFrame);
        tuple_Tagged_GcSafeCode_ref_i32_ref::op_assign_Tagged_GcSafeCode_i32_0(
            &mut tie_Tagged_GcSafeCode_i32(&raw mut gcsafe_code, &raw mut offset),
            &raw mut t_2,
        );
        let code = DirectHandle::<Code>::internal_new_T_Isolate_ptr_439a9(
            internal_TrustedCast_T_SourceLocation_390_8b37f::<GcSafeCode, Code>(
                gcsafe_code,
                SourceLocation::CurrentIfDebug(),
            ),
            StackFrame::isolate(this as *const StackFrame),
        );
        if Code::kind(code.op_arrow().internal_op_arrow_const_e867b().op_arrow()) == code_kind::BUILTIN
            && Code::builtin_id(code.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                == builtin::WasmMethodWrapper
        {
            // Skip generated method wrappers, they are not useful to see in traces.
            *ret = rt::zeroed!(FrameSummaries);
            FrameSummaries::ctor(ret);
            return;
        }
        rt::local!(summary, FrameSummary_JavaScriptFrameSummary);
        FrameSummary_JavaScriptFrameSummary::ctor(
            summary,
            StackFrame::isolate(this as *const StackFrame),
            Self::receiver(this),
            ((**(this as *const *const CommonFrameWithJSLinkage_vtable)).function)(this),
            internal_Cast_T_SourceLocation_520_cef79::<Code, AbstractCode>(code, SourceLocation::CurrentIfDebug())
                .internal_op_deref_const_6bcd5(),
            offset,
            ((**(this as *const *const CommonFrameWithJSLinkage_vtable)).IsConstructor)(this),
        );
        FrameSummaries::ctor_FrameSummary(ret, &mut rt::scoped(FrameSummary::new_JavaScriptFrameSummary(*summary)).0);
    }
}

impl JavaScriptFrame {
    /// Accessors.
    pub unsafe fn function(this: *const Self) -> internal_Tagged_c3d49<JSFunction> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Self::function_slot_object(this),
            SourceLocation::CurrentIfDebug(),
        )
    }

    pub unsafe fn unchecked_function(this: *const Self) -> Tagged_Object {
        // During deoptimization of an optimized function, we may have yet to
        // materialize some closures on the stack. The arguments marker object
        // marks this case.
        Self::function_slot_object(this)
    }
}

impl CommonFrameWithJSLinkage {
    /// Access the parameters.
    pub unsafe fn receiver(this: *const Self) -> Tagged_Object {
        // TODO(cbruni): document this better
        Self::GetParameter(this, -1)
    }
}

impl JavaScriptFrame {
    pub unsafe fn context(this: *const Self) -> Tagged_Object {
        let offset = StandardFrameConstants::kContextOffset;
        let maybe_result = Tagged_Object::new_usize(*Memory::<usize>(
            StackFrame::fp(this as *const StackFrame).wrapping_add(offset as usize),
        ));
        maybe_result
    }

    pub unsafe fn script(this: *const Self) -> internal_Tagged_c3d49<Script> {
        internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
            SharedFunctionInfo::script(JSFunction::shared(Self::function(this).op_arrow()).op_arrow()),
            SourceLocation::CurrentIfDebug(),
        )
    }
}

impl CommonFrameWithJSLinkage {
    /// Lookup exception handler for current {pc}, returns -1 if none found. Also
    /// returns data associated with the handler site specific to the frame type:
    ///  - OptimizedJSFrame  : Data is not used and will not return a value.
    ///  - UnoptimizedJSFrame: Data is the register index holding the context.
    pub unsafe fn LookupExceptionHandlerInTable(
        this: *mut Self,
        stack_depth: *mut i32,
        prediction: *mut HandlerTable_CatchPrediction,
    ) -> i32 {
        -1
    }
}

impl JavaScriptFrame {
    pub unsafe fn PrintFunctionAndOffset(
        isolate: *mut Isolate,
        function: internal_Tagged_c3d49<JSFunction>,
        code: internal_Tagged_c3d49<AbstractCode>,
        code_offset: i32,
        file: *mut _IO_FILE,
        print_line_number: bool,
    ) {
        PrintF__IO_FILE_ptr(
            file,
            c"%s".as_ptr(),
            rt::va!(CodeKindToMarker(
                AbstractCode::kind(code.op_arrow()),
                AbstractCode::is_context_specialized(code.op_arrow()),
                AbstractCode::osr_offset(code.op_arrow())
            )),
        );
        JSFunction::PrintName(function.op_arrow(), file);
        PrintF__IO_FILE_ptr(file, c"+%d".as_ptr(), rt::va!(code_offset));
        if print_line_number {
            let shared = JSFunction::shared(function.op_arrow());
            let source_pos = AbstractCode::SourcePosition(code.op_arrow(), isolate, code_offset);
            let maybe_script =
                Tagged_Object::new_TaggedImpl_1_usize(SharedFunctionInfo::script(shared.op_arrow()).base);
            if IsScript(maybe_script) {
                let script = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Script>(
                    maybe_script,
                    SourceLocation::CurrentIfDebug(),
                );
                let line = Script::GetLineNumber(script.op_arrow(), source_pos).wrapping_add(1);
                let script_name_raw = Script::name(script.op_arrow());
                if IsString(script_name_raw) {
                    let script_name = internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                        Script::name(script.op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    );
                    let mut c_script_name = String_::ToCString(script_name.op_arrow(), std::ptr::null_mut::<usize>());
                    let _c_script_name = rt::guard(&raw mut c_script_name);
                    PrintF__IO_FILE_ptr(file, c" at %s:%d".as_ptr(), rt::va!(c_script_name.get(), line));
                } else {
                    PrintF__IO_FILE_ptr(file, c" at <unknown>:%d".as_ptr(), rt::va!(line));
                }
            } else {
                PrintF__IO_FILE_ptr(file, c" at <unknown>:<unknown>".as_ptr(), rt::va!());
            }
        }
    }

    pub unsafe fn PrintTop(isolate: *mut Isolate, file: *mut _IO_FILE, print_args: bool, print_line_number: bool) {
        // constructor calls
        rt::local!(it, JavaScriptStackFrameIterator);
        JavaScriptStackFrameIterator::ctor(it, isolate);
        while !JavaScriptStackFrameIterator::done(it) {
            if StackFrame::is_javascript(JavaScriptStackFrameIterator::frame(it) as *const StackFrame) {
                let frame = JavaScriptStackFrameIterator::frame(it);
                if Self::IsConstructor(frame) {
                    PrintF__IO_FILE_ptr(file, c"new ".as_ptr(), rt::va!());
                }
                let function: internal_Tagged_c3d49<JSFunction> = Self::function(frame);
                let mut code_offset: i32 = 0;
                let mut code = <internal_Tagged_c3d49<AbstractCode>>::new();
                let mut t_2 = Self::GetActiveCodeAndOffset(frame);
                tuple_Tagged_AbstractCode_ref_i32_ref::op_assign_Tagged_AbstractCode_i32_0(
                    &mut tie_Tagged_AbstractCode_i32(&raw mut code, &raw mut code_offset),
                    &raw mut t_2,
                );
                Self::PrintFunctionAndOffset(isolate, function, code, code_offset, file, print_line_number);
                if print_args {
                    // function arguments
                    // (we are intentionally only printing the actually
                    // supplied parameters, not all parameters required)
                    PrintF__IO_FILE_ptr(file, c"(this=".as_ptr(), rt::va!());
                    ShortPrint__IO_FILE_ptr(
                        CommonFrameWithJSLinkage::receiver(frame as *const CommonFrameWithJSLinkage),
                        file,
                    );
                    let length: u32 = ((**(frame as *const *const CommonFrameWithJSLinkage_vtable))
                        .ComputeParametersCount)(
                        frame as *const CommonFrameWithJSLinkage
                    );
                    for i in 0..length {
                        PrintF__IO_FILE_ptr(file, c", ".as_ptr(), rt::va!());
                        ShortPrint__IO_FILE_ptr(
                            CommonFrameWithJSLinkage::GetParameter(frame as *const CommonFrameWithJSLinkage, i as i32),
                            file,
                        );
                    }
                    PrintF__IO_FILE_ptr(file, c")".as_ptr(), rt::va!());
                }
                break;
            }
            JavaScriptStackFrameIterator::Advance(it);
        }
    }

    pub unsafe fn CollectFunctionAndOffsetForICStats(
        isolate: *mut Isolate,
        function: internal_Tagged_c3d49<JSFunction>,
        code: internal_Tagged_c3d49<AbstractCode>,
        code_offset: i32,
    ) {
        let ic_stats = ICStats::instance();
        let ic_info = ICStats::Current(ic_stats);
        let shared = JSFunction::shared(function.op_arrow());
        (*ic_info).function_name =
            ICStats::GetOrCacheFunctionName(ic_stats, IsolateForSandbox::new_Isolate(isolate), function);
        (*ic_info).script_offset = code_offset;
        let source_pos = AbstractCode::SourcePosition(code.op_arrow(), isolate, code_offset);
        let maybe_script = Tagged_Object::new_TaggedImpl_1_usize(
            SharedFunctionInfo::script_AcquireLoadTag(shared.op_arrow(), kAcquireLoad).base,
        );
        if IsScript(maybe_script) {
            let script = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Script>(
                maybe_script,
                SourceLocation::CurrentIfDebug(),
            );
            let mut info = Script_PositionInfo::new();
            Script::GetPositionInfo(script.op_arrow(), source_pos, &raw mut info, script_offset_flag::kWithOffset);
            (*ic_info).line_num = info.line.wrapping_add(1);
            (*ic_info).column_num = info.column.wrapping_add(1);
            (*ic_info).script_name = ICStats::GetOrCacheScriptName(ic_stats, script);
        }
    }
}

impl CommonFrameWithJSLinkage {
    pub unsafe fn GetParameter(this: *const Self, index: i32) -> Tagged_Object {
        Tagged_Object::new_usize(*Memory::<usize>(Self::GetParameterSlot(this, index)))
    }

    pub unsafe fn ComputeParametersCount(this: *const Self) -> u32 {
        // Use the (trusted) parameter count from the Bytecode or Code object.
        let parameter_count: u32;
        if StackFrame::is_unoptimized_js(this as *const StackFrame) {
            parameter_count = BytecodeArray::parameter_count_without_receiver(
                UnoptimizedJSFrame::GetBytecodeArray(UnoptimizedJSFrame::internal_cast_StackFrame_ptr_f1ff1(
                    this as *const StackFrame,
                ))
                .op_arrow(),
            ) as u32;
        } else {
            let code = StackFrame::GcSafeLookupCode(this as *const StackFrame);
            parameter_count = GcSafeCode::parameter_count_without_receiver(code.op_arrow()) as u32;
            let _cmp = CmpNEImpl_u16_u16(GcSafeCode::parameter_count(code.op_arrow()), kDontAdaptArgumentsSentinel);
            rt::check!(_cmp, V8_Fatal, c"code->parameter_count() != kDontAdaptArgumentsSentinel");
        }
        parameter_count
    }
}

impl JavaScriptFrame {
    pub unsafe fn GetActualArgumentCount(this: *const Self) -> u32 {
        let argc = *Memory::<isize>(
            StackFrame::fp(this as *const StackFrame).wrapping_add(StandardFrameConstants::kArgCOffset as usize),
        ) as u32;
        argc.wrapping_sub(kJSArgcReceiverSlots as u32)
    }
}

impl JavaScriptBuiltinContinuationFrame {
    pub unsafe fn function(this: *const Self) -> internal_Tagged_c3d49<JSFunction> {
        let offset = BuiltinContinuationFrameConstants::kFunctionOffset;
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Tagged_Object::new_usize(*Memory::<usize>(
                StackFrame::fp(this as *const StackFrame).wrapping_add(offset as usize),
            )),
            SourceLocation::CurrentIfDebug(),
        )
    }

    pub unsafe fn ComputeParametersCount(this: *const Self) -> u32 {
        // Assert that the first allocatable register is also the argument count
        // register.
        let argc_object = Tagged_Object::new_usize(*Memory::<usize>(
            StackFrame::fp(this as *const StackFrame)
                .wrapping_add(BuiltinContinuationFrameConstants::kArgCOffset as usize),
        ));
        let argc = Smi::ToUInt(argc_object);
        argc.wrapping_sub(kJSArgcReceiverSlots as u32)
    }

    pub unsafe fn GetSPToFPDelta(this: *const Self) -> isize {
        let height_slot = StackFrame::fp(this as *const StackFrame)
            .wrapping_add(BuiltinContinuationFrameConstants::kFrameSPtoFPDeltaAtDeoptimize as usize);
        let height = Smi::ToInt(Tagged_Object::new_TaggedImpl_1_usize(
            Tagged_Smi::new_usize(*Memory::<usize>(height_slot)).base,
        )) as isize;
        height
    }

    pub unsafe fn context(this: *const Self) -> Tagged_Object {
        Tagged_Object::new_usize(*Memory::<usize>(
            StackFrame::fp(this as *const StackFrame)
                .wrapping_add(BuiltinContinuationFrameConstants::kBuiltinContextOffset as usize),
        ))
    }
}

impl JavaScriptBuiltinContinuationWithCatchFrame {
    /// Patch in the exception object at the appropriate location into the stack
    /// frame.
    pub unsafe fn SetException(this: *mut Self, exception: Tagged_Object) {
        let argc: u32 = JavaScriptBuiltinContinuationFrame::ComputeParametersCount(
            this as *const JavaScriptBuiltinContinuationFrame,
        );
        let exception_argument_slot = StackFrame::fp(this as *const StackFrame)
            .wrapping_add(CommonFrameConstants::kFixedFrameSizeAboveFp as usize)
            .wrapping_add((argc as usize).wrapping_sub(1).wrapping_mul(kSystemPointerSize as usize));
        // Only allow setting exception if previous value was the hole.
        let _cmp = CmpEQImpl_6c20(
            ReadOnlyRoots::new_Isolate_ptr(StackFrame::isolate(this as *const StackFrame)).the_hole_value(),
            Tagged_Object::new_usize(*Memory::<usize>(exception_argument_slot)),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"ReadOnlyRoots(isolate()).the_hole_value() == Tagged<Object>(Memory<Address>(exception_argument_slot))"
        );
        *Memory::<usize>(exception_argument_slot) = exception.base.ptr();
    }
}

impl FrameSummary_JavaScriptFrameSummary {
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        receiver: Tagged_Object,
        function: internal_Tagged_c3d49<JSFunction>,
        abstract_code: internal_Tagged_c3d49<AbstractCode>,
        code_offset: i32,
        is_constructor: bool,
    ) {
        *(this as *mut FrameSummary_FrameSummaryBase) =
            FrameSummary_FrameSummaryBase::new(isolate, FrameSummary::JAVASCRIPT);
        (*this).receiver_ = Handle::<Object>::new_Tagged_Object_Isolate_ptr(receiver, isolate);
        (*this).function_ = Handle::<JSFunction>::internal_new_T_Isolate_ptr_8d6f3(function, isolate);
        (*this).abstract_code_ = Handle::<AbstractCode>::internal_new_T_Isolate_ptr_8d6f3(abstract_code, isolate);
        (*this).code_offset_ = code_offset;
        (*this).is_constructor_ = is_constructor;
    }
}

impl FrameSummary {
    pub unsafe fn EnsureSourcePositionsAvailable(this: *mut Self) {
        if Self::IsJavaScript(this) {
            FrameSummary_JavaScriptFrameSummary::EnsureSourcePositionsAvailable((*this).javascript_summary_());
        }
    }

    pub unsafe fn AreSourcePositionsAvailable(this: *const Self) -> bool {
        if Self::IsJavaScript(this) {
            return FrameSummary_JavaScriptFrameSummary::AreSourcePositionsAvailable((*this).javascript_summary_());
        }
        true
    }
}

impl FrameSummary_JavaScriptFrameSummary {
    pub unsafe fn EnsureSourcePositionsAvailable(this: *mut Self) {
        let shared = DirectHandle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_439a9(
            JSFunction::shared(Self::function(this).internal_op_arrow_const_e867b().op_arrow()),
            (*this).base.isolate(),
        );
        SharedFunctionInfo::EnsureSourcePositionsAvailable((*this).base.isolate(), shared);
    }

    pub unsafe fn AreSourcePositionsAvailable(this: *const Self) -> bool {
        if !(*v8_flags.p()).enable_lazy_source_positions.to_bool() {
            return true;
        }
        let sfi = JSFunction::shared(Self::function(this).internal_op_arrow_const_e867b().op_arrow());
        SharedFunctionInfo::HasBytecodeArray(sfi.op_arrow())
            && BytecodeArray::HasSourcePositionTable(
                SharedFunctionInfo::GetBytecodeArray_Isolate(sfi.op_arrow(), (*this).base.isolate()).op_arrow(),
            )
    }

    pub unsafe fn is_subject_to_debugging(this: *const Self) -> bool {
        SharedFunctionInfo::IsSubjectToDebugging(
            JSFunction::shared(Self::function(this).internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        )
    }

    pub unsafe fn SourcePosition(this: *const Self) -> i32 {
        AbstractCode::SourcePosition(
            Self::abstract_code(this).internal_op_arrow_const_e867b().op_arrow(),
            (*this).base.isolate(),
            Self::code_offset(this),
        )
    }

    pub unsafe fn SourceStatementPosition(this: *const Self) -> i32 {
        AbstractCode::SourceStatementPosition(
            Self::abstract_code(this).internal_op_arrow_const_e867b().op_arrow(),
            (*this).base.isolate(),
            Self::code_offset(this),
        )
    }

    pub unsafe fn script(this: *const Self) -> Handle<Object> {
        Handle::<Object>::new_T_172::<HeapObject>(handle_HeapObject(
            SharedFunctionInfo::script(
                JSFunction::shared((*this).function_.internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            ),
            (*this).base.isolate(),
        ))
    }

    pub unsafe fn native_context(this: *const Self) -> DirectHandle<NativeContext> {
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<NativeContext>(
            JSFunction::native_context((*this).function_.internal_op_arrow_const_e867b().op_arrow()),
            (*this).base.isolate(),
        )
    }

    pub unsafe fn CreateStackFrameInfo(this: *const Self) -> DirectHandle<StackFrameInfo> {
        let shared = DirectHandle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_439a9(
            JSFunction::shared((*this).function_.internal_op_arrow_const_e867b().op_arrow()),
            (*this).base.isolate(),
        );
        let script = DirectHandle::<Script>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                SharedFunctionInfo::script(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            (*this).base.isolate(),
        );
        let mut function_name = JSFunction::GetDebugName(
            (*this).base.isolate(),
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef((*this).function_),
            StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true),
        );
        if String_::length(function_name.op_arrow().internal_op_arrow_const_e867b().op_arrow()) == 0
            && Script::is_eval(script.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        {
            function_name = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_eval_string_f7f3e(
                    Isolate::factory((*this).base.isolate()) as *mut FactoryBase<Factory>
                ),
            );
        }
        let bytecode_offset = Self::code_offset(this);
        if bytecode_offset == kFunctionEntryBytecodeOffset {
            // For the special function entry bytecode offset (-1), which signals
            // that the stack trace was captured while the function entry was
            // executing (i.e. during the interrupt check), we cannot store this
            // sentinel in the bit field, so we just eagerly lookup the source
            // position within the script.
            SharedFunctionInfo::EnsureSourcePositionsAvailable((*this).base.isolate(), shared);
            let source_position = AbstractCode::SourcePosition(
                Self::abstract_code(this).internal_op_arrow_const_e867b().op_arrow(),
                (*this).base.isolate(),
                bytecode_offset,
            );
            return Factory::NewStackFrameInfo(
                Isolate::factory((*this).base.isolate()),
                DirectHandle_Union_SharedFunctionInfo_Script::new_T_669::<Script>(script),
                source_position,
                function_name,
                Self::is_constructor(this),
            );
        }
        Factory::NewStackFrameInfo(
            Isolate::factory((*this).base.isolate()),
            DirectHandle_Union_SharedFunctionInfo_Script::new_T_669::<SharedFunctionInfo>(shared),
            bytecode_offset,
            function_name,
            Self::is_constructor(this),
        )
    }
}

impl FrameSummary_WasmFrameSummary {
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        instance_data: Handle<WasmTrustedInstanceData>,
        code: *mut WasmCode,
        byte_offset: i32,
        function_index: i32,
    ) {
        *(this as *mut FrameSummary_FrameSummaryBase) = FrameSummary_FrameSummaryBase::new(isolate, FrameSummary::WASM);
        (*this).instance_data_ = instance_data;
        (*this).code_ = code;
        (*this).byte_offset_ = byte_offset;
        (*this).function_index_ = function_index;
    }

    pub unsafe fn receiver(this: *const Self) -> Handle<Object> {
        Handle::<Object>::new_T_172::<JSGlobalProxy>(Isolate::global_proxy((*this).base.isolate()))
    }

    pub unsafe fn function_index(this: *const Self) -> u32 { (*this).function_index_ as u32 }

    pub unsafe fn SourcePosition(this: *const Self) -> i32 {
        let module = WasmTrustedInstanceData::module(
            Self::wasm_trusted_instance_data(this).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        );
        GetSourcePosition(module, Self::function_index(this), Self::code_offset(this) as u32)
    }

    pub unsafe fn script(this: *const Self) -> Handle<Script> {
        internal_handle_T_Isolate_ptr_72_3c72b::<Script>(
            WasmModuleObject::script(
                WasmInstanceObject::module_object(
                    Self::wasm_instance(this).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )
                .op_arrow(),
            ),
            (*this).base.isolate(),
        )
    }

    pub unsafe fn wasm_instance(this: *const Self) -> DirectHandle<WasmInstanceObject> {
        // TODO(42204563): Avoid crashing if the instance object is not available.
        rt::check!(
            WasmTrustedInstanceData::has_instance_object(
                (*this).instance_data_.internal_op_arrow_const_e867b().op_arrow()
            ),
            V8_Fatal,
            c"instance_data_->has_instance_object()"
        );
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<WasmInstanceObject>(
            WasmTrustedInstanceData::instance_object((*this).instance_data_.internal_op_arrow_const_e867b().op_arrow()),
            (*this).base.isolate(),
        )
    }

    pub unsafe fn native_context(this: *const Self) -> DirectHandle<NativeContext> {
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<NativeContext>(
            WasmTrustedInstanceData::native_context(
                Self::wasm_trusted_instance_data(this).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ),
            (*this).base.isolate(),
        )
    }

    pub unsafe fn CreateStackFrameInfo(this: *const Self) -> DirectHandle<StackFrameInfo> {
        let function_name = GetWasmFunctionDebugName(
            (*this).base.isolate(),
            DirectHandle::<WasmTrustedInstanceData>::internal_new_T_674_f08ef((*this).instance_data_),
            Self::function_index(this),
        );
        Factory::NewStackFrameInfo(
            Isolate::factory((*this).base.isolate()),
            DirectHandle_Union_SharedFunctionInfo_Script::internal_new_T_674_84c5b::<Script>(Self::script(this)),
            Self::SourcePosition(this),
            function_name,
            false,
        )
    }
}

impl FrameSummary_WasmInlinedFrameSummary {
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        instance_data: Handle<WasmTrustedInstanceData>,
        function_index: i32,
        op_wire_bytes_offset: i32,
    ) {
        *(this as *mut FrameSummary_FrameSummaryBase) =
            FrameSummary_FrameSummaryBase::new(isolate, FrameSummary::WASM_INLINED);
        (*this).instance_data_ = instance_data;
        (*this).function_index_ = function_index;
        (*this).op_wire_bytes_offset_ = op_wire_bytes_offset;
    }

    pub unsafe fn wasm_instance(this: *const Self) -> DirectHandle<WasmInstanceObject> {
        // TODO(42204563): Avoid crashing if the instance object is not available.
        rt::check!(
            WasmTrustedInstanceData::has_instance_object(
                (*this).instance_data_.internal_op_arrow_const_e867b().op_arrow()
            ),
            V8_Fatal,
            c"instance_data_->has_instance_object()"
        );
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<WasmInstanceObject>(
            WasmTrustedInstanceData::instance_object((*this).instance_data_.internal_op_arrow_const_e867b().op_arrow()),
            (*this).base.isolate(),
        )
    }

    pub unsafe fn receiver(this: *const Self) -> Handle<Object> {
        Handle::<Object>::new_T_172::<JSGlobalProxy>(Isolate::global_proxy((*this).base.isolate()))
    }

    pub unsafe fn function_index(this: *const Self) -> u32 { (*this).function_index_ as u32 }

    pub unsafe fn SourcePosition(this: *const Self) -> i32 {
        let module = WasmTrustedInstanceData::module((*this).instance_data_.internal_op_arrow_const_e867b().op_arrow());
        GetSourcePosition(module, Self::function_index(this), Self::code_offset(this) as u32)
    }

    pub unsafe fn script(this: *const Self) -> Handle<Script> {
        internal_handle_T_Isolate_ptr_72_3c72b::<Script>(
            WasmModuleObject::script(
                WasmInstanceObject::module_object(
                    Self::wasm_instance(this).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )
                .op_arrow(),
            ),
            (*this).base.isolate(),
        )
    }

    pub unsafe fn native_context(this: *const Self) -> DirectHandle<NativeContext> {
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<NativeContext>(
            WasmTrustedInstanceData::native_context(
                Self::wasm_trusted_instance_data(this).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ),
            (*this).base.isolate(),
        )
    }

    pub unsafe fn CreateStackFrameInfo(this: *const Self) -> DirectHandle<StackFrameInfo> {
        let function_name = GetWasmFunctionDebugName(
            (*this).base.isolate(),
            DirectHandle::<WasmTrustedInstanceData>::internal_new_T_674_f08ef((*this).instance_data_),
            Self::function_index(this),
        );
        Factory::NewStackFrameInfo(
            Isolate::factory((*this).base.isolate()),
            DirectHandle_Union_SharedFunctionInfo_Script::internal_new_T_674_84c5b::<Script>(Self::script(this)),
            Self::SourcePosition(this),
            function_name,
            false,
        )
    }
}

impl FrameSummary_BuiltinFrameSummary {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, builtin: Builtin) {
        *(this as *mut FrameSummary_FrameSummaryBase) =
            FrameSummary_FrameSummaryBase::new(isolate, FrameSummary::BUILTIN);
        (*this).builtin_ = builtin;
    }

    pub unsafe fn receiver(this: *const Self) -> Handle<Object> {
        Handle::<Object>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
            Isolate::factory((*(this as *const FrameSummary_FrameSummaryBase)).isolate()) as *mut FactoryBase<Factory>,
        ))
    }

    pub unsafe fn script(this: *const Self) -> Handle<Object> {
        Handle::<Object>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
            Isolate::factory((*(this as *const FrameSummary_FrameSummaryBase)).isolate()) as *mut FactoryBase<Factory>,
        ))
    }

    pub unsafe fn native_context(this: *const Self) -> DirectHandle<NativeContext> {
        DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context(
            (*(this as *const FrameSummary_FrameSummaryBase)).isolate(),
        ))
    }

    pub unsafe fn CreateStackFrameInfo(this: *const Self) -> DirectHandle<StackFrameInfo> {
        let name_str = DirectHandle::<String_>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                Isolate::factory((*(this as *const FrameSummary_FrameSummaryBase)).isolate())
                    as *mut FactoryBase<Factory>,
                Builtins::NameForStackTrace(
                    (*(this as *const FrameSummary_FrameSummaryBase)).isolate(),
                    (*this).builtin_,
                ),
                allocation_type::kYoung,
            ),
        );
        Factory::NewStackFrameInfo(
            Isolate::factory((*(this as *const FrameSummary_FrameSummaryBase)).isolate()),
            DirectHandle_Union_SharedFunctionInfo_Script::internal_new_T_674_84c5b::<Script>(
                internal_Cast_T_SourceLocation_520_d4b93::<Object, Script>(
                    Self::script(this),
                    SourceLocation::CurrentIfDebug(),
                ),
            ),
            (*this).SourcePosition(),
            name_str,
            false,
        )
    }
}

impl FrameSummary {
    pub unsafe fn dtor(this: *mut Self) {
        match (*(*this).base_()).kind() {
            Self::JAVASCRIPT => {}
            Self::BUILTIN => {}
            Self::WASM => {}
            Self::WASM_INLINED => {}
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    pub unsafe fn GetInnermost(ret: *mut Self, frame: *const CommonFrame) {
        rt::local!(summaries, FrameSummaries);
        ((**(frame as *const *const CommonFrame_vtable)).Summarize)(
            summaries,
            frame,
            rt::same_bytes(StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true)),
        );
        let _summaries = rt::guard(summaries);
        *ret = *SmallVector_FrameSummary_3::back(&raw mut (*summaries).frames);
    }

    pub unsafe fn Get(ret: *mut Self, frame: *const CommonFrame, index: i32) {
        rt::local!(summaries, FrameSummaries);
        ((**(frame as *const *const CommonFrame_vtable)).Summarize)(
            summaries,
            frame,
            rt::same_bytes(StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true)),
        );
        let _summaries = rt::guard(summaries);
        *ret = *SmallVector_FrameSummary_3::op_index(&raw mut (*summaries).frames, index as usize);
    }

    /// Dispatched accessors.
    pub unsafe fn receiver(this: *const Self) -> Handle<Object> {
        match (*(*this).base_()).kind() {
            Self::JAVASCRIPT => FrameSummary_JavaScriptFrameSummary::receiver((*this).javascript_summary_()),
            Self::WASM => FrameSummary_WasmFrameSummary::receiver((*this).wasm_summary_()),
            Self::WASM_INLINED => FrameSummary_WasmInlinedFrameSummary::receiver((*this).wasm_inlined_summary_()),
            Self::BUILTIN => FrameSummary_BuiltinFrameSummary::receiver((*this).builtin_summary_()),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    pub unsafe fn code_offset(this: *const Self) -> i32 {
        match (*(*this).base_()).kind() {
            Self::JAVASCRIPT => FrameSummary_JavaScriptFrameSummary::code_offset((*this).javascript_summary_()),
            Self::WASM => FrameSummary_WasmFrameSummary::code_offset((*this).wasm_summary_()),
            Self::WASM_INLINED => FrameSummary_WasmInlinedFrameSummary::code_offset((*this).wasm_inlined_summary_()),
            Self::BUILTIN => (*(*this).builtin_summary_()).code_offset(),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    pub unsafe fn is_constructor(this: *const Self) -> bool {
        match (*(*this).base_()).kind() {
            Self::JAVASCRIPT => FrameSummary_JavaScriptFrameSummary::is_constructor((*this).javascript_summary_()),
            Self::WASM => FrameSummary_WasmFrameSummary::is_constructor((*this).wasm_summary_()),
            Self::WASM_INLINED => FrameSummary_WasmInlinedFrameSummary::is_constructor((*this).wasm_inlined_summary_()),
            Self::BUILTIN => (*(*this).builtin_summary_()).is_constructor(),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    pub unsafe fn is_subject_to_debugging(this: *const Self) -> bool {
        match (*(*this).base_()).kind() {
            Self::JAVASCRIPT => {
                FrameSummary_JavaScriptFrameSummary::is_subject_to_debugging((*this).javascript_summary_())
            }
            Self::WASM => FrameSummary_WasmFrameSummary::is_subject_to_debugging((*this).wasm_summary_()),
            Self::WASM_INLINED => {
                FrameSummary_WasmInlinedFrameSummary::is_subject_to_debugging((*this).wasm_inlined_summary_())
            }
            Self::BUILTIN => (*(*this).builtin_summary_()).is_subject_to_debugging(),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    pub unsafe fn script(this: *const Self) -> Handle<Object> {
        match (*(*this).base_()).kind() {
            Self::JAVASCRIPT => FrameSummary_JavaScriptFrameSummary::script((*this).javascript_summary_()),
            Self::WASM => {
                Handle::<Object>::new_T_172::<Script>(FrameSummary_WasmFrameSummary::script((*this).wasm_summary_()))
            }
            Self::WASM_INLINED => Handle::<Object>::new_T_172::<Script>(FrameSummary_WasmInlinedFrameSummary::script(
                (*this).wasm_inlined_summary_(),
            )),
            Self::BUILTIN => FrameSummary_BuiltinFrameSummary::script((*this).builtin_summary_()),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    pub unsafe fn SourcePosition(this: *const Self) -> i32 {
        match (*(*this).base_()).kind() {
            Self::JAVASCRIPT => FrameSummary_JavaScriptFrameSummary::SourcePosition((*this).javascript_summary_()),
            Self::WASM => FrameSummary_WasmFrameSummary::SourcePosition((*this).wasm_summary_()),
            Self::WASM_INLINED => FrameSummary_WasmInlinedFrameSummary::SourcePosition((*this).wasm_inlined_summary_()),
            Self::BUILTIN => (*(*this).builtin_summary_()).SourcePosition(),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    pub unsafe fn SourceStatementPosition(this: *const Self) -> i32 {
        match (*(*this).base_()).kind() {
            Self::JAVASCRIPT => {
                FrameSummary_JavaScriptFrameSummary::SourceStatementPosition((*this).javascript_summary_())
            }
            Self::WASM => FrameSummary_WasmFrameSummary::SourceStatementPosition((*this).wasm_summary_()),
            Self::WASM_INLINED => {
                FrameSummary_WasmInlinedFrameSummary::SourceStatementPosition((*this).wasm_inlined_summary_())
            }
            Self::BUILTIN => (*(*this).builtin_summary_()).SourceStatementPosition(),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    pub unsafe fn native_context(this: *const Self) -> DirectHandle<NativeContext> {
        match (*(*this).base_()).kind() {
            Self::JAVASCRIPT => FrameSummary_JavaScriptFrameSummary::native_context((*this).javascript_summary_()),
            Self::WASM => FrameSummary_WasmFrameSummary::native_context((*this).wasm_summary_()),
            Self::WASM_INLINED => FrameSummary_WasmInlinedFrameSummary::native_context((*this).wasm_inlined_summary_()),
            Self::BUILTIN => FrameSummary_BuiltinFrameSummary::native_context((*this).builtin_summary_()),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    pub unsafe fn CreateStackFrameInfo(this: *const Self) -> DirectHandle<StackFrameInfo> {
        match (*(*this).base_()).kind() {
            Self::JAVASCRIPT => {
                FrameSummary_JavaScriptFrameSummary::CreateStackFrameInfo((*this).javascript_summary_())
            }
            Self::WASM => FrameSummary_WasmFrameSummary::CreateStackFrameInfo((*this).wasm_summary_()),
            Self::WASM_INLINED => {
                FrameSummary_WasmInlinedFrameSummary::CreateStackFrameInfo((*this).wasm_inlined_summary_())
            }
            Self::BUILTIN => FrameSummary_BuiltinFrameSummary::CreateStackFrameInfo((*this).builtin_summary_()),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }
}

impl OptimizedJSFrame {
    pub unsafe fn Summarize(
        ret: *mut FrameSummaries,
        this: *const Self,
        allow_allocation: StrongAlias<AllowAllocationTag, bool>,
    ) {
        rt::local!(summaries, FrameSummaries);
        FrameSummaries::ctor(summaries);
        let _summaries = rt::guard(summaries);
        // Delegate to JS frame in absence of deoptimization info.
        // TODO(turbofan): Revisit once we support deoptimization across the board.
        let code = DirectHandle::<Code>::internal_new_T_Isolate_ptr_439a9(
            StackFrame::LookupCode(this as *const StackFrame),
            StackFrame::isolate(this as *const StackFrame),
        );
        if Code::kind(code.op_arrow().internal_op_arrow_const_e867b().op_arrow()) == code_kind::BUILTIN
            || Code::kind(code.op_arrow().internal_op_arrow_const_e867b().op_arrow()) == code_kind::FOR_TESTING_JS
        {
            CommonFrameWithJSLinkage::Summarize(ret, this as *const CommonFrameWithJSLinkage, allow_allocation);
            return;
        }
        let mut deopt_index = SafepointEntryBase::kNoDeoptIndex;
        let data = Self::GetDeoptimizationData(this, code.internal_op_deref_const_6bcd5(), &raw mut deopt_index);
        if deopt_index == SafepointEntryBase::kNoDeoptIndex {
            // Hack: For maglevved function entry, we don't emit lazy deopt information,
            // so create an extra special summary here.
            //
            // TODO(leszeks): Remove this hack, by having a maglev-specific frame
            // summary which is a bit more aware of maglev behaviour and can e.g. handle
            // more compact safepointed frame information for both function entry and
            // loop stack checks.
            //
            // Isolate::BuildMinimalStack() can trigger this code path from a regular
            // heap allocation site in Turbofan. Heap allocation sites do not have a
            // DeoptimizationEntry in general. Instead of crashing we simply report here
            // just one frame.
            if Code::is_maglevved(code.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                || !*StrongAlias::<AllowAllocationTag, bool>::to_bool_ref(&raw const allow_allocation)
            {
                let mut abstract_code = DirectHandle::<AbstractCode>::internal_new_T_Isolate_ptr_439a9(
                    internal_Cast_T_SourceLocation_520_d1ea1::<BytecodeArray, AbstractCode>(
                        SharedFunctionInfo::GetBytecodeArray_Isolate(
                            JSFunction::shared(JavaScriptFrame::function(this as *const JavaScriptFrame).op_arrow())
                                .op_arrow(),
                            StackFrame::isolate(this as *const StackFrame),
                        ),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    StackFrame::isolate(this as *const StackFrame),
                );
                rt::local!(summary, FrameSummary_JavaScriptFrameSummary);
                FrameSummary_JavaScriptFrameSummary::ctor(
                    summary,
                    StackFrame::isolate(this as *const StackFrame),
                    CommonFrameWithJSLinkage::receiver(this as *const CommonFrameWithJSLinkage),
                    JavaScriptFrame::function(this as *const JavaScriptFrame),
                    abstract_code.internal_op_deref_const_6bcd5(),
                    kFunctionEntryBytecodeOffset,
                    JavaScriptFrame::IsConstructor(this as *const JavaScriptFrame),
                );
                SmallVector_FrameSummary_3::push_back_FrameSummary(
                    &raw mut (*summaries).frames,
                    &mut rt::scoped(FrameSummary::new_JavaScriptFrameSummary(*summary)).0,
                );
                FrameSummaries::ctor_FrameSummaries_ref(ret, summaries);
                return;
            }
            rt::check!(data.base.is_null(), V8_Fatal, c"data.is_null()");
            rt::fatal!(V8_Fatal, c"Missing deoptimization information for OptimizedJSFrame::Summarize.");
        }
        // Lightweight walk: iterate frame headers only, resolving just the
        // function and receiver from the live frame via ResolveTaggedValue.
        // This avoids the expensive TranslatedState::Init + Prepare path that
        // would parse every value in every inlined frame.

        let literal_array = DeoptimizationData::LiteralArray(data.op_arrow());
        // Lightweight walk: resolve function and receiver from live frame headers
        // and build JavaScriptFrameSummary objects directly.
        let mut needs_full_walk = false;
        {
            rt::local!(it, DeoptimizationFrameTranslation_Iterator_);
            DeoptimizationFrameTranslation_Iterator_::ctor(
                it,
                DeoptimizationData::FrameTranslation(data.op_arrow()),
                DeoptimizationData::TranslationIndex(data.op_arrow(), deopt_index).value(),
            );
            let mut is_constructor: bool = JavaScriptFrame::IsConstructor(this as *const JavaScriptFrame);
            let mut remaining =
                DeoptTranslationIterator::EnterBeginOpcode(it as *mut DeoptTranslationIterator).total_frame_count;
            while remaining > 0 {
                let opcode = DeoptTranslationIterator::SeekNextFrame(it as *mut DeoptTranslationIterator);
                remaining = remaining.wrapping_sub(1);
                if opcode == translation_opcode::CONSTRUCT_CREATE_STUB_FRAME
                    || opcode == translation_opcode::CONSTRUCT_INVOKE_STUB_FRAME
                {
                    is_constructor = true;
                    DeoptTranslationIterator::SkipOperands(
                        it as *mut DeoptTranslationIterator,
                        TranslationOpcodeOperandCount(opcode),
                    );
                    continue;
                }
                if !IsTranslationJsFrameOpcode(opcode) {
                    // Wasm-inlined-into-JS frames need the full TranslatedState
                    // machinery to produce WasmFrameSummary entries.
                    if opcode == translation_opcode::WASM_INLINED_INTO_JS_FRAME {
                        needs_full_walk = true;
                        break;
                    }
                    DeoptTranslationIterator::SkipOperands(
                        it as *mut DeoptTranslationIterator,
                        TranslationOpcodeOperandCount(opcode),
                    );
                    continue;
                }
                let is_builtin_cont = opcode == translation_opcode::JAVASCRIPT_BUILTIN_CONTINUATION_FRAME
                    || opcode == translation_opcode::JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH_FRAME;
                let bytecode_offset = DeoptTranslationIterator::NextOperand(it as *mut DeoptTranslationIterator);
                let sfi_id = DeoptTranslationIterator::NextOperand(it as *mut DeoptTranslationIterator);
                let sfi = internal_Cast_Tagged_Object_SourceLocation_520_19179::<SharedFunctionInfo>(
                    DeoptimizationLiteralArray::get(literal_array.op_arrow(), sfi_id),
                    SourceLocation::CurrentIfDebug(),
                );
                // Skip remaining header operands to reach the values.
                DeoptTranslationIterator::SkipOperands(
                    it as *mut DeoptTranslationIterator,
                    TranslationOpcodeOperandCount(opcode).wrapping_sub(2),
                );
                // Resolve closure and receiver from the live frame.  The closure is
                // always tagged (LITERAL or TAGGED_STACK_SLOT), but the receiver is
                // just parameter 0 of the (possibly inlined) frame and may be encoded
                // in any representation the optimizer chose (e.g. DOUBLE_STACK_SLOT
                // for an unboxed Float64). Fall back to the full materialization path
                // in that case.
                let mut function_obj = TranslatedState::TryResolveTaggedValue(
                    it as *mut DeoptTranslationIterator,
                    StackFrame::fp(this as *const StackFrame),
                    literal_array,
                );
                let mut receiver_obj = TranslatedState::TryResolveTaggedValue(
                    it as *mut DeoptTranslationIterator,
                    StackFrame::fp(this as *const StackFrame),
                    literal_array,
                );
                if !receiver_obj.base.base.base.base.base.__Cr_has_value_const_bef97() {
                    needs_full_walk = true;
                    break;
                }
                let abstract_code: internal_Tagged_c3d49<AbstractCode>;
                let code_offset: i32;
                if is_builtin_cont {
                    code_offset = 0;
                    abstract_code = internal_Cast_T_SourceLocation_520_d1ea1::<Code, AbstractCode>(
                        Builtins::code(
                            Isolate::builtins(StackFrame::isolate(this as *const StackFrame)),
                            Builtins::GetBuiltinFromBytecodeOffset(BytecodeOffset::new(bytecode_offset)),
                        ),
                        SourceLocation::CurrentIfDebug(),
                    );
                } else {
                    code_offset = bytecode_offset;
                    abstract_code = internal_Cast_T_SourceLocation_520_d1ea1::<BytecodeArray, AbstractCode>(
                        SharedFunctionInfo::GetBytecodeArray_Isolate(
                            sfi.op_arrow(),
                            StackFrame::isolate(this as *const StackFrame),
                        ),
                        SourceLocation::CurrentIfDebug(),
                    );
                }
                rt::local!(summary, FrameSummary_JavaScriptFrameSummary);
                FrameSummary_JavaScriptFrameSummary::ctor(
                    summary,
                    StackFrame::isolate(this as *const StackFrame),
                    *__Cr_optional_15d95::<Tagged_Object>::__Cr_op_deref_67575(&raw mut receiver_obj),
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
                        *__Cr_optional_15d95::<Tagged_Object>::__Cr_op_deref_67575(&raw mut function_obj),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    abstract_code,
                    code_offset,
                    is_constructor,
                );
                SmallVector_FrameSummary_3::push_back_FrameSummary(
                    &raw mut (*summaries).frames,
                    &mut rt::scoped(FrameSummary::new_JavaScriptFrameSummary(*summary)).0,
                );
                is_constructor = false;
            }
            if !needs_full_walk && is_constructor {
                (*summaries).top_frame_is_construct_call = true;
            }
        }
        if needs_full_walk {
            Self::SummarizeFull(ret, this, data, deopt_index, allow_allocation);
            return;
        }
        FrameSummaries::ctor_FrameSummaries_ref(ret, summaries);
    }

    /// Full TranslatedState-based walk, used as fallback when the lightweight
    /// path in Summarize() encounters frames it cannot handle (e.g.
    /// wasm-inlined-into-JS frames).
    pub unsafe fn SummarizeFull(
        ret: *mut FrameSummaries,
        this: *const Self,
        data: internal_Tagged_c3d49<DeoptimizationData>,
        deopt_index: i32,
        allow_allocation: StrongAlias<AllowAllocationTag, bool>,
    ) {
        FrameSummaries::ctor(ret);
        let _summaries = rt::guard(ret);
        // Prepare iteration over translation.  We must not materialize values here
        // because we do not deoptimize the function.
        rt::local!(translated, TranslatedState);
        TranslatedState::ctor_JavaScriptFrame_ptr(translated, this as *const JavaScriptFrame);
        let _translated = rt::guard(translated);
        TranslatedState::Prepare(translated, StackFrame::fp(this as *const StackFrame));
        // We create the summary in reverse order because the frames
        // in the deoptimization translation are ordered bottom-to-top.
        let mut is_constructor: bool = JavaScriptFrame::IsConstructor(this as *const JavaScriptFrame);
        let mut it = TranslatedState::begin(translated);
        while it != TranslatedState::end(translated) {
            if TranslatedFrame::IsJavaScriptFrame(TranslatedFrame::kind(it)) {
                let shared_info = TranslatedFrame::shared_info(it);
                // The translation commands are ordered and the function is always
                // at the first position, and the receiver is next.
                let mut translated_values = TranslatedFrame::begin(it);
                // Get the correct function in the optimized frame.
                rt::check!(
                    !TranslatedValue::IsMaterializedObject(TranslatedFrame_iterator::op_arrow(
                        &raw mut translated_values
                    )),
                    V8_Fatal,
                    c"!translated_values->IsMaterializedObject()"
                );
                let function_obj =
                    TranslatedValue::GetRawValue(TranslatedFrame_iterator::op_arrow(&raw mut translated_values));
                rt::check!(IsJSFunction(function_obj), V8_Fatal, c"IsJSFunction(function_obj)");
                let function = internal_Cast_T_SourceLocation_520_cef79::<Object, JSFunction>(
                    direct_handle_Object(function_obj, StackFrame::isolate(this as *const StackFrame)),
                    SourceLocation::CurrentIfDebug(),
                );
                TranslatedFrame_iterator::op_post_inc(&raw mut translated_values, 0);
                // Get the correct receiver in the optimized frame.
                rt::check!(
                    !TranslatedValue::IsMaterializedObject(TranslatedFrame_iterator::op_arrow(
                        &raw mut translated_values
                    )),
                    V8_Fatal,
                    c"!translated_values->IsMaterializedObject()"
                );
                // Check GetRawValue() against arguments_marker() first to see whether
                // calling GetValue() allocates.
                let receiver_obj =
                    TranslatedValue::GetRawValue(TranslatedFrame_iterator::op_arrow(&raw mut translated_values));
                let receiver: DirectHandle<Object> = if receiver_obj.base.op_eq::<1>(
                    ReadOnlyRoots::new_Isolate_ptr(StackFrame::isolate(this as *const StackFrame))
                        .arguments_marker()
                        .base
                        .base
                        .base,
                ) && !*StrongAlias::<AllowAllocationTag, bool>::to_bool_ref(
                    &raw const allow_allocation,
                ) {
                    // Calling GetValue() would definitely trigger allocation but with
                    // `never_allocate` allocations are not allowed. Simply pick `undefined`
                    // as receiver instead even though it is off. `never_allocate` is
                    // currently only used for OOM stacks, where we don't even emit the
                    // receiver but want to see as many stack frames as possible.
                    DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                        FactoryBase::<Factory>::internal_undefined_value_cd139(Isolate::factory(StackFrame::isolate(
                            this as *const StackFrame,
                        ))
                            as *mut FactoryBase<Factory>),
                    )
                } else {
                    DirectHandle::<Object>::internal_new_T_674_f08ef(TranslatedValue::GetValue(
                        TranslatedFrame_iterator::op_arrow(&raw mut translated_values),
                    ))
                };
                TranslatedFrame_iterator::op_post_inc(&raw mut translated_values, 0);
                // Determine the underlying code object and the position within it from
                // the translation corresponding to the frame type in question.
                let abstract_code: DirectHandle<AbstractCode>;
                let code_offset: u32;
                if TranslatedFrame::IsJavaScriptBuiltinContinuationFrame(TranslatedFrame::kind(it)) {
                    code_offset = 0;
                    abstract_code = DirectHandle::<AbstractCode>::internal_new_T_674_f08ef(
                        internal_Cast_T_SourceLocation_520_d4b93::<Code, AbstractCode>(
                            Builtins::code_handle(
                                Isolate::builtins(StackFrame::isolate(this as *const StackFrame)),
                                Builtins::GetBuiltinFromBytecodeOffset(TranslatedFrame::bytecode_offset(it)),
                            ),
                            SourceLocation::CurrentIfDebug(),
                        ),
                    );
                } else {
                    code_offset = TranslatedFrame::bytecode_offset(it).ToInt() as u32;
                    abstract_code = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<AbstractCode>(
                        SharedFunctionInfo::abstract_code(
                            shared_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                            StackFrame::isolate(this as *const StackFrame),
                        ),
                        StackFrame::isolate(this as *const StackFrame),
                    );
                }
                // Append full summary of the encountered JS frame.
                rt::local!(summary, FrameSummary_JavaScriptFrameSummary);
                FrameSummary_JavaScriptFrameSummary::ctor(
                    summary,
                    StackFrame::isolate(this as *const StackFrame),
                    receiver.internal_op_deref_const_1a7e3(),
                    function.internal_op_deref_const_6bcd5(),
                    abstract_code.internal_op_deref_const_6bcd5(),
                    code_offset as i32,
                    is_constructor,
                );
                SmallVector_FrameSummary_3::push_back_FrameSummary(
                    &raw mut (*ret).frames,
                    &mut rt::scoped(FrameSummary::new_JavaScriptFrameSummary(*summary)).0,
                );
                is_constructor = false;
            } else if TranslatedFrame::kind(it) == TranslatedFrame::kConstructCreateStub
                || TranslatedFrame::kind(it) == TranslatedFrame::kConstructInvokeStub
            {
                // The next encountered JS frame will be marked as a constructor call.
                is_constructor = true;
            } else if TranslatedFrame::kind(it) == TranslatedFrame::kWasmInlinedIntoJS {
                let shared_info = TranslatedFrame::shared_info(it);
                let function_data = SharedFunctionInfo::wasm_exported_function_data(
                    shared_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                );
                let instance = Handle::<WasmTrustedInstanceData>::internal_new_T_Isolate_ptr_8d6f3(
                    WasmExportedFunctionData::instance_data(function_data.op_arrow()),
                    StackFrame::isolate(this as *const StackFrame),
                );
                let func_index = WasmExportedFunctionData::function_index(function_data.op_arrow());
                rt::local!(summary, FrameSummary_WasmInlinedFrameSummary);
                FrameSummary_WasmInlinedFrameSummary::ctor(
                    summary,
                    StackFrame::isolate(this as *const StackFrame),
                    instance,
                    func_index,
                    TranslatedFrame::bytecode_offset(it).ToInt(),
                );
                SmallVector_FrameSummary_3::push_back_FrameSummary(
                    &raw mut (*ret).frames,
                    &mut rt::scoped(FrameSummary::new_WasmInlinedFrameSummary(*summary)).0,
                );
            }
            it = it.add(1);
        }
        if is_constructor {
            // If {is_constructor} is true, then we haven't inlined the constructor in
            // the optimized frames and the previous visited frame (top of the inlined
            // frames) is a construct call.
            (*ret).top_frame_is_construct_call = true;
        }
        core::mem::forget(_summaries);
    }

    /// Lookup exception handler for current {pc}, returns -1 if none found.
    pub unsafe fn LookupExceptionHandlerInTable(
        this: *mut Self,
        data: *mut i32,
        prediction: *mut HandlerTable_CatchPrediction,
    ) -> i32 {
        // We cannot perform exception prediction on optimized code. Instead, we need
        // to use FrameSummary to find the corresponding code offset in unoptimized
        // code to perform prediction there.
        let mut code = <internal_Tagged_c3d49<Code>>::new();
        let mut pc_offset: i32 = -1;
        let mut t_2 = StackFrame::LookupCodeAndOffset(this as *const StackFrame);
        tuple_Tagged_Code_ref_i32_ref::op_assign_Tagged_Code_i32_0(
            &mut tie_Tagged_Code_i32(&raw mut code, &raw mut pc_offset),
            &raw mut t_2,
        );
        rt::local!(table, HandlerTable);
        HandlerTable::ctor(table, code);
        if HandlerTable::NumberOfReturnEntries(table) == 0 {
            return -1;
        }
        // When the return pc has been replaced by a trampoline there won't be
        // a handler for this trampoline. Thus we need to use the return pc that
        // _used to be_ on the stack to get the right ExceptionHandler.
        if CodeKindCanDeoptimize(Code::kind(code.op_arrow())) {
            if !Code::marked_for_deoptimization(code.op_arrow()) {
                // Lazy deoptimize the function in case the handler table entry flags that
                // it wants to be lazily deoptimized on throw. This allows the optimizing
                // compiler to omit catch blocks that were never reached in practice.
                let optimized_exception_handler = HandlerTable::LookupReturn(table, pc_offset);
                if optimized_exception_handler != HandlerTable::kLazyDeopt {
                    return optimized_exception_handler;
                }
                Deoptimizer::DeoptimizeFunction(
                    JavaScriptFrame::function(this as *const JavaScriptFrame),
                    lazy_deoptimize_reason::kExceptionCaught,
                    code,
                );
            }
            pc_offset = ((**(this as *const *const OptimizedJSFrame_vtable)).FindReturnPCForTrampoline)(
                this,
                rt::same_bytes(code),
                pc_offset,
            );
        }
        HandlerTable::LookupReturn(table, pc_offset)
    }
}

impl MaglevFrame {
    pub unsafe fn FindReturnPCForTrampoline(
        this: *const Self,
        code: internal_Tagged_c3d49<Code>,
        trampoline_pc: i32,
    ) -> i32 {
        rt::local!(safepoints, MaglevSafepointTable);
        MaglevSafepointTable::ctor_Isolate_ptr_usize_Tagged_Code(
            safepoints,
            StackFrame::isolate(this as *const StackFrame),
            StackFrame::pc(this as *const StackFrame),
            code,
        );
        MaglevSafepointTable::find_return_pc(safepoints, trampoline_pc)
    }
}

impl TurbofanJSFrame {
    pub unsafe fn FindReturnPCForTrampoline(
        this: *const Self,
        code: internal_Tagged_c3d49<Code>,
        trampoline_pc: i32,
    ) -> i32 {
        rt::local!(safepoints, SafepointTable);
        SafepointTable::ctor_Isolate_ptr_usize_Tagged_Code(
            safepoints,
            StackFrame::isolate(this as *const StackFrame),
            StackFrame::pc(this as *const StackFrame),
            code,
        );
        let _safepoints = rt::guard(safepoints);
        SafepointTable::FindReturnPC(safepoints, trampoline_pc)
    }
}

impl OptimizedJSFrame {
    /// Like GetDeoptimizationData, but takes an explicit PC instead of reading
    /// it from the frame.  Can be used without a live frame.
    pub unsafe fn GetDeoptimizationDataForPC(
        isolate: *mut Isolate,
        code: internal_Tagged_c3d49<Code>,
        pc: usize,
        deopt_index: *mut i32,
    ) -> internal_Tagged_c3d49<DeoptimizationData> {
        if Code::is_maglevved(code.op_arrow()) {
            rt::local!(table, MaglevSafepointTable);
            MaglevSafepointTable::ctor_Isolate_ptr_usize_Tagged_Code(table, isolate, pc, code);
            let safepoint_entry = MaglevSafepointTable::FindEntry(table, pc);
            if safepoint_entry.base.has_deoptimization_index() {
                *deopt_index = safepoint_entry.base.deoptimization_index();
                return Code::deoptimization_data(code.op_arrow());
            }
        } else {
            rt::local!(table, SafepointTable);
            SafepointTable::ctor_Isolate_ptr_usize_Tagged_Code(table, isolate, pc, code);
            let _table = rt::guard(table);
            let safepoint_entry = SafepointTable::FindEntry_NoStackSlots(table, pc);
            if (*safepoint_entry).base.has_deoptimization_index() {
                *deopt_index = (*safepoint_entry).base.deoptimization_index();
                return Code::deoptimization_data(code.op_arrow());
            }
        }
        *deopt_index = SafepointEntryBase::kNoDeoptIndex;
        <internal_Tagged_c3d49<DeoptimizationData>>::new()
    }

    pub unsafe fn GetDeoptimizationData(
        this: *const Self,
        code: internal_Tagged_c3d49<Code>,
        deopt_index: *mut i32,
    ) -> internal_Tagged_c3d49<DeoptimizationData> {
        let pc = StackFrame::maybe_unauthenticated_pc(this as *const StackFrame);
        Self::GetDeoptimizationDataForPC(StackFrame::isolate(this as *const StackFrame), code, pc, deopt_index)
    }

    /// Return a list with {SharedFunctionInfo} objects of this frame.
    /// The functions are ordered bottom-to-top (i.e. functions.last()
    /// is the top-most activation)
    pub unsafe fn GetFunctions(this: *const Self, functions: *mut vector_Tagged_SharedFunctionInfo) {
        // Delegate to JS frame in absence of turbofan deoptimization.
        // TODO(turbofan): Revisit once we support deoptimization across the board.
        let code = StackFrame::LookupCode(this as *const StackFrame);
        if Code::kind(code.op_arrow()) == code_kind::BUILTIN {
            JavaScriptFrame::GetFunctions_vector_Tagged_SharedFunctionInfo_ptr(
                this as *const JavaScriptFrame,
                functions,
            );
            return;
        }
        let mut deopt_index = SafepointEntryBase::kNoDeoptIndex;
        let data = Self::GetDeoptimizationData(this, code, &raw mut deopt_index);
        let literal_array = DeoptimizationData::LiteralArray(data.op_arrow());
        rt::local!(it, DeoptimizationFrameTranslation_Iterator_);
        DeoptimizationFrameTranslation_Iterator_::ctor(
            it,
            DeoptimizationData::FrameTranslation(data.op_arrow()),
            DeoptimizationData::TranslationIndex(data.op_arrow(), deopt_index).value(),
        );
        let mut jsframe_count =
            DeoptTranslationIterator::EnterBeginOpcode(it as *mut DeoptTranslationIterator).js_frame_count;
        // We insert the frames in reverse order because the frames
        // in the deoptimization translation are ordered bottom-to-top.
        while jsframe_count != 0 {
            let opcode = DeoptTranslationIterator::SeekNextJSFrame(it as *mut DeoptTranslationIterator);
            DeoptTranslationIterator::NextOperand(it as *mut DeoptTranslationIterator); // Skip bailout id.
            jsframe_count = jsframe_count.wrapping_sub(1);
            // The second operand of the frame points to the function.
            let shared = DeoptimizationLiteralArray::get(
                literal_array.op_arrow(),
                DeoptTranslationIterator::NextOperand(it as *mut DeoptTranslationIterator),
            );
            vector_Tagged_SharedFunctionInfo::__Cr_push_back_T_780bf(
                functions,
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<SharedFunctionInfo>(
                    shared,
                    SourceLocation::CurrentIfDebug(),
                ),
            );
            // Skip over remaining operands to advance to the next opcode.
            DeoptTranslationIterator::SkipOperands(
                it as *mut DeoptTranslationIterator,
                TranslationOpcodeOperandCount(opcode).wrapping_sub(2),
            );
        }
    }

    pub unsafe fn StackSlotOffsetRelativeToFp(slot_index: i32) -> i32 {
        CommonFrameConstants::kCallerSPOffset.wrapping_sub(slot_index.wrapping_add(1).wrapping_mul(kSystemPointerSize))
    }
}

impl UnoptimizedJSFrame {
    /// Accessors.
    pub unsafe fn position(this: *const Self) -> i32 {
        let code = Self::GetBytecodeArray(this);
        let code_offset: i32 = ((**(this as *const *const UnoptimizedJSFrame_vtable)).GetBytecodeOffset)(this);
        BytecodeArray::SourcePosition(code.op_arrow(), code_offset)
    }

    /// Lookup exception handler for current {pc}, returns -1 if none found.
    pub unsafe fn LookupExceptionHandlerInTable(
        this: *mut Self,
        context_register: *mut i32,
        prediction: *mut HandlerTable_CatchPrediction,
    ) -> i32 {
        rt::local!(table, HandlerTable);
        HandlerTable::ctor_Tagged_BytecodeArray(table, Self::GetBytecodeArray(this));
        let handler_index = HandlerTable::LookupHandlerIndexForRange(
            table,
            ((**(this as *const *const UnoptimizedJSFrame_vtable)).GetBytecodeOffset)(this),
        );
        if handler_index != HandlerTable::kNoHandlerFound {
            let index = handler_index as u32;
            if !context_register.is_null() {
                *context_register = HandlerTable::GetRangeData(table, index);
            }
            if !prediction.is_null() {
                *prediction = HandlerTable::GetRangePrediction(table, index);
            }
            HandlerTable::MarkHandlerUsed(table, index);
            return HandlerTable::GetRangeHandler(table, index);
        }
        handler_index
    }

    /// Returns the frame's current bytecode array.
    pub unsafe fn GetBytecodeArray(this: *const Self) -> internal_Tagged_c3d49<BytecodeArray> {
        let index = UnoptimizedFrameConstants::kBytecodeArrayExpressionIndex;
        internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb::<BytecodeArray>(
            CommonFrame::GetExpression(this as *const CommonFrame, index),
            SourceLocation::CurrentIfDebug(),
        )
    }
}

/// Validates that an interpreter register index points to a legitimate register
/// in the unoptimized frame: either a local register in the register file,
/// a parameter passed by the caller, or a recognized fixed frame
/// pseudo-register. This prevents out-of-bounds reads into adjacent frames or
/// into the frame linkage gap (saved FP / return address) between the context
/// and parameters.
pub unsafe fn IsValidInterpreterRegisterIndex(
    bytecode_array: internal_Tagged_c3d49<BytecodeArray>,
    register_index: i32,
) -> bool {
    if register_index >= 0 {
        return register_index < BytecodeArray::register_count(bytecode_array.op_arrow());
    }
    if BytecodeArray::parameter_count(bytecode_array.op_arrow()) > 0 {
        let max_param_reg = crate::src::interpreter::bytecode_register::Register::FromParameterIndex(0).index();
        let min_param_reg = crate::src::interpreter::bytecode_register::Register::FromParameterIndex(
            (BytecodeArray::parameter_count(bytecode_array.op_arrow()) as i32).wrapping_sub(1),
        )
        .index();
        if register_index >= min_param_reg && register_index <= max_param_reg {
            return true;
        }
    }
    register_index == crate::src::interpreter::bytecode_register::Register::current_context().index()
        || register_index == crate::src::interpreter::bytecode_register::Register::function_closure().index()
        || register_index == crate::src::interpreter::bytecode_register::Register::bytecode_array().index()
        || register_index == crate::src::interpreter::bytecode_register::Register::bytecode_offset().index()
        || register_index == crate::src::interpreter::bytecode_register::Register::feedback_vector().index()
}

impl UnoptimizedJSFrame {
    /// Access to the interpreter register file for this frame.
    pub unsafe fn ReadInterpreterRegister(this: *const Self, register_index: i32) -> Tagged_Object {
        let bytecode_array = Self::GetBytecodeArray(this);
        rt::check!(
            IsValidInterpreterRegisterIndex(bytecode_array, register_index),
            V8_Fatal,
            c"IsValidInterpreterRegisterIndex(bytecode_array, register_index)"
        );
        let index = UnoptimizedFrameConstants::kRegisterFileExpressionIndex;
        CommonFrame::GetExpression(this as *const CommonFrame, index.wrapping_add(register_index))
    }

    /// Build a list with summaries for this frame including all inlined frames.
    pub unsafe fn Summarize(
        ret: *mut FrameSummaries,
        this: *const Self,
        allow_allocation: StrongAlias<AllowAllocationTag, bool>,
    ) {
        let abstract_code = DirectHandle::<AbstractCode>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<BytecodeArray, AbstractCode>(
                Self::GetBytecodeArray(this),
                SourceLocation::CurrentIfDebug(),
            ),
            StackFrame::isolate(this as *const StackFrame),
        );
        rt::local!(summary, FrameSummary_JavaScriptFrameSummary);
        FrameSummary_JavaScriptFrameSummary::ctor(
            summary,
            StackFrame::isolate(this as *const StackFrame),
            CommonFrameWithJSLinkage::receiver(this as *const CommonFrameWithJSLinkage),
            JavaScriptFrame::function(this as *const JavaScriptFrame),
            abstract_code.internal_op_deref_const_6bcd5(),
            ((**(this as *const *const UnoptimizedJSFrame_vtable)).GetBytecodeOffset)(this),
            JavaScriptFrame::IsConstructor(this as *const JavaScriptFrame),
        );
        FrameSummaries::ctor_FrameSummary(ret, &mut rt::scoped(FrameSummary::new_JavaScriptFrameSummary(*summary)).0);
    }
}

impl InterpretedFrame {
    /// Returns the current offset into the bytecode stream.
    pub unsafe fn GetBytecodeOffset(this: *const Self) -> i32 {
        let index = InterpreterFrameConstants::kBytecodeOffsetExpressionIndex;
        let raw_offset = Smi::ToInt(CommonFrame::GetExpression(this as *const CommonFrame, index));
        raw_offset.wrapping_sub(BytecodeArray::kHeaderSize).wrapping_add(kHeapObjectTag)
    }

    /// Updates the current offset into the bytecode stream, mainly used for stack
    /// unwinding to continue execution at a different bytecode offset.
    pub unsafe fn PatchBytecodeOffset(this: *mut Self, new_offset: i32) {
        let index = InterpreterFrameConstants::kBytecodeOffsetExpressionIndex;
        let raw_offset = (BytecodeArray::kHeaderSize - kHeapObjectTag).wrapping_add(new_offset);
        CommonFrame::SetExpression(
            this as *mut CommonFrame,
            index,
            Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(raw_offset).base),
        );
    }

    /// Updates the frame's BytecodeArray with |bytecode_array|. Used by the
    /// debugger to swap execution onto a BytecodeArray patched with breakpoints.
    pub unsafe fn PatchBytecodeArray(this: *mut Self, bytecode_array: internal_Tagged_c3d49<BytecodeArray>) {
        let index = UnoptimizedFrameConstants::kBytecodeArrayExpressionIndex;
        CommonFrame::SetExpression(
            this as *mut CommonFrame,
            index,
            Tagged_Object::new_TaggedImpl_1_usize(bytecode_array.base.base),
        );
    }

    /// Returns the original (non-debug) BytecodeArray associated with this frame's
    /// SharedFunctionInfo after verifying that the frame's current BytecodeArray
    /// is consistent with it.
    pub unsafe fn GetOriginalBytecodeArray(this: *const Self) -> internal_Tagged_c3d49<BytecodeArray> {
        let mut bytecodes = SharedFunctionInfo::GetBytecodeArrays(
            JSFunction::shared(JavaScriptFrame::function(this as *const JavaScriptFrame).op_arrow()).op_arrow(),
            StackFrame::isolate(this as *const StackFrame),
        );
        let p_1 = bytecodes.active() as *const internal_Tagged_c3d49<BytecodeArray>;
        let a_2 = UnoptimizedJSFrame::GetBytecodeArray(this as *const UnoptimizedJSFrame);
        let _cmp = base_CmpEQImpl_T_T_424_f7a63::<BytecodeArray, BytecodeArray>(*p_1, a_2);
        rt::check!(_cmp, V8_Fatal, c"bytecodes.active == GetBytecodeArray()");
        bytecodes.original().read_unaligned()
    }
}

impl BaselineFrame {
    /// Returns the current offset into the bytecode stream.
    pub unsafe fn GetBytecodeOffset(this: *const Self) -> i32 {
        let code = StackFrame::LookupCode(this as *const StackFrame);
        Code::GetBytecodeOffsetForBaselinePC(
            code.op_arrow(),
            StackFrame::pc(this as *const StackFrame),
            UnoptimizedJSFrame::GetBytecodeArray(this as *const UnoptimizedJSFrame),
        )
    }

    pub unsafe fn GetPCForBytecodeOffset(this: *const Self, bytecode_offset: i32) -> isize {
        let code = StackFrame::LookupCode(this as *const StackFrame);
        Code::GetBaselineStartPCForBytecodeOffset(
            code.op_arrow(),
            bytecode_offset,
            UnoptimizedJSFrame::GetBytecodeArray(this as *const UnoptimizedJSFrame),
        ) as isize
    }

    pub unsafe fn PatchContext(this: *mut Self, value: internal_Tagged_c3d49<Context>) {
        *Memory::<usize>(
            StackFrame::fp(this as *const StackFrame).wrapping_add(StandardFrameConstants::kContextOffset as usize),
        ) = value.base.base.ptr();
    }
}

impl BuiltinFrame {
    pub unsafe fn function(this: *const Self) -> internal_Tagged_c3d49<JSFunction> {
        let offset = BuiltinFrameConstants::kFunctionOffset;
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Tagged_Object::new_usize(*Memory::<usize>(
                StackFrame::fp(this as *const StackFrame).wrapping_add(offset as usize),
            )),
            SourceLocation::CurrentIfDebug(),
        )
    }

    pub unsafe fn ComputeParametersCount(this: *const Self) -> u32 {
        let offset = BuiltinFrameConstants::kLengthOffset;
        let argc = Smi::ToUInt(Tagged_Object::new_usize(*Memory::<usize>(
            StackFrame::fp(this as *const StackFrame).wrapping_add(offset as usize),
        )));
        argc.wrapping_sub(kJSArgcReceiverSlots as u32)
    }
}

impl TypedFrame {
    pub unsafe fn ComputeCallerState(this: *const Self, state: *mut StackFrame_State) {
        CommonFrame::ComputeCallerState(this as *const CommonFrame, state);
        Self::UnwindWasmReturnFromSegment(this, state);
    }

    pub unsafe fn UnwindWasmReturnFromSegment(this: *const Self, state: *mut StackFrame_State) {
        if (*v8_flags.p()).wasm_growable_stacks.to_bool()
            && !StackFrameIteratorBase::wasm_stack((*this).base.base.iterator_).is_null()
            && (*state).fp != kNullAddress
            && *(*state).pc_address != kNullAddress
        {
            let mut raw_pc = *(*state).pc_address;
            let trampoline =
                Builtins::EntryOf(builtin::WasmReturnFromSegment, StackFrame::isolate(this as *const StackFrame));
            let mut current_fp = StackFrame::fp(this as *const StackFrame);
            while raw_pc == trampoline {
                let old_fp = StackMemory::GetParentSegmentOldFP(
                    StackFrameIteratorBase::wasm_stack((*this).base.base.iterator_),
                    current_fp,
                );
                let _cmp = CmpNEImpl_usize_i32(old_fp, 0);
                rt::check!(_cmp, V8_Fatal, c"old_fp != 0");
                (*state).pc_address = StackFrame::ResolveReturnAddressLocation(
                    old_fp.wrapping_add(CommonFrameConstants::kCallerPCOffset as usize) as *mut usize,
                );
                raw_pc = *(*state).pc_address;
                current_fp = old_fp;
            }
            if current_fp != StackFrame::fp(this as *const StackFrame) {
                (*state).sp = current_fp.wrapping_add(CommonFrameConstants::kCallerSPOffset as usize);
            }
        }
    }
}

impl WasmFrame {
    /// Printing support.
    pub unsafe fn Print(
        this: *const Self,
        accumulator: *mut StringStream,
        mode: StackFrame_PrintMode,
        index: i32,
        allow_allocation: StrongAlias<AllowAllocationTag, bool>,
    ) {
        PrintIndex(accumulator, mode, index);
        if WasmCode::index(Self::wasm_code(this)) == kAnonymousFuncIndex {
            StringStream::Add_void_ptr(
                accumulator,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"Anonymous wasm wrapper [pc: %p]\n".as_ptr(),
                    __size_: 32,
                    _of: std::marker::PhantomData,
                },
                StackFrame::maybe_unauthenticated_pc(this as *const StackFrame) as *mut rt::c_void,
            );
            return;
        }
        rt::local!(code_ref_scope, WasmCodeRefScope);
        WasmCodeRefScope::ctor(code_ref_scope);
        let _code_ref_scope = rt::guard(code_ref_scope);
        StringStream::Add(
            accumulator,
            if StackFrame::is_wasm_to_js(this as *const StackFrame) {
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"Wasm-to-JS [".as_ptr(),
                    __size_: 12,
                    _of: std::marker::PhantomData,
                }
            } else {
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"Wasm [".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                }
            },
        );
        StringStream::PrintName(accumulator, Script::name(Self::script(this).op_arrow()));
        let top_summary: FrameSummary_WasmFrameSummary = {
            rt::temp!(t_1, FrameSummary);
            FrameSummary::GetInnermost(t_1.p(), this as *const CommonFrame);
            *FrameSummary::AsWasm(t_1.live())
        };
        let func_index = FrameSummary_WasmFrameSummary::function_index(&raw const top_summary) as i32;
        let raw_func_name = WasmModuleObject::GetRawFunctionName(Self::module_object(this).op_arrow(), func_index);
        let kMaxPrintedFunctionName: i32 = 64;
        rt::local!(func_name, [i8; 65]);
        let func_name_len = kMaxPrintedFunctionName.min(raw_func_name.length());
        rt::memcpy(func_name as *mut rt::c_void, raw_func_name.begin() as *const rt::c_void, func_name_len as usize);
        *(func_name as *mut i8).offset(func_name_len as isize) = 0;
        let pos = FrameSummary_WasmFrameSummary::SourcePosition(&raw const top_summary);
        let module = WasmTrustedInstanceData::module(
            ((**(this as *const *const WasmFrame_vtable)).trusted_instance_data)(this).op_arrow(),
        );
        let func_code_offset =
            (*vector_WasmFunction::op_index_const(&raw const (*module).functions, func_index as usize)).code.offset()
                as i32;
        StringStream::Add_i32_i8_ptr_a4ca(
            accumulator,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"], function #%u ('%s'), pc=%p (+0x%x), pos=%d (+%d) instance=%p\n".as_ptr(),
                __size_: 64,
                _of: std::marker::PhantomData,
            },
            func_index,
            func_name as *mut i8,
            StackFrame::maybe_unauthenticated_pc(this as *const StackFrame) as *mut rt::c_void,
            StackFrame::maybe_unauthenticated_pc(this as *const StackFrame)
                .wrapping_sub(WasmCode::instruction_start(FrameSummary_WasmFrameSummary::code(&raw const top_summary)))
                as i32,
            pos,
            pos.wrapping_sub(func_code_offset),
            HeapObject::ptr(((**(this as *const *const WasmFrame_vtable)).trusted_instance_data)(this).op_arrow()
                as *const HeapObject) as *mut rt::c_void,
        );
        if mode != StackFrame::OVERVIEW {
            StringStream::Add(
                accumulator,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"\n".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            );
        }
    }

    pub unsafe fn wasm_code(this: *const Self) -> *mut WasmCode {
        WasmCodeManager::LookupCode_Isolate_ptr(
            GetWasmCodeManager(),
            StackFrame::isolate(this as *const StackFrame),
            StackFrame::maybe_unauthenticated_pc(this as *const StackFrame),
        )
    }

    /// Accessors.
    pub unsafe fn wasm_instance(this: *const Self) -> internal_Tagged_c3d49<WasmInstanceObject> {
        // TODO(42204563): Avoid crashing if the instance object is not available.
        rt::check!(
            WasmTrustedInstanceData::has_instance_object(
                ((**(this as *const *const WasmFrame_vtable)).trusted_instance_data)(this).op_arrow()
            ),
            V8_Fatal,
            c"trusted_instance_data()->has_instance_object()"
        );
        WasmTrustedInstanceData::instance_object(
            ((**(this as *const *const WasmFrame_vtable)).trusted_instance_data)(this).op_arrow(),
        )
    }

    pub unsafe fn trusted_instance_data(this: *const Self) -> internal_Tagged_c3d49<WasmTrustedInstanceData> {
        let trusted_data = Tagged_Object::new_usize(*Memory::<usize>(
            StackFrame::fp(this as *const StackFrame)
                .wrapping_add(WasmFrameConstants::kWasmInstanceDataOffset as usize),
        ));
        internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb::<WasmTrustedInstanceData>(
            trusted_data,
            SourceLocation::CurrentIfDebug(),
        )
    }

    pub unsafe fn native_module(this: *const Self) -> *mut NativeModule {
        WasmTrustedInstanceData::native_module(
            ((**(this as *const *const WasmFrame_vtable)).trusted_instance_data)(this).op_arrow(),
        )
    }

    pub unsafe fn module_object(this: *const Self) -> internal_Tagged_c3d49<WasmModuleObject> {
        WasmTrustedInstanceData::module_object(
            ((**(this as *const *const WasmFrame_vtable)).trusted_instance_data)(this).op_arrow(),
        )
    }

    pub unsafe fn script(this: *const Self) -> internal_Tagged_c3d49<Script> {
        WasmModuleObject::script(Self::module_object(this).op_arrow())
    }

    pub unsafe fn GetInnermostSourcePositionAndFunctionIndex(this: *const Self) -> tuple_SourcePosition_i32 {
        let code: *mut WasmCode = Self::wasm_code(this);
        let offset = StackFrame::maybe_unauthenticated_pc(this as *const StackFrame)
            .wrapping_sub(WasmCode::instruction_start(code)) as i32;
        let pos = WasmCode::GetSourcePositionBefore(code, offset);
        let mut func_index = WasmCode::index(code);
        if pos.isInlined() {
            func_index =
                *get_0_i32_bool_SourcePosition_1102(&mut WasmCode::GetInliningPosition(code, pos.InliningId()));
        }
        tuple_SourcePosition_i32::new_SourcePosition_ref_i32_ref_0(pos, func_index)
    }

    /// Returns the module-relative byte position in the module of the innermost
    /// inlined frame. This method is handle-free; use FrameSummary for more
    /// comprehensive information.
    pub unsafe fn position(this: *const Self) -> i32 {
        let mut parts = Self::GetInnermostSourcePositionAndFunctionIndex(this);
        let pos = get_0_SourcePosition_i32(&raw mut parts);
        let func_index = get_1_SourcePosition_i32(&raw mut parts);
        GetSourcePosition(
            WasmTrustedInstanceData::module(
                ((**(this as *const *const WasmFrame_vtable)).trusted_instance_data)(this).op_arrow(),
            ),
            *func_index as u32,
            (*pos).ScriptOffset() as u32,
        )
    }

    /// Returns the function index of the innermost inlined frame.
    /// This method is handle-free; use FrameSummary for more comprehensive
    /// information.
    pub unsafe fn GetInnermostFunctionIndex(this: *const Self) -> i32 {
        let code: *mut WasmCode = Self::wasm_code(this);
        if !code.is_null() && WasmCode::is_liftoff(code) {
            return WasmCode::index(code);
        }
        *get_1_SourcePosition_i32(&mut Self::GetInnermostSourcePositionAndFunctionIndex(this))
    }

    pub unsafe fn is_inspectable(this: *const Self) -> bool { WasmCode::is_inspectable(Self::wasm_code(this)) }

    pub unsafe fn context(this: *const Self) -> Tagged_Object {
        Tagged_Object::new_TaggedImpl_1_usize(
            WasmTrustedInstanceData::native_context(
                ((**(this as *const *const WasmFrame_vtable)).trusted_instance_data)(this).op_arrow(),
            )
            .base
            .base,
        )
    }

    pub unsafe fn Summarize(
        ret: *mut FrameSummaries,
        this: *const Self,
        allow_allocation: StrongAlias<AllowAllocationTag, bool>,
    ) {
        FrameSummaries::ctor(ret);
        let _summaries = rt::guard(ret);
        // The {WasmCode*} escapes this scope via the {FrameSummary}, which is fine,
        // since this code object is part of our stack.
        let code: *mut WasmCode = Self::wasm_code(this);
        let offset = StackFrame::maybe_unauthenticated_pc(this as *const StackFrame)
            .wrapping_sub(WasmCode::instruction_start(code)) as i32;
        let instance_data = Handle::<WasmTrustedInstanceData>::internal_new_T_Isolate_ptr_8d6f3(
            ((**(this as *const *const WasmFrame_vtable)).trusted_instance_data)(this),
            StackFrame::isolate(this as *const StackFrame),
        );
        // Push regular non-inlined summary.
        let mut pos = WasmCode::GetSourcePositionBefore(code, offset);
        let mut child_was_tail_call = false;
        // Add summaries for each inlined function at the current location.
        while pos.isInlined() {
            // Use current pc offset as the code offset for inlined functions.
            // This is not fully correct but there isn't a real code offset of a stack
            // frame for an inlined function as the inlined function is not a true
            // function with a defined start and end in the generated code.
            let parts = WasmCode::GetInliningPosition(code, pos.InliningId());
            let func_index = get_0_i32_bool_SourcePosition_1110(&raw const parts);
            let was_tail_call = get_1_i32_bool_SourcePosition_1110(&raw const parts);
            let caller_pos = get_2_i32_bool_SourcePosition_1110(&raw const parts);
            if !child_was_tail_call {
                rt::local!(summary, FrameSummary_WasmFrameSummary);
                FrameSummary_WasmFrameSummary::ctor(
                    summary,
                    StackFrame::isolate(this as *const StackFrame),
                    instance_data,
                    code,
                    pos.ScriptOffset(),
                    *func_index,
                );
                SmallVector_FrameSummary_3::push_back_FrameSummary(
                    &raw mut (*ret).frames,
                    &mut rt::scoped(FrameSummary::new(*summary)).0,
                );
            }
            pos = *caller_pos;
            child_was_tail_call = *was_tail_call;
        }
        if !child_was_tail_call {
            let func_index = WasmCode::index(code);
            rt::local!(summary, FrameSummary_WasmFrameSummary);
            FrameSummary_WasmFrameSummary::ctor(
                summary,
                StackFrame::isolate(this as *const StackFrame),
                instance_data,
                code,
                pos.ScriptOffset(),
                func_index,
            );
            SmallVector_FrameSummary_3::push_back_FrameSummary(
                &raw mut (*ret).frames,
                &mut rt::scoped(FrameSummary::new(*summary)).0,
            );
        }
        // The caller has to be on top.
        reverse_FrameSummary_ptr(
            SmallVector_FrameSummary_3::begin(&raw mut (*ret).frames),
            SmallVector_FrameSummary_3::end(&raw mut (*ret).frames),
        );
        core::mem::forget(_summaries);
    }

    /// Lookup exception handler for current {pc}, returns -1 if none found.
    pub unsafe fn LookupExceptionHandlerInTable(this: *mut Self) -> i32 {
        let code = WasmCodeManager::LookupCode_Isolate_ptr(
            GetWasmCodeManager(),
            StackFrame::isolate(this as *const StackFrame),
            StackFrame::maybe_unauthenticated_pc(this as *const StackFrame),
        );
        if !WasmCode::IsAnonymous(code) && WasmCode::handler_table_size(code) > 0 {
            rt::local!(table, HandlerTable);
            HandlerTable::ctor_WasmCode_ptr(table, code);
            let pc_offset = StackFrame::maybe_unauthenticated_pc(this as *const StackFrame)
                .wrapping_sub(WasmCode::instruction_start(code)) as i32;
            return HandlerTable::LookupReturn(table, pc_offset);
        }
        -1
    }
}

impl WasmDebugBreakFrame {
    /// GC support.
    pub unsafe fn Iterate(this: *const Self, v: *mut RootVisitor) {
        let mut parts = WasmCodeManager::LookupCodeAndSafepoint(
            GetWasmCodeManager(),
            StackFrame::isolate(this as *const StackFrame),
            CommonFrame::caller_pc(this as *const CommonFrame),
        );
        let safepoint_entry = __Cr_get_T_610_df36d::<WasmCode, SafepointEntry>(&raw mut parts);
        if !(*safepoint_entry).base.is_initialized() {
            // Trap handler traps from non-debugging code also enter a WASM_DEBUG_BREAK
            // frame via kWasmTrapHandlerThrowTrap, but do not emit safepoints with
            // callee-saved registers. In that case, there are no tagged registers to
            // iterate. Debugging code, however, must always have an initialized
            // safepoint.
            return;
        }
        let mut tagged_register_indexes = SafepointEntry::tagged_register_indexes(safepoint_entry);
        while tagged_register_indexes != 0 {
            let reg_code = CountTrailingZeros_u32_32(tagged_register_indexes) as i32;
            tagged_register_indexes &= !1i32.wrapping_shl(reg_code as u32) as u32;
            let spill_slot = FullObjectSlot::new_usize_ptr(Memory::<usize>(
                StackFrame::fp(this as *const StackFrame)
                    .wrapping_add(WasmDebugBreakFrameConstants::GetPushedGpRegisterOffset(reg_code) as usize),
            ));
            ((**(v as *const *const RootVisitor_vtable)).VisitRootPointer)(
                v,
                root::kStackRoots,
                std::ptr::null::<i8>(),
                rt::same_bytes(spill_slot),
            );
        }
    }

    pub unsafe fn Print(
        this: *const Self,
        accumulator: *mut StringStream,
        mode: StackFrame_PrintMode,
        index: i32,
        allow_allocation: StrongAlias<AllowAllocationTag, bool>,
    ) {
        PrintIndex(accumulator, mode, index);
        StringStream::Add(
            accumulator,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"WasmDebugBreak".as_ptr(),
                __size_: 14,
                _of: std::marker::PhantomData,
            },
        );
        if mode != StackFrame::OVERVIEW {
            StringStream::Add(
                accumulator,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"\n".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            );
        }
    }
}

impl WasmToJsFrame {
    pub unsafe fn wasm_instance(this: *const Self) -> internal_Tagged_c3d49<WasmInstanceObject> {
        // WasmToJsFrames hold the {WasmImportData} object in the instance slot.
        // Load the instance from there.
        let import_data = internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb::<WasmImportData>(
            Tagged_Object::new_usize(*Memory::<usize>(
                StackFrame::fp(this as *const StackFrame)
                    .wrapping_add(WasmFrameConstants::kWasmInstanceDataOffset as usize),
            )),
            SourceLocation::CurrentIfDebug(),
        );
        // TODO(42204563): Avoid crashing if the instance object is not available.
        rt::check!(
            WasmTrustedInstanceData::has_instance_object(
                WasmImportData::importing_instance_data(import_data.op_arrow()).op_arrow()
            ),
            V8_Fatal,
            c"import_data->importing_instance_data()->has_instance_object()"
        );
        WasmTrustedInstanceData::instance_object(
            WasmImportData::importing_instance_data(import_data.op_arrow()).op_arrow(),
        )
    }

    pub unsafe fn trusted_instance_data(this: *const Self) -> internal_Tagged_c3d49<WasmTrustedInstanceData> {
        WasmInstanceObject::trusted_data(
            Self::wasm_instance(this).op_arrow(),
            IsolateForSandbox::new_Isolate(StackFrame::isolate(this as *const StackFrame)),
        )
    }
}

impl JsToWasmFrame {
    pub unsafe fn Iterate(this: *const Self, v: *mut RootVisitor) {}
}

impl WasmJspiFrame {
    pub unsafe fn Iterate(this: *const Self, v: *mut RootVisitor) {
        //  See JsToWasmFrame layout.
        //  We cannot DCHECK that the pc matches the expected builtin code here,
        //  because the return address is on a different stack.
        // The [fp + BuiltinFrameConstants::kGCScanSlotCountOffset] on the stack is a
        // value indicating how many values should be scanned from the top.
        let scan_count = *Memory::<isize>(
            StackFrame::fp(this as *const StackFrame)
                .wrapping_add(WasmJspiFrameConstants::kGCScanSlotCountOffset as usize),
        );
        let spill_slot_base = FullObjectSlot::new_usize_ptr(Memory::<usize>(StackFrame::sp(this as *const StackFrame)));
        let spill_slot_limit = FullObjectSlot::new_usize_ptr(Memory::<usize>(
            StackFrame::sp(this as *const StackFrame)
                .wrapping_add(scan_count.wrapping_mul(kSystemPointerSize as isize) as usize),
        ));
        ((**(v as *const *const RootVisitor_vtable)).VisitRootPointers)(
            v,
            root::kStackRoots,
            std::ptr::null::<i8>(),
            rt::same_bytes(spill_slot_base),
            rt::same_bytes(spill_slot_limit),
        );
        // Also visit fixed spill slots that contain references.
        let instance_slot = FullObjectSlot::new_usize_ptr(Memory::<usize>(
            StackFrame::fp(this as *const StackFrame).wrapping_add(WasmJspiFrameConstants::kImplicitArgOffset as usize),
        ));
        ((**(v as *const *const RootVisitor_vtable)).VisitRootPointer)(
            v,
            root::kStackRoots,
            std::ptr::null::<i8>(),
            rt::same_bytes(instance_slot),
        );
        let result_array_slot = FullObjectSlot::new_usize_ptr(Memory::<usize>(
            StackFrame::fp(this as *const StackFrame).wrapping_add(WasmJspiFrameConstants::kResultArrayOffset as usize),
        ));
        ((**(v as *const *const RootVisitor_vtable)).VisitRootPointer)(
            v,
            root::kStackRoots,
            std::ptr::null::<i8>(),
            rt::same_bytes(result_array_slot),
        );
    }
}

impl WasmStackEntryFrame {
    pub unsafe fn wasm_code(this: *mut Self) -> *mut WasmCode {
        WasmWrapperCache::<StackEntryWrapperCacheKey, StackEntryWrapperCacheKey_Hash>::Lookup(
            GetWasmStackEntryWrapperCache()
                as *const WasmWrapperCache<StackEntryWrapperCacheKey, StackEntryWrapperCacheKey_Hash>,
            StackFrame::maybe_unauthenticated_pc(this as *const StackFrame),
        )
    }
}

impl WasmJspiFrame {
    pub unsafe fn GetStateForJumpBuffer(jmpbuf: *mut JumpBuffer, state: *mut StackFrame_State) {
        ExitFrame::FillState((*jmpbuf).fp, (*jmpbuf).sp, state);
        (*state).pc_address = &raw mut (*jmpbuf).pc;
        (*state).is_stack_exit_frame = true;
    }
}

impl WasmLiftoffSetupFrame {
    pub unsafe fn GetDeclaredFunctionIndex(this: *const Self) -> i32 {
        let func_index = Tagged_Object::new_usize(*Memory::<usize>(
            StackFrame::sp(this as *const StackFrame)
                .wrapping_add(WasmLiftoffSetupFrameConstants::kDeclaredFunctionIndexOffset as usize),
        ));
        Smi::ToInt(func_index)
    }

    pub unsafe fn GetNativeModule(this: *const Self) -> *mut NativeModule {
        *Memory::<*mut NativeModule>(
            StackFrame::sp(this as *const StackFrame)
                .wrapping_add(WasmLiftoffSetupFrameConstants::kNativeModuleOffset as usize),
        )
    }

    pub unsafe fn wasm_instance_data_slot(this: *const Self) -> FullObjectSlot {
        FullObjectSlot::new_usize_ptr(Memory::<usize>(
            StackFrame::sp(this as *const StackFrame)
                .wrapping_add(WasmLiftoffSetupFrameConstants::kWasmInstanceDataOffset as usize),
        ))
    }

    pub unsafe fn CallingPC(this: *const Self) -> usize {
        StackFrame::ReadPC(
            StackFrame::fp(this as *const StackFrame)
                .wrapping_add(WasmLiftoffSetupFrameConstants::kCallingPCOffset as usize) as *mut usize,
        )
    }

    pub unsafe fn ComputeCallerState(this: *const Self, state: *mut StackFrame_State) {
        TypedFrame::ComputeCallerState(this as *const TypedFrame, state);
        // Unlike {CallingPC}, which only runs at safepoints, this can run on a
        // profiler tick: the setup builtin sets the frame marker a few instructions
        // before it signs and spills the calling PC, so the slot can still be
        // unsigned here. Don't authenticate it; {callee_pc} is only a lookup key,
        // never a branch target.
        (*state).callee_pc = StackFrame::unauthenticated_pc_usize_ptr(
            StackFrame::fp(this as *const StackFrame)
                .wrapping_add(WasmLiftoffSetupFrameConstants::kCallingPCOffset as usize) as *mut usize,
        );
    }

    /// Garbage collection support.
    pub unsafe fn Iterate(this: *const Self, v: *mut RootVisitor) {
        let spilled_instance_slot = FullObjectSlot::new_usize_ptr(Memory::<usize>(
            StackFrame::fp(this as *const StackFrame)
                .wrapping_add(WasmLiftoffSetupFrameConstants::kInstanceSpillOffset as usize),
        ));
        ((**(v as *const *const RootVisitor_vtable)).VisitRootPointer)(
            v,
            root::kStackRoots,
            c"spilled wasm instance".as_ptr(),
            rt::same_bytes(spilled_instance_slot),
        );
        ((**(v as *const *const RootVisitor_vtable)).VisitRootPointer)(
            v,
            root::kStackRoots,
            c"wasm instance data".as_ptr(),
            rt::same_bytes(Self::wasm_instance_data_slot(this)),
        );
        let native_module = Self::GetNativeModule(this);
        let func_index = Self::GetDeclaredFunctionIndex(this)
            .wrapping_add((*NativeModule::module(native_module)).num_imported_functions as i32);
        // Scan the spill slots of the parameter registers. Parameters in WebAssembly
        // get reordered such that first all value parameters get put into registers.
        // If there are more registers than value parameters, the remaining registers
        // are used for reference parameters. Therefore we can determine which
        // registers get used for which parameters by counting the number of value
        // parameters and the number of reference parameters.
        let mut num_int_params: i32 = 0;
        let mut num_ref_params: i32 = 0;
        let sig = (*vector_WasmFunction::op_index_const(
            &raw const (*NativeModule::module(native_module)).functions,
            func_index as usize,
        ))
        .sig;
        let range_1 = Signature::<ValueType>::parameters(sig);
        for param in rt::values(range_1.begin(), range_1.end()) {
            if kWasmI32.op_eq(param) {
                num_int_params = num_int_params.wrapping_add(1);
            } else if kWasmI64.op_eq(param) {
                num_int_params = num_int_params.wrapping_add(if kSystemPointerSize == 8 { 1 } else { 2 });
            } else if param.base.is_ref() {
                num_ref_params = num_ref_params.wrapping_add(1);
            }
        }
        // There are no reference parameters, there is nothing to scan.
        if num_ref_params == 0 {
            return;
        }
        let num_int_params_in_registers = num_int_params.min(WasmLiftoffSetupFrameConstants::kNumberOfSavedGpParamRegs);
        let num_ref_params_in_registers = num_ref_params
            .min(WasmLiftoffSetupFrameConstants::kNumberOfSavedGpParamRegs.wrapping_sub(num_int_params_in_registers));
        for i in 0..num_ref_params_in_registers {
            let spill_slot = FullObjectSlot::new_usize(
                StackFrame::fp(this as *const StackFrame).wrapping_add(
                    *(WasmLiftoffSetupFrameConstants_kParameterSpillsOffset.p() as *const i32)
                        .offset(num_int_params_in_registers.wrapping_add(i) as isize) as usize,
                ),
            );
            VisitWasmParameterSlot(v, spill_slot);
        }
        // Next we scan the slots of stack parameters.
        let wasm_code = WasmCodeManager::LookupCode_Isolate_ptr(
            GetWasmCodeManager(),
            StackFrame::isolate(this as *const StackFrame),
            Self::CallingPC(this),
        );
        let first_tagged_stack_slot = WasmCode::first_tagged_parameter_slot(wasm_code) as u32;
        let num_tagged_stack_slots = WasmCode::num_tagged_parameter_slots(wasm_code) as u32;
        // Visit tagged parameters that have been passed to the function of this
        // frame. Conceptionally these parameters belong to the parent frame.
        // However, the exact count is only known by this frame (in the presence of
        // tail calls, this information cannot be derived from the call site).
        if num_tagged_stack_slots > 0 {
            let mut tagged_parameter_base =
                FullObjectSlot::new_usize_ptr(Memory::<usize>(StackFrame::caller_sp(this as *const StackFrame)));
            SlotBase_FullObjectSlot_usize_8::op_add_assign::<{ internal_kSlotDataSize_e5c4a }>(
                &raw mut tagged_parameter_base.base,
                first_tagged_stack_slot,
            );
            let tagged_parameter_limit =
                tagged_parameter_base.base.internal_op_add_u32_const_8235e(num_tagged_stack_slots);
            VisitWasmParameterSlots(v, tagged_parameter_base, tagged_parameter_limit);
        }
    }
}

pub unsafe fn PrintFunctionSource(accumulator: *mut StringStream, shared: internal_Tagged_c3d49<SharedFunctionInfo>) {
    if (*v8_flags.p()).max_stack_trace_source_length.to_i32() != 0 {
        rt::local!(os, ostringstream);
        ostringstream::ctor(os);
        let _os = rt::guard(os);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_SourceCodeOf_ref(
                op_shl_char_traits_i8_i8_ptr(
                    os as *mut ostream,
                    c"--------- s o u r c e   c o d e ---------\n".as_ptr(),
                ),
                &SourceCodeOf::new(shared, (*v8_flags.p()).max_stack_trace_source_length.to_i32()),
            ),
            c"\n-----------------------------------------\n".as_ptr(),
        );
        {
            rt::temp!(t_1, basic_string<i8>);
            ostringstream::str__const(t_1.p(), os);
            StringStream::Add(
                accumulator,
                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
                    <basic_string<i8>>::__Cr_c_str_const_e0295(t_1.live()),
                ),
            );
        }
    }
}

impl JavaScriptFrame {
    /// Printing support.
    pub unsafe fn Print(
        this: *const Self,
        accumulator: *mut StringStream,
        mode: StackFrame_PrintMode,
        index: i32,
        allow_allocation: StrongAlias<AllowAllocationTag, bool>,
    ) {
        let shared = DirectHandle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_439a9(
            JSFunction::shared(Self::function(this).op_arrow()),
            StackFrame::isolate(this as *const StackFrame),
        );
        if *StrongAlias::<AllowAllocationTag, bool>::to_bool_ref(&raw const allow_allocation) {
            SharedFunctionInfo::EnsureSourcePositionsAvailable(StackFrame::isolate(this as *const StackFrame), shared);
        }
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let receiver: Tagged_Object = CommonFrameWithJSLinkage::receiver(this as *const CommonFrameWithJSLinkage);
        let function: internal_Tagged_c3d49<JSFunction> = Self::function(this);
        StringStream::PrintSecurityTokenIfChanged(
            accumulator,
            StackFrame::isolate(this as *const StackFrame),
            function,
        );
        PrintIndex(accumulator, mode, index);
        Self::PrintFrameKind(this, accumulator);
        if Self::IsConstructor(this) {
            StringStream::Add(
                accumulator,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"new ".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
            );
        }
        StringStream::PrintFunction(accumulator, StackFrame::isolate(this as *const StackFrame), function, receiver);
        StringStream::Add_Tagged_JSFunction(
            accumulator,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c" [%p]".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
            function,
        );
        // Get scope information for nicer output, if possible. If code is nullptr, or
        // doesn't contain scope info, scope_info will return 0 for the number of
        // parameters, stack local variables, context local variables, stack slots,
        // or context slots.
        let scope_info = SharedFunctionInfo::scope_info(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let script_obj = Tagged_Object::new_TaggedImpl_1_usize(
            SharedFunctionInfo::script(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
        );
        if IsScript(script_obj) {
            let script = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Script>(
                script_obj,
                SourceLocation::CurrentIfDebug(),
            );
            StringStream::Add(
                accumulator,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c" [".as_ptr(),
                    __size_: 2,
                    _of: std::marker::PhantomData,
                },
            );
            StringStream::PrintName(accumulator, Script::name(script.op_arrow()));
            if StackFrame::is_interpreted(this as *const StackFrame) {
                let iframe = InterpretedFrame::internal_cast_StackFrame_ptr_fd9ee(this as *const StackFrame);
                let bytecodes = UnoptimizedJSFrame::GetBytecodeArray(iframe as *const UnoptimizedJSFrame);
                let offset: i32 = InterpretedFrame::GetBytecodeOffset(iframe);
                let source_pos = BytecodeArray::SourcePosition(bytecodes.op_arrow(), offset);
                let line = Script::GetLineNumber(script.op_arrow(), source_pos).wrapping_add(1);
                StringStream::Add_i32_void_ptr_i32(
                    accumulator,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c":%d] [bytecode=%p offset=%d]".as_ptr(),
                        __size_: 28,
                        _of: std::marker::PhantomData,
                    },
                    line,
                    bytecodes.base.base.ptr() as *mut rt::c_void,
                    offset,
                );
            } else {
                let function_start_pos =
                    SharedFunctionInfo::StartPosition(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow());
                let line = Script::GetLineNumber(script.op_arrow(), function_start_pos).wrapping_add(1);
                StringStream::Add_i32_void_ptr(
                    accumulator,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c":~%d] [pc=%p]".as_ptr(),
                        __size_: 13,
                        _of: std::marker::PhantomData,
                    },
                    line,
                    StackFrame::maybe_unauthenticated_pc(this as *const StackFrame) as *mut rt::c_void,
                );
            }
        }
        StringStream::Add_Tagged_Object(
            accumulator,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(this=%o".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
            receiver,
        );
        // Print the parameters.
        let parameters_count: u32 = ((**(this as *const *const CommonFrameWithJSLinkage_vtable))
            .ComputeParametersCount)(this as *const CommonFrameWithJSLinkage);
        for i in 0..parameters_count {
            StringStream::Add(
                accumulator,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c",".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            );
            StringStream::Add_Tagged_Object(
                accumulator,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"%o".as_ptr(),
                    __size_: 2,
                    _of: std::marker::PhantomData,
                },
                CommonFrameWithJSLinkage::GetParameter(this as *const CommonFrameWithJSLinkage, i as i32),
            );
        }
        StringStream::Add(
            accumulator,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c")".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        );
        if mode == StackFrame::OVERVIEW {
            StringStream::Add(
                accumulator,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"\n".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            );
            return;
        }
        if Self::is_optimized(this) {
            StringStream::Add(
                accumulator,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c" {\n// optimized frame\n".as_ptr(),
                    __size_: 22,
                    _of: std::marker::PhantomData,
                },
            );
            PrintFunctionSource(accumulator, shared.internal_op_deref_const_6bcd5());
            StringStream::Add(
                accumulator,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"}\n".as_ptr(),
                    __size_: 2,
                    _of: std::marker::PhantomData,
                },
            );
            return;
        }
        StringStream::Add(
            accumulator,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c" {\n".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        );
        // Compute the number of locals and expression stack elements.
        let heap_locals_count = ScopeInfo::ContextLocalCount(scope_info.op_arrow());
        let expressions_count = CommonFrame::ComputeExpressionsCount(this as *const CommonFrame);
        // Try to get hold of the context of this frame.
        let mut context = <internal_Tagged_c3d49<Context>>::new();
        if IsContext(Self::context(this)) {
            context = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Context>(
                Self::context(this),
                SourceLocation::CurrentIfDebug(),
            );
            while Context::IsWithContext(context.op_arrow()) {
                context = Context::previous(context.op_arrow());
            }
        }
        // Print heap-allocated local variables.
        if heap_locals_count > 0 {
            StringStream::Add(
                accumulator,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"  // heap-allocated locals\n".as_ptr(),
                    __size_: 27,
                    _of: std::marker::PhantomData,
                },
            );
        }
        let range_1 = ScopeInfo::IterateLocalNames_Tagged_ScopeInfo(scope_info, no_gc);
        let mut begin_1 = ScopeInfo_LocalNamesRange::<internal_Tagged_c3d49<ScopeInfo>>::internal_begin_const_c7128(
            &raw const range_1,
        );
        let end_1 =
            ScopeInfo_LocalNamesRange::<internal_Tagged_c3d49<ScopeInfo>>::internal_end_const_ca820(&raw const range_1);
        while op_ne::<internal_Tagged_c3d49<ScopeInfo>>(begin_1, end_1) {
            let it =
                ScopeInfo_LocalNamesRange_Iterator_::<internal_Tagged_c3d49<ScopeInfo>>::op_deref(&raw const begin_1);
            StringStream::Add(
                accumulator,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"  var ".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
            );
            StringStream::PrintName(
                accumulator,
                Tagged_Object::new_TaggedImpl_1_usize(
                    ScopeInfo_LocalNamesRange_Iterator_::<internal_Tagged_c3d49<ScopeInfo>>::internal_name_const_4e7b9(
                        it,
                    )
                    .base
                    .base,
                ),
            );
            StringStream::Add(
                accumulator,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c" = ".as_ptr(),
                    __size_: 3,
                    _of: std::marker::PhantomData,
                },
            );
            if !context.base.is_null() {
                let slot_index = (Context::MIN_CONTEXT_SLOTS as i32).wrapping_add(
                    ScopeInfo_LocalNamesRange_Iterator_::<internal_Tagged_c3d49<ScopeInfo>>::internal_index_const_c7829(
                        it,
                    ),
                );
                if slot_index < Context::length(context.op_arrow()) {
                    StringStream::Add_Tagged_Object(
                        accumulator,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"%o".as_ptr(),
                            __size_: 2,
                            _of: std::marker::PhantomData,
                        },
                        Context::get_RelaxedLoadTag(context.op_arrow(), slot_index, kRelaxedLoad),
                    );
                } else {
                    StringStream::Add(
                        accumulator,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"// warning: missing context slot - inconsistent frame?".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                    );
                }
            } else {
                StringStream::Add(
                    accumulator,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"// warning: no context found - inconsistent frame?".as_ptr(),
                        __size_: 50,
                        _of: std::marker::PhantomData,
                    },
                );
            }
            StringStream::Add(
                accumulator,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"\n".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            );
            ScopeInfo_LocalNamesRange_Iterator_::<internal_Tagged_c3d49<ScopeInfo>>::internal_op_inc_9a0ba(
                &raw mut begin_1,
            );
        }
        // Print the expression stack.
        if 0 < expressions_count {
            StringStream::Add(
                accumulator,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"  // expression stack (top to bottom)\n".as_ptr(),
                    __size_: 38,
                    _of: std::marker::PhantomData,
                },
            );
        }
        let mut i = expressions_count.wrapping_sub(1);
        while i >= 0 {
            StringStream::Add_i32_Tagged_Object(
                accumulator,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"  [%02d] : %o\n".as_ptr(),
                    __size_: 14,
                    _of: std::marker::PhantomData,
                },
                i,
                CommonFrame::GetExpression(this as *const CommonFrame, i),
            );
            i = i.wrapping_sub(1);
        }
        PrintFunctionSource(accumulator, shared.internal_op_deref_const_6bcd5());
        StringStream::Add(
            accumulator,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"}\n\n".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        );
    }
}

impl EntryFrame {
    /// Garbage collection support.
    pub unsafe fn Iterate(this: *const Self, v: *mut RootVisitor) {
        StackFrame::IteratePc(
            this as *const StackFrame,
            v,
            StackFrame::constant_pool_address(this as *const StackFrame),
            StackFrame::GcSafeLookupCode(this as *const StackFrame),
        );
    }
}

impl CommonFrame {
    /// Iterate over expression stack including stack handlers, locals,
    /// and parts of the fixed part including context and code fields.
    pub unsafe fn IterateExpressions(this: *const Self, v: *mut RootVisitor) {
        let last_object_offset = StandardFrameConstants::kLastObjectOffset;
        let marker = *Memory::<isize>(
            StackFrame::fp(this as *const StackFrame)
                .wrapping_add(CommonFrameConstants::kContextOrFrameTypeOffset as usize),
        );
        let base = FullObjectSlot::new_usize_ptr(Memory::<usize>(StackFrame::sp(this as *const StackFrame)));
        let limit = FullObjectSlot::new_usize_ptr(
            Memory::<usize>(StackFrame::fp(this as *const StackFrame).wrapping_add(last_object_offset as usize)).add(1),
        );
        rt::check!(StackFrame::IsTypeMarker(marker as usize), V8_Fatal, c"StackFrame::IsTypeMarker(marker)");
        ((**(v as *const *const RootVisitor_vtable)).VisitRootPointers)(
            v,
            root::kStackRoots,
            std::ptr::null::<i8>(),
            rt::same_bytes(base),
            rt::same_bytes(limit),
        );
    }
}

impl JavaScriptFrame {
    /// Garbage collection support.
    pub unsafe fn Iterate(this: *const Self, v: *mut RootVisitor) {
        // The frame contains the actual argument count (intptr) that should not be
        // visited.
        let argc = FullObjectSlot::new_usize_ptr(Memory::<usize>(
            StackFrame::fp(this as *const StackFrame).wrapping_add(StandardFrameConstants::kArgCOffset as usize),
        ));
        let last_object_offset = StandardFrameConstants::kLastObjectOffset;
        let base = FullObjectSlot::new_usize_ptr(Memory::<usize>(StackFrame::sp(this as *const StackFrame)));
        let limit = FullObjectSlot::new_usize_ptr(
            Memory::<usize>(StackFrame::fp(this as *const StackFrame).wrapping_add(last_object_offset as usize)).add(1),
        );
        ((**(v as *const *const RootVisitor_vtable)).VisitRootPointers)(
            v,
            root::kStackRoots,
            std::ptr::null::<i8>(),
            rt::same_bytes(base),
            rt::same_bytes(argc),
        );
        ((**(v as *const *const RootVisitor_vtable)).VisitRootPointers)(
            v,
            root::kStackRoots,
            std::ptr::null::<i8>(),
            rt::same_bytes(argc.base.internal_op_add_u32_const_8235e(1)),
            rt::same_bytes(limit),
        );
        StackFrame::IteratePc(
            this as *const StackFrame,
            v,
            StackFrame::constant_pool_address(this as *const StackFrame),
            StackFrame::GcSafeLookupCode(this as *const StackFrame),
        );
    }
}

impl InternalFrame {
    /// Garbage collection support.
    pub unsafe fn Iterate(this: *const Self, v: *mut RootVisitor) {
        let code = StackFrame::GcSafeLookupCode(this as *const StackFrame);
        StackFrame::IteratePc(
            this as *const StackFrame,
            v,
            StackFrame::constant_pool_address(this as *const StackFrame),
            code,
        );
        // Internal frames typically do not receive any arguments, hence their stack
        // only contains tagged pointers.
        // We are misusing the has_tagged_outgoing_params flag here to tell us whether
        // the full stack frame contains only tagged pointers or only raw values.
        // This is used for the WasmCompileLazy builtin, where we actually pass
        // untagged arguments and also store untagged values on the stack.
        if GcSafeCode::has_tagged_outgoing_params(code.op_arrow()) {
            CommonFrame::IterateExpressions(this as *const CommonFrame, v);
        }
    }
}

// -------------------------------------------------------------------------

/// Predictably converts PC to uint32 by calculating offset of the PC in
/// from the embedded builtins start or from respective MemoryChunk.
pub unsafe fn PcAddressForHashing(isolate: *mut Isolate, address: usize) -> u32 {
    let mut hashable_address: u32 = 0;
    if OffHeapInstructionStream::TryGetAddressForHashing(isolate, address, &raw mut hashable_address) {
        return hashable_address;
    }
    ObjectAddressForHashing(address)
}

impl InnerPointerToCodeCache {
    pub unsafe fn GetCacheEntry(this: *mut Self, inner_pointer: usize) -> *mut InnerPointerToCodeCache_Entry {
        let hash = hash32(PcAddressForHashing((*this).isolate_, inner_pointer));
        let index = hash & (Self::kInnerPointerToCodeCacheSize - 1) as u32;
        let entry = Self::cache(this, index as i32);
        if (*entry).inner_pointer == inner_pointer {
            // Why this DCHECK holds is nontrivial:
            //
            // - the cache is filled lazily on calls to this function.
            // - this function may be called while GC, and in particular
            //   MarkCompactCollector::UpdatePointersAfterEvacuation, is in progress.
            // - the cache is cleared at the end of UpdatePointersAfterEvacuation.
            // - now, why does pointer equality hold even during moving GC?
            // - .. because GcSafeFindCodeForInnerPointer does not follow forwarding
            //   pointers and always returns the old object (which is still valid,
            //   *except* for the map_word).
        } else {
            // Because this code may be interrupted by a profiling signal that
            // also queries the cache, we cannot update inner_pointer before the code
            // has been set. Otherwise, we risk trying to use a cache entry before
            // the code has been computed.
            __Cr_optional_15d95::<internal_Tagged_c3d49<GcSafeCode>>::__Cr_op_assign_T_444_1bbeb(
                &raw mut (*entry).code,
                Heap::GcSafeFindCodeForInnerPointer(Isolate::heap((*this).isolate_), inner_pointer),
            );
            InnerPointerToCodeCache_Entry::ResetSafepoint(entry);
            (*entry).inner_pointer = inner_pointer;
        }
        entry
    }
}

pub unsafe fn BuiltinContinuationModeIsWithCatch(mode: BuiltinContinuationMode) -> bool {
    match mode {
        builtin_continuation_mode::STUB | builtin_continuation_mode::JAVASCRIPT => return false,
        builtin_continuation_mode::JAVASCRIPT_WITH_CATCH | builtin_continuation_mode::JAVASCRIPT_HANDLE_EXCEPTION => {
            return true;
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl UnoptimizedFrameInfo {
    pub unsafe fn ctor(
        this: *mut Self,
        parameters_count_with_receiver: i32,
        translation_height: i32,
        is_topmost: bool,
        pad_arguments: bool,
        frame_info_kind: FrameInfoKind,
    ) {
        let locals_count = translation_height;
        (*this).register_stack_slot_count_ = UnoptimizedFrameConstants::RegisterStackSlotCount(locals_count) as u32;
        let maybe_additional_slots: i32 = if is_topmost || frame_info_kind == frame_info_kind::kConservative {
            UnoptimizedFrameInfo_ctor_kTheAccumulator.wrapping_add(UnoptimizedFrameInfo_ctor_kTopOfStackPadding)
        } else {
            0
        };
        (*this).frame_size_in_bytes_without_fixed_ = (*this)
            .register_stack_slot_count_
            .wrapping_add(maybe_additional_slots as u32)
            .wrapping_mul(kSystemPointerSize as u32);
        // The 'fixed' part of the frame consists of the incoming parameters and
        // the part described by InterpreterFrameConstants. This will include
        // argument padding, when needed.
        let parameter_padding_slots: i32 =
            if pad_arguments { ArgumentPaddingSlots(parameters_count_with_receiver) } else { 0 };
        let fixed_frame_size = UnoptimizedFrameConstants::kFixedFrameSize.wrapping_add(
            parameters_count_with_receiver.wrapping_add(parameter_padding_slots).wrapping_mul(kSystemPointerSize),
        );
        (*this).frame_size_in_bytes_ = (*this).frame_size_in_bytes_without_fixed_.wrapping_add(fixed_frame_size as u32);
    }
}

pub const UnoptimizedFrameInfo_ctor_kTheAccumulator: i32 = 1;

pub const UnoptimizedFrameInfo_ctor_kTopOfStackPadding: i32 = 0;

impl UnoptimizedFrameInfo {
    pub unsafe fn GetStackSizeForAdditionalArguments(parameters_count: i32) -> u32 {
        parameters_count.wrapping_add(ArgumentPaddingSlots(parameters_count)).wrapping_mul(kSystemPointerSize) as u32
    }
}

impl ConstructStubFrameInfo {
    pub unsafe fn ctor(this: *mut Self, translation_height: i32, is_topmost: bool, frame_info_kind: FrameInfoKind) {
        // Note: This is according to the Translation's notion of 'parameters' which
        // differs to that of the SharedFunctionInfo, e.g. by including the receiver.
        let parameters_count = translation_height;
        // If the construct frame appears to be topmost we should ensure that the
        // value of result register is preserved during continuation execution.
        // We do this here by "pushing" the result of the constructor function to
        // the top of the reconstructed stack and popping it in
        // {Builtin::kNotifyDeoptimized}.

        let argument_padding = ArgumentPaddingSlots(parameters_count);
        let adjusted_height: i32 = if is_topmost || frame_info_kind == frame_info_kind::kConservative {
            parameters_count
                .wrapping_add(argument_padding)
                .wrapping_add(ConstructStubFrameInfo_ctor_kTheResult)
                .wrapping_add(ConstructStubFrameInfo_ctor_kTopOfStackPadding)
        } else {
            parameters_count.wrapping_add(argument_padding)
        };
        (*this).frame_size_in_bytes_without_fixed_ = adjusted_height.wrapping_mul(kSystemPointerSize) as u32;
        (*this).frame_size_in_bytes_ =
            (*this).frame_size_in_bytes_without_fixed_.wrapping_add(ConstructFrameConstants::kFixedFrameSize as u32);
    }
}

// If the construct frame appears to be topmost we should ensure that the
// value of result register is preserved during continuation execution.
// We do this here by "pushing" the result of the constructor function to
// the top of the reconstructed stack and popping it in
// {Builtin::kNotifyDeoptimized}.

pub const ConstructStubFrameInfo_ctor_kTopOfStackPadding: i32 = 0;

pub const ConstructStubFrameInfo_ctor_kTheResult: i32 = 1;

impl FastConstructStubFrameInfo {
    pub unsafe fn ctor(this: *mut Self, is_topmost: bool) {
        // If the construct frame appears to be topmost we should ensure that the
        // value of result register is preserved during continuation execution.
        // We do this here by "pushing" the result of the constructor function to
        // the top of the reconstructed stack and popping it in
        // {Builtin::kNotifyDeoptimized}.

        let adjusted_height = ArgumentPaddingSlots(1).wrapping_add(if is_topmost {
            FastConstructStubFrameInfo_ctor_kTheResult.wrapping_add(FastConstructStubFrameInfo_ctor_kTopOfStackPadding)
        } else {
            0
        });
        (*this).frame_size_in_bytes_without_fixed_ = adjusted_height.wrapping_mul(kSystemPointerSize) as u32;
        (*this).frame_size_in_bytes_ = (*this)
            .frame_size_in_bytes_without_fixed_
            .wrapping_add(FastConstructFrameConstants::kFixedFrameSize as u32);
    }
}

// If the construct frame appears to be topmost we should ensure that the
// value of result register is preserved during continuation execution.
// We do this here by "pushing" the result of the constructor function to
// the top of the reconstructed stack and popping it in
// {Builtin::kNotifyDeoptimized}.

pub const FastConstructStubFrameInfo_ctor_kTopOfStackPadding: i32 = 0;

pub const FastConstructStubFrameInfo_ctor_kTheResult: i32 = 1;

impl BuiltinContinuationFrameInfo {
    pub unsafe fn ctor(
        this: *mut Self,
        translation_height: i32,
        continuation_descriptor: *const CallInterfaceDescriptor,
        register_config: *const RegisterConfiguration,
        is_topmost: bool,
        deopt_kind: DeoptimizeKind,
        continuation_mode: BuiltinContinuationMode,
        frame_info_kind: FrameInfoKind,
    ) {
        let is_conservative = frame_info_kind == frame_info_kind::kConservative;
        // Note: This is according to the Translation's notion of 'parameters' which
        // differs to that of the SharedFunctionInfo, e.g. by including the receiver.
        let parameters_count = translation_height;
        (*this).frame_has_result_stack_slot_ = !is_topmost || deopt_kind == deoptimize_kind::kLazy;
        let result_slot_count: i32 = if (*this).frame_has_result_stack_slot_ || is_conservative { 1 } else { 0 };
        let exception_slot_count: i32 =
            if BuiltinContinuationModeIsWithCatch(continuation_mode) || is_conservative { 1 } else { 0 };
        let allocatable_register_count = RegisterConfiguration::num_allocatable_general_registers(register_config);
        let padding_slot_count = BuiltinContinuationFrameConstants::PaddingSlotCount(allocatable_register_count);
        let register_parameter_count = (*continuation_descriptor).GetRegisterParameterCount();
        (*this).translated_stack_parameter_count_ = parameters_count.wrapping_sub(register_parameter_count) as u32;
        (*this).stack_parameter_count_ = (*this)
            .translated_stack_parameter_count_
            .wrapping_add(result_slot_count as u32)
            .wrapping_add(exception_slot_count as u32);
        let stack_param_pad_count = ArgumentPaddingSlots((*this).stack_parameter_count_ as i32);
        // If the builtins frame appears to be topmost we should ensure that the
        // value of result register is preserved during continuation execution.
        // We do this here by "pushing" the result of callback function to the
        // top of the reconstructed stack and popping it in
        // {Builtin::kNotifyDeoptimized}.
        let push_result_count: i32 = if is_topmost || is_conservative {
            BuiltinContinuationFrameInfo_ctor_kTheResult
                .wrapping_add(BuiltinContinuationFrameInfo_ctor_kTopOfStackPadding)
        } else {
            0
        };
        (*this).frame_size_in_bytes_ = (kSystemPointerSize as u32)
            .wrapping_mul(
                (*this)
                    .stack_parameter_count_
                    .wrapping_add(stack_param_pad_count as u32)
                    .wrapping_add(allocatable_register_count as u32)
                    .wrapping_add(padding_slot_count as u32)
                    .wrapping_add(push_result_count as u32),
            )
            .wrapping_add(BuiltinContinuationFrameConstants::kFixedFrameSize as u32);
        (*this).frame_size_in_bytes_above_fp_ = kSystemPointerSize
            .wrapping_mul(allocatable_register_count.wrapping_add(padding_slot_count).wrapping_add(push_result_count))
            .wrapping_add(
                BuiltinContinuationFrameConstants::kFixedFrameSize - CommonFrameConstants::kFixedFrameSizeAboveFp,
            ) as u32;
    }
}

/// If the builtins frame appears to be topmost we should ensure that the
/// value of result register is preserved during continuation execution.
/// We do this here by "pushing" the result of callback function to the
/// top of the reconstructed stack and popping it in
/// {Builtin::kNotifyDeoptimized}.
pub const BuiltinContinuationFrameInfo_ctor_kTopOfStackPadding: i32 = 0;

pub const BuiltinContinuationFrameInfo_ctor_kTheResult: i32 = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackHandlerConstants {
    pub _empty: u8,
}

impl StackHandlerConstants {
    pub const kNextOffset: i32 = 0 * kSystemPointerSize;

    pub const kPaddingOffset: i32 = 1 * kSystemPointerSize;

    pub const kSize: i32 = Self::kPaddingOffset + kSystemPointerSize;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackHandler {
    pub _empty: u8,
}

/// Abstract base class for all stack frames.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackFrame_vtable {
    pub type_: unsafe fn(*const StackFrame) -> StackFrame_Type,
    pub unchecked_code: unsafe fn(*const StackFrame) -> Tagged_HeapObject,
    pub Iterate: unsafe fn(*const StackFrame, *mut RootVisitor),
    pub Print: unsafe fn(*const StackFrame, *mut StringStream, StackFrame_PrintMode, i32, u8),
    pub GetCallerStackPointer: unsafe fn(*const StackFrame) -> usize,
    pub ComputeCallerState: unsafe fn(*const StackFrame, *mut StackFrame_State),
    pub GetCallerState: unsafe fn(*const StackFrame, *mut StackFrame_State) -> StackFrame_Type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackFrame {
    pub vptr: *const rt::Table,
    pub iterator_: *const StackFrameIteratorBase,
    pub isolate_: *mut Isolate,
    pub state_: StackFrame_State,
}
const _: () = assert!((StackFrame::INNER_JSENTRY_FRAME as isize & kHeapObjectTagMask) != kHeapObjectTag as isize);
const _: () = assert!((StackFrame::OUTERMOST_JSENTRY_FRAME as isize & kHeapObjectTagMask) != kHeapObjectTag as isize);

pub static StackFrame_VTABLE: rt::Const<(rt::VTable<StackFrame_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StackFrame_vtable {
        type_: |p0| rt::pure_virtual(),
        unchecked_code: |p0| rt::pure_virtual(),
        Iterate: |p0, p1| rt::pure_virtual(),
        Print: |p0, p1, p2, p3, p4| unsafe { StackFrame::Print(p0, p1, p2, p3, rt::same_bytes(p4)) },
        GetCallerStackPointer: |p0| rt::pure_virtual(),
        ComputeCallerState: |p0, p1| rt::pure_virtual(),
        GetCallerState: StackFrame::GetCallerState,
    },
},));

pub type StackFrame_Type = u32;
impl StackFrame {
    pub const NO_FRAME_TYPE: StackFrame_Type = 0;
    pub const ENTRY: StackFrame_Type = 1;
    pub const CONSTRUCT_ENTRY: StackFrame_Type = 2;
    pub const EXIT: StackFrame_Type = 3;
    pub const INTERPRETED: StackFrame_Type = 4;
    pub const BASELINE: StackFrame_Type = 5;
    pub const MAGLEV: StackFrame_Type = 6;
    pub const TURBOFAN_JS: StackFrame_Type = 7;
    pub const STUB: StackFrame_Type = 8;
    pub const TURBOFAN_STUB_WITH_CONTEXT: StackFrame_Type = 9;
    pub const BUILTIN_CONTINUATION: StackFrame_Type = 10;
    pub const JAVASCRIPT_BUILTIN_CONTINUATION: StackFrame_Type = 11;
    pub const JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH: StackFrame_Type = 12;
    pub const INTERNAL: StackFrame_Type = 13;
    pub const CONSTRUCT: StackFrame_Type = 14;
    pub const FAST_CONSTRUCT: StackFrame_Type = 15;
    pub const BUILTIN: StackFrame_Type = 16;
    pub const BUILTIN_EXIT: StackFrame_Type = 17;
    pub const API_CALLBACK_EXIT: StackFrame_Type = 18;
    pub const API_CONSTRUCT_EXIT: StackFrame_Type = 19;
    pub const API_NAMED_ACCESSOR_EXIT: StackFrame_Type = 20;
    pub const API_INDEXED_ACCESSOR_EXIT: StackFrame_Type = 21;
    pub const NATIVE: StackFrame_Type = 22;
    pub const IRREGEXP: StackFrame_Type = 23;
    pub const WASM: StackFrame_Type = 24;
    pub const WASM_TO_JS: StackFrame_Type = 25;
    pub const JS_TO_WASM: StackFrame_Type = 26;
    pub const WASM_JSPI: StackFrame_Type = 27;
    pub const WASM_DEBUG_BREAK: StackFrame_Type = 28;
    pub const C_WASM_ENTRY: StackFrame_Type = 29;
    pub const WASM_STACK_ENTRY: StackFrame_Type = 30;
    pub const WASM_STACK_EXIT: StackFrame_Type = 31;
    pub const WASM_EXIT: StackFrame_Type = 32;
    pub const WASM_LIFTOFF_SETUP: StackFrame_Type = 33;
    pub const NUMBER_OF_TYPES: StackFrame_Type = 34;
    /// Used by FrameScope to indicate that the stack frame is constructed
    /// manually and the FrameScope does not need to emit code.
    pub const MANUAL: StackFrame_Type = 35;
}

/// Used to mark the outermost JS entry frame.
///
/// The mark is an opaque value that should be pushed onto the stack directly,
/// carefully crafted to not be interpreted as a tagged pointer.
pub type StackFrame_JsFrameMarker = u32;
impl StackFrame {
    pub const INNER_JSENTRY_FRAME: StackFrame_JsFrameMarker = ((0 << kSmiTagSize) | kSmiTag) as u32;
    pub const OUTERMOST_JSENTRY_FRAME: StackFrame_JsFrameMarker = ((1 << kSmiTagSize) | kSmiTag) as u32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackFrame_State {
    pub sp: usize,
    pub fp: usize,
    pub pc_address: *mut usize,
    pub callee_fp: usize,
    pub callee_pc: usize,
    pub constant_pool_address: *mut usize,
    pub is_profiler_entry_frame: bool,
    pub is_stack_exit_frame: bool,
    /// The iteration depth of StackFrameIterator,
    /// see StackFrameIterator::Advance.
    pub iteration_depth: u32,
}

impl StackFrame_State {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            sp: kNullAddress,
            fp: kNullAddress,
            pc_address: std::ptr::null_mut::<usize>(),
            callee_fp: kNullAddress,
            callee_pc: kNullAddress,
            constant_pool_address: std::ptr::null_mut::<usize>(),
            is_profiler_entry_frame: false,
            is_stack_exit_frame: false,
            iteration_depth: 0,
        }
    }
}

impl StackFrame {
    /// Convert a stack frame type to a marker that can be stored on the stack.
    ///
    /// The marker is an opaque value, not intended to be interpreted in any way
    /// except being checked by IsTypeMarker or converted by MarkerToType.
    /// It has the same tagging as Smis, so any marker value that does not pass
    /// IsTypeMarker can instead be interpreted as a tagged pointer.
    ///
    /// Note that the marker is not a Smi: Smis on 64-bit architectures are stored
    /// in the top 32 bits of a 64-bit value, which in turn makes them expensive
    /// (in terms of code/instruction size) to push as immediates onto the stack.
    #[inline]
    pub unsafe fn TypeToMarker(type_: StackFrame_Type) -> i32 {
        (type_ as i32).wrapping_shl(kSmiTagSize as u32) | kSmiTag
    }

    /// Convert a marker back to a stack frame type.
    ///
    /// Unlike the return value of TypeToMarker, this takes an intptr_t, as that is
    /// the type of the value on the stack.
    #[inline]
    pub unsafe fn MarkerToType(marker: isize) -> StackFrame_Type {
        marker.wrapping_shr(kSmiTagSize as u32) as StackFrame_Type
    }

    /// Check if a marker is a stack frame type marker.
    ///
    /// Returns true if the given marker is tagged as a stack frame type marker,
    /// and should be converted back to a stack frame type using MarkerToType.
    #[inline]
    pub unsafe fn IsTypeMarker(function_or_marker: usize) -> bool {
        const { assert!(kSmiTag == 0) };
        const { assert!(usize::MAX >> kSmiTagSize > Self::NUMBER_OF_TYPES as usize) };
        (function_or_marker & kSmiTagMask as usize) == kSmiTag as usize
            && function_or_marker < ((Self::NUMBER_OF_TYPES as i32) << kSmiTagSize) as usize
    }

    /// Type testers.
    #[inline]
    pub unsafe fn is_entry(this: *const Self) -> bool {
        ((**(this as *const *const StackFrame_vtable)).type_)(this) == Self::ENTRY
    }

    #[inline]
    pub unsafe fn is_construct_entry(this: *const Self) -> bool {
        ((**(this as *const *const StackFrame_vtable)).type_)(this) == Self::CONSTRUCT_ENTRY
    }

    #[inline]
    pub unsafe fn is_exit(this: *const Self) -> bool {
        ((**(this as *const *const StackFrame_vtable)).type_)(this) == Self::EXIT
    }

    #[inline]
    pub unsafe fn is_optimized_js(this: *const Self) -> bool {
        const { assert!(Self::TURBOFAN_JS as i32 == Self::MAGLEV as i32 + 1) };
        base_IsInRange_T_T_T_20_3e54d(
            ((**(this as *const *const StackFrame_vtable)).type_)(this),
            Self::MAGLEV,
            Self::TURBOFAN_JS,
        )
    }

    #[inline]
    pub unsafe fn is_unoptimized_js(this: *const Self) -> bool {
        const { assert!(Self::BASELINE as i32 == Self::INTERPRETED as i32 + 1) };
        base_IsInRange_T_T_T_20_3e54d(
            ((**(this as *const *const StackFrame_vtable)).type_)(this),
            Self::INTERPRETED,
            Self::BASELINE,
        )
    }

    #[inline]
    pub unsafe fn is_interpreted(this: *const Self) -> bool {
        ((**(this as *const *const StackFrame_vtable)).type_)(this) == Self::INTERPRETED
    }

    #[inline]
    pub unsafe fn is_baseline(this: *const Self) -> bool {
        ((**(this as *const *const StackFrame_vtable)).type_)(this) == Self::BASELINE
    }

    #[inline]
    pub unsafe fn is_maglev(this: *const Self) -> bool {
        ((**(this as *const *const StackFrame_vtable)).type_)(this) == Self::MAGLEV
    }

    #[inline]
    pub unsafe fn is_turbofan_js(this: *const Self) -> bool {
        ((**(this as *const *const StackFrame_vtable)).type_)(this) == Self::TURBOFAN_JS
    }

    #[inline]
    pub unsafe fn is_wasm(this: *const Self) -> bool {
        ((**(this as *const *const StackFrame_vtable)).type_)(this) == Self::WASM
    }

    #[inline]
    pub unsafe fn is_c_wasm_entry(this: *const Self) -> bool {
        ((**(this as *const *const StackFrame_vtable)).type_)(this) == Self::C_WASM_ENTRY
    }

    #[inline]
    pub unsafe fn is_wasm_debug_break(this: *const Self) -> bool {
        ((**(this as *const *const StackFrame_vtable)).type_)(this) == Self::WASM_DEBUG_BREAK
    }

    #[inline]
    pub unsafe fn is_wasm_to_js(this: *const Self) -> bool {
        ((**(this as *const *const StackFrame_vtable)).type_)(this) == Self::WASM_TO_JS
    }

    #[inline]
    pub unsafe fn is_js_to_wasm(this: *const Self) -> bool {
        ((**(this as *const *const StackFrame_vtable)).type_)(this) == Self::JS_TO_WASM
    }

    #[inline]
    pub unsafe fn is_construct(this: *const Self) -> bool {
        ((**(this as *const *const StackFrame_vtable)).type_)(this) == Self::CONSTRUCT
    }

    #[inline]
    pub unsafe fn is_fast_construct(this: *const Self) -> bool {
        ((**(this as *const *const StackFrame_vtable)).type_)(this) == Self::FAST_CONSTRUCT
    }

    #[inline]
    pub unsafe fn is_builtin_exit(this: *const Self) -> bool {
        ((**(this as *const *const StackFrame_vtable)).type_)(this) == Self::BUILTIN_EXIT
    }

    #[inline]
    pub unsafe fn is_api_named_accessor_exit(this: *const Self) -> bool {
        ((**(this as *const *const StackFrame_vtable)).type_)(this) == Self::API_NAMED_ACCESSOR_EXIT
    }

    #[inline]
    pub unsafe fn is_api_indexed_accessor_exit(this: *const Self) -> bool {
        ((**(this as *const *const StackFrame_vtable)).type_)(this) == Self::API_INDEXED_ACCESSOR_EXIT
    }

    #[inline]
    pub unsafe fn is_api_callback_exit(this: *const Self) -> bool {
        ((**(this as *const *const StackFrame_vtable)).type_)(this) == Self::API_CALLBACK_EXIT
    }

    #[inline]
    pub unsafe fn IsJavaScript(t: StackFrame_Type) -> bool {
        const { assert!(Self::INTERPRETED as i32 + 1 == Self::BASELINE as i32) };
        const { assert!(Self::BASELINE as i32 + 1 == Self::MAGLEV as i32) };
        const { assert!(Self::MAGLEV as i32 + 1 == Self::TURBOFAN_JS as i32) };
        t as i32 >= Self::INTERPRETED as i32 && t as i32 <= Self::TURBOFAN_JS as i32
    }

    #[inline]
    pub unsafe fn is_javascript(this: *const Self) -> bool {
        Self::IsJavaScript(((**(this as *const *const StackFrame_vtable)).type_)(this))
    }

    /// Accessors.
    #[inline]
    pub unsafe fn sp(this: *const Self) -> usize { (*this).state_.sp }

    #[inline]
    pub unsafe fn fp(this: *const Self) -> usize { (*this).state_.fp }

    #[inline]
    pub unsafe fn callee_fp(this: *const Self) -> usize { (*this).state_.callee_fp }

    #[inline]
    pub unsafe fn callee_pc(this: *const Self) -> usize { (*this).state_.callee_pc }

    #[inline]
    pub unsafe fn caller_sp(this: *const Self) -> usize {
        ((**(this as *const *const StackFrame_vtable)).GetCallerStackPointer)(this)
    }

    #[inline]
    pub unsafe fn iteration_depth(this: *const Self) -> u32 { (*this).state_.iteration_depth }

    #[inline]
    pub unsafe fn is_profiler_entry_frame(this: *const Self) -> bool { (*this).state_.is_profiler_entry_frame }

    #[inline]
    pub unsafe fn is_stack_exit_frame(this: *const Self) -> bool { (*this).state_.is_stack_exit_frame }

    /// If the stack pointer is missing, this is a fast C call frame. For such
    /// frames we cannot compute a stack pointer because of the missing ExitFrame.
    #[inline]
    pub unsafe fn InFastCCall(this: *const Self) -> bool { (*this).state_.sp == kNullAddress }

    #[inline]
    pub unsafe fn pc_address(this: *const Self) -> *mut usize { (*this).state_.pc_address }

    #[inline]
    pub unsafe fn constant_pool_address(this: *const Self) -> *mut usize { (*this).state_.constant_pool_address }

    /// Get the id of this stack frame.
    #[inline]
    pub unsafe fn id(this: *const Self) -> StackFrameId { Self::caller_sp(this) as StackFrameId }
}

/// Printing support.
pub type StackFrame_PrintMode = u32;
impl StackFrame {
    pub const OVERVIEW: StackFrame_PrintMode = 0;
    pub const DETAILS: StackFrame_PrintMode = 1;

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameSummary {
    pub bytes: [u64; 6],
}

impl FrameSummary {
    #[inline(always)]
    pub unsafe fn base_(&self) -> *mut FrameSummary_FrameSummaryBase {
        &raw const *self as *mut FrameSummary_FrameSummaryBase
    }

    #[inline(always)]
    pub unsafe fn javascript_summary_(&self) -> *mut FrameSummary_JavaScriptFrameSummary {
        &raw const *self as *mut FrameSummary_JavaScriptFrameSummary
    }

    #[inline(always)]
    pub unsafe fn builtin_summary_(&self) -> *mut FrameSummary_BuiltinFrameSummary {
        &raw const *self as *mut FrameSummary_BuiltinFrameSummary
    }

    #[inline(always)]
    pub unsafe fn wasm_summary_(&self) -> *mut FrameSummary_WasmFrameSummary {
        &raw const *self as *mut FrameSummary_WasmFrameSummary
    }

    #[inline(always)]
    pub unsafe fn wasm_inlined_summary_(&self) -> *mut FrameSummary_WasmInlinedFrameSummary {
        &raw const *self as *mut FrameSummary_WasmInlinedFrameSummary
    }
}

impl rt::Destroy for FrameSummary {
    #[inline(always)]
    unsafe fn destroy(this: *mut FrameSummary) { FrameSummary::dtor(this) }
}

pub type FrameSummary_Kind = u32;
impl FrameSummary {
    pub const JAVASCRIPT: FrameSummary_Kind = 0;
    pub const BUILTIN: FrameSummary_Kind = 1;
    pub const WASM: FrameSummary_Kind = 2;
    pub const WASM_INLINED: FrameSummary_Kind = 3;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameSummary_FrameSummaryBase {
    pub isolate_: *mut Isolate,
    pub kind_: FrameSummary_Kind,
}

impl FrameSummary_FrameSummaryBase {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, kind: FrameSummary_Kind) -> Self {
        Self { isolate_: isolate, kind_: kind }
    }

    #[inline]
    pub unsafe fn isolate(self) -> *mut Isolate { self.isolate_ }

    #[inline]
    pub unsafe fn kind(self) -> FrameSummary_Kind { self.kind_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameSummary_JavaScriptFrameSummary {
    pub base: FrameSummary_FrameSummaryBase,
    pub receiver_: Handle<Object>,
    pub function_: Handle<JSFunction>,
    pub abstract_code_: Handle<AbstractCode>,
    pub code_offset_: i32,
    pub is_constructor_: bool,
}

impl FrameSummary_JavaScriptFrameSummary {
    #[inline]
    pub unsafe fn receiver(this: *const Self) -> Handle<Object> { (*this).receiver_ }

    #[inline]
    pub unsafe fn function(this: *const Self) -> Handle<JSFunction> { (*this).function_ }

    #[inline]
    pub unsafe fn abstract_code(this: *const Self) -> Handle<AbstractCode> { (*this).abstract_code_ }

    #[inline]
    pub unsafe fn code_offset(this: *const Self) -> i32 { (*this).code_offset_ }

    #[inline]
    pub unsafe fn is_constructor(this: *const Self) -> bool { (*this).is_constructor_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameSummary_WasmFrameSummary {
    pub base: FrameSummary_FrameSummaryBase,
    pub instance_data_: Handle<WasmTrustedInstanceData>,
    pub code_: *mut WasmCode,
    pub byte_offset_: i32,
    pub function_index_: i32,
}

impl FrameSummary_WasmFrameSummary {
    #[inline]
    pub unsafe fn code(this: *const Self) -> *mut WasmCode { (*this).code_ }

    /// Returns the wire bytes offset relative to the function entry.
    #[inline]
    pub unsafe fn code_offset(this: *const Self) -> i32 { (*this).byte_offset_ }

    #[inline]
    pub unsafe fn is_constructor(this: *const Self) -> bool { false }

    #[inline]
    pub unsafe fn is_subject_to_debugging(this: *const Self) -> bool { true }

    #[inline]
    pub unsafe fn SourceStatementPosition(this: *const Self) -> i32 { Self::SourcePosition(this) }

    #[inline]
    pub unsafe fn wasm_trusted_instance_data(this: *const Self) -> DirectHandle<WasmTrustedInstanceData> {
        DirectHandle::<WasmTrustedInstanceData>::internal_new_T_674_f08ef((*this).instance_data_)
    }
}

/// Summary of a wasm frame inlined into JavaScript. (Wasm frames inlined into
/// wasm are expressed by a WasmFrameSummary.)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameSummary_WasmInlinedFrameSummary {
    pub base: FrameSummary_FrameSummaryBase,
    pub instance_data_: Handle<WasmTrustedInstanceData>,
    pub function_index_: i32,
    /// relative to function offset.
    pub op_wire_bytes_offset_: i32,
}

impl FrameSummary_WasmInlinedFrameSummary {
    #[inline]
    pub unsafe fn wasm_trusted_instance_data(this: *const Self) -> DirectHandle<WasmTrustedInstanceData> {
        DirectHandle::<WasmTrustedInstanceData>::internal_new_T_674_f08ef((*this).instance_data_)
    }

    #[inline]
    pub unsafe fn code_offset(this: *const Self) -> i32 { (*this).op_wire_bytes_offset_ }

    #[inline]
    pub unsafe fn is_constructor(this: *const Self) -> bool { false }

    #[inline]
    pub unsafe fn is_subject_to_debugging(this: *const Self) -> bool { true }

    #[inline]
    pub unsafe fn SourceStatementPosition(this: *const Self) -> i32 { Self::SourcePosition(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameSummary_BuiltinFrameSummary {
    pub isolate_: *mut Isolate,
    pub kind_: FrameSummary_Kind,
    pub builtin_: Builtin,
}

impl FrameSummary_BuiltinFrameSummary {
    #[inline]
    pub unsafe fn builtin(self) -> Builtin { self.builtin_ }

    #[inline]
    pub unsafe fn code_offset(self) -> i32 { 0 }

    #[inline]
    pub unsafe fn is_constructor(self) -> bool { false }

    #[inline]
    pub unsafe fn is_subject_to_debugging(self) -> bool { false }

    #[inline]
    pub unsafe fn SourcePosition(self) -> i32 { kNoSourcePosition }

    #[inline]
    pub unsafe fn SourceStatementPosition(self) -> i32 { 0 }
}

impl FrameSummary {
    #[inline]
    pub unsafe fn new_JavaScriptFrameSummary(summ: FrameSummary_JavaScriptFrameSummary) -> Self {
        let mut this = Self { bytes: [0; 6] };
        *this.javascript_summary_() = summ;
        this
    }

    #[inline]
    pub unsafe fn new_WasmInlinedFrameSummary(summ: FrameSummary_WasmInlinedFrameSummary) -> Self {
        let mut this = Self { bytes: [0; 6] };
        *this.wasm_inlined_summary_() = summ;
        this
    }

    #[inline]
    pub unsafe fn new(summ: FrameSummary_WasmFrameSummary) -> Self {
        let mut this = Self { bytes: [0; 6] };
        *this.wasm_summary_() = summ;
        this
    }

    #[inline]
    pub unsafe fn new_BuiltinFrameSummary(summ: FrameSummary_BuiltinFrameSummary) -> Self {
        let mut this = Self { bytes: [0; 6] };
        *this.builtin_summary_() = summ;
        this
    }

    #[inline]
    pub unsafe fn AsBuiltin(this: *const Self) -> *const FrameSummary_BuiltinFrameSummary { (*this).builtin_summary_() }

    #[inline]
    pub unsafe fn AsJavaScript(this: *const Self) -> *const FrameSummary_JavaScriptFrameSummary {
        (*this).javascript_summary_()
    }

    #[inline]
    pub unsafe fn AsWasm(this: *const Self) -> *const FrameSummary_WasmFrameSummary { (*this).wasm_summary_() }

    #[inline]
    pub unsafe fn AsWasmInlined(this: *const Self) -> *const FrameSummary_WasmInlinedFrameSummary {
        (*this).wasm_inlined_summary_()
    }

    #[inline]
    pub unsafe fn IsBuiltin(this: *const Self) -> bool { (*(*this).base_()).kind() == Self::BUILTIN }

    #[inline]
    pub unsafe fn IsJavaScript(this: *const Self) -> bool { (*(*this).base_()).kind() == Self::JAVASCRIPT }

    #[inline]
    pub unsafe fn IsWasm(this: *const Self) -> bool { (*(*this).base_()).kind() == Self::WASM }

    #[inline]
    pub unsafe fn IsWasmInlined(this: *const Self) -> bool { (*(*this).base_()).kind() == Self::WASM_INLINED }
}

/// FrameSummaries represents a collection of summarized frames
/// within a standard frame. In unoptimized code, there is only one frame,
/// while in optimized code, multiple frames may exist due to inlining.
/// The functions are ordered bottom-to-top (i.e. summaries.last() is the
/// top-most activation; caller comes before callee).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameSummaries {
    pub frames: SmallVector_FrameSummary_3,
    pub top_frame_is_construct_call: bool,
}

impl rt::Destroy for FrameSummaries {
    #[inline(always)]
    unsafe fn destroy(this: *mut FrameSummaries) { FrameSummaries::dtor(this) }
}

impl FrameSummaries {
    #[inline]
    pub unsafe fn ctor_FrameSummaries_ref(this: *mut Self, p1: *mut Self) {
        SmallVector_FrameSummary_3::ctor_SmallVector_FrameSummary_3_ref(&raw mut (*this).frames, &raw mut (*p1).frames);
        (*this).top_frame_is_construct_call = (*p1).top_frame_is_construct_call;
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        SmallVector_FrameSummary_3::op_assign_SmallVector_FrameSummary_3_ref(
            &raw mut (*this).frames,
            &raw mut (*p1).frames,
        );
        (*this).top_frame_is_construct_call = (*p1).top_frame_is_construct_call;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SmallVector_FrameSummary_3::base_dtor_2cf46(&raw mut (*this).frames); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SmallVector_FrameSummary_3::ctor::<{ base_kInlineSize_c63ae }>(&raw mut (*this).frames);
        (*this).top_frame_is_construct_call = false;
    }

    #[inline]
    pub unsafe fn ctor_FrameSummary(this: *mut Self, summary: *mut FrameSummary) {
        (*this).frames = rt::zeroed!(SmallVector_FrameSummary_3);
        SmallVector_FrameSummary_3::ctor::<{ base_kInlineSize_c63ae }>(&raw mut (*this).frames);
        (*this).top_frame_is_construct_call = false;
        SmallVector_FrameSummary_3::push_back_FrameSummary(&raw mut (*this).frames, &mut rt::scoped(*summary).0);
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> i32 { SmallVector_FrameSummary_3::size(&raw const (*this).frames) as i32 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonFrame {
    pub base: StackFrame,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonFrame_vtable {
    pub type_: unsafe fn(*const CommonFrame) -> StackFrame_Type,
    pub unchecked_code: unsafe fn(*const CommonFrame) -> Tagged_HeapObject,
    pub Iterate: unsafe fn(*const CommonFrame, *mut RootVisitor),
    pub Print: unsafe fn(*const CommonFrame, *mut StringStream, StackFrame_PrintMode, i32, u8),
    pub GetCallerStackPointer: unsafe fn(*const CommonFrame) -> usize,
    pub ComputeCallerState: unsafe fn(*const CommonFrame, *mut StackFrame_State),
    pub GetCallerState: unsafe fn(*const CommonFrame, *mut StackFrame_State) -> StackFrame_Type,
    pub context: unsafe fn(*const CommonFrame) -> Tagged_Object,
    pub position: unsafe fn(*const CommonFrame) -> i32,
    pub Summarize: unsafe fn(*mut FrameSummaries, *const CommonFrame, u8),
    pub GetExpressionAddress: unsafe fn(*const CommonFrame, i32) -> usize,
}

pub static CommonFrame_VTABLE: rt::Const<(rt::VTable<CommonFrame_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonFrame_vtable {
        type_: |p0| rt::pure_virtual(),
        unchecked_code: |p0| rt::pure_virtual(),
        Iterate: |p0, p1| rt::pure_virtual(),
        Print: |p0, p1, p2, p3, p4| unsafe {
            StackFrame::Print(p0 as *const StackFrame, p1, p2, p3, rt::same_bytes(p4))
        },
        GetCallerStackPointer: CommonFrame::GetCallerStackPointer,
        ComputeCallerState: CommonFrame::ComputeCallerState,
        GetCallerState: |p0, p1| unsafe { StackFrame::GetCallerState(p0 as *const StackFrame, p1) },
        context: CommonFrame::context,
        position: CommonFrame::position,
        Summarize: |p0, p1, p2| unsafe { CommonFrame::Summarize(p0, p1, rt::same_bytes(p2)) },
        GetExpressionAddress: CommonFrame::GetExpressionAddress,
    },
},));

impl CommonFrame {
    #[inline]
    pub unsafe fn cast(frame: *mut StackFrame) -> *mut Self {
        // It is always safe to cast to common.
        frame as *mut Self
    }
}

/// This frame is used for TF-optimized code without JS linkage, but
/// contains the context instead of a type marker.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbofanStubWithContextFrame {
    pub base: CommonFrame,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbofanStubWithContextFrame_vtable {
    pub type_: unsafe fn(*const TurbofanStubWithContextFrame) -> StackFrame_Type,
    pub unchecked_code: unsafe fn(*const TurbofanStubWithContextFrame) -> Tagged_HeapObject,
    pub Iterate: unsafe fn(*const TurbofanStubWithContextFrame, *mut RootVisitor),
    pub Print: unsafe fn(*const TurbofanStubWithContextFrame, *mut StringStream, StackFrame_PrintMode, i32, u8),
    pub GetCallerStackPointer: unsafe fn(*const TurbofanStubWithContextFrame) -> usize,
    pub ComputeCallerState: unsafe fn(*const TurbofanStubWithContextFrame, *mut StackFrame_State),
    pub GetCallerState: unsafe fn(*const TurbofanStubWithContextFrame, *mut StackFrame_State) -> StackFrame_Type,
    pub context: unsafe fn(*const TurbofanStubWithContextFrame) -> Tagged_Object,
    pub position: unsafe fn(*const TurbofanStubWithContextFrame) -> i32,
    pub Summarize: unsafe fn(*mut FrameSummaries, *const TurbofanStubWithContextFrame, u8),
    pub GetExpressionAddress: unsafe fn(*const TurbofanStubWithContextFrame, i32) -> usize,
}

pub static TurbofanStubWithContextFrame_VTABLE: rt::Const<(rt::VTable<TurbofanStubWithContextFrame_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TurbofanStubWithContextFrame_vtable {
            type_: TurbofanStubWithContextFrame::type_,
            unchecked_code: TurbofanStubWithContextFrame::unchecked_code,
            Iterate: TurbofanStubWithContextFrame::Iterate,
            Print: |p0, p1, p2, p3, p4| unsafe {
                StackFrame::Print(p0 as *const StackFrame, p1, p2, p3, rt::same_bytes(p4))
            },
            GetCallerStackPointer: |p0| unsafe { CommonFrame::GetCallerStackPointer(p0 as *const CommonFrame) },
            ComputeCallerState: |p0, p1| unsafe { CommonFrame::ComputeCallerState(p0 as *const CommonFrame, p1) },
            GetCallerState: |p0, p1| unsafe { StackFrame::GetCallerState(p0 as *const StackFrame, p1) },
            context: |p0| unsafe { CommonFrame::context(p0 as *const CommonFrame) },
            position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
            Summarize: |p0, p1, p2| unsafe { CommonFrame::Summarize(p0, p1 as *const CommonFrame, rt::same_bytes(p2)) },
            GetExpressionAddress: |p0, p1| unsafe { CommonFrame::GetExpressionAddress(p0 as *const CommonFrame, p1) },
        },
    },));

impl TurbofanStubWithContextFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrame_Type { StackFrame::TURBOFAN_STUB_WITH_CONTEXT }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedFrame {
    pub base: CommonFrame,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedFrame_vtable {
    pub type_: unsafe fn(*const TypedFrame) -> StackFrame_Type,
    pub unchecked_code: unsafe fn(*const TypedFrame) -> Tagged_HeapObject,
    pub Iterate: unsafe fn(*const TypedFrame, *mut RootVisitor),
    pub Print: unsafe fn(*const TypedFrame, *mut StringStream, StackFrame_PrintMode, i32, u8),
    pub GetCallerStackPointer: unsafe fn(*const TypedFrame) -> usize,
    pub ComputeCallerState: unsafe fn(*const TypedFrame, *mut StackFrame_State),
    pub GetCallerState: unsafe fn(*const TypedFrame, *mut StackFrame_State) -> StackFrame_Type,
    pub context: unsafe fn(*const TypedFrame) -> Tagged_Object,
    pub position: unsafe fn(*const TypedFrame) -> i32,
    pub Summarize: unsafe fn(*mut FrameSummaries, *const TypedFrame, u8),
    pub GetExpressionAddress: unsafe fn(*const TypedFrame, i32) -> usize,
}

pub static TypedFrame_VTABLE: rt::Const<(rt::VTable<TypedFrame_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypedFrame_vtable {
        type_: |p0| rt::pure_virtual(),
        unchecked_code: TypedFrame::unchecked_code,
        Iterate: TypedFrame::Iterate,
        Print: |p0, p1, p2, p3, p4| unsafe {
            StackFrame::Print(p0 as *const StackFrame, p1, p2, p3, rt::same_bytes(p4))
        },
        GetCallerStackPointer: |p0| unsafe { CommonFrame::GetCallerStackPointer(p0 as *const CommonFrame) },
        ComputeCallerState: TypedFrame::ComputeCallerState,
        GetCallerState: |p0, p1| unsafe { StackFrame::GetCallerState(p0 as *const StackFrame, p1) },
        context: |p0| unsafe { CommonFrame::context(p0 as *const CommonFrame) },
        position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
        Summarize: |p0, p1, p2| unsafe { CommonFrame::Summarize(p0, p1 as *const CommonFrame, rt::same_bytes(p2)) },
        GetExpressionAddress: |p0, p1| unsafe { CommonFrame::GetExpressionAddress(p0 as *const CommonFrame, p1) },
    },
},));

impl TypedFrame {
    #[inline]
    pub unsafe fn unchecked_code(this: *const Self) -> Tagged_HeapObject { Tagged_HeapObject::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonFrameWithJSLinkage {
    pub base: CommonFrame,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonFrameWithJSLinkage_vtable {
    pub type_: unsafe fn(*const CommonFrameWithJSLinkage) -> StackFrame_Type,
    pub unchecked_code: unsafe fn(*const CommonFrameWithJSLinkage) -> Tagged_HeapObject,
    pub Iterate: unsafe fn(*const CommonFrameWithJSLinkage, *mut RootVisitor),
    pub Print: unsafe fn(*const CommonFrameWithJSLinkage, *mut StringStream, StackFrame_PrintMode, i32, u8),
    pub GetCallerStackPointer: unsafe fn(*const CommonFrameWithJSLinkage) -> usize,
    pub ComputeCallerState: unsafe fn(*const CommonFrameWithJSLinkage, *mut StackFrame_State),
    pub GetCallerState: unsafe fn(*const CommonFrameWithJSLinkage, *mut StackFrame_State) -> StackFrame_Type,
    pub context: unsafe fn(*const CommonFrameWithJSLinkage) -> Tagged_Object,
    pub position: unsafe fn(*const CommonFrameWithJSLinkage) -> i32,
    pub Summarize: unsafe fn(*mut FrameSummaries, *const CommonFrameWithJSLinkage, u8),
    pub GetExpressionAddress: unsafe fn(*const CommonFrameWithJSLinkage, i32) -> usize,
    pub function: unsafe fn(*const CommonFrameWithJSLinkage) -> internal_Tagged_c3d49<JSFunction>,
    pub receiver: unsafe fn(*const CommonFrameWithJSLinkage) -> Tagged_Object,
    pub GetParameter: unsafe fn(*const CommonFrameWithJSLinkage, i32) -> Tagged_Object,
    pub ComputeParametersCount: unsafe fn(*const CommonFrameWithJSLinkage) -> u32,
    pub GetActualArgumentCount: unsafe fn(*const CommonFrameWithJSLinkage) -> u32,
    pub LookupExceptionHandlerInTable:
        unsafe fn(*mut CommonFrameWithJSLinkage, *mut i32, *mut HandlerTable_CatchPrediction) -> i32,
    pub IsConstructor: unsafe fn(*const CommonFrameWithJSLinkage) -> bool,
}

pub static CommonFrameWithJSLinkage_VTABLE: rt::Const<(rt::VTable<CommonFrameWithJSLinkage_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CommonFrameWithJSLinkage_vtable {
            type_: |p0| rt::pure_virtual(),
            unchecked_code: CommonFrameWithJSLinkage::unchecked_code,
            Iterate: |p0, p1| rt::pure_virtual(),
            Print: |p0, p1, p2, p3, p4| unsafe {
                StackFrame::Print(p0 as *const StackFrame, p1, p2, p3, rt::same_bytes(p4))
            },
            GetCallerStackPointer: |p0| unsafe { CommonFrame::GetCallerStackPointer(p0 as *const CommonFrame) },
            ComputeCallerState: |p0, p1| unsafe { CommonFrame::ComputeCallerState(p0 as *const CommonFrame, p1) },
            GetCallerState: |p0, p1| unsafe { StackFrame::GetCallerState(p0 as *const StackFrame, p1) },
            context: |p0| unsafe { CommonFrame::context(p0 as *const CommonFrame) },
            position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
            Summarize: |p0, p1, p2| unsafe { CommonFrameWithJSLinkage::Summarize(p0, p1, rt::same_bytes(p2)) },
            GetExpressionAddress: |p0, p1| unsafe { CommonFrame::GetExpressionAddress(p0 as *const CommonFrame, p1) },
            function: |p0| rt::pure_virtual(),
            receiver: CommonFrameWithJSLinkage::receiver,
            GetParameter: CommonFrameWithJSLinkage::GetParameter,
            ComputeParametersCount: CommonFrameWithJSLinkage::ComputeParametersCount,
            GetActualArgumentCount: CommonFrameWithJSLinkage::GetActualArgumentCount,
            LookupExceptionHandlerInTable: CommonFrameWithJSLinkage::LookupExceptionHandlerInTable,
            IsConstructor: CommonFrameWithJSLinkage::IsConstructor,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedFrameWithJSLinkage {
    pub base: CommonFrameWithJSLinkage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedFrameWithJSLinkage_vtable {
    pub type_: unsafe fn(*const TypedFrameWithJSLinkage) -> StackFrame_Type,
    pub unchecked_code: unsafe fn(*const TypedFrameWithJSLinkage) -> Tagged_HeapObject,
    pub Iterate: unsafe fn(*const TypedFrameWithJSLinkage, *mut RootVisitor),
    pub Print: unsafe fn(*const TypedFrameWithJSLinkage, *mut StringStream, StackFrame_PrintMode, i32, u8),
    pub GetCallerStackPointer: unsafe fn(*const TypedFrameWithJSLinkage) -> usize,
    pub ComputeCallerState: unsafe fn(*const TypedFrameWithJSLinkage, *mut StackFrame_State),
    pub GetCallerState: unsafe fn(*const TypedFrameWithJSLinkage, *mut StackFrame_State) -> StackFrame_Type,
    pub context: unsafe fn(*const TypedFrameWithJSLinkage) -> Tagged_Object,
    pub position: unsafe fn(*const TypedFrameWithJSLinkage) -> i32,
    pub Summarize: unsafe fn(*mut FrameSummaries, *const TypedFrameWithJSLinkage, u8),
    pub GetExpressionAddress: unsafe fn(*const TypedFrameWithJSLinkage, i32) -> usize,
    pub function: unsafe fn(*const TypedFrameWithJSLinkage) -> internal_Tagged_c3d49<JSFunction>,
    pub receiver: unsafe fn(*const TypedFrameWithJSLinkage) -> Tagged_Object,
    pub GetParameter: unsafe fn(*const TypedFrameWithJSLinkage, i32) -> Tagged_Object,
    pub ComputeParametersCount: unsafe fn(*const TypedFrameWithJSLinkage) -> u32,
    pub GetActualArgumentCount: unsafe fn(*const TypedFrameWithJSLinkage) -> u32,
    pub LookupExceptionHandlerInTable:
        unsafe fn(*mut TypedFrameWithJSLinkage, *mut i32, *mut HandlerTable_CatchPrediction) -> i32,
    pub IsConstructor: unsafe fn(*const TypedFrameWithJSLinkage) -> bool,
}

pub static TypedFrameWithJSLinkage_VTABLE: rt::Const<(rt::VTable<TypedFrameWithJSLinkage_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedFrameWithJSLinkage_vtable {
            type_: |p0| rt::pure_virtual(),
            unchecked_code: |p0| unsafe {
                CommonFrameWithJSLinkage::unchecked_code(p0 as *const CommonFrameWithJSLinkage)
            },
            Iterate: TypedFrameWithJSLinkage::Iterate,
            Print: |p0, p1, p2, p3, p4| unsafe {
                StackFrame::Print(p0 as *const StackFrame, p1, p2, p3, rt::same_bytes(p4))
            },
            GetCallerStackPointer: |p0| unsafe { CommonFrame::GetCallerStackPointer(p0 as *const CommonFrame) },
            ComputeCallerState: |p0, p1| unsafe { CommonFrame::ComputeCallerState(p0 as *const CommonFrame, p1) },
            GetCallerState: |p0, p1| unsafe { StackFrame::GetCallerState(p0 as *const StackFrame, p1) },
            context: |p0| unsafe { CommonFrame::context(p0 as *const CommonFrame) },
            position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
            Summarize: |p0, p1, p2| unsafe {
                CommonFrameWithJSLinkage::Summarize(p0, p1 as *const CommonFrameWithJSLinkage, rt::same_bytes(p2))
            },
            GetExpressionAddress: |p0, p1| unsafe { CommonFrame::GetExpressionAddress(p0 as *const CommonFrame, p1) },
            function: |p0| rt::pure_virtual(),
            receiver: |p0| unsafe { CommonFrameWithJSLinkage::receiver(p0 as *const CommonFrameWithJSLinkage) },
            GetParameter: |p0, p1| unsafe {
                CommonFrameWithJSLinkage::GetParameter(p0 as *const CommonFrameWithJSLinkage, p1)
            },
            ComputeParametersCount: |p0| unsafe {
                CommonFrameWithJSLinkage::ComputeParametersCount(p0 as *const CommonFrameWithJSLinkage)
            },
            GetActualArgumentCount: |p0| unsafe {
                CommonFrameWithJSLinkage::GetActualArgumentCount(p0 as *const CommonFrameWithJSLinkage)
            },
            LookupExceptionHandlerInTable: |p0, p1, p2| unsafe {
                CommonFrameWithJSLinkage::LookupExceptionHandlerInTable(p0 as *mut CommonFrameWithJSLinkage, p1, p2)
            },
            IsConstructor: |p0| unsafe {
                CommonFrameWithJSLinkage::IsConstructor(p0 as *const CommonFrameWithJSLinkage)
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JavaScriptFrame {
    pub base: CommonFrameWithJSLinkage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JavaScriptFrame_vtable {
    pub type_: unsafe fn(*const JavaScriptFrame) -> StackFrame_Type,
    pub unchecked_code: unsafe fn(*const JavaScriptFrame) -> Tagged_HeapObject,
    pub Iterate: unsafe fn(*const JavaScriptFrame, *mut RootVisitor),
    pub Print: unsafe fn(*const JavaScriptFrame, *mut StringStream, StackFrame_PrintMode, i32, u8),
    pub GetCallerStackPointer: unsafe fn(*const JavaScriptFrame) -> usize,
    pub ComputeCallerState: unsafe fn(*const JavaScriptFrame, *mut StackFrame_State),
    pub GetCallerState: unsafe fn(*const JavaScriptFrame, *mut StackFrame_State) -> StackFrame_Type,
    pub context: unsafe fn(*const JavaScriptFrame) -> Tagged_Object,
    pub position: unsafe fn(*const JavaScriptFrame) -> i32,
    pub Summarize: unsafe fn(*mut FrameSummaries, *const JavaScriptFrame, u8),
    pub GetExpressionAddress: unsafe fn(*const JavaScriptFrame, i32) -> usize,
    pub function: unsafe fn(*const JavaScriptFrame) -> internal_Tagged_c3d49<JSFunction>,
    pub receiver: unsafe fn(*const JavaScriptFrame) -> Tagged_Object,
    pub GetParameter: unsafe fn(*const JavaScriptFrame, i32) -> Tagged_Object,
    pub ComputeParametersCount: unsafe fn(*const JavaScriptFrame) -> u32,
    pub GetActualArgumentCount: unsafe fn(*const JavaScriptFrame) -> u32,
    pub LookupExceptionHandlerInTable:
        unsafe fn(*mut JavaScriptFrame, *mut i32, *mut HandlerTable_CatchPrediction) -> i32,
    pub IsConstructor: unsafe fn(*const JavaScriptFrame) -> bool,
    pub GetFunctions: unsafe fn(*const JavaScriptFrame, *mut vector_Tagged_SharedFunctionInfo),
    pub PrintFrameKind: unsafe fn(*const JavaScriptFrame, *mut StringStream),
}

pub static JavaScriptFrame_VTABLE: rt::Const<(rt::VTable<JavaScriptFrame_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JavaScriptFrame_vtable {
        type_: |p0| rt::pure_virtual(),
        unchecked_code: |p0| unsafe { CommonFrameWithJSLinkage::unchecked_code(p0 as *const CommonFrameWithJSLinkage) },
        Iterate: JavaScriptFrame::Iterate,
        Print: |p0, p1, p2, p3, p4| unsafe { JavaScriptFrame::Print(p0, p1, p2, p3, rt::same_bytes(p4)) },
        GetCallerStackPointer: JavaScriptFrame::GetCallerStackPointer,
        ComputeCallerState: |p0, p1| unsafe { CommonFrame::ComputeCallerState(p0 as *const CommonFrame, p1) },
        GetCallerState: |p0, p1| unsafe { StackFrame::GetCallerState(p0 as *const StackFrame, p1) },
        context: JavaScriptFrame::context,
        position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
        Summarize: |p0, p1, p2| unsafe {
            CommonFrameWithJSLinkage::Summarize(p0, p1 as *const CommonFrameWithJSLinkage, rt::same_bytes(p2))
        },
        GetExpressionAddress: |p0, p1| unsafe { CommonFrame::GetExpressionAddress(p0 as *const CommonFrame, p1) },
        function: JavaScriptFrame::function,
        receiver: |p0| unsafe { CommonFrameWithJSLinkage::receiver(p0 as *const CommonFrameWithJSLinkage) },
        GetParameter: |p0, p1| unsafe {
            CommonFrameWithJSLinkage::GetParameter(p0 as *const CommonFrameWithJSLinkage, p1)
        },
        ComputeParametersCount: |p0| unsafe {
            CommonFrameWithJSLinkage::ComputeParametersCount(p0 as *const CommonFrameWithJSLinkage)
        },
        GetActualArgumentCount: JavaScriptFrame::GetActualArgumentCount,
        LookupExceptionHandlerInTable: |p0, p1, p2| unsafe {
            CommonFrameWithJSLinkage::LookupExceptionHandlerInTable(p0 as *mut CommonFrameWithJSLinkage, p1, p2)
        },
        IsConstructor: JavaScriptFrame::IsConstructor,
        GetFunctions: JavaScriptFrame::GetFunctions_vector_Tagged_SharedFunctionInfo_ptr,
        PrintFrameKind: JavaScriptFrame::PrintFrameKind,
    },
},));

impl JavaScriptFrame {
    #[inline]
    pub unsafe fn is_unoptimized(this: *const Self) -> bool { StackFrame::is_unoptimized_js(this as *const StackFrame) }

    #[inline]
    pub unsafe fn is_optimized(this: *const Self) -> bool { StackFrame::is_optimized_js(this as *const StackFrame) }

    #[inline]
    pub unsafe fn is_turbofan(this: *const Self) -> bool { StackFrame::is_turbofan_js(this as *const StackFrame) }

    #[inline]
    pub unsafe fn cast(frame: *mut StackFrame) -> *mut Self { frame as *mut Self }

    #[inline]
    pub unsafe fn PrintFrameKind(this: *const Self, accumulator: *mut StringStream) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeFrame {
    pub base: TypedFrame,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeFrame_vtable {
    pub type_: unsafe fn(*const NativeFrame) -> StackFrame_Type,
    pub unchecked_code: unsafe fn(*const NativeFrame) -> Tagged_HeapObject,
    pub Iterate: unsafe fn(*const NativeFrame, *mut RootVisitor),
    pub Print: unsafe fn(*const NativeFrame, *mut StringStream, StackFrame_PrintMode, i32, u8),
    pub GetCallerStackPointer: unsafe fn(*const NativeFrame) -> usize,
    pub ComputeCallerState: unsafe fn(*const NativeFrame, *mut StackFrame_State),
    pub GetCallerState: unsafe fn(*const NativeFrame, *mut StackFrame_State) -> StackFrame_Type,
    pub context: unsafe fn(*const NativeFrame) -> Tagged_Object,
    pub position: unsafe fn(*const NativeFrame) -> i32,
    pub Summarize: unsafe fn(*mut FrameSummaries, *const NativeFrame, u8),
    pub GetExpressionAddress: unsafe fn(*const NativeFrame, i32) -> usize,
}

pub static NativeFrame_VTABLE: rt::Const<(rt::VTable<NativeFrame_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NativeFrame_vtable {
        type_: NativeFrame::type_,
        unchecked_code: |p0| unsafe { TypedFrame::unchecked_code(p0 as *const TypedFrame) },
        Iterate: NativeFrame::Iterate,
        Print: |p0, p1, p2, p3, p4| unsafe {
            StackFrame::Print(p0 as *const StackFrame, p1, p2, p3, rt::same_bytes(p4))
        },
        GetCallerStackPointer: |p0| unsafe { CommonFrame::GetCallerStackPointer(p0 as *const CommonFrame) },
        ComputeCallerState: NativeFrame::ComputeCallerState,
        GetCallerState: |p0, p1| unsafe { StackFrame::GetCallerState(p0 as *const StackFrame, p1) },
        context: |p0| unsafe { CommonFrame::context(p0 as *const CommonFrame) },
        position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
        Summarize: |p0, p1, p2| unsafe { CommonFrame::Summarize(p0, p1 as *const CommonFrame, rt::same_bytes(p2)) },
        GetExpressionAddress: |p0, p1| unsafe { CommonFrame::GetExpressionAddress(p0 as *const CommonFrame, p1) },
    },
},));

impl NativeFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrame_Type { StackFrame::NATIVE }

    /// Garbage collection support.
    #[inline]
    pub unsafe fn Iterate(this: *const Self, v: *mut RootVisitor) {}
}

/// Entry frames are used to enter JavaScript execution from C.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EntryFrame {
    pub base: TypedFrame,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EntryFrame_vtable {
    pub type_: unsafe fn(*const EntryFrame) -> StackFrame_Type,
    pub unchecked_code: unsafe fn(*const EntryFrame) -> Tagged_HeapObject,
    pub Iterate: unsafe fn(*const EntryFrame, *mut RootVisitor),
    pub Print: unsafe fn(*const EntryFrame, *mut StringStream, StackFrame_PrintMode, i32, u8),
    pub GetCallerStackPointer: unsafe fn(*const EntryFrame) -> usize,
    pub ComputeCallerState: unsafe fn(*const EntryFrame, *mut StackFrame_State),
    pub GetCallerState: unsafe fn(*const EntryFrame, *mut StackFrame_State) -> StackFrame_Type,
    pub context: unsafe fn(*const EntryFrame) -> Tagged_Object,
    pub position: unsafe fn(*const EntryFrame) -> i32,
    pub Summarize: unsafe fn(*mut FrameSummaries, *const EntryFrame, u8),
    pub GetExpressionAddress: unsafe fn(*const EntryFrame, i32) -> usize,
}

pub static EntryFrame_VTABLE: rt::Const<(rt::VTable<EntryFrame_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EntryFrame_vtable {
        type_: EntryFrame::type_,
        unchecked_code: EntryFrame::unchecked_code,
        Iterate: EntryFrame::Iterate,
        Print: |p0, p1, p2, p3, p4| unsafe {
            StackFrame::Print(p0 as *const StackFrame, p1, p2, p3, rt::same_bytes(p4))
        },
        GetCallerStackPointer: EntryFrame::GetCallerStackPointer,
        ComputeCallerState: EntryFrame::ComputeCallerState,
        GetCallerState: EntryFrame::GetCallerState,
        context: |p0| unsafe { CommonFrame::context(p0 as *const CommonFrame) },
        position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
        Summarize: |p0, p1, p2| unsafe { CommonFrame::Summarize(p0, p1 as *const CommonFrame, rt::same_bytes(p2)) },
        GetExpressionAddress: |p0, p1| unsafe { CommonFrame::GetExpressionAddress(p0 as *const CommonFrame, p1) },
    },
},));

impl EntryFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrame_Type { StackFrame::ENTRY }

    /// The caller stack pointer for entry frames is always zero. The
    /// real information about the caller frame is available through the
    /// link to the top exit frame.
    #[inline]
    pub unsafe fn GetCallerStackPointer(this: *const Self) -> usize { 0 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructEntryFrame {
    pub base: EntryFrame,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructEntryFrame_vtable {
    pub type_: unsafe fn(*const ConstructEntryFrame) -> StackFrame_Type,
    pub unchecked_code: unsafe fn(*const ConstructEntryFrame) -> Tagged_HeapObject,
    pub Iterate: unsafe fn(*const ConstructEntryFrame, *mut RootVisitor),
    pub Print: unsafe fn(*const ConstructEntryFrame, *mut StringStream, StackFrame_PrintMode, i32, u8),
    pub GetCallerStackPointer: unsafe fn(*const ConstructEntryFrame) -> usize,
    pub ComputeCallerState: unsafe fn(*const ConstructEntryFrame, *mut StackFrame_State),
    pub GetCallerState: unsafe fn(*const ConstructEntryFrame, *mut StackFrame_State) -> StackFrame_Type,
    pub context: unsafe fn(*const ConstructEntryFrame) -> Tagged_Object,
    pub position: unsafe fn(*const ConstructEntryFrame) -> i32,
    pub Summarize: unsafe fn(*mut FrameSummaries, *const ConstructEntryFrame, u8),
    pub GetExpressionAddress: unsafe fn(*const ConstructEntryFrame, i32) -> usize,
}

pub static ConstructEntryFrame_VTABLE: rt::Const<(rt::VTable<ConstructEntryFrame_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConstructEntryFrame_vtable {
            type_: ConstructEntryFrame::type_,
            unchecked_code: ConstructEntryFrame::unchecked_code,
            Iterate: |p0, p1| unsafe { EntryFrame::Iterate(p0 as *const EntryFrame, p1) },
            Print: |p0, p1, p2, p3, p4| unsafe {
                StackFrame::Print(p0 as *const StackFrame, p1, p2, p3, rt::same_bytes(p4))
            },
            GetCallerStackPointer: |p0| unsafe { EntryFrame::GetCallerStackPointer(p0 as *const EntryFrame) },
            ComputeCallerState: |p0, p1| unsafe { EntryFrame::ComputeCallerState(p0 as *const EntryFrame, p1) },
            GetCallerState: |p0, p1| unsafe { EntryFrame::GetCallerState(p0 as *const EntryFrame, p1) },
            context: |p0| unsafe { CommonFrame::context(p0 as *const CommonFrame) },
            position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
            Summarize: |p0, p1, p2| unsafe { CommonFrame::Summarize(p0, p1 as *const CommonFrame, rt::same_bytes(p2)) },
            GetExpressionAddress: |p0, p1| unsafe { CommonFrame::GetExpressionAddress(p0 as *const CommonFrame, p1) },
        },
    },));

impl ConstructEntryFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrame_Type { StackFrame::CONSTRUCT_ENTRY }
}

/// Exit frames are used to exit JavaScript execution and go to C, or to switch
/// out of the current stack for wasm stack-switching.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExitFrame {
    pub base: TypedFrame,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExitFrame_vtable {
    pub type_: unsafe fn(*const ExitFrame) -> StackFrame_Type,
    pub unchecked_code: unsafe fn(*const ExitFrame) -> Tagged_HeapObject,
    pub Iterate: unsafe fn(*const ExitFrame, *mut RootVisitor),
    pub Print: unsafe fn(*const ExitFrame, *mut StringStream, StackFrame_PrintMode, i32, u8),
    pub GetCallerStackPointer: unsafe fn(*const ExitFrame) -> usize,
    pub ComputeCallerState: unsafe fn(*const ExitFrame, *mut StackFrame_State),
    pub GetCallerState: unsafe fn(*const ExitFrame, *mut StackFrame_State) -> StackFrame_Type,
    pub context: unsafe fn(*const ExitFrame) -> Tagged_Object,
    pub position: unsafe fn(*const ExitFrame) -> i32,
    pub Summarize: unsafe fn(*mut FrameSummaries, *const ExitFrame, u8),
    pub GetExpressionAddress: unsafe fn(*const ExitFrame, i32) -> usize,
}

pub static ExitFrame_VTABLE: rt::Const<(rt::VTable<ExitFrame_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ExitFrame_vtable {
        type_: ExitFrame::type_,
        unchecked_code: |p0| unsafe { TypedFrame::unchecked_code(p0 as *const TypedFrame) },
        Iterate: ExitFrame::Iterate,
        Print: |p0, p1, p2, p3, p4| unsafe {
            StackFrame::Print(p0 as *const StackFrame, p1, p2, p3, rt::same_bytes(p4))
        },
        GetCallerStackPointer: |p0| unsafe { CommonFrame::GetCallerStackPointer(p0 as *const CommonFrame) },
        ComputeCallerState: ExitFrame::ComputeCallerState,
        GetCallerState: |p0, p1| unsafe { StackFrame::GetCallerState(p0 as *const StackFrame, p1) },
        context: |p0| unsafe { CommonFrame::context(p0 as *const CommonFrame) },
        position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
        Summarize: |p0, p1, p2| unsafe { CommonFrame::Summarize(p0, p1 as *const CommonFrame, rt::same_bytes(p2)) },
        GetExpressionAddress: |p0, p1| unsafe { CommonFrame::GetExpressionAddress(p0 as *const CommonFrame, p1) },
    },
},));

impl ExitFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrame_Type { StackFrame::EXIT }
}

/// Builtin exit frames are a special case of exit frames, which are used
/// whenever C++ builtins (e.g., Math.acos) are called. Their main purpose is
/// to allow such builtins to appear in stack traces.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinExitFrame {
    pub base: ExitFrame,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinExitFrame_vtable {
    pub type_: unsafe fn(*const BuiltinExitFrame) -> StackFrame_Type,
    pub unchecked_code: unsafe fn(*const BuiltinExitFrame) -> Tagged_HeapObject,
    pub Iterate: unsafe fn(*const BuiltinExitFrame, *mut RootVisitor),
    pub Print: unsafe fn(*const BuiltinExitFrame, *mut StringStream, StackFrame_PrintMode, i32, u8),
    pub GetCallerStackPointer: unsafe fn(*const BuiltinExitFrame) -> usize,
    pub ComputeCallerState: unsafe fn(*const BuiltinExitFrame, *mut StackFrame_State),
    pub GetCallerState: unsafe fn(*const BuiltinExitFrame, *mut StackFrame_State) -> StackFrame_Type,
    pub context: unsafe fn(*const BuiltinExitFrame) -> Tagged_Object,
    pub position: unsafe fn(*const BuiltinExitFrame) -> i32,
    pub Summarize: unsafe fn(*mut FrameSummaries, *const BuiltinExitFrame, u8),
    pub GetExpressionAddress: unsafe fn(*const BuiltinExitFrame, i32) -> usize,
}

pub static BuiltinExitFrame_VTABLE: rt::Const<(rt::VTable<BuiltinExitFrame_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BuiltinExitFrame_vtable {
        type_: BuiltinExitFrame::type_,
        unchecked_code: |p0| unsafe { TypedFrame::unchecked_code(p0 as *const TypedFrame) },
        Iterate: |p0, p1| unsafe { ExitFrame::Iterate(p0 as *const ExitFrame, p1) },
        Print: |p0, p1, p2, p3, p4| unsafe { BuiltinExitFrame::Print(p0, p1, p2, p3, rt::same_bytes(p4)) },
        GetCallerStackPointer: |p0| unsafe { CommonFrame::GetCallerStackPointer(p0 as *const CommonFrame) },
        ComputeCallerState: |p0, p1| unsafe { ExitFrame::ComputeCallerState(p0 as *const ExitFrame, p1) },
        GetCallerState: |p0, p1| unsafe { StackFrame::GetCallerState(p0 as *const StackFrame, p1) },
        context: |p0| unsafe { CommonFrame::context(p0 as *const CommonFrame) },
        position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
        Summarize: |p0, p1, p2| unsafe { BuiltinExitFrame::Summarize(p0, p1, rt::same_bytes(p2)) },
        GetExpressionAddress: |p0, p1| unsafe { CommonFrame::GetExpressionAddress(p0 as *const CommonFrame, p1) },
    },
},));

impl BuiltinExitFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrame_Type { StackFrame::BUILTIN_EXIT }
}

/// Api callback exit frames are a special case of exit frames, which are used
/// whenever an Api functions (such as v8::Function or v8::FunctionTemplate) are
/// called. Their main purpose is to support preprocessing of exceptions thrown
/// from Api functions and as a bonus it allows these functions to appear in
/// stack traces (see v8_flags.experimental_stack_trace_frames).
/// TODO(ishell, http://crbug.com/326505377): Rename the class and frame type
/// to ApiCallExitFrame and API_CALL_EXIT.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiCallbackExitFrame {
    pub base: ExitFrame,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiCallbackExitFrame_vtable {
    pub type_: unsafe fn(*const ApiCallbackExitFrame) -> StackFrame_Type,
    pub unchecked_code: unsafe fn(*const ApiCallbackExitFrame) -> Tagged_HeapObject,
    pub Iterate: unsafe fn(*const ApiCallbackExitFrame, *mut RootVisitor),
    pub Print: unsafe fn(*const ApiCallbackExitFrame, *mut StringStream, StackFrame_PrintMode, i32, u8),
    pub GetCallerStackPointer: unsafe fn(*const ApiCallbackExitFrame) -> usize,
    pub ComputeCallerState: unsafe fn(*const ApiCallbackExitFrame, *mut StackFrame_State),
    pub GetCallerState: unsafe fn(*const ApiCallbackExitFrame, *mut StackFrame_State) -> StackFrame_Type,
    pub context: unsafe fn(*const ApiCallbackExitFrame) -> Tagged_Object,
    pub position: unsafe fn(*const ApiCallbackExitFrame) -> i32,
    pub Summarize: unsafe fn(*mut FrameSummaries, *const ApiCallbackExitFrame, u8),
    pub GetExpressionAddress: unsafe fn(*const ApiCallbackExitFrame, i32) -> usize,
}

pub static ApiCallbackExitFrame_VTABLE: rt::Const<(rt::VTable<ApiCallbackExitFrame_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ApiCallbackExitFrame_vtable {
            type_: ApiCallbackExitFrame::type_,
            unchecked_code: |p0| unsafe { TypedFrame::unchecked_code(p0 as *const TypedFrame) },
            Iterate: |p0, p1| unsafe { ExitFrame::Iterate(p0 as *const ExitFrame, p1) },
            Print: |p0, p1, p2, p3, p4| unsafe { ApiCallbackExitFrame::Print(p0, p1, p2, p3, rt::same_bytes(p4)) },
            GetCallerStackPointer: |p0| unsafe { CommonFrame::GetCallerStackPointer(p0 as *const CommonFrame) },
            ComputeCallerState: |p0, p1| unsafe { ExitFrame::ComputeCallerState(p0 as *const ExitFrame, p1) },
            GetCallerState: |p0, p1| unsafe { StackFrame::GetCallerState(p0 as *const StackFrame, p1) },
            context: ApiCallbackExitFrame::context,
            position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
            Summarize: |p0, p1, p2| unsafe { ApiCallbackExitFrame::Summarize(p0, p1, rt::same_bytes(p2)) },
            GetExpressionAddress: |p0, p1| unsafe { CommonFrame::GetExpressionAddress(p0 as *const CommonFrame, p1) },
        },
    },));

impl ApiCallbackExitFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrame_Type { StackFrame::API_CALLBACK_EXIT }

    /// Summarize Frame
    #[inline]
    pub unsafe fn Summarize(
        ret: *mut FrameSummaries,
        this: *const Self,
        allow_allocation: StrongAlias<AllowAllocationTag, bool>,
    ) {
        Self::SummarizeApiFrame(ret, this, false, allow_allocation);
    }

    #[inline]
    pub unsafe fn cast(frame: *mut StackFrame) -> *mut Self { frame as *mut Self }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiConstructExitFrame {
    pub base: ApiCallbackExitFrame,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiConstructExitFrame_vtable {
    pub type_: unsafe fn(*const ApiConstructExitFrame) -> StackFrame_Type,
    pub unchecked_code: unsafe fn(*const ApiConstructExitFrame) -> Tagged_HeapObject,
    pub Iterate: unsafe fn(*const ApiConstructExitFrame, *mut RootVisitor),
    pub Print: unsafe fn(*const ApiConstructExitFrame, *mut StringStream, StackFrame_PrintMode, i32, u8),
    pub GetCallerStackPointer: unsafe fn(*const ApiConstructExitFrame) -> usize,
    pub ComputeCallerState: unsafe fn(*const ApiConstructExitFrame, *mut StackFrame_State),
    pub GetCallerState: unsafe fn(*const ApiConstructExitFrame, *mut StackFrame_State) -> StackFrame_Type,
    pub context: unsafe fn(*const ApiConstructExitFrame) -> Tagged_Object,
    pub position: unsafe fn(*const ApiConstructExitFrame) -> i32,
    pub Summarize: unsafe fn(*mut FrameSummaries, *const ApiConstructExitFrame, u8),
    pub GetExpressionAddress: unsafe fn(*const ApiConstructExitFrame, i32) -> usize,
}

pub static ApiConstructExitFrame_VTABLE: rt::Const<(rt::VTable<ApiConstructExitFrame_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ApiConstructExitFrame_vtable {
            type_: ApiConstructExitFrame::type_,
            unchecked_code: |p0| unsafe { TypedFrame::unchecked_code(p0 as *const TypedFrame) },
            Iterate: ApiConstructExitFrame::Iterate,
            Print: |p0, p1, p2, p3, p4| unsafe { ApiConstructExitFrame::Print(p0, p1, p2, p3, rt::same_bytes(p4)) },
            GetCallerStackPointer: |p0| unsafe { CommonFrame::GetCallerStackPointer(p0 as *const CommonFrame) },
            ComputeCallerState: |p0, p1| unsafe { ExitFrame::ComputeCallerState(p0 as *const ExitFrame, p1) },
            GetCallerState: |p0, p1| unsafe { StackFrame::GetCallerState(p0 as *const StackFrame, p1) },
            context: |p0| unsafe { ApiCallbackExitFrame::context(p0 as *const ApiCallbackExitFrame) },
            position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
            Summarize: |p0, p1, p2| unsafe { ApiConstructExitFrame::Summarize(p0, p1, rt::same_bytes(p2)) },
            GetExpressionAddress: |p0, p1| unsafe { CommonFrame::GetExpressionAddress(p0 as *const CommonFrame, p1) },
        },
    },));

impl ApiConstructExitFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrame_Type { StackFrame::API_CONSTRUCT_EXIT }

    /// Summarize Frame
    #[inline]
    pub unsafe fn Summarize(
        ret: *mut FrameSummaries,
        this: *const Self,
        allow_allocation: StrongAlias<AllowAllocationTag, bool>,
    ) {
        ApiCallbackExitFrame::SummarizeApiFrame(ret, this as *const ApiCallbackExitFrame, true, allow_allocation);
    }
}

/// Api accessor exit frames are a special case of exit frames, which are used
/// whenever an Api property accessor callbacks (v8::AccessorGetterCallback or
/// v8::AccessorSetterCallback) are called. Their main purpose is to support
/// preprocessing of exceptions thrown from these callbacks.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiAccessorExitFrame {
    pub base: ExitFrame,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiAccessorExitFrame_vtable {
    pub type_: unsafe fn(*const ApiAccessorExitFrame) -> StackFrame_Type,
    pub unchecked_code: unsafe fn(*const ApiAccessorExitFrame) -> Tagged_HeapObject,
    pub Iterate: unsafe fn(*const ApiAccessorExitFrame, *mut RootVisitor),
    pub Print: unsafe fn(*const ApiAccessorExitFrame, *mut StringStream, StackFrame_PrintMode, i32, u8),
    pub GetCallerStackPointer: unsafe fn(*const ApiAccessorExitFrame) -> usize,
    pub ComputeCallerState: unsafe fn(*const ApiAccessorExitFrame, *mut StackFrame_State),
    pub GetCallerState: unsafe fn(*const ApiAccessorExitFrame, *mut StackFrame_State) -> StackFrame_Type,
    pub context: unsafe fn(*const ApiAccessorExitFrame) -> Tagged_Object,
    pub position: unsafe fn(*const ApiAccessorExitFrame) -> i32,
    pub Summarize: unsafe fn(*mut FrameSummaries, *const ApiAccessorExitFrame, u8),
    pub GetExpressionAddress: unsafe fn(*const ApiAccessorExitFrame, i32) -> usize,
}

pub static ApiAccessorExitFrame_VTABLE: rt::Const<(rt::VTable<ApiAccessorExitFrame_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ApiAccessorExitFrame_vtable {
            type_: |p0| unsafe { ExitFrame::type_(p0 as *const ExitFrame) },
            unchecked_code: |p0| unsafe { TypedFrame::unchecked_code(p0 as *const TypedFrame) },
            Iterate: |p0, p1| unsafe { ExitFrame::Iterate(p0 as *const ExitFrame, p1) },
            Print: |p0, p1, p2, p3, p4| unsafe {
                StackFrame::Print(p0 as *const StackFrame, p1, p2, p3, rt::same_bytes(p4))
            },
            GetCallerStackPointer: |p0| unsafe { CommonFrame::GetCallerStackPointer(p0 as *const CommonFrame) },
            ComputeCallerState: |p0, p1| unsafe { ExitFrame::ComputeCallerState(p0 as *const ExitFrame, p1) },
            GetCallerState: |p0, p1| unsafe { StackFrame::GetCallerState(p0 as *const StackFrame, p1) },
            context: |p0| unsafe { CommonFrame::context(p0 as *const CommonFrame) },
            position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
            Summarize: |p0, p1, p2| unsafe { ApiAccessorExitFrame::Summarize(p0, p1, rt::same_bytes(p2)) },
            GetExpressionAddress: |p0, p1| unsafe { CommonFrame::GetExpressionAddress(p0 as *const CommonFrame, p1) },
        },
    },));

/// Exit frame used for calling named Api accessor/interceptor callbacks.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiNamedAccessorExitFrame {
    pub base: ApiAccessorExitFrame,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiNamedAccessorExitFrame_vtable {
    pub type_: unsafe fn(*const ApiNamedAccessorExitFrame) -> StackFrame_Type,
    pub unchecked_code: unsafe fn(*const ApiNamedAccessorExitFrame) -> Tagged_HeapObject,
    pub Iterate: unsafe fn(*const ApiNamedAccessorExitFrame, *mut RootVisitor),
    pub Print: unsafe fn(*const ApiNamedAccessorExitFrame, *mut StringStream, StackFrame_PrintMode, i32, u8),
    pub GetCallerStackPointer: unsafe fn(*const ApiNamedAccessorExitFrame) -> usize,
    pub ComputeCallerState: unsafe fn(*const ApiNamedAccessorExitFrame, *mut StackFrame_State),
    pub GetCallerState: unsafe fn(*const ApiNamedAccessorExitFrame, *mut StackFrame_State) -> StackFrame_Type,
    pub context: unsafe fn(*const ApiNamedAccessorExitFrame) -> Tagged_Object,
    pub position: unsafe fn(*const ApiNamedAccessorExitFrame) -> i32,
    pub Summarize: unsafe fn(*mut FrameSummaries, *const ApiNamedAccessorExitFrame, u8),
    pub GetExpressionAddress: unsafe fn(*const ApiNamedAccessorExitFrame, i32) -> usize,
}

pub static ApiNamedAccessorExitFrame_VTABLE: rt::Const<(rt::VTable<ApiNamedAccessorExitFrame_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ApiNamedAccessorExitFrame_vtable {
            type_: ApiNamedAccessorExitFrame::type_,
            unchecked_code: |p0| unsafe { TypedFrame::unchecked_code(p0 as *const TypedFrame) },
            Iterate: ApiNamedAccessorExitFrame::Iterate,
            Print: |p0, p1, p2, p3, p4| unsafe { ApiNamedAccessorExitFrame::Print(p0, p1, p2, p3, rt::same_bytes(p4)) },
            GetCallerStackPointer: |p0| unsafe { CommonFrame::GetCallerStackPointer(p0 as *const CommonFrame) },
            ComputeCallerState: |p0, p1| unsafe { ExitFrame::ComputeCallerState(p0 as *const ExitFrame, p1) },
            GetCallerState: |p0, p1| unsafe { StackFrame::GetCallerState(p0 as *const StackFrame, p1) },
            context: |p0| unsafe { CommonFrame::context(p0 as *const CommonFrame) },
            position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
            Summarize: |p0, p1, p2| unsafe {
                ApiAccessorExitFrame::Summarize(p0, p1 as *const ApiAccessorExitFrame, rt::same_bytes(p2))
            },
            GetExpressionAddress: |p0, p1| unsafe { CommonFrame::GetExpressionAddress(p0 as *const CommonFrame, p1) },
        },
    },));

impl ApiNamedAccessorExitFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrame_Type { StackFrame::API_NAMED_ACCESSOR_EXIT }

    #[inline]
    pub unsafe fn cast(frame: *mut StackFrame) -> *mut Self { frame as *mut Self }
}

/// Exit frame used for calling indexed Api interceptor callbacks.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiIndexedAccessorExitFrame {
    pub base: ApiAccessorExitFrame,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiIndexedAccessorExitFrame_vtable {
    pub type_: unsafe fn(*const ApiIndexedAccessorExitFrame) -> StackFrame_Type,
    pub unchecked_code: unsafe fn(*const ApiIndexedAccessorExitFrame) -> Tagged_HeapObject,
    pub Iterate: unsafe fn(*const ApiIndexedAccessorExitFrame, *mut RootVisitor),
    pub Print: unsafe fn(*const ApiIndexedAccessorExitFrame, *mut StringStream, StackFrame_PrintMode, i32, u8),
    pub GetCallerStackPointer: unsafe fn(*const ApiIndexedAccessorExitFrame) -> usize,
    pub ComputeCallerState: unsafe fn(*const ApiIndexedAccessorExitFrame, *mut StackFrame_State),
    pub GetCallerState: unsafe fn(*const ApiIndexedAccessorExitFrame, *mut StackFrame_State) -> StackFrame_Type,
    pub context: unsafe fn(*const ApiIndexedAccessorExitFrame) -> Tagged_Object,
    pub position: unsafe fn(*const ApiIndexedAccessorExitFrame) -> i32,
    pub Summarize: unsafe fn(*mut FrameSummaries, *const ApiIndexedAccessorExitFrame, u8),
    pub GetExpressionAddress: unsafe fn(*const ApiIndexedAccessorExitFrame, i32) -> usize,
}

pub static ApiIndexedAccessorExitFrame_VTABLE: rt::Const<(rt::VTable<ApiIndexedAccessorExitFrame_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ApiIndexedAccessorExitFrame_vtable {
            type_: ApiIndexedAccessorExitFrame::type_,
            unchecked_code: |p0| unsafe { TypedFrame::unchecked_code(p0 as *const TypedFrame) },
            Iterate: |p0, p1| unsafe { ExitFrame::Iterate(p0 as *const ExitFrame, p1) },
            Print: |p0, p1, p2, p3, p4| unsafe {
                ApiIndexedAccessorExitFrame::Print(p0, p1, p2, p3, rt::same_bytes(p4))
            },
            GetCallerStackPointer: |p0| unsafe { CommonFrame::GetCallerStackPointer(p0 as *const CommonFrame) },
            ComputeCallerState: |p0, p1| unsafe { ExitFrame::ComputeCallerState(p0 as *const ExitFrame, p1) },
            GetCallerState: |p0, p1| unsafe { StackFrame::GetCallerState(p0 as *const StackFrame, p1) },
            context: |p0| unsafe { CommonFrame::context(p0 as *const CommonFrame) },
            position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
            Summarize: |p0, p1, p2| unsafe {
                ApiAccessorExitFrame::Summarize(p0, p1 as *const ApiAccessorExitFrame, rt::same_bytes(p2))
            },
            GetExpressionAddress: |p0, p1| unsafe { CommonFrame::GetExpressionAddress(p0 as *const CommonFrame, p1) },
        },
    },));

impl ApiIndexedAccessorExitFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrame_Type { StackFrame::API_INDEXED_ACCESSOR_EXIT }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StubFrame {
    pub base: TypedFrame,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StubFrame_vtable {
    pub type_: unsafe fn(*const StubFrame) -> StackFrame_Type,
    pub unchecked_code: unsafe fn(*const StubFrame) -> Tagged_HeapObject,
    pub Iterate: unsafe fn(*const StubFrame, *mut RootVisitor),
    pub Print: unsafe fn(*const StubFrame, *mut StringStream, StackFrame_PrintMode, i32, u8),
    pub GetCallerStackPointer: unsafe fn(*const StubFrame) -> usize,
    pub ComputeCallerState: unsafe fn(*const StubFrame, *mut StackFrame_State),
    pub GetCallerState: unsafe fn(*const StubFrame, *mut StackFrame_State) -> StackFrame_Type,
    pub context: unsafe fn(*const StubFrame) -> Tagged_Object,
    pub position: unsafe fn(*const StubFrame) -> i32,
    pub Summarize: unsafe fn(*mut FrameSummaries, *const StubFrame, u8),
    pub GetExpressionAddress: unsafe fn(*const StubFrame, i32) -> usize,
}

pub static StubFrame_VTABLE: rt::Const<(rt::VTable<StubFrame_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StubFrame_vtable {
        type_: StubFrame::type_,
        unchecked_code: StubFrame::unchecked_code,
        Iterate: |p0, p1| unsafe { TypedFrame::Iterate(p0 as *const TypedFrame, p1) },
        Print: |p0, p1, p2, p3, p4| unsafe {
            StackFrame::Print(p0 as *const StackFrame, p1, p2, p3, rt::same_bytes(p4))
        },
        GetCallerStackPointer: |p0| unsafe { CommonFrame::GetCallerStackPointer(p0 as *const CommonFrame) },
        ComputeCallerState: |p0, p1| unsafe { TypedFrame::ComputeCallerState(p0 as *const TypedFrame, p1) },
        GetCallerState: |p0, p1| unsafe { StackFrame::GetCallerState(p0 as *const StackFrame, p1) },
        context: |p0| unsafe { CommonFrame::context(p0 as *const CommonFrame) },
        position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
        Summarize: |p0, p1, p2| unsafe { StubFrame::Summarize(p0, p1, rt::same_bytes(p2)) },
        GetExpressionAddress: |p0, p1| unsafe { CommonFrame::GetExpressionAddress(p0 as *const CommonFrame, p1) },
    },
},));

impl StubFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrame_Type { StackFrame::STUB }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizedJSFrame {
    pub base: JavaScriptFrame,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizedJSFrame_vtable {
    pub type_: unsafe fn(*const OptimizedJSFrame) -> StackFrame_Type,
    pub unchecked_code: unsafe fn(*const OptimizedJSFrame) -> Tagged_HeapObject,
    pub Iterate: unsafe fn(*const OptimizedJSFrame, *mut RootVisitor),
    pub Print: unsafe fn(*const OptimizedJSFrame, *mut StringStream, StackFrame_PrintMode, i32, u8),
    pub GetCallerStackPointer: unsafe fn(*const OptimizedJSFrame) -> usize,
    pub ComputeCallerState: unsafe fn(*const OptimizedJSFrame, *mut StackFrame_State),
    pub GetCallerState: unsafe fn(*const OptimizedJSFrame, *mut StackFrame_State) -> StackFrame_Type,
    pub context: unsafe fn(*const OptimizedJSFrame) -> Tagged_Object,
    pub position: unsafe fn(*const OptimizedJSFrame) -> i32,
    pub Summarize: unsafe fn(*mut FrameSummaries, *const OptimizedJSFrame, u8),
    pub GetExpressionAddress: unsafe fn(*const OptimizedJSFrame, i32) -> usize,
    pub function: unsafe fn(*const OptimizedJSFrame) -> internal_Tagged_c3d49<JSFunction>,
    pub receiver: unsafe fn(*const OptimizedJSFrame) -> Tagged_Object,
    pub GetParameter: unsafe fn(*const OptimizedJSFrame, i32) -> Tagged_Object,
    pub ComputeParametersCount: unsafe fn(*const OptimizedJSFrame) -> u32,
    pub GetActualArgumentCount: unsafe fn(*const OptimizedJSFrame) -> u32,
    pub LookupExceptionHandlerInTable:
        unsafe fn(*mut OptimizedJSFrame, *mut i32, *mut HandlerTable_CatchPrediction) -> i32,
    pub IsConstructor: unsafe fn(*const OptimizedJSFrame) -> bool,
    pub GetFunctions: unsafe fn(*const OptimizedJSFrame, *mut vector_Tagged_SharedFunctionInfo),
    pub PrintFrameKind: unsafe fn(*const OptimizedJSFrame, *mut StringStream),
    pub FindReturnPCForTrampoline: unsafe fn(*const OptimizedJSFrame, usize, i32) -> i32,
}

pub static OptimizedJSFrame_VTABLE: rt::Const<(rt::VTable<OptimizedJSFrame_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OptimizedJSFrame_vtable {
        type_: |p0| rt::pure_virtual(),
        unchecked_code: |p0| unsafe { CommonFrameWithJSLinkage::unchecked_code(p0 as *const CommonFrameWithJSLinkage) },
        Iterate: |p0, p1| unsafe { JavaScriptFrame::Iterate(p0 as *const JavaScriptFrame, p1) },
        Print: |p0, p1, p2, p3, p4| unsafe {
            JavaScriptFrame::Print(p0 as *const JavaScriptFrame, p1, p2, p3, rt::same_bytes(p4))
        },
        GetCallerStackPointer: |p0| unsafe { JavaScriptFrame::GetCallerStackPointer(p0 as *const JavaScriptFrame) },
        ComputeCallerState: |p0, p1| unsafe { CommonFrame::ComputeCallerState(p0 as *const CommonFrame, p1) },
        GetCallerState: |p0, p1| unsafe { StackFrame::GetCallerState(p0 as *const StackFrame, p1) },
        context: |p0| unsafe { JavaScriptFrame::context(p0 as *const JavaScriptFrame) },
        position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
        Summarize: |p0, p1, p2| unsafe { OptimizedJSFrame::Summarize(p0, p1, rt::same_bytes(p2)) },
        GetExpressionAddress: |p0, p1| unsafe { CommonFrame::GetExpressionAddress(p0 as *const CommonFrame, p1) },
        function: |p0| unsafe { JavaScriptFrame::function(p0 as *const JavaScriptFrame) },
        receiver: |p0| unsafe { CommonFrameWithJSLinkage::receiver(p0 as *const CommonFrameWithJSLinkage) },
        GetParameter: |p0, p1| unsafe {
            CommonFrameWithJSLinkage::GetParameter(p0 as *const CommonFrameWithJSLinkage, p1)
        },
        ComputeParametersCount: |p0| unsafe {
            CommonFrameWithJSLinkage::ComputeParametersCount(p0 as *const CommonFrameWithJSLinkage)
        },
        GetActualArgumentCount: |p0| unsafe { JavaScriptFrame::GetActualArgumentCount(p0 as *const JavaScriptFrame) },
        LookupExceptionHandlerInTable: OptimizedJSFrame::LookupExceptionHandlerInTable,
        IsConstructor: |p0| unsafe { JavaScriptFrame::IsConstructor(p0 as *const JavaScriptFrame) },
        GetFunctions: OptimizedJSFrame::GetFunctions,
        PrintFrameKind: |p0, p1| unsafe { JavaScriptFrame::PrintFrameKind(p0 as *const JavaScriptFrame, p1) },
        FindReturnPCForTrampoline: |p0, p1, p2| rt::pure_virtual(),
    },
},));

/// An unoptimized frame is a JavaScript frame that is executing bytecode. It
/// may be executing it using the interpreter, or via baseline code compiled from
/// the bytecode.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnoptimizedJSFrame {
    pub base: JavaScriptFrame,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnoptimizedJSFrame_vtable {
    pub type_: unsafe fn(*const UnoptimizedJSFrame) -> StackFrame_Type,
    pub unchecked_code: unsafe fn(*const UnoptimizedJSFrame) -> Tagged_HeapObject,
    pub Iterate: unsafe fn(*const UnoptimizedJSFrame, *mut RootVisitor),
    pub Print: unsafe fn(*const UnoptimizedJSFrame, *mut StringStream, StackFrame_PrintMode, i32, u8),
    pub GetCallerStackPointer: unsafe fn(*const UnoptimizedJSFrame) -> usize,
    pub ComputeCallerState: unsafe fn(*const UnoptimizedJSFrame, *mut StackFrame_State),
    pub GetCallerState: unsafe fn(*const UnoptimizedJSFrame, *mut StackFrame_State) -> StackFrame_Type,
    pub context: unsafe fn(*const UnoptimizedJSFrame) -> Tagged_Object,
    pub position: unsafe fn(*const UnoptimizedJSFrame) -> i32,
    pub Summarize: unsafe fn(*mut FrameSummaries, *const UnoptimizedJSFrame, u8),
    pub GetExpressionAddress: unsafe fn(*const UnoptimizedJSFrame, i32) -> usize,
    pub function: unsafe fn(*const UnoptimizedJSFrame) -> internal_Tagged_c3d49<JSFunction>,
    pub receiver: unsafe fn(*const UnoptimizedJSFrame) -> Tagged_Object,
    pub GetParameter: unsafe fn(*const UnoptimizedJSFrame, i32) -> Tagged_Object,
    pub ComputeParametersCount: unsafe fn(*const UnoptimizedJSFrame) -> u32,
    pub GetActualArgumentCount: unsafe fn(*const UnoptimizedJSFrame) -> u32,
    pub LookupExceptionHandlerInTable:
        unsafe fn(*mut UnoptimizedJSFrame, *mut i32, *mut HandlerTable_CatchPrediction) -> i32,
    pub IsConstructor: unsafe fn(*const UnoptimizedJSFrame) -> bool,
    pub GetFunctions: unsafe fn(*const UnoptimizedJSFrame, *mut vector_Tagged_SharedFunctionInfo),
    pub PrintFrameKind: unsafe fn(*const UnoptimizedJSFrame, *mut StringStream),
    pub GetBytecodeOffset: unsafe fn(*const UnoptimizedJSFrame) -> i32,
}

pub static UnoptimizedJSFrame_VTABLE: rt::Const<(rt::VTable<UnoptimizedJSFrame_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UnoptimizedJSFrame_vtable {
            type_: |p0| rt::pure_virtual(),
            unchecked_code: |p0| unsafe {
                CommonFrameWithJSLinkage::unchecked_code(p0 as *const CommonFrameWithJSLinkage)
            },
            Iterate: |p0, p1| unsafe { JavaScriptFrame::Iterate(p0 as *const JavaScriptFrame, p1) },
            Print: |p0, p1, p2, p3, p4| unsafe {
                JavaScriptFrame::Print(p0 as *const JavaScriptFrame, p1, p2, p3, rt::same_bytes(p4))
            },
            GetCallerStackPointer: |p0| unsafe { JavaScriptFrame::GetCallerStackPointer(p0 as *const JavaScriptFrame) },
            ComputeCallerState: |p0, p1| unsafe { CommonFrame::ComputeCallerState(p0 as *const CommonFrame, p1) },
            GetCallerState: |p0, p1| unsafe { StackFrame::GetCallerState(p0 as *const StackFrame, p1) },
            context: |p0| unsafe { JavaScriptFrame::context(p0 as *const JavaScriptFrame) },
            position: UnoptimizedJSFrame::position,
            Summarize: |p0, p1, p2| unsafe { UnoptimizedJSFrame::Summarize(p0, p1, rt::same_bytes(p2)) },
            GetExpressionAddress: UnoptimizedJSFrame::GetExpressionAddress,
            function: |p0| unsafe { JavaScriptFrame::function(p0 as *const JavaScriptFrame) },
            receiver: |p0| unsafe { CommonFrameWithJSLinkage::receiver(p0 as *const CommonFrameWithJSLinkage) },
            GetParameter: |p0, p1| unsafe {
                CommonFrameWithJSLinkage::GetParameter(p0 as *const CommonFrameWithJSLinkage, p1)
            },
            ComputeParametersCount: |p0| unsafe {
                CommonFrameWithJSLinkage::ComputeParametersCount(p0 as *const CommonFrameWithJSLinkage)
            },
            GetActualArgumentCount: |p0| unsafe {
                JavaScriptFrame::GetActualArgumentCount(p0 as *const JavaScriptFrame)
            },
            LookupExceptionHandlerInTable: UnoptimizedJSFrame::LookupExceptionHandlerInTable,
            IsConstructor: |p0| unsafe { JavaScriptFrame::IsConstructor(p0 as *const JavaScriptFrame) },
            GetFunctions: |p0, p1| unsafe {
                JavaScriptFrame::GetFunctions_vector_Tagged_SharedFunctionInfo_ptr(p0 as *const JavaScriptFrame, p1)
            },
            PrintFrameKind: |p0, p1| unsafe { JavaScriptFrame::PrintFrameKind(p0 as *const JavaScriptFrame, p1) },
            GetBytecodeOffset: |p0| rt::pure_virtual(),
        },
    },));

impl UnoptimizedJSFrame {
    #[inline]
    pub unsafe fn internal_cast_StackFrame_ptr_dbdd3(frame: *mut StackFrame) -> *mut Self { frame as *mut Self }

    #[inline]
    pub unsafe fn internal_cast_StackFrame_ptr_f1ff1(frame: *const StackFrame) -> *const Self { frame as *const Self }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpretedFrame {
    pub base: UnoptimizedJSFrame,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpretedFrame_vtable {
    pub type_: unsafe fn(*const InterpretedFrame) -> StackFrame_Type,
    pub unchecked_code: unsafe fn(*const InterpretedFrame) -> Tagged_HeapObject,
    pub Iterate: unsafe fn(*const InterpretedFrame, *mut RootVisitor),
    pub Print: unsafe fn(*const InterpretedFrame, *mut StringStream, StackFrame_PrintMode, i32, u8),
    pub GetCallerStackPointer: unsafe fn(*const InterpretedFrame) -> usize,
    pub ComputeCallerState: unsafe fn(*const InterpretedFrame, *mut StackFrame_State),
    pub GetCallerState: unsafe fn(*const InterpretedFrame, *mut StackFrame_State) -> StackFrame_Type,
    pub context: unsafe fn(*const InterpretedFrame) -> Tagged_Object,
    pub position: unsafe fn(*const InterpretedFrame) -> i32,
    pub Summarize: unsafe fn(*mut FrameSummaries, *const InterpretedFrame, u8),
    pub GetExpressionAddress: unsafe fn(*const InterpretedFrame, i32) -> usize,
    pub function: unsafe fn(*const InterpretedFrame) -> internal_Tagged_c3d49<JSFunction>,
    pub receiver: unsafe fn(*const InterpretedFrame) -> Tagged_Object,
    pub GetParameter: unsafe fn(*const InterpretedFrame, i32) -> Tagged_Object,
    pub ComputeParametersCount: unsafe fn(*const InterpretedFrame) -> u32,
    pub GetActualArgumentCount: unsafe fn(*const InterpretedFrame) -> u32,
    pub LookupExceptionHandlerInTable:
        unsafe fn(*mut InterpretedFrame, *mut i32, *mut HandlerTable_CatchPrediction) -> i32,
    pub IsConstructor: unsafe fn(*const InterpretedFrame) -> bool,
    pub GetFunctions: unsafe fn(*const InterpretedFrame, *mut vector_Tagged_SharedFunctionInfo),
    pub PrintFrameKind: unsafe fn(*const InterpretedFrame, *mut StringStream),
    pub GetBytecodeOffset: unsafe fn(*const InterpretedFrame) -> i32,
}

pub static InterpretedFrame_VTABLE: rt::Const<(rt::VTable<InterpretedFrame_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InterpretedFrame_vtable {
        type_: InterpretedFrame::type_,
        unchecked_code: |p0| unsafe { CommonFrameWithJSLinkage::unchecked_code(p0 as *const CommonFrameWithJSLinkage) },
        Iterate: |p0, p1| unsafe { JavaScriptFrame::Iterate(p0 as *const JavaScriptFrame, p1) },
        Print: |p0, p1, p2, p3, p4| unsafe {
            JavaScriptFrame::Print(p0 as *const JavaScriptFrame, p1, p2, p3, rt::same_bytes(p4))
        },
        GetCallerStackPointer: |p0| unsafe { JavaScriptFrame::GetCallerStackPointer(p0 as *const JavaScriptFrame) },
        ComputeCallerState: |p0, p1| unsafe { CommonFrame::ComputeCallerState(p0 as *const CommonFrame, p1) },
        GetCallerState: |p0, p1| unsafe { StackFrame::GetCallerState(p0 as *const StackFrame, p1) },
        context: |p0| unsafe { JavaScriptFrame::context(p0 as *const JavaScriptFrame) },
        position: |p0| unsafe { UnoptimizedJSFrame::position(p0 as *const UnoptimizedJSFrame) },
        Summarize: |p0, p1, p2| unsafe {
            UnoptimizedJSFrame::Summarize(p0, p1 as *const UnoptimizedJSFrame, rt::same_bytes(p2))
        },
        GetExpressionAddress: |p0, p1| unsafe {
            UnoptimizedJSFrame::GetExpressionAddress(p0 as *const UnoptimizedJSFrame, p1)
        },
        function: |p0| unsafe { JavaScriptFrame::function(p0 as *const JavaScriptFrame) },
        receiver: |p0| unsafe { CommonFrameWithJSLinkage::receiver(p0 as *const CommonFrameWithJSLinkage) },
        GetParameter: |p0, p1| unsafe {
            CommonFrameWithJSLinkage::GetParameter(p0 as *const CommonFrameWithJSLinkage, p1)
        },
        ComputeParametersCount: |p0| unsafe {
            CommonFrameWithJSLinkage::ComputeParametersCount(p0 as *const CommonFrameWithJSLinkage)
        },
        GetActualArgumentCount: |p0| unsafe { JavaScriptFrame::GetActualArgumentCount(p0 as *const JavaScriptFrame) },
        LookupExceptionHandlerInTable: |p0, p1, p2| unsafe {
            UnoptimizedJSFrame::LookupExceptionHandlerInTable(p0 as *mut UnoptimizedJSFrame, p1, p2)
        },
        IsConstructor: |p0| unsafe { JavaScriptFrame::IsConstructor(p0 as *const JavaScriptFrame) },
        GetFunctions: |p0, p1| unsafe {
            JavaScriptFrame::GetFunctions_vector_Tagged_SharedFunctionInfo_ptr(p0 as *const JavaScriptFrame, p1)
        },
        PrintFrameKind: |p0, p1| unsafe { JavaScriptFrame::PrintFrameKind(p0 as *const JavaScriptFrame, p1) },
        GetBytecodeOffset: InterpretedFrame::GetBytecodeOffset,
    },
},));

impl InterpretedFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrame_Type { StackFrame::INTERPRETED }

    #[inline]
    pub unsafe fn internal_cast_StackFrame_ptr_833ac(frame: *mut StackFrame) -> *mut Self { frame as *mut Self }

    #[inline]
    pub unsafe fn internal_cast_StackFrame_ptr_fd9ee(frame: *const StackFrame) -> *const Self { frame as *const Self }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineFrame {
    pub base: UnoptimizedJSFrame,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineFrame_vtable {
    pub type_: unsafe fn(*const BaselineFrame) -> StackFrame_Type,
    pub unchecked_code: unsafe fn(*const BaselineFrame) -> Tagged_HeapObject,
    pub Iterate: unsafe fn(*const BaselineFrame, *mut RootVisitor),
    pub Print: unsafe fn(*const BaselineFrame, *mut StringStream, StackFrame_PrintMode, i32, u8),
    pub GetCallerStackPointer: unsafe fn(*const BaselineFrame) -> usize,
    pub ComputeCallerState: unsafe fn(*const BaselineFrame, *mut StackFrame_State),
    pub GetCallerState: unsafe fn(*const BaselineFrame, *mut StackFrame_State) -> StackFrame_Type,
    pub context: unsafe fn(*const BaselineFrame) -> Tagged_Object,
    pub position: unsafe fn(*const BaselineFrame) -> i32,
    pub Summarize: unsafe fn(*mut FrameSummaries, *const BaselineFrame, u8),
    pub GetExpressionAddress: unsafe fn(*const BaselineFrame, i32) -> usize,
    pub function: unsafe fn(*const BaselineFrame) -> internal_Tagged_c3d49<JSFunction>,
    pub receiver: unsafe fn(*const BaselineFrame) -> Tagged_Object,
    pub GetParameter: unsafe fn(*const BaselineFrame, i32) -> Tagged_Object,
    pub ComputeParametersCount: unsafe fn(*const BaselineFrame) -> u32,
    pub GetActualArgumentCount: unsafe fn(*const BaselineFrame) -> u32,
    pub LookupExceptionHandlerInTable:
        unsafe fn(*mut BaselineFrame, *mut i32, *mut HandlerTable_CatchPrediction) -> i32,
    pub IsConstructor: unsafe fn(*const BaselineFrame) -> bool,
    pub GetFunctions: unsafe fn(*const BaselineFrame, *mut vector_Tagged_SharedFunctionInfo),
    pub PrintFrameKind: unsafe fn(*const BaselineFrame, *mut StringStream),
    pub GetBytecodeOffset: unsafe fn(*const BaselineFrame) -> i32,
}

pub static BaselineFrame_VTABLE: rt::Const<(rt::VTable<BaselineFrame_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BaselineFrame_vtable {
        type_: BaselineFrame::type_,
        unchecked_code: |p0| unsafe { CommonFrameWithJSLinkage::unchecked_code(p0 as *const CommonFrameWithJSLinkage) },
        Iterate: |p0, p1| unsafe { JavaScriptFrame::Iterate(p0 as *const JavaScriptFrame, p1) },
        Print: |p0, p1, p2, p3, p4| unsafe {
            JavaScriptFrame::Print(p0 as *const JavaScriptFrame, p1, p2, p3, rt::same_bytes(p4))
        },
        GetCallerStackPointer: |p0| unsafe { JavaScriptFrame::GetCallerStackPointer(p0 as *const JavaScriptFrame) },
        ComputeCallerState: |p0, p1| unsafe { CommonFrame::ComputeCallerState(p0 as *const CommonFrame, p1) },
        GetCallerState: |p0, p1| unsafe { StackFrame::GetCallerState(p0 as *const StackFrame, p1) },
        context: |p0| unsafe { JavaScriptFrame::context(p0 as *const JavaScriptFrame) },
        position: |p0| unsafe { UnoptimizedJSFrame::position(p0 as *const UnoptimizedJSFrame) },
        Summarize: |p0, p1, p2| unsafe {
            UnoptimizedJSFrame::Summarize(p0, p1 as *const UnoptimizedJSFrame, rt::same_bytes(p2))
        },
        GetExpressionAddress: |p0, p1| unsafe {
            UnoptimizedJSFrame::GetExpressionAddress(p0 as *const UnoptimizedJSFrame, p1)
        },
        function: |p0| unsafe { JavaScriptFrame::function(p0 as *const JavaScriptFrame) },
        receiver: |p0| unsafe { CommonFrameWithJSLinkage::receiver(p0 as *const CommonFrameWithJSLinkage) },
        GetParameter: |p0, p1| unsafe {
            CommonFrameWithJSLinkage::GetParameter(p0 as *const CommonFrameWithJSLinkage, p1)
        },
        ComputeParametersCount: |p0| unsafe {
            CommonFrameWithJSLinkage::ComputeParametersCount(p0 as *const CommonFrameWithJSLinkage)
        },
        GetActualArgumentCount: |p0| unsafe { JavaScriptFrame::GetActualArgumentCount(p0 as *const JavaScriptFrame) },
        LookupExceptionHandlerInTable: |p0, p1, p2| unsafe {
            UnoptimizedJSFrame::LookupExceptionHandlerInTable(p0 as *mut UnoptimizedJSFrame, p1, p2)
        },
        IsConstructor: |p0| unsafe { JavaScriptFrame::IsConstructor(p0 as *const JavaScriptFrame) },
        GetFunctions: |p0, p1| unsafe {
            JavaScriptFrame::GetFunctions_vector_Tagged_SharedFunctionInfo_ptr(p0 as *const JavaScriptFrame, p1)
        },
        PrintFrameKind: |p0, p1| unsafe { JavaScriptFrame::PrintFrameKind(p0 as *const JavaScriptFrame, p1) },
        GetBytecodeOffset: BaselineFrame::GetBytecodeOffset,
    },
},));

impl BaselineFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrame_Type { StackFrame::BASELINE }

    #[inline]
    pub unsafe fn internal_cast_StackFrame_ptr_4bbc4(frame: *mut StackFrame) -> *mut Self { frame as *mut Self }

    #[inline]
    pub unsafe fn internal_cast_StackFrame_ptr_15629(frame: *const StackFrame) -> *const Self { frame as *const Self }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevFrame {
    pub base: OptimizedJSFrame,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevFrame_vtable {
    pub type_: unsafe fn(*const MaglevFrame) -> StackFrame_Type,
    pub unchecked_code: unsafe fn(*const MaglevFrame) -> Tagged_HeapObject,
    pub Iterate: unsafe fn(*const MaglevFrame, *mut RootVisitor),
    pub Print: unsafe fn(*const MaglevFrame, *mut StringStream, StackFrame_PrintMode, i32, u8),
    pub GetCallerStackPointer: unsafe fn(*const MaglevFrame) -> usize,
    pub ComputeCallerState: unsafe fn(*const MaglevFrame, *mut StackFrame_State),
    pub GetCallerState: unsafe fn(*const MaglevFrame, *mut StackFrame_State) -> StackFrame_Type,
    pub context: unsafe fn(*const MaglevFrame) -> Tagged_Object,
    pub position: unsafe fn(*const MaglevFrame) -> i32,
    pub Summarize: unsafe fn(*mut FrameSummaries, *const MaglevFrame, u8),
    pub GetExpressionAddress: unsafe fn(*const MaglevFrame, i32) -> usize,
    pub function: unsafe fn(*const MaglevFrame) -> internal_Tagged_c3d49<JSFunction>,
    pub receiver: unsafe fn(*const MaglevFrame) -> Tagged_Object,
    pub GetParameter: unsafe fn(*const MaglevFrame, i32) -> Tagged_Object,
    pub ComputeParametersCount: unsafe fn(*const MaglevFrame) -> u32,
    pub GetActualArgumentCount: unsafe fn(*const MaglevFrame) -> u32,
    pub LookupExceptionHandlerInTable: unsafe fn(*mut MaglevFrame, *mut i32, *mut HandlerTable_CatchPrediction) -> i32,
    pub IsConstructor: unsafe fn(*const MaglevFrame) -> bool,
    pub GetFunctions: unsafe fn(*const MaglevFrame, *mut vector_Tagged_SharedFunctionInfo),
    pub PrintFrameKind: unsafe fn(*const MaglevFrame, *mut StringStream),
    pub FindReturnPCForTrampoline: unsafe fn(*const MaglevFrame, usize, i32) -> i32,
}

pub static MaglevFrame_VTABLE: rt::Const<(rt::VTable<MaglevFrame_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevFrame_vtable {
        type_: MaglevFrame::type_,
        unchecked_code: |p0| unsafe { CommonFrameWithJSLinkage::unchecked_code(p0 as *const CommonFrameWithJSLinkage) },
        Iterate: MaglevFrame::Iterate,
        Print: |p0, p1, p2, p3, p4| unsafe {
            JavaScriptFrame::Print(p0 as *const JavaScriptFrame, p1, p2, p3, rt::same_bytes(p4))
        },
        GetCallerStackPointer: |p0| unsafe { JavaScriptFrame::GetCallerStackPointer(p0 as *const JavaScriptFrame) },
        ComputeCallerState: |p0, p1| unsafe { CommonFrame::ComputeCallerState(p0 as *const CommonFrame, p1) },
        GetCallerState: |p0, p1| unsafe { StackFrame::GetCallerState(p0 as *const StackFrame, p1) },
        context: |p0| unsafe { JavaScriptFrame::context(p0 as *const JavaScriptFrame) },
        position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
        Summarize: |p0, p1, p2| unsafe {
            OptimizedJSFrame::Summarize(p0, p1 as *const OptimizedJSFrame, rt::same_bytes(p2))
        },
        GetExpressionAddress: |p0, p1| unsafe { CommonFrame::GetExpressionAddress(p0 as *const CommonFrame, p1) },
        function: |p0| unsafe { JavaScriptFrame::function(p0 as *const JavaScriptFrame) },
        receiver: |p0| unsafe { CommonFrameWithJSLinkage::receiver(p0 as *const CommonFrameWithJSLinkage) },
        GetParameter: |p0, p1| unsafe {
            CommonFrameWithJSLinkage::GetParameter(p0 as *const CommonFrameWithJSLinkage, p1)
        },
        ComputeParametersCount: |p0| unsafe {
            CommonFrameWithJSLinkage::ComputeParametersCount(p0 as *const CommonFrameWithJSLinkage)
        },
        GetActualArgumentCount: |p0| unsafe { JavaScriptFrame::GetActualArgumentCount(p0 as *const JavaScriptFrame) },
        LookupExceptionHandlerInTable: |p0, p1, p2| unsafe {
            OptimizedJSFrame::LookupExceptionHandlerInTable(p0 as *mut OptimizedJSFrame, p1, p2)
        },
        IsConstructor: |p0| unsafe { JavaScriptFrame::IsConstructor(p0 as *const JavaScriptFrame) },
        GetFunctions: |p0, p1| unsafe { OptimizedJSFrame::GetFunctions(p0 as *const OptimizedJSFrame, p1) },
        PrintFrameKind: |p0, p1| unsafe { JavaScriptFrame::PrintFrameKind(p0 as *const JavaScriptFrame, p1) },
        FindReturnPCForTrampoline: |p0, p1, p2| unsafe {
            MaglevFrame::FindReturnPCForTrampoline(p0, rt::same_bytes(p1), p2)
        },
    },
},));

impl MaglevFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrame_Type { StackFrame::MAGLEV }

    #[inline]
    pub unsafe fn cast(frame: *mut StackFrame) -> *mut Self { frame as *mut Self }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbofanJSFrame {
    pub base: OptimizedJSFrame,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbofanJSFrame_vtable {
    pub type_: unsafe fn(*const TurbofanJSFrame) -> StackFrame_Type,
    pub unchecked_code: unsafe fn(*const TurbofanJSFrame) -> Tagged_HeapObject,
    pub Iterate: unsafe fn(*const TurbofanJSFrame, *mut RootVisitor),
    pub Print: unsafe fn(*const TurbofanJSFrame, *mut StringStream, StackFrame_PrintMode, i32, u8),
    pub GetCallerStackPointer: unsafe fn(*const TurbofanJSFrame) -> usize,
    pub ComputeCallerState: unsafe fn(*const TurbofanJSFrame, *mut StackFrame_State),
    pub GetCallerState: unsafe fn(*const TurbofanJSFrame, *mut StackFrame_State) -> StackFrame_Type,
    pub context: unsafe fn(*const TurbofanJSFrame) -> Tagged_Object,
    pub position: unsafe fn(*const TurbofanJSFrame) -> i32,
    pub Summarize: unsafe fn(*mut FrameSummaries, *const TurbofanJSFrame, u8),
    pub GetExpressionAddress: unsafe fn(*const TurbofanJSFrame, i32) -> usize,
    pub function: unsafe fn(*const TurbofanJSFrame) -> internal_Tagged_c3d49<JSFunction>,
    pub receiver: unsafe fn(*const TurbofanJSFrame) -> Tagged_Object,
    pub GetParameter: unsafe fn(*const TurbofanJSFrame, i32) -> Tagged_Object,
    pub ComputeParametersCount: unsafe fn(*const TurbofanJSFrame) -> u32,
    pub GetActualArgumentCount: unsafe fn(*const TurbofanJSFrame) -> u32,
    pub LookupExceptionHandlerInTable:
        unsafe fn(*mut TurbofanJSFrame, *mut i32, *mut HandlerTable_CatchPrediction) -> i32,
    pub IsConstructor: unsafe fn(*const TurbofanJSFrame) -> bool,
    pub GetFunctions: unsafe fn(*const TurbofanJSFrame, *mut vector_Tagged_SharedFunctionInfo),
    pub PrintFrameKind: unsafe fn(*const TurbofanJSFrame, *mut StringStream),
    pub FindReturnPCForTrampoline: unsafe fn(*const TurbofanJSFrame, usize, i32) -> i32,
}

pub static TurbofanJSFrame_VTABLE: rt::Const<(rt::VTable<TurbofanJSFrame_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurbofanJSFrame_vtable {
        type_: TurbofanJSFrame::type_,
        unchecked_code: |p0| unsafe { CommonFrameWithJSLinkage::unchecked_code(p0 as *const CommonFrameWithJSLinkage) },
        Iterate: TurbofanJSFrame::Iterate,
        Print: |p0, p1, p2, p3, p4| unsafe {
            JavaScriptFrame::Print(p0 as *const JavaScriptFrame, p1, p2, p3, rt::same_bytes(p4))
        },
        GetCallerStackPointer: |p0| unsafe { JavaScriptFrame::GetCallerStackPointer(p0 as *const JavaScriptFrame) },
        ComputeCallerState: |p0, p1| unsafe { CommonFrame::ComputeCallerState(p0 as *const CommonFrame, p1) },
        GetCallerState: |p0, p1| unsafe { StackFrame::GetCallerState(p0 as *const StackFrame, p1) },
        context: |p0| unsafe { JavaScriptFrame::context(p0 as *const JavaScriptFrame) },
        position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
        Summarize: |p0, p1, p2| unsafe {
            OptimizedJSFrame::Summarize(p0, p1 as *const OptimizedJSFrame, rt::same_bytes(p2))
        },
        GetExpressionAddress: |p0, p1| unsafe { CommonFrame::GetExpressionAddress(p0 as *const CommonFrame, p1) },
        function: |p0| unsafe { JavaScriptFrame::function(p0 as *const JavaScriptFrame) },
        receiver: |p0| unsafe { CommonFrameWithJSLinkage::receiver(p0 as *const CommonFrameWithJSLinkage) },
        GetParameter: |p0, p1| unsafe {
            CommonFrameWithJSLinkage::GetParameter(p0 as *const CommonFrameWithJSLinkage, p1)
        },
        ComputeParametersCount: TurbofanJSFrame::ComputeParametersCount,
        GetActualArgumentCount: |p0| unsafe { JavaScriptFrame::GetActualArgumentCount(p0 as *const JavaScriptFrame) },
        LookupExceptionHandlerInTable: |p0, p1, p2| unsafe {
            OptimizedJSFrame::LookupExceptionHandlerInTable(p0 as *mut OptimizedJSFrame, p1, p2)
        },
        IsConstructor: |p0| unsafe { JavaScriptFrame::IsConstructor(p0 as *const JavaScriptFrame) },
        GetFunctions: |p0, p1| unsafe { OptimizedJSFrame::GetFunctions(p0 as *const OptimizedJSFrame, p1) },
        PrintFrameKind: |p0, p1| unsafe { JavaScriptFrame::PrintFrameKind(p0 as *const JavaScriptFrame, p1) },
        FindReturnPCForTrampoline: |p0, p1, p2| unsafe {
            TurbofanJSFrame::FindReturnPCForTrampoline(p0, rt::same_bytes(p1), p2)
        },
    },
},));

impl TurbofanJSFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrame_Type { StackFrame::TURBOFAN_JS }
}

/// Builtin frames are built for builtins with JavaScript linkage, such as
/// various standard library functions (i.e. Math.asin, Math.floor, etc.).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinFrame {
    pub base: TypedFrameWithJSLinkage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinFrame_vtable {
    pub type_: unsafe fn(*const BuiltinFrame) -> StackFrame_Type,
    pub unchecked_code: unsafe fn(*const BuiltinFrame) -> Tagged_HeapObject,
    pub Iterate: unsafe fn(*const BuiltinFrame, *mut RootVisitor),
    pub Print: unsafe fn(*const BuiltinFrame, *mut StringStream, StackFrame_PrintMode, i32, u8),
    pub GetCallerStackPointer: unsafe fn(*const BuiltinFrame) -> usize,
    pub ComputeCallerState: unsafe fn(*const BuiltinFrame, *mut StackFrame_State),
    pub GetCallerState: unsafe fn(*const BuiltinFrame, *mut StackFrame_State) -> StackFrame_Type,
    pub context: unsafe fn(*const BuiltinFrame) -> Tagged_Object,
    pub position: unsafe fn(*const BuiltinFrame) -> i32,
    pub Summarize: unsafe fn(*mut FrameSummaries, *const BuiltinFrame, u8),
    pub GetExpressionAddress: unsafe fn(*const BuiltinFrame, i32) -> usize,
    pub function: unsafe fn(*const BuiltinFrame) -> internal_Tagged_c3d49<JSFunction>,
    pub receiver: unsafe fn(*const BuiltinFrame) -> Tagged_Object,
    pub GetParameter: unsafe fn(*const BuiltinFrame, i32) -> Tagged_Object,
    pub ComputeParametersCount: unsafe fn(*const BuiltinFrame) -> u32,
    pub GetActualArgumentCount: unsafe fn(*const BuiltinFrame) -> u32,
    pub LookupExceptionHandlerInTable: unsafe fn(*mut BuiltinFrame, *mut i32, *mut HandlerTable_CatchPrediction) -> i32,
    pub IsConstructor: unsafe fn(*const BuiltinFrame) -> bool,
}

pub static BuiltinFrame_VTABLE: rt::Const<(rt::VTable<BuiltinFrame_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BuiltinFrame_vtable {
        type_: BuiltinFrame::type_,
        unchecked_code: |p0| unsafe { CommonFrameWithJSLinkage::unchecked_code(p0 as *const CommonFrameWithJSLinkage) },
        Iterate: |p0, p1| unsafe { TypedFrameWithJSLinkage::Iterate(p0 as *const TypedFrameWithJSLinkage, p1) },
        Print: |p0, p1, p2, p3, p4| unsafe {
            StackFrame::Print(p0 as *const StackFrame, p1, p2, p3, rt::same_bytes(p4))
        },
        GetCallerStackPointer: |p0| unsafe { CommonFrame::GetCallerStackPointer(p0 as *const CommonFrame) },
        ComputeCallerState: |p0, p1| unsafe { CommonFrame::ComputeCallerState(p0 as *const CommonFrame, p1) },
        GetCallerState: |p0, p1| unsafe { StackFrame::GetCallerState(p0 as *const StackFrame, p1) },
        context: |p0| unsafe { CommonFrame::context(p0 as *const CommonFrame) },
        position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
        Summarize: |p0, p1, p2| unsafe {
            CommonFrameWithJSLinkage::Summarize(p0, p1 as *const CommonFrameWithJSLinkage, rt::same_bytes(p2))
        },
        GetExpressionAddress: |p0, p1| unsafe { CommonFrame::GetExpressionAddress(p0 as *const CommonFrame, p1) },
        function: BuiltinFrame::function,
        receiver: |p0| unsafe { CommonFrameWithJSLinkage::receiver(p0 as *const CommonFrameWithJSLinkage) },
        GetParameter: |p0, p1| unsafe {
            CommonFrameWithJSLinkage::GetParameter(p0 as *const CommonFrameWithJSLinkage, p1)
        },
        ComputeParametersCount: BuiltinFrame::ComputeParametersCount,
        GetActualArgumentCount: |p0| unsafe {
            CommonFrameWithJSLinkage::GetActualArgumentCount(p0 as *const CommonFrameWithJSLinkage)
        },
        LookupExceptionHandlerInTable: |p0, p1, p2| unsafe {
            CommonFrameWithJSLinkage::LookupExceptionHandlerInTable(p0 as *mut CommonFrameWithJSLinkage, p1, p2)
        },
        IsConstructor: |p0| unsafe { CommonFrameWithJSLinkage::IsConstructor(p0 as *const CommonFrameWithJSLinkage) },
    },
},));

impl BuiltinFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrame_Type { StackFrame::BUILTIN }

    #[inline]
    pub unsafe fn cast(frame: *mut StackFrame) -> *mut Self { frame as *mut Self }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFrame {
    pub base: TypedFrame,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFrame_vtable {
    pub type_: unsafe fn(*const WasmFrame) -> StackFrame_Type,
    pub unchecked_code: unsafe fn(*const WasmFrame) -> Tagged_HeapObject,
    pub Iterate: unsafe fn(*const WasmFrame, *mut RootVisitor),
    pub Print: unsafe fn(*const WasmFrame, *mut StringStream, StackFrame_PrintMode, i32, u8),
    pub GetCallerStackPointer: unsafe fn(*const WasmFrame) -> usize,
    pub ComputeCallerState: unsafe fn(*const WasmFrame, *mut StackFrame_State),
    pub GetCallerState: unsafe fn(*const WasmFrame, *mut StackFrame_State) -> StackFrame_Type,
    pub context: unsafe fn(*const WasmFrame) -> Tagged_Object,
    pub position: unsafe fn(*const WasmFrame) -> i32,
    pub Summarize: unsafe fn(*mut FrameSummaries, *const WasmFrame, u8),
    pub GetExpressionAddress: unsafe fn(*const WasmFrame, i32) -> usize,
    pub wasm_instance: unsafe fn(*const WasmFrame) -> internal_Tagged_c3d49<WasmInstanceObject>,
    pub trusted_instance_data: unsafe fn(*const WasmFrame) -> internal_Tagged_c3d49<WasmTrustedInstanceData>,
    pub wasm_code: unsafe fn(*const WasmFrame) -> *mut WasmCode,
}

pub static WasmFrame_VTABLE: rt::Const<(rt::VTable<WasmFrame_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmFrame_vtable {
        type_: WasmFrame::type_,
        unchecked_code: |p0| unsafe { TypedFrame::unchecked_code(p0 as *const TypedFrame) },
        Iterate: WasmFrame::Iterate,
        Print: |p0, p1, p2, p3, p4| unsafe { WasmFrame::Print(p0, p1, p2, p3, rt::same_bytes(p4)) },
        GetCallerStackPointer: |p0| unsafe { CommonFrame::GetCallerStackPointer(p0 as *const CommonFrame) },
        ComputeCallerState: |p0, p1| unsafe { TypedFrame::ComputeCallerState(p0 as *const TypedFrame, p1) },
        GetCallerState: |p0, p1| unsafe { StackFrame::GetCallerState(p0 as *const StackFrame, p1) },
        context: WasmFrame::context,
        position: WasmFrame::position,
        Summarize: |p0, p1, p2| unsafe { WasmFrame::Summarize(p0, p1, rt::same_bytes(p2)) },
        GetExpressionAddress: |p0, p1| unsafe { CommonFrame::GetExpressionAddress(p0 as *const CommonFrame, p1) },
        wasm_instance: WasmFrame::wasm_instance,
        trusted_instance_data: WasmFrame::trusted_instance_data,
        wasm_code: WasmFrame::wasm_code,
    },
},));

impl WasmFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrame_Type { StackFrame::WASM }

    #[inline]
    pub unsafe fn cast(frame: *mut StackFrame) -> *mut Self { frame as *mut Self }
}

/// Wasm to C-API exit frame.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmExitFrame {
    pub base: WasmFrame,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmExitFrame_vtable {
    pub type_: unsafe fn(*const WasmExitFrame) -> StackFrame_Type,
    pub unchecked_code: unsafe fn(*const WasmExitFrame) -> Tagged_HeapObject,
    pub Iterate: unsafe fn(*const WasmExitFrame, *mut RootVisitor),
    pub Print: unsafe fn(*const WasmExitFrame, *mut StringStream, StackFrame_PrintMode, i32, u8),
    pub GetCallerStackPointer: unsafe fn(*const WasmExitFrame) -> usize,
    pub ComputeCallerState: unsafe fn(*const WasmExitFrame, *mut StackFrame_State),
    pub GetCallerState: unsafe fn(*const WasmExitFrame, *mut StackFrame_State) -> StackFrame_Type,
    pub context: unsafe fn(*const WasmExitFrame) -> Tagged_Object,
    pub position: unsafe fn(*const WasmExitFrame) -> i32,
    pub Summarize: unsafe fn(*mut FrameSummaries, *const WasmExitFrame, u8),
    pub GetExpressionAddress: unsafe fn(*const WasmExitFrame, i32) -> usize,
    pub wasm_instance: unsafe fn(*const WasmExitFrame) -> internal_Tagged_c3d49<WasmInstanceObject>,
    pub trusted_instance_data: unsafe fn(*const WasmExitFrame) -> internal_Tagged_c3d49<WasmTrustedInstanceData>,
    pub wasm_code: unsafe fn(*const WasmExitFrame) -> *mut WasmCode,
}

pub static WasmExitFrame_VTABLE: rt::Const<(rt::VTable<WasmExitFrame_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmExitFrame_vtable {
        type_: WasmExitFrame::type_,
        unchecked_code: |p0| unsafe { TypedFrame::unchecked_code(p0 as *const TypedFrame) },
        Iterate: |p0, p1| unsafe { WasmFrame::Iterate(p0 as *const WasmFrame, p1) },
        Print: |p0, p1, p2, p3, p4| unsafe { WasmFrame::Print(p0 as *const WasmFrame, p1, p2, p3, rt::same_bytes(p4)) },
        GetCallerStackPointer: |p0| unsafe { CommonFrame::GetCallerStackPointer(p0 as *const CommonFrame) },
        ComputeCallerState: |p0, p1| unsafe { TypedFrame::ComputeCallerState(p0 as *const TypedFrame, p1) },
        GetCallerState: |p0, p1| unsafe { StackFrame::GetCallerState(p0 as *const StackFrame, p1) },
        context: |p0| unsafe { WasmFrame::context(p0 as *const WasmFrame) },
        position: |p0| unsafe { WasmFrame::position(p0 as *const WasmFrame) },
        Summarize: |p0, p1, p2| unsafe { WasmFrame::Summarize(p0, p1 as *const WasmFrame, rt::same_bytes(p2)) },
        GetExpressionAddress: |p0, p1| unsafe { CommonFrame::GetExpressionAddress(p0 as *const CommonFrame, p1) },
        wasm_instance: |p0| unsafe { WasmFrame::wasm_instance(p0 as *const WasmFrame) },
        trusted_instance_data: |p0| unsafe { WasmFrame::trusted_instance_data(p0 as *const WasmFrame) },
        wasm_code: |p0| unsafe { WasmFrame::wasm_code(p0 as *const WasmFrame) },
    },
},));

impl WasmExitFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrame_Type { StackFrame::WASM_EXIT }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDebugBreakFrame {
    pub base: TypedFrame,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDebugBreakFrame_vtable {
    pub type_: unsafe fn(*const WasmDebugBreakFrame) -> StackFrame_Type,
    pub unchecked_code: unsafe fn(*const WasmDebugBreakFrame) -> Tagged_HeapObject,
    pub Iterate: unsafe fn(*const WasmDebugBreakFrame, *mut RootVisitor),
    pub Print: unsafe fn(*const WasmDebugBreakFrame, *mut StringStream, StackFrame_PrintMode, i32, u8),
    pub GetCallerStackPointer: unsafe fn(*const WasmDebugBreakFrame) -> usize,
    pub ComputeCallerState: unsafe fn(*const WasmDebugBreakFrame, *mut StackFrame_State),
    pub GetCallerState: unsafe fn(*const WasmDebugBreakFrame, *mut StackFrame_State) -> StackFrame_Type,
    pub context: unsafe fn(*const WasmDebugBreakFrame) -> Tagged_Object,
    pub position: unsafe fn(*const WasmDebugBreakFrame) -> i32,
    pub Summarize: unsafe fn(*mut FrameSummaries, *const WasmDebugBreakFrame, u8),
    pub GetExpressionAddress: unsafe fn(*const WasmDebugBreakFrame, i32) -> usize,
}

pub static WasmDebugBreakFrame_VTABLE: rt::Const<(rt::VTable<WasmDebugBreakFrame_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmDebugBreakFrame_vtable {
            type_: WasmDebugBreakFrame::type_,
            unchecked_code: |p0| unsafe { TypedFrame::unchecked_code(p0 as *const TypedFrame) },
            Iterate: WasmDebugBreakFrame::Iterate,
            Print: |p0, p1, p2, p3, p4| unsafe { WasmDebugBreakFrame::Print(p0, p1, p2, p3, rt::same_bytes(p4)) },
            GetCallerStackPointer: |p0| unsafe { CommonFrame::GetCallerStackPointer(p0 as *const CommonFrame) },
            ComputeCallerState: |p0, p1| unsafe { TypedFrame::ComputeCallerState(p0 as *const TypedFrame, p1) },
            GetCallerState: |p0, p1| unsafe { StackFrame::GetCallerState(p0 as *const StackFrame, p1) },
            context: |p0| unsafe { CommonFrame::context(p0 as *const CommonFrame) },
            position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
            Summarize: |p0, p1, p2| unsafe { CommonFrame::Summarize(p0, p1 as *const CommonFrame, rt::same_bytes(p2)) },
            GetExpressionAddress: |p0, p1| unsafe { CommonFrame::GetExpressionAddress(p0 as *const CommonFrame, p1) },
        },
    },));

impl WasmDebugBreakFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrame_Type { StackFrame::WASM_DEBUG_BREAK }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmToJsFrame {
    pub base: WasmFrame,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmToJsFrame_vtable {
    pub type_: unsafe fn(*const WasmToJsFrame) -> StackFrame_Type,
    pub unchecked_code: unsafe fn(*const WasmToJsFrame) -> Tagged_HeapObject,
    pub Iterate: unsafe fn(*const WasmToJsFrame, *mut RootVisitor),
    pub Print: unsafe fn(*const WasmToJsFrame, *mut StringStream, StackFrame_PrintMode, i32, u8),
    pub GetCallerStackPointer: unsafe fn(*const WasmToJsFrame) -> usize,
    pub ComputeCallerState: unsafe fn(*const WasmToJsFrame, *mut StackFrame_State),
    pub GetCallerState: unsafe fn(*const WasmToJsFrame, *mut StackFrame_State) -> StackFrame_Type,
    pub context: unsafe fn(*const WasmToJsFrame) -> Tagged_Object,
    pub position: unsafe fn(*const WasmToJsFrame) -> i32,
    pub Summarize: unsafe fn(*mut FrameSummaries, *const WasmToJsFrame, u8),
    pub GetExpressionAddress: unsafe fn(*const WasmToJsFrame, i32) -> usize,
    pub wasm_instance: unsafe fn(*const WasmToJsFrame) -> internal_Tagged_c3d49<WasmInstanceObject>,
    pub trusted_instance_data: unsafe fn(*const WasmToJsFrame) -> internal_Tagged_c3d49<WasmTrustedInstanceData>,
    pub wasm_code: unsafe fn(*const WasmToJsFrame) -> *mut WasmCode,
}

pub static WasmToJsFrame_VTABLE: rt::Const<(rt::VTable<WasmToJsFrame_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmToJsFrame_vtable {
        type_: WasmToJsFrame::type_,
        unchecked_code: |p0| unsafe { TypedFrame::unchecked_code(p0 as *const TypedFrame) },
        Iterate: |p0, p1| unsafe { WasmFrame::Iterate(p0 as *const WasmFrame, p1) },
        Print: |p0, p1, p2, p3, p4| unsafe { WasmFrame::Print(p0 as *const WasmFrame, p1, p2, p3, rt::same_bytes(p4)) },
        GetCallerStackPointer: |p0| unsafe { CommonFrame::GetCallerStackPointer(p0 as *const CommonFrame) },
        ComputeCallerState: |p0, p1| unsafe { TypedFrame::ComputeCallerState(p0 as *const TypedFrame, p1) },
        GetCallerState: |p0, p1| unsafe { StackFrame::GetCallerState(p0 as *const StackFrame, p1) },
        context: |p0| unsafe { WasmFrame::context(p0 as *const WasmFrame) },
        position: WasmToJsFrame::position,
        Summarize: |p0, p1, p2| unsafe { WasmFrame::Summarize(p0, p1 as *const WasmFrame, rt::same_bytes(p2)) },
        GetExpressionAddress: |p0, p1| unsafe { CommonFrame::GetExpressionAddress(p0 as *const CommonFrame, p1) },
        wasm_instance: WasmToJsFrame::wasm_instance,
        trusted_instance_data: WasmToJsFrame::trusted_instance_data,
        wasm_code: |p0| unsafe { WasmFrame::wasm_code(p0 as *const WasmFrame) },
    },
},));

impl WasmToJsFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrame_Type { StackFrame::WASM_TO_JS }

    #[inline]
    pub unsafe fn position(this: *const Self) -> i32 { 0 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsToWasmFrame {
    pub base: StubFrame,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsToWasmFrame_vtable {
    pub type_: unsafe fn(*const JsToWasmFrame) -> StackFrame_Type,
    pub unchecked_code: unsafe fn(*const JsToWasmFrame) -> Tagged_HeapObject,
    pub Iterate: unsafe fn(*const JsToWasmFrame, *mut RootVisitor),
    pub Print: unsafe fn(*const JsToWasmFrame, *mut StringStream, StackFrame_PrintMode, i32, u8),
    pub GetCallerStackPointer: unsafe fn(*const JsToWasmFrame) -> usize,
    pub ComputeCallerState: unsafe fn(*const JsToWasmFrame, *mut StackFrame_State),
    pub GetCallerState: unsafe fn(*const JsToWasmFrame, *mut StackFrame_State) -> StackFrame_Type,
    pub context: unsafe fn(*const JsToWasmFrame) -> Tagged_Object,
    pub position: unsafe fn(*const JsToWasmFrame) -> i32,
    pub Summarize: unsafe fn(*mut FrameSummaries, *const JsToWasmFrame, u8),
    pub GetExpressionAddress: unsafe fn(*const JsToWasmFrame, i32) -> usize,
}

pub static JsToWasmFrame_VTABLE: rt::Const<(rt::VTable<JsToWasmFrame_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsToWasmFrame_vtable {
        type_: JsToWasmFrame::type_,
        unchecked_code: |p0| unsafe { StubFrame::unchecked_code(p0 as *const StubFrame) },
        Iterate: JsToWasmFrame::Iterate,
        Print: |p0, p1, p2, p3, p4| unsafe {
            StackFrame::Print(p0 as *const StackFrame, p1, p2, p3, rt::same_bytes(p4))
        },
        GetCallerStackPointer: |p0| unsafe { CommonFrame::GetCallerStackPointer(p0 as *const CommonFrame) },
        ComputeCallerState: |p0, p1| unsafe { TypedFrame::ComputeCallerState(p0 as *const TypedFrame, p1) },
        GetCallerState: |p0, p1| unsafe { StackFrame::GetCallerState(p0 as *const StackFrame, p1) },
        context: |p0| unsafe { CommonFrame::context(p0 as *const CommonFrame) },
        position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
        Summarize: |p0, p1, p2| unsafe { StubFrame::Summarize(p0, p1 as *const StubFrame, rt::same_bytes(p2)) },
        GetExpressionAddress: |p0, p1| unsafe { CommonFrame::GetExpressionAddress(p0 as *const CommonFrame, p1) },
    },
},));

impl JsToWasmFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrame_Type { StackFrame::JS_TO_WASM }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmJspiFrame {
    pub base: ExitFrame,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmJspiFrame_vtable {
    pub type_: unsafe fn(*const WasmJspiFrame) -> StackFrame_Type,
    pub unchecked_code: unsafe fn(*const WasmJspiFrame) -> Tagged_HeapObject,
    pub Iterate: unsafe fn(*const WasmJspiFrame, *mut RootVisitor),
    pub Print: unsafe fn(*const WasmJspiFrame, *mut StringStream, StackFrame_PrintMode, i32, u8),
    pub GetCallerStackPointer: unsafe fn(*const WasmJspiFrame) -> usize,
    pub ComputeCallerState: unsafe fn(*const WasmJspiFrame, *mut StackFrame_State),
    pub GetCallerState: unsafe fn(*const WasmJspiFrame, *mut StackFrame_State) -> StackFrame_Type,
    pub context: unsafe fn(*const WasmJspiFrame) -> Tagged_Object,
    pub position: unsafe fn(*const WasmJspiFrame) -> i32,
    pub Summarize: unsafe fn(*mut FrameSummaries, *const WasmJspiFrame, u8),
    pub GetExpressionAddress: unsafe fn(*const WasmJspiFrame, i32) -> usize,
}

pub static WasmJspiFrame_VTABLE: rt::Const<(rt::VTable<WasmJspiFrame_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmJspiFrame_vtable {
        type_: WasmJspiFrame::type_,
        unchecked_code: |p0| unsafe { TypedFrame::unchecked_code(p0 as *const TypedFrame) },
        Iterate: WasmJspiFrame::Iterate,
        Print: |p0, p1, p2, p3, p4| unsafe {
            StackFrame::Print(p0 as *const StackFrame, p1, p2, p3, rt::same_bytes(p4))
        },
        GetCallerStackPointer: |p0| unsafe { CommonFrame::GetCallerStackPointer(p0 as *const CommonFrame) },
        ComputeCallerState: |p0, p1| unsafe { ExitFrame::ComputeCallerState(p0 as *const ExitFrame, p1) },
        GetCallerState: |p0, p1| unsafe { StackFrame::GetCallerState(p0 as *const StackFrame, p1) },
        context: |p0| unsafe { CommonFrame::context(p0 as *const CommonFrame) },
        position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
        Summarize: |p0, p1, p2| unsafe { CommonFrame::Summarize(p0, p1 as *const CommonFrame, rt::same_bytes(p2)) },
        GetExpressionAddress: |p0, p1| unsafe { CommonFrame::GetExpressionAddress(p0 as *const CommonFrame, p1) },
    },
},));

impl WasmJspiFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrame_Type { StackFrame::WASM_JSPI }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStackEntryFrame {
    pub base: TypedFrame,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStackEntryFrame_vtable {
    pub type_: unsafe fn(*const WasmStackEntryFrame) -> StackFrame_Type,
    pub unchecked_code: unsafe fn(*const WasmStackEntryFrame) -> Tagged_HeapObject,
    pub Iterate: unsafe fn(*const WasmStackEntryFrame, *mut RootVisitor),
    pub Print: unsafe fn(*const WasmStackEntryFrame, *mut StringStream, StackFrame_PrintMode, i32, u8),
    pub GetCallerStackPointer: unsafe fn(*const WasmStackEntryFrame) -> usize,
    pub ComputeCallerState: unsafe fn(*const WasmStackEntryFrame, *mut StackFrame_State),
    pub GetCallerState: unsafe fn(*const WasmStackEntryFrame, *mut StackFrame_State) -> StackFrame_Type,
    pub context: unsafe fn(*const WasmStackEntryFrame) -> Tagged_Object,
    pub position: unsafe fn(*const WasmStackEntryFrame) -> i32,
    pub Summarize: unsafe fn(*mut FrameSummaries, *const WasmStackEntryFrame, u8),
    pub GetExpressionAddress: unsafe fn(*const WasmStackEntryFrame, i32) -> usize,
}

pub static WasmStackEntryFrame_VTABLE: rt::Const<(rt::VTable<WasmStackEntryFrame_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmStackEntryFrame_vtable {
            type_: WasmStackEntryFrame::type_,
            unchecked_code: |p0| unsafe { TypedFrame::unchecked_code(p0 as *const TypedFrame) },
            Iterate: WasmStackEntryFrame::Iterate,
            Print: |p0, p1, p2, p3, p4| unsafe {
                StackFrame::Print(p0 as *const StackFrame, p1, p2, p3, rt::same_bytes(p4))
            },
            GetCallerStackPointer: |p0| unsafe { CommonFrame::GetCallerStackPointer(p0 as *const CommonFrame) },
            ComputeCallerState: |p0, p1| unsafe { TypedFrame::ComputeCallerState(p0 as *const TypedFrame, p1) },
            GetCallerState: |p0, p1| unsafe { StackFrame::GetCallerState(p0 as *const StackFrame, p1) },
            context: |p0| unsafe { CommonFrame::context(p0 as *const CommonFrame) },
            position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
            Summarize: |p0, p1, p2| unsafe { CommonFrame::Summarize(p0, p1 as *const CommonFrame, rt::same_bytes(p2)) },
            GetExpressionAddress: |p0, p1| unsafe { CommonFrame::GetExpressionAddress(p0 as *const CommonFrame, p1) },
        },
    },));

impl WasmStackEntryFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrame_Type { StackFrame::WASM_STACK_ENTRY }

    #[inline]
    pub unsafe fn Iterate(this: *const Self, v: *mut RootVisitor) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStackExitFrame {
    pub base: TypedFrame,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStackExitFrame_vtable {
    pub type_: unsafe fn(*const WasmStackExitFrame) -> StackFrame_Type,
    pub unchecked_code: unsafe fn(*const WasmStackExitFrame) -> Tagged_HeapObject,
    pub Iterate: unsafe fn(*const WasmStackExitFrame, *mut RootVisitor),
    pub Print: unsafe fn(*const WasmStackExitFrame, *mut StringStream, StackFrame_PrintMode, i32, u8),
    pub GetCallerStackPointer: unsafe fn(*const WasmStackExitFrame) -> usize,
    pub ComputeCallerState: unsafe fn(*const WasmStackExitFrame, *mut StackFrame_State),
    pub GetCallerState: unsafe fn(*const WasmStackExitFrame, *mut StackFrame_State) -> StackFrame_Type,
    pub context: unsafe fn(*const WasmStackExitFrame) -> Tagged_Object,
    pub position: unsafe fn(*const WasmStackExitFrame) -> i32,
    pub Summarize: unsafe fn(*mut FrameSummaries, *const WasmStackExitFrame, u8),
    pub GetExpressionAddress: unsafe fn(*const WasmStackExitFrame, i32) -> usize,
}

pub static WasmStackExitFrame_VTABLE: rt::Const<(rt::VTable<WasmStackExitFrame_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmStackExitFrame_vtable {
            type_: WasmStackExitFrame::type_,
            unchecked_code: |p0| unsafe { TypedFrame::unchecked_code(p0 as *const TypedFrame) },
            Iterate: WasmStackExitFrame::Iterate,
            Print: |p0, p1, p2, p3, p4| unsafe {
                StackFrame::Print(p0 as *const StackFrame, p1, p2, p3, rt::same_bytes(p4))
            },
            GetCallerStackPointer: |p0| unsafe { CommonFrame::GetCallerStackPointer(p0 as *const CommonFrame) },
            ComputeCallerState: |p0, p1| unsafe { TypedFrame::ComputeCallerState(p0 as *const TypedFrame, p1) },
            GetCallerState: |p0, p1| unsafe { StackFrame::GetCallerState(p0 as *const StackFrame, p1) },
            context: |p0| unsafe { CommonFrame::context(p0 as *const CommonFrame) },
            position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
            Summarize: |p0, p1, p2| unsafe { CommonFrame::Summarize(p0, p1 as *const CommonFrame, rt::same_bytes(p2)) },
            GetExpressionAddress: |p0, p1| unsafe { CommonFrame::GetExpressionAddress(p0 as *const CommonFrame, p1) },
        },
    },));

impl WasmStackExitFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrame_Type { StackFrame::WASM_STACK_EXIT }

    #[inline]
    pub unsafe fn Iterate(this: *const Self, v: *mut RootVisitor) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryFrame {
    pub base: StubFrame,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryFrame_vtable {
    pub type_: unsafe fn(*const CWasmEntryFrame) -> StackFrame_Type,
    pub unchecked_code: unsafe fn(*const CWasmEntryFrame) -> Tagged_HeapObject,
    pub Iterate: unsafe fn(*const CWasmEntryFrame, *mut RootVisitor),
    pub Print: unsafe fn(*const CWasmEntryFrame, *mut StringStream, StackFrame_PrintMode, i32, u8),
    pub GetCallerStackPointer: unsafe fn(*const CWasmEntryFrame) -> usize,
    pub ComputeCallerState: unsafe fn(*const CWasmEntryFrame, *mut StackFrame_State),
    pub GetCallerState: unsafe fn(*const CWasmEntryFrame, *mut StackFrame_State) -> StackFrame_Type,
    pub context: unsafe fn(*const CWasmEntryFrame) -> Tagged_Object,
    pub position: unsafe fn(*const CWasmEntryFrame) -> i32,
    pub Summarize: unsafe fn(*mut FrameSummaries, *const CWasmEntryFrame, u8),
    pub GetExpressionAddress: unsafe fn(*const CWasmEntryFrame, i32) -> usize,
}

pub static CWasmEntryFrame_VTABLE: rt::Const<(rt::VTable<CWasmEntryFrame_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CWasmEntryFrame_vtable {
        type_: CWasmEntryFrame::type_,
        unchecked_code: |p0| unsafe { StubFrame::unchecked_code(p0 as *const StubFrame) },
        Iterate: |p0, p1| unsafe { TypedFrame::Iterate(p0 as *const TypedFrame, p1) },
        Print: |p0, p1, p2, p3, p4| unsafe {
            StackFrame::Print(p0 as *const StackFrame, p1, p2, p3, rt::same_bytes(p4))
        },
        GetCallerStackPointer: |p0| unsafe { CommonFrame::GetCallerStackPointer(p0 as *const CommonFrame) },
        ComputeCallerState: |p0, p1| unsafe { TypedFrame::ComputeCallerState(p0 as *const TypedFrame, p1) },
        GetCallerState: CWasmEntryFrame::GetCallerState,
        context: |p0| unsafe { CommonFrame::context(p0 as *const CommonFrame) },
        position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
        Summarize: |p0, p1, p2| unsafe { StubFrame::Summarize(p0, p1 as *const StubFrame, rt::same_bytes(p2)) },
        GetExpressionAddress: |p0, p1| unsafe { CommonFrame::GetExpressionAddress(p0 as *const CommonFrame, p1) },
    },
},));

impl CWasmEntryFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrame_Type { StackFrame::C_WASM_ENTRY }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLiftoffSetupFrame {
    pub base: TypedFrame,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLiftoffSetupFrame_vtable {
    pub type_: unsafe fn(*const WasmLiftoffSetupFrame) -> StackFrame_Type,
    pub unchecked_code: unsafe fn(*const WasmLiftoffSetupFrame) -> Tagged_HeapObject,
    pub Iterate: unsafe fn(*const WasmLiftoffSetupFrame, *mut RootVisitor),
    pub Print: unsafe fn(*const WasmLiftoffSetupFrame, *mut StringStream, StackFrame_PrintMode, i32, u8),
    pub GetCallerStackPointer: unsafe fn(*const WasmLiftoffSetupFrame) -> usize,
    pub ComputeCallerState: unsafe fn(*const WasmLiftoffSetupFrame, *mut StackFrame_State),
    pub GetCallerState: unsafe fn(*const WasmLiftoffSetupFrame, *mut StackFrame_State) -> StackFrame_Type,
    pub context: unsafe fn(*const WasmLiftoffSetupFrame) -> Tagged_Object,
    pub position: unsafe fn(*const WasmLiftoffSetupFrame) -> i32,
    pub Summarize: unsafe fn(*mut FrameSummaries, *const WasmLiftoffSetupFrame, u8),
    pub GetExpressionAddress: unsafe fn(*const WasmLiftoffSetupFrame, i32) -> usize,
}

pub static WasmLiftoffSetupFrame_VTABLE: rt::Const<(rt::VTable<WasmLiftoffSetupFrame_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmLiftoffSetupFrame_vtable {
            type_: WasmLiftoffSetupFrame::type_,
            unchecked_code: |p0| unsafe { TypedFrame::unchecked_code(p0 as *const TypedFrame) },
            Iterate: WasmLiftoffSetupFrame::Iterate,
            Print: |p0, p1, p2, p3, p4| unsafe {
                StackFrame::Print(p0 as *const StackFrame, p1, p2, p3, rt::same_bytes(p4))
            },
            GetCallerStackPointer: |p0| unsafe { CommonFrame::GetCallerStackPointer(p0 as *const CommonFrame) },
            ComputeCallerState: WasmLiftoffSetupFrame::ComputeCallerState,
            GetCallerState: |p0, p1| unsafe { StackFrame::GetCallerState(p0 as *const StackFrame, p1) },
            context: |p0| unsafe { CommonFrame::context(p0 as *const CommonFrame) },
            position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
            Summarize: |p0, p1, p2| unsafe { CommonFrame::Summarize(p0, p1 as *const CommonFrame, rt::same_bytes(p2)) },
            GetExpressionAddress: |p0, p1| unsafe { CommonFrame::GetExpressionAddress(p0 as *const CommonFrame, p1) },
        },
    },));

impl WasmLiftoffSetupFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrame_Type { StackFrame::WASM_LIFTOFF_SETUP }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InternalFrame {
    pub base: TypedFrame,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InternalFrame_vtable {
    pub type_: unsafe fn(*const InternalFrame) -> StackFrame_Type,
    pub unchecked_code: unsafe fn(*const InternalFrame) -> Tagged_HeapObject,
    pub Iterate: unsafe fn(*const InternalFrame, *mut RootVisitor),
    pub Print: unsafe fn(*const InternalFrame, *mut StringStream, StackFrame_PrintMode, i32, u8),
    pub GetCallerStackPointer: unsafe fn(*const InternalFrame) -> usize,
    pub ComputeCallerState: unsafe fn(*const InternalFrame, *mut StackFrame_State),
    pub GetCallerState: unsafe fn(*const InternalFrame, *mut StackFrame_State) -> StackFrame_Type,
    pub context: unsafe fn(*const InternalFrame) -> Tagged_Object,
    pub position: unsafe fn(*const InternalFrame) -> i32,
    pub Summarize: unsafe fn(*mut FrameSummaries, *const InternalFrame, u8),
    pub GetExpressionAddress: unsafe fn(*const InternalFrame, i32) -> usize,
}

pub static InternalFrame_VTABLE: rt::Const<(rt::VTable<InternalFrame_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InternalFrame_vtable {
        type_: InternalFrame::type_,
        unchecked_code: |p0| unsafe { TypedFrame::unchecked_code(p0 as *const TypedFrame) },
        Iterate: InternalFrame::Iterate,
        Print: |p0, p1, p2, p3, p4| unsafe {
            StackFrame::Print(p0 as *const StackFrame, p1, p2, p3, rt::same_bytes(p4))
        },
        GetCallerStackPointer: |p0| unsafe { CommonFrame::GetCallerStackPointer(p0 as *const CommonFrame) },
        ComputeCallerState: |p0, p1| unsafe { TypedFrame::ComputeCallerState(p0 as *const TypedFrame, p1) },
        GetCallerState: |p0, p1| unsafe { StackFrame::GetCallerState(p0 as *const StackFrame, p1) },
        context: |p0| unsafe { CommonFrame::context(p0 as *const CommonFrame) },
        position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
        Summarize: |p0, p1, p2| unsafe { CommonFrame::Summarize(p0, p1 as *const CommonFrame, rt::same_bytes(p2)) },
        GetExpressionAddress: |p0, p1| unsafe { CommonFrame::GetExpressionAddress(p0 as *const CommonFrame, p1) },
    },
},));

impl InternalFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrame_Type { StackFrame::INTERNAL }
}

/// Construct frames are special trampoline frames introduced to handle
/// function invocations through 'new'.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructFrame {
    pub base: InternalFrame,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructFrame_vtable {
    pub type_: unsafe fn(*const ConstructFrame) -> StackFrame_Type,
    pub unchecked_code: unsafe fn(*const ConstructFrame) -> Tagged_HeapObject,
    pub Iterate: unsafe fn(*const ConstructFrame, *mut RootVisitor),
    pub Print: unsafe fn(*const ConstructFrame, *mut StringStream, StackFrame_PrintMode, i32, u8),
    pub GetCallerStackPointer: unsafe fn(*const ConstructFrame) -> usize,
    pub ComputeCallerState: unsafe fn(*const ConstructFrame, *mut StackFrame_State),
    pub GetCallerState: unsafe fn(*const ConstructFrame, *mut StackFrame_State) -> StackFrame_Type,
    pub context: unsafe fn(*const ConstructFrame) -> Tagged_Object,
    pub position: unsafe fn(*const ConstructFrame) -> i32,
    pub Summarize: unsafe fn(*mut FrameSummaries, *const ConstructFrame, u8),
    pub GetExpressionAddress: unsafe fn(*const ConstructFrame, i32) -> usize,
}

pub static ConstructFrame_VTABLE: rt::Const<(rt::VTable<ConstructFrame_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConstructFrame_vtable {
        type_: ConstructFrame::type_,
        unchecked_code: |p0| unsafe { TypedFrame::unchecked_code(p0 as *const TypedFrame) },
        Iterate: ConstructFrame::Iterate,
        Print: |p0, p1, p2, p3, p4| unsafe {
            StackFrame::Print(p0 as *const StackFrame, p1, p2, p3, rt::same_bytes(p4))
        },
        GetCallerStackPointer: |p0| unsafe { CommonFrame::GetCallerStackPointer(p0 as *const CommonFrame) },
        ComputeCallerState: |p0, p1| unsafe { TypedFrame::ComputeCallerState(p0 as *const TypedFrame, p1) },
        GetCallerState: |p0, p1| unsafe { StackFrame::GetCallerState(p0 as *const StackFrame, p1) },
        context: |p0| unsafe { CommonFrame::context(p0 as *const CommonFrame) },
        position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
        Summarize: |p0, p1, p2| unsafe { CommonFrame::Summarize(p0, p1 as *const CommonFrame, rt::same_bytes(p2)) },
        GetExpressionAddress: |p0, p1| unsafe { CommonFrame::GetExpressionAddress(p0 as *const CommonFrame, p1) },
    },
},));

impl ConstructFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrame_Type { StackFrame::CONSTRUCT }
}

/// Fast construct frames are special construct trampoline frames that avoid
/// pushing arguments to the stack twice.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastConstructFrame {
    pub base: InternalFrame,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastConstructFrame_vtable {
    pub type_: unsafe fn(*const FastConstructFrame) -> StackFrame_Type,
    pub unchecked_code: unsafe fn(*const FastConstructFrame) -> Tagged_HeapObject,
    pub Iterate: unsafe fn(*const FastConstructFrame, *mut RootVisitor),
    pub Print: unsafe fn(*const FastConstructFrame, *mut StringStream, StackFrame_PrintMode, i32, u8),
    pub GetCallerStackPointer: unsafe fn(*const FastConstructFrame) -> usize,
    pub ComputeCallerState: unsafe fn(*const FastConstructFrame, *mut StackFrame_State),
    pub GetCallerState: unsafe fn(*const FastConstructFrame, *mut StackFrame_State) -> StackFrame_Type,
    pub context: unsafe fn(*const FastConstructFrame) -> Tagged_Object,
    pub position: unsafe fn(*const FastConstructFrame) -> i32,
    pub Summarize: unsafe fn(*mut FrameSummaries, *const FastConstructFrame, u8),
    pub GetExpressionAddress: unsafe fn(*const FastConstructFrame, i32) -> usize,
}

pub static FastConstructFrame_VTABLE: rt::Const<(rt::VTable<FastConstructFrame_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FastConstructFrame_vtable {
            type_: FastConstructFrame::type_,
            unchecked_code: |p0| unsafe { TypedFrame::unchecked_code(p0 as *const TypedFrame) },
            Iterate: |p0, p1| unsafe { InternalFrame::Iterate(p0 as *const InternalFrame, p1) },
            Print: |p0, p1, p2, p3, p4| unsafe {
                StackFrame::Print(p0 as *const StackFrame, p1, p2, p3, rt::same_bytes(p4))
            },
            GetCallerStackPointer: |p0| unsafe { CommonFrame::GetCallerStackPointer(p0 as *const CommonFrame) },
            ComputeCallerState: |p0, p1| unsafe { TypedFrame::ComputeCallerState(p0 as *const TypedFrame, p1) },
            GetCallerState: |p0, p1| unsafe { StackFrame::GetCallerState(p0 as *const StackFrame, p1) },
            context: |p0| unsafe { CommonFrame::context(p0 as *const CommonFrame) },
            position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
            Summarize: |p0, p1, p2| unsafe { CommonFrame::Summarize(p0, p1 as *const CommonFrame, rt::same_bytes(p2)) },
            GetExpressionAddress: |p0, p1| unsafe { CommonFrame::GetExpressionAddress(p0 as *const CommonFrame, p1) },
        },
    },));

impl FastConstructFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrame_Type { StackFrame::FAST_CONSTRUCT }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinContinuationFrame {
    pub base: InternalFrame,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinContinuationFrame_vtable {
    pub type_: unsafe fn(*const BuiltinContinuationFrame) -> StackFrame_Type,
    pub unchecked_code: unsafe fn(*const BuiltinContinuationFrame) -> Tagged_HeapObject,
    pub Iterate: unsafe fn(*const BuiltinContinuationFrame, *mut RootVisitor),
    pub Print: unsafe fn(*const BuiltinContinuationFrame, *mut StringStream, StackFrame_PrintMode, i32, u8),
    pub GetCallerStackPointer: unsafe fn(*const BuiltinContinuationFrame) -> usize,
    pub ComputeCallerState: unsafe fn(*const BuiltinContinuationFrame, *mut StackFrame_State),
    pub GetCallerState: unsafe fn(*const BuiltinContinuationFrame, *mut StackFrame_State) -> StackFrame_Type,
    pub context: unsafe fn(*const BuiltinContinuationFrame) -> Tagged_Object,
    pub position: unsafe fn(*const BuiltinContinuationFrame) -> i32,
    pub Summarize: unsafe fn(*mut FrameSummaries, *const BuiltinContinuationFrame, u8),
    pub GetExpressionAddress: unsafe fn(*const BuiltinContinuationFrame, i32) -> usize,
}

pub static BuiltinContinuationFrame_VTABLE: rt::Const<(rt::VTable<BuiltinContinuationFrame_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BuiltinContinuationFrame_vtable {
            type_: BuiltinContinuationFrame::type_,
            unchecked_code: |p0| unsafe { TypedFrame::unchecked_code(p0 as *const TypedFrame) },
            Iterate: |p0, p1| unsafe { InternalFrame::Iterate(p0 as *const InternalFrame, p1) },
            Print: |p0, p1, p2, p3, p4| unsafe {
                StackFrame::Print(p0 as *const StackFrame, p1, p2, p3, rt::same_bytes(p4))
            },
            GetCallerStackPointer: |p0| unsafe { CommonFrame::GetCallerStackPointer(p0 as *const CommonFrame) },
            ComputeCallerState: |p0, p1| unsafe { TypedFrame::ComputeCallerState(p0 as *const TypedFrame, p1) },
            GetCallerState: |p0, p1| unsafe { StackFrame::GetCallerState(p0 as *const StackFrame, p1) },
            context: |p0| unsafe { CommonFrame::context(p0 as *const CommonFrame) },
            position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
            Summarize: |p0, p1, p2| unsafe { CommonFrame::Summarize(p0, p1 as *const CommonFrame, rt::same_bytes(p2)) },
            GetExpressionAddress: |p0, p1| unsafe { CommonFrame::GetExpressionAddress(p0 as *const CommonFrame, p1) },
        },
    },));

impl BuiltinContinuationFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrame_Type { StackFrame::BUILTIN_CONTINUATION }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JavaScriptBuiltinContinuationFrame {
    pub base: TypedFrameWithJSLinkage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JavaScriptBuiltinContinuationFrame_vtable {
    pub type_: unsafe fn(*const JavaScriptBuiltinContinuationFrame) -> StackFrame_Type,
    pub unchecked_code: unsafe fn(*const JavaScriptBuiltinContinuationFrame) -> Tagged_HeapObject,
    pub Iterate: unsafe fn(*const JavaScriptBuiltinContinuationFrame, *mut RootVisitor),
    pub Print: unsafe fn(*const JavaScriptBuiltinContinuationFrame, *mut StringStream, StackFrame_PrintMode, i32, u8),
    pub GetCallerStackPointer: unsafe fn(*const JavaScriptBuiltinContinuationFrame) -> usize,
    pub ComputeCallerState: unsafe fn(*const JavaScriptBuiltinContinuationFrame, *mut StackFrame_State),
    pub GetCallerState: unsafe fn(*const JavaScriptBuiltinContinuationFrame, *mut StackFrame_State) -> StackFrame_Type,
    pub context: unsafe fn(*const JavaScriptBuiltinContinuationFrame) -> Tagged_Object,
    pub position: unsafe fn(*const JavaScriptBuiltinContinuationFrame) -> i32,
    pub Summarize: unsafe fn(*mut FrameSummaries, *const JavaScriptBuiltinContinuationFrame, u8),
    pub GetExpressionAddress: unsafe fn(*const JavaScriptBuiltinContinuationFrame, i32) -> usize,
    pub function: unsafe fn(*const JavaScriptBuiltinContinuationFrame) -> internal_Tagged_c3d49<JSFunction>,
    pub receiver: unsafe fn(*const JavaScriptBuiltinContinuationFrame) -> Tagged_Object,
    pub GetParameter: unsafe fn(*const JavaScriptBuiltinContinuationFrame, i32) -> Tagged_Object,
    pub ComputeParametersCount: unsafe fn(*const JavaScriptBuiltinContinuationFrame) -> u32,
    pub GetActualArgumentCount: unsafe fn(*const JavaScriptBuiltinContinuationFrame) -> u32,
    pub LookupExceptionHandlerInTable:
        unsafe fn(*mut JavaScriptBuiltinContinuationFrame, *mut i32, *mut HandlerTable_CatchPrediction) -> i32,
    pub IsConstructor: unsafe fn(*const JavaScriptBuiltinContinuationFrame) -> bool,
}

pub static JavaScriptBuiltinContinuationFrame_VTABLE: rt::Const<(
    rt::VTable<JavaScriptBuiltinContinuationFrame_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JavaScriptBuiltinContinuationFrame_vtable {
        type_: JavaScriptBuiltinContinuationFrame::type_,
        unchecked_code: |p0| unsafe { CommonFrameWithJSLinkage::unchecked_code(p0 as *const CommonFrameWithJSLinkage) },
        Iterate: |p0, p1| unsafe { TypedFrameWithJSLinkage::Iterate(p0 as *const TypedFrameWithJSLinkage, p1) },
        Print: |p0, p1, p2, p3, p4| unsafe {
            StackFrame::Print(p0 as *const StackFrame, p1, p2, p3, rt::same_bytes(p4))
        },
        GetCallerStackPointer: |p0| unsafe { CommonFrame::GetCallerStackPointer(p0 as *const CommonFrame) },
        ComputeCallerState: |p0, p1| unsafe { CommonFrame::ComputeCallerState(p0 as *const CommonFrame, p1) },
        GetCallerState: |p0, p1| unsafe { StackFrame::GetCallerState(p0 as *const StackFrame, p1) },
        context: JavaScriptBuiltinContinuationFrame::context,
        position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
        Summarize: |p0, p1, p2| unsafe {
            CommonFrameWithJSLinkage::Summarize(p0, p1 as *const CommonFrameWithJSLinkage, rt::same_bytes(p2))
        },
        GetExpressionAddress: |p0, p1| unsafe { CommonFrame::GetExpressionAddress(p0 as *const CommonFrame, p1) },
        function: JavaScriptBuiltinContinuationFrame::function,
        receiver: |p0| unsafe { CommonFrameWithJSLinkage::receiver(p0 as *const CommonFrameWithJSLinkage) },
        GetParameter: |p0, p1| unsafe {
            CommonFrameWithJSLinkage::GetParameter(p0 as *const CommonFrameWithJSLinkage, p1)
        },
        ComputeParametersCount: JavaScriptBuiltinContinuationFrame::ComputeParametersCount,
        GetActualArgumentCount: |p0| unsafe {
            CommonFrameWithJSLinkage::GetActualArgumentCount(p0 as *const CommonFrameWithJSLinkage)
        },
        LookupExceptionHandlerInTable: |p0, p1, p2| unsafe {
            CommonFrameWithJSLinkage::LookupExceptionHandlerInTable(p0 as *mut CommonFrameWithJSLinkage, p1, p2)
        },
        IsConstructor: |p0| unsafe { CommonFrameWithJSLinkage::IsConstructor(p0 as *const CommonFrameWithJSLinkage) },
    },
},));

impl JavaScriptBuiltinContinuationFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrame_Type { StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JavaScriptBuiltinContinuationWithCatchFrame {
    pub base: JavaScriptBuiltinContinuationFrame,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JavaScriptBuiltinContinuationWithCatchFrame_vtable {
    pub type_: unsafe fn(*const JavaScriptBuiltinContinuationWithCatchFrame) -> StackFrame_Type,
    pub unchecked_code: unsafe fn(*const JavaScriptBuiltinContinuationWithCatchFrame) -> Tagged_HeapObject,
    pub Iterate: unsafe fn(*const JavaScriptBuiltinContinuationWithCatchFrame, *mut RootVisitor),
    pub Print:
        unsafe fn(*const JavaScriptBuiltinContinuationWithCatchFrame, *mut StringStream, StackFrame_PrintMode, i32, u8),
    pub GetCallerStackPointer: unsafe fn(*const JavaScriptBuiltinContinuationWithCatchFrame) -> usize,
    pub ComputeCallerState: unsafe fn(*const JavaScriptBuiltinContinuationWithCatchFrame, *mut StackFrame_State),
    pub GetCallerState:
        unsafe fn(*const JavaScriptBuiltinContinuationWithCatchFrame, *mut StackFrame_State) -> StackFrame_Type,
    pub context: unsafe fn(*const JavaScriptBuiltinContinuationWithCatchFrame) -> Tagged_Object,
    pub position: unsafe fn(*const JavaScriptBuiltinContinuationWithCatchFrame) -> i32,
    pub Summarize: unsafe fn(*mut FrameSummaries, *const JavaScriptBuiltinContinuationWithCatchFrame, u8),
    pub GetExpressionAddress: unsafe fn(*const JavaScriptBuiltinContinuationWithCatchFrame, i32) -> usize,
    pub function: unsafe fn(*const JavaScriptBuiltinContinuationWithCatchFrame) -> internal_Tagged_c3d49<JSFunction>,
    pub receiver: unsafe fn(*const JavaScriptBuiltinContinuationWithCatchFrame) -> Tagged_Object,
    pub GetParameter: unsafe fn(*const JavaScriptBuiltinContinuationWithCatchFrame, i32) -> Tagged_Object,
    pub ComputeParametersCount: unsafe fn(*const JavaScriptBuiltinContinuationWithCatchFrame) -> u32,
    pub GetActualArgumentCount: unsafe fn(*const JavaScriptBuiltinContinuationWithCatchFrame) -> u32,
    pub LookupExceptionHandlerInTable:
        unsafe fn(*mut JavaScriptBuiltinContinuationWithCatchFrame, *mut i32, *mut HandlerTable_CatchPrediction) -> i32,
    pub IsConstructor: unsafe fn(*const JavaScriptBuiltinContinuationWithCatchFrame) -> bool,
}

pub static JavaScriptBuiltinContinuationWithCatchFrame_VTABLE: rt::Const<(
    rt::VTable<JavaScriptBuiltinContinuationWithCatchFrame_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JavaScriptBuiltinContinuationWithCatchFrame_vtable {
        type_: JavaScriptBuiltinContinuationWithCatchFrame::type_,
        unchecked_code: |p0| unsafe { CommonFrameWithJSLinkage::unchecked_code(p0 as *const CommonFrameWithJSLinkage) },
        Iterate: |p0, p1| unsafe { TypedFrameWithJSLinkage::Iterate(p0 as *const TypedFrameWithJSLinkage, p1) },
        Print: |p0, p1, p2, p3, p4| unsafe {
            StackFrame::Print(p0 as *const StackFrame, p1, p2, p3, rt::same_bytes(p4))
        },
        GetCallerStackPointer: |p0| unsafe { CommonFrame::GetCallerStackPointer(p0 as *const CommonFrame) },
        ComputeCallerState: |p0, p1| unsafe { CommonFrame::ComputeCallerState(p0 as *const CommonFrame, p1) },
        GetCallerState: |p0, p1| unsafe { StackFrame::GetCallerState(p0 as *const StackFrame, p1) },
        context: |p0| unsafe {
            JavaScriptBuiltinContinuationFrame::context(p0 as *const JavaScriptBuiltinContinuationFrame)
        },
        position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
        Summarize: |p0, p1, p2| unsafe {
            CommonFrameWithJSLinkage::Summarize(p0, p1 as *const CommonFrameWithJSLinkage, rt::same_bytes(p2))
        },
        GetExpressionAddress: |p0, p1| unsafe { CommonFrame::GetExpressionAddress(p0 as *const CommonFrame, p1) },
        function: |p0| unsafe {
            JavaScriptBuiltinContinuationFrame::function(p0 as *const JavaScriptBuiltinContinuationFrame)
        },
        receiver: |p0| unsafe { CommonFrameWithJSLinkage::receiver(p0 as *const CommonFrameWithJSLinkage) },
        GetParameter: |p0, p1| unsafe {
            CommonFrameWithJSLinkage::GetParameter(p0 as *const CommonFrameWithJSLinkage, p1)
        },
        ComputeParametersCount: |p0| unsafe {
            JavaScriptBuiltinContinuationFrame::ComputeParametersCount(p0 as *const JavaScriptBuiltinContinuationFrame)
        },
        GetActualArgumentCount: |p0| unsafe {
            CommonFrameWithJSLinkage::GetActualArgumentCount(p0 as *const CommonFrameWithJSLinkage)
        },
        LookupExceptionHandlerInTable: |p0, p1, p2| unsafe {
            CommonFrameWithJSLinkage::LookupExceptionHandlerInTable(p0 as *mut CommonFrameWithJSLinkage, p1, p2)
        },
        IsConstructor: |p0| unsafe { CommonFrameWithJSLinkage::IsConstructor(p0 as *const CommonFrameWithJSLinkage) },
    },
},));

impl JavaScriptBuiltinContinuationWithCatchFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrame_Type { StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH }

    #[inline]
    pub unsafe fn cast(frame: *mut StackFrame) -> *mut Self { frame as *mut Self }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IrregexpFrame {
    pub base: TypedFrame,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IrregexpFrame_vtable {
    pub type_: unsafe fn(*const IrregexpFrame) -> StackFrame_Type,
    pub unchecked_code: unsafe fn(*const IrregexpFrame) -> Tagged_HeapObject,
    pub Iterate: unsafe fn(*const IrregexpFrame, *mut RootVisitor),
    pub Print: unsafe fn(*const IrregexpFrame, *mut StringStream, StackFrame_PrintMode, i32, u8),
    pub GetCallerStackPointer: unsafe fn(*const IrregexpFrame) -> usize,
    pub ComputeCallerState: unsafe fn(*const IrregexpFrame, *mut StackFrame_State),
    pub GetCallerState: unsafe fn(*const IrregexpFrame, *mut StackFrame_State) -> StackFrame_Type,
    pub context: unsafe fn(*const IrregexpFrame) -> Tagged_Object,
    pub position: unsafe fn(*const IrregexpFrame) -> i32,
    pub Summarize: unsafe fn(*mut FrameSummaries, *const IrregexpFrame, u8),
    pub GetExpressionAddress: unsafe fn(*const IrregexpFrame, i32) -> usize,
}

pub static IrregexpFrame_VTABLE: rt::Const<(rt::VTable<IrregexpFrame_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IrregexpFrame_vtable {
        type_: IrregexpFrame::type_,
        unchecked_code: |p0| unsafe { TypedFrame::unchecked_code(p0 as *const TypedFrame) },
        Iterate: IrregexpFrame::Iterate,
        Print: |p0, p1, p2, p3, p4| unsafe {
            StackFrame::Print(p0 as *const StackFrame, p1, p2, p3, rt::same_bytes(p4))
        },
        GetCallerStackPointer: |p0| unsafe { CommonFrame::GetCallerStackPointer(p0 as *const CommonFrame) },
        ComputeCallerState: |p0, p1| unsafe { TypedFrame::ComputeCallerState(p0 as *const TypedFrame, p1) },
        GetCallerState: |p0, p1| unsafe { StackFrame::GetCallerState(p0 as *const StackFrame, p1) },
        context: |p0| unsafe { CommonFrame::context(p0 as *const CommonFrame) },
        position: |p0| unsafe { CommonFrame::position(p0 as *const CommonFrame) },
        Summarize: |p0, p1, p2| unsafe { CommonFrame::Summarize(p0, p1 as *const CommonFrame, rt::same_bytes(p2)) },
        GetExpressionAddress: |p0, p1| unsafe { CommonFrame::GetExpressionAddress(p0 as *const CommonFrame, p1) },
    },
},));

impl IrregexpFrame {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> StackFrame_Type { StackFrame::IRREGEXP }

    #[inline]
    pub unsafe fn Iterate(this: *const Self, v: *mut RootVisitor) {
        // Irregexp frames should not be visited by GC because they are not visible
        // to any stack iterator except StackFrameIteratorForProfiler, which is not
        // used by GC.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackFrameIteratorBase_vtable {
    pub ComputeStackFrameType: unsafe fn(*const StackFrameIteratorBase, *mut StackFrame_State) -> StackFrame_Type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackFrameIteratorBase {
    pub vptr: *const rt::Table,
    pub isolate_: *mut Isolate,
    pub EntryFrame_: EntryFrame,
    pub frame_: *mut StackFrame,
    pub handler_: *mut StackHandler,
    /// Stop at the end of the topmost (wasm) stack.
    pub first_stack_only_: bool,
    /// Current wasm stack being iterated.
    pub wasm_stack_: *mut StackMemory,
}

impl StackFrameIteratorBase {
    #[inline(always)]
    pub unsafe fn uninitialized_(&self) -> *mut i8 { (&raw const *self as *mut u8).add(16) as *mut i8 }

    #[inline(always)]
    pub unsafe fn ConstructEntryFrame_(&self) -> *mut ConstructEntryFrame {
        (&raw const *self as *mut u8).add(16) as *mut ConstructEntryFrame
    }

    #[inline(always)]
    pub unsafe fn ExitFrame_(&self) -> *mut ExitFrame { (&raw const *self as *mut u8).add(16) as *mut ExitFrame }

    #[inline(always)]
    pub unsafe fn InterpretedFrame_(&self) -> *mut InterpretedFrame {
        (&raw const *self as *mut u8).add(16) as *mut InterpretedFrame
    }

    #[inline(always)]
    pub unsafe fn BaselineFrame_(&self) -> *mut BaselineFrame {
        (&raw const *self as *mut u8).add(16) as *mut BaselineFrame
    }

    #[inline(always)]
    pub unsafe fn MaglevFrame_(&self) -> *mut MaglevFrame { (&raw const *self as *mut u8).add(16) as *mut MaglevFrame }

    #[inline(always)]
    pub unsafe fn TurbofanJSFrame_(&self) -> *mut TurbofanJSFrame {
        (&raw const *self as *mut u8).add(16) as *mut TurbofanJSFrame
    }

    #[inline(always)]
    pub unsafe fn StubFrame_(&self) -> *mut StubFrame { (&raw const *self as *mut u8).add(16) as *mut StubFrame }

    #[inline(always)]
    pub unsafe fn TurbofanStubWithContextFrame_(&self) -> *mut TurbofanStubWithContextFrame {
        (&raw const *self as *mut u8).add(16) as *mut TurbofanStubWithContextFrame
    }

    #[inline(always)]
    pub unsafe fn BuiltinContinuationFrame_(&self) -> *mut BuiltinContinuationFrame {
        (&raw const *self as *mut u8).add(16) as *mut BuiltinContinuationFrame
    }

    #[inline(always)]
    pub unsafe fn JavaScriptBuiltinContinuationFrame_(&self) -> *mut JavaScriptBuiltinContinuationFrame {
        (&raw const *self as *mut u8).add(16) as *mut JavaScriptBuiltinContinuationFrame
    }

    #[inline(always)]
    pub unsafe fn JavaScriptBuiltinContinuationWithCatchFrame_(
        &self,
    ) -> *mut JavaScriptBuiltinContinuationWithCatchFrame {
        (&raw const *self as *mut u8).add(16) as *mut JavaScriptBuiltinContinuationWithCatchFrame
    }

    #[inline(always)]
    pub unsafe fn InternalFrame_(&self) -> *mut InternalFrame {
        (&raw const *self as *mut u8).add(16) as *mut InternalFrame
    }

    #[inline(always)]
    pub unsafe fn ConstructFrame_(&self) -> *mut ConstructFrame {
        (&raw const *self as *mut u8).add(16) as *mut ConstructFrame
    }

    #[inline(always)]
    pub unsafe fn FastConstructFrame_(&self) -> *mut FastConstructFrame {
        (&raw const *self as *mut u8).add(16) as *mut FastConstructFrame
    }

    #[inline(always)]
    pub unsafe fn BuiltinFrame_(&self) -> *mut BuiltinFrame {
        (&raw const *self as *mut u8).add(16) as *mut BuiltinFrame
    }

    #[inline(always)]
    pub unsafe fn BuiltinExitFrame_(&self) -> *mut BuiltinExitFrame {
        (&raw const *self as *mut u8).add(16) as *mut BuiltinExitFrame
    }

    #[inline(always)]
    pub unsafe fn ApiCallbackExitFrame_(&self) -> *mut ApiCallbackExitFrame {
        (&raw const *self as *mut u8).add(16) as *mut ApiCallbackExitFrame
    }

    #[inline(always)]
    pub unsafe fn ApiConstructExitFrame_(&self) -> *mut ApiConstructExitFrame {
        (&raw const *self as *mut u8).add(16) as *mut ApiConstructExitFrame
    }

    #[inline(always)]
    pub unsafe fn ApiNamedAccessorExitFrame_(&self) -> *mut ApiNamedAccessorExitFrame {
        (&raw const *self as *mut u8).add(16) as *mut ApiNamedAccessorExitFrame
    }

    #[inline(always)]
    pub unsafe fn ApiIndexedAccessorExitFrame_(&self) -> *mut ApiIndexedAccessorExitFrame {
        (&raw const *self as *mut u8).add(16) as *mut ApiIndexedAccessorExitFrame
    }

    #[inline(always)]
    pub unsafe fn NativeFrame_(&self) -> *mut NativeFrame { (&raw const *self as *mut u8).add(16) as *mut NativeFrame }

    #[inline(always)]
    pub unsafe fn IrregexpFrame_(&self) -> *mut IrregexpFrame {
        (&raw const *self as *mut u8).add(16) as *mut IrregexpFrame
    }

    #[inline(always)]
    pub unsafe fn WasmFrame_(&self) -> *mut WasmFrame { (&raw const *self as *mut u8).add(16) as *mut WasmFrame }

    #[inline(always)]
    pub unsafe fn WasmToJsFrame_(&self) -> *mut WasmToJsFrame {
        (&raw const *self as *mut u8).add(16) as *mut WasmToJsFrame
    }

    #[inline(always)]
    pub unsafe fn JsToWasmFrame_(&self) -> *mut JsToWasmFrame {
        (&raw const *self as *mut u8).add(16) as *mut JsToWasmFrame
    }

    #[inline(always)]
    pub unsafe fn WasmJspiFrame_(&self) -> *mut WasmJspiFrame {
        (&raw const *self as *mut u8).add(16) as *mut WasmJspiFrame
    }

    #[inline(always)]
    pub unsafe fn WasmDebugBreakFrame_(&self) -> *mut WasmDebugBreakFrame {
        (&raw const *self as *mut u8).add(16) as *mut WasmDebugBreakFrame
    }

    #[inline(always)]
    pub unsafe fn CWasmEntryFrame_(&self) -> *mut CWasmEntryFrame {
        (&raw const *self as *mut u8).add(16) as *mut CWasmEntryFrame
    }

    #[inline(always)]
    pub unsafe fn WasmStackEntryFrame_(&self) -> *mut WasmStackEntryFrame {
        (&raw const *self as *mut u8).add(16) as *mut WasmStackEntryFrame
    }

    #[inline(always)]
    pub unsafe fn WasmStackExitFrame_(&self) -> *mut WasmStackExitFrame {
        (&raw const *self as *mut u8).add(16) as *mut WasmStackExitFrame
    }

    #[inline(always)]
    pub unsafe fn WasmExitFrame_(&self) -> *mut WasmExitFrame {
        (&raw const *self as *mut u8).add(16) as *mut WasmExitFrame
    }

    #[inline(always)]
    pub unsafe fn WasmLiftoffSetupFrame_(&self) -> *mut WasmLiftoffSetupFrame {
        (&raw const *self as *mut u8).add(16) as *mut WasmLiftoffSetupFrame
    }
}

pub static StackFrameIteratorBase_VTABLE: rt::Const<(rt::VTable<StackFrameIteratorBase_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StackFrameIteratorBase_vtable { ComputeStackFrameType: |p0, p1| rt::pure_virtual() },
    },));

impl StackFrameIteratorBase {
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate_ }

    #[inline]
    pub unsafe fn wasm_stack(this: *const Self) -> *mut StackMemory { (*this).wasm_stack_ }

    #[inline]
    pub unsafe fn done(this: *const Self) -> bool { (*this).frame_.is_null() }

    #[inline]
    pub unsafe fn handler(this: *const Self) -> *mut StackHandler { (*this).handler_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackFrameIterator_vtable {
    pub ComputeStackFrameType: unsafe fn(*const StackFrameIterator, *mut StackFrame_State) -> StackFrame_Type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackFrameIterator {
    pub base: StackFrameIteratorBase,
}

pub static StackFrameIterator_VTABLE: rt::Const<(rt::VTable<StackFrameIterator_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StackFrameIterator_vtable { ComputeStackFrameType: StackFrameIterator::ComputeStackFrameType },
    },));

/// Depending on the use case, users of the StackFrameIterator should either:
/// - Use the default constructor, which iterates the active stack and its
/// ancestors, but not the suspended stacks.
/// - Or use the constructor below to iterate the topmost stack only, and
/// iterate the {Isolate::wasm_stacks()} list on the side to visit all
/// inactive stacks.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackFrameIterator_FirstStackOnly {
    pub _empty: u8,
}

impl StackFrameIterator {
    #[inline]
    pub unsafe fn frame(this: *const Self) -> *mut StackFrame { (*this).base.frame_ }
}

/// A wrapper around StackFrameIterator that skips over all non-JS frames.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JavaScriptStackFrameIterator {
    pub iterator_: StackFrameIterator,
}

impl JavaScriptStackFrameIterator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        StackFrameIterator::ctor(&raw mut (*this).iterator_, isolate);
        if !Self::done(this) {
            Self::Advance(this);
        }
    }

    #[inline]
    pub unsafe fn ctor_ThreadLocalTop_ptr(this: *mut Self, isolate: *mut Isolate, top: *mut ThreadLocalTop) {
        StackFrameIterator::ctor_Isolate_ptr_ThreadLocalTop_ptr(&raw mut (*this).iterator_, isolate, top);
        if !Self::done(this) {
            Self::Advance(this);
        }
    }

    #[inline]
    pub unsafe fn frame(this: *const Self) -> *mut JavaScriptFrame {
        JavaScriptFrame::cast(StackFrameIterator::frame(&raw const (*this).iterator_))
    }

    #[inline]
    pub unsafe fn Reframe(this: *mut Self) -> *mut JavaScriptFrame {
        JavaScriptFrame::cast(StackFrameIterator::Reframe(&raw mut (*this).iterator_))
    }

    #[inline]
    pub unsafe fn done(this: *const Self) -> bool { StackFrameIteratorBase::done(&raw const (*this).iterator_.base) }
}

/// A wrapper around StackFrameIterator that skips over all non-debuggable
/// frames (i.e. it iterates over Wasm and debuggable JS frames).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebuggableStackFrameIterator {
    pub iterator_: StackFrameIterator,
}

impl DebuggableStackFrameIterator {
    #[inline]
    pub unsafe fn done(this: *const Self) -> bool { StackFrameIteratorBase::done(&raw const (*this).iterator_.base) }
}

/// Similar to StackFrameIterator, but can be created and used at any time and
/// any stack state. Currently, the only user is the profiler; if this ever
/// changes, find another name for this class.
/// IMPORTANT: Do not mark this class as V8_EXPORT_PRIVATE. The profiler creates
/// instances of this class from a signal handler. If we use V8_EXPORT_PRIVATE
/// "ld" inserts a symbol stub for the constructor call that may crash with
/// a stackoverflow when called from a signal handler.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackFrameIteratorForProfiler_vtable {
    pub ComputeStackFrameType:
        unsafe fn(*const StackFrameIteratorForProfiler, *mut StackFrame_State) -> StackFrame_Type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackFrameIteratorForProfiler {
    pub base: StackFrameIteratorBase,
    pub low_bound_: usize,
    pub high_bound_: usize,
    pub top_frame_type_: StackFrame_Type,
    pub external_callback_scope_: *mut ExternalCallbackScope,
    pub top_link_register_: usize,
}

pub static StackFrameIteratorForProfiler_VTABLE: rt::Const<(rt::VTable<StackFrameIteratorForProfiler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StackFrameIteratorForProfiler_vtable {
            ComputeStackFrameType: StackFrameIteratorForProfiler::ComputeStackFrameType,
        },
    },));

impl StackFrameIteratorForProfiler {
    #[inline]
    pub unsafe fn top_frame_type(this: *const Self) -> StackFrame_Type { (*this).top_frame_type_ }

    #[inline]
    pub unsafe fn IsValidStackAddress(this: *const Self, addr: usize) -> bool {
        (*this).low_bound_ <= addr && addr <= (*this).high_bound_
    }
}

/// We cannot export 'StackFrameIteratorForProfiler' for cctests since the
/// linker inserted symbol stub may cause a stack overflow
/// (https://crbug.com/1449195).
/// We subclass it and export the subclass instead.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackFrameIteratorForProfilerForTesting_vtable {
    pub ComputeStackFrameType:
        unsafe fn(*const StackFrameIteratorForProfilerForTesting, *mut StackFrame_State) -> StackFrame_Type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackFrameIteratorForProfilerForTesting {
    pub base: StackFrameIteratorForProfiler,
}

pub static StackFrameIteratorForProfilerForTesting_VTABLE: rt::Const<(
    rt::VTable<StackFrameIteratorForProfilerForTesting_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StackFrameIteratorForProfilerForTesting_vtable {
        ComputeStackFrameType: |p0, p1| unsafe {
            StackFrameIteratorForProfiler::ComputeStackFrameType(p0 as *const StackFrameIteratorForProfiler, p1)
        },
    },
},));

// Frame layout helper classes. Used by the deoptimizer and instruction
// selector.
// -------------------------------------------------------------------------

/// How to calculate the frame layout information. Precise, when all information
/// is available during deoptimization. Conservative, when an overapproximation
/// is fine.
/// TODO(jgruber): Investigate whether the conservative kind can be removed. It
/// seems possible: 1. is_topmost should be known through the outer_state chain
/// of FrameStateDescriptor; 2. the deopt_kind may be a property of the bailout
/// id; 3. for continuation_mode, we only care whether it is a mode with catch,
/// and that is likewise known at compile-time.
/// There is nothing specific blocking this, the investigation just requires time
/// and it is not that important to get the exact frame height at compile-time.
pub type FrameInfoKind = i32;
pub mod frame_info_kind {
    pub const kPrecise: i32 = 0;
    pub const kConservative: i32 = 1;
}

/// Used by the deoptimizer. Corresponds to frame kinds:
pub type BuiltinContinuationMode = i32;
pub mod builtin_continuation_mode {
    /// BuiltinContinuationFrame
    pub const STUB: i32 = 0;
    /// JavaScriptBuiltinContinuationFrame
    pub const JAVASCRIPT: i32 = 1;
    /// JavaScriptBuiltinContinuationWithCatchFrame
    pub const JAVASCRIPT_WITH_CATCH: i32 = 2;
    /// JavaScriptBuiltinContinuationWithCatchFrame
    pub const JAVASCRIPT_HANDLE_EXCEPTION: i32 = 3;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnoptimizedFrameInfo {
    pub register_stack_slot_count_: u32,
    pub frame_size_in_bytes_without_fixed_: u32,
    pub frame_size_in_bytes_: u32,
}

impl UnoptimizedFrameInfo {
    #[inline]
    pub unsafe fn Precise(
        parameters_count_with_receiver: i32,
        translation_height: i32,
        is_topmost: bool,
        pad_arguments: bool,
    ) -> Self {
        rt::local!(v_1, Self);
        Self::ctor(
            v_1,
            parameters_count_with_receiver,
            translation_height,
            is_topmost,
            pad_arguments,
            frame_info_kind::kPrecise,
        );
        *v_1
    }

    #[inline]
    pub unsafe fn Conservative(parameters_count_with_receiver: i32, locals_count: i32) -> Self {
        rt::local!(v_1, Self);
        Self::ctor(v_1, parameters_count_with_receiver, locals_count, false, true, frame_info_kind::kConservative);
        *v_1
    }

    #[inline]
    pub unsafe fn register_stack_slot_count(self) -> u32 { self.register_stack_slot_count_ }

    #[inline]
    pub unsafe fn frame_size_in_bytes_without_fixed(self) -> u32 { self.frame_size_in_bytes_without_fixed_ }

    #[inline]
    pub unsafe fn frame_size_in_bytes(self) -> u32 { self.frame_size_in_bytes_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructStubFrameInfo {
    pub frame_size_in_bytes_without_fixed_: u32,
    pub frame_size_in_bytes_: u32,
}

impl ConstructStubFrameInfo {
    #[inline]
    pub unsafe fn Precise(translation_height: i32, is_topmost: bool) -> Self {
        rt::local!(v_1, Self);
        Self::ctor(v_1, translation_height, is_topmost, frame_info_kind::kPrecise);
        *v_1
    }

    #[inline]
    pub unsafe fn Conservative(parameters_count: i32) -> Self {
        rt::local!(v_1, Self);
        Self::ctor(v_1, parameters_count, false, frame_info_kind::kConservative);
        *v_1
    }

    #[inline]
    pub unsafe fn frame_size_in_bytes_without_fixed(self) -> u32 { self.frame_size_in_bytes_without_fixed_ }

    #[inline]
    pub unsafe fn frame_size_in_bytes(self) -> u32 { self.frame_size_in_bytes_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastConstructStubFrameInfo {
    pub frame_size_in_bytes_without_fixed_: u32,
    pub frame_size_in_bytes_: u32,
}

impl FastConstructStubFrameInfo {
    #[inline]
    pub unsafe fn Precise(is_topmost: bool) -> Self {
        rt::local!(v_1, Self);
        Self::ctor(v_1, is_topmost);
        *v_1
    }

    #[inline]
    pub unsafe fn Conservative() -> Self {
        // Assume it is the top most frame when conservative.
        rt::local!(v_1, Self);
        Self::ctor(v_1, true);
        *v_1
    }

    #[inline]
    pub unsafe fn frame_size_in_bytes_without_fixed(self) -> u32 { self.frame_size_in_bytes_without_fixed_ }

    #[inline]
    pub unsafe fn frame_size_in_bytes(self) -> u32 { self.frame_size_in_bytes_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinContinuationFrameInfo {
    pub frame_has_result_stack_slot_: bool,
    pub translated_stack_parameter_count_: u32,
    pub stack_parameter_count_: u32,
    pub frame_size_in_bytes_: u32,
    pub frame_size_in_bytes_above_fp_: u32,
}

impl BuiltinContinuationFrameInfo {
    #[inline]
    pub unsafe fn Precise(
        translation_height: i32,
        continuation_descriptor: *const CallInterfaceDescriptor,
        register_config: *const RegisterConfiguration,
        is_topmost: bool,
        deopt_kind: DeoptimizeKind,
        continuation_mode: BuiltinContinuationMode,
    ) -> Self {
        rt::local!(v_1, Self);
        Self::ctor(
            v_1,
            translation_height,
            continuation_descriptor,
            register_config,
            is_topmost,
            deopt_kind,
            continuation_mode,
            frame_info_kind::kPrecise,
        );
        *v_1
    }

    #[inline]
    pub unsafe fn Conservative(
        parameters_count: i32,
        continuation_descriptor: *const CallInterfaceDescriptor,
        register_config: *const RegisterConfiguration,
    ) -> Self {
        // It doesn't matter what we pass as is_topmost, deopt_kind and
        // continuation_mode; these values are ignored in conservative mode.
        rt::local!(v_1, Self);
        Self::ctor(
            v_1,
            parameters_count,
            continuation_descriptor,
            register_config,
            false,
            deoptimize_kind::kEager,
            builtin_continuation_mode::STUB,
            frame_info_kind::kConservative,
        );
        *v_1
    }

    #[inline]
    pub unsafe fn frame_has_result_stack_slot(this: *const Self) -> bool { (*this).frame_has_result_stack_slot_ }

    #[inline]
    pub unsafe fn translated_stack_parameter_count(this: *const Self) -> u32 {
        (*this).translated_stack_parameter_count_
    }

    #[inline]
    pub unsafe fn stack_parameter_count(this: *const Self) -> u32 { (*this).stack_parameter_count_ }

    #[inline]
    pub unsafe fn frame_size_in_bytes(this: *const Self) -> u32 { (*this).frame_size_in_bytes_ }

    #[inline]
    pub unsafe fn frame_size_in_bytes_above_fp(this: *const Self) -> u32 { (*this).frame_size_in_bytes_above_fp_ }
}
