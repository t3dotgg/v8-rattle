// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/macro-assembler-base.cc, src/codegen/macro-assembler-base.h

use crate::builtin_definitions::builtin;
use crate::lib::__memory::unique_ptr::unique_ptr_AssemblerBuffer;
use crate::lib::variant::variant_Zone_ptr_AccountingAllocator_ptr;
use crate::opaque::CodeObjectRequiredTag;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::builtins::constants_table_builder::BuiltinsConstantsTableBuilder;
use crate::src::codegen::assembler::{AssemblerBase, AssemblerOptions};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::external_reference_encoder::ExternalReferenceEncoder;
use crate::src::codegen::external_reference_table::ExternalReferenceTable;
use crate::src::codegen::x64::assembler_x64::Assembler;
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::codegen::x64::register_x64::Register;
use crate::src::common::ptr_compr::{MainCage, V8HeapCompressionSchemeImpl};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::handles::handles::Handle;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::object_predicates::IsHeapObject;
use crate::src::objects::objects::Object;
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex, RootsTable};
use crate::src::sandbox::code_sandboxing_mode::{CodeSandboxingMode, code_sandboxing_mode};
use crate::src::snapshot::embedded::embedded_data::EmbeddedData;
use crate::src::utils::allocation::Malloced;

impl MacroAssemblerBase {
    pub unsafe fn ctor_AssemblerOptions_ref(
        this: *mut Self,
        isolate: *mut Isolate,
        options: *const AssemblerOptions,
        create_code_object: StrongAlias<CodeObjectRequiredTag, bool>,
        mut buffer: unique_ptr_AssemblerBuffer,
    ) {
        let _buffer = rt::guard(&raw mut buffer);
        Self::internal_ctor_Isolate_ptr_variant_Zone_ptr_AccountingAllocato_4597b(
            this,
            isolate,
            variant_Zone_ptr_AccountingAllocator_ptr::__Cr_new_T_1199_7e8d7(Isolate::allocator(isolate)),
            *options,
            create_code_object,
            unique_ptr_AssemblerBuffer::new(&raw mut buffer),
        );
    }

    pub unsafe fn internal_ctor_Isolate_ptr_variant_Zone_ptr_AccountingAllocato_4597b(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: variant_Zone_ptr_AccountingAllocator_ptr,
        options: AssemblerOptions,
        create_code_object: StrongAlias<CodeObjectRequiredTag, bool>,
        mut buffer: unique_ptr_AssemblerBuffer,
    ) {
        let _buffer = rt::guard(&raw mut buffer);
        Assembler::ctor_variant_Zone_ptr_AccountingAllocator_ptr_ref(
            this as *mut Assembler,
            &raw const zone,
            &raw const options,
            unique_ptr_AssemblerBuffer::new(&raw mut buffer),
        );
        (*this).base.base.vptr = &raw const MacroAssemblerBase_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).code_object_ = Handle::<HeapObject>::new();
        (*this).root_array_available_ = true;
        (*this).hard_abort_ = false;
        (*this).has_frame_ = false;
        (*this).sandboxing_mode_ = code_sandboxing_mode::kSandboxed;
        (*this).maybe_builtin_ = builtin::NoBuiltinId;
        (*this).comment_depth_ = 0;
        if *StrongAlias::<CodeObjectRequiredTag, bool>::to_bool_ref(&raw const create_code_object) {
            (*this).code_object_ = Handle::<HeapObject>::New_Tagged_HeapObject(
                ReadOnlyRoots::new_Isolate_ptr(isolate).self_reference_marker().base.base,
                isolate,
            );
        }
    }

    pub unsafe fn BuiltinEntry(this: *mut Self, builtin: Builtin) -> usize {
        if !(*this).isolate_.is_null() {
            let entry = *Isolate::builtin_entry_table((*this).isolate_).offset(Builtins::ToInt(builtin) as isize);
            return entry;
        }
        let d = EmbeddedData::FromBlob();
        EmbeddedData::InstructionStartOf(&raw const d, builtin)
    }

    /// Loads the given constant or external reference without embedding its direct
    /// pointer. The produced code is isolate-independent.
    pub unsafe fn IndirectLoadConstant(this: *mut Self, destination: Register, object: Handle<HeapObject>) {
        rt::check!((*this).root_array_available_, V8_Fatal, c"root_array_available_");
        // Before falling back to the (fairly slow) lookup from the constants table,
        // check if any of the fast paths can be applied.

        let mut builtin: Builtin = 0;
        let mut root_index: RootIndex = 0;
        if RootsTable::IsRootHandle_HeapObject(Isolate::roots_table(Self::isolate(this)), object, &raw mut root_index) {
            // Roots are loaded relative to the root register.
            MacroAssembler::LoadRoot(this as *mut MacroAssembler, destination, root_index);
        } else if Builtins::IsBuiltinHandle(Isolate::builtins(Self::isolate(this)), object, &raw mut builtin) {
            // Similar to roots, builtins may be loaded from the builtins table.
            MacroAssembler::LoadRootRelative(
                this as *mut MacroAssembler,
                destination,
                Self::RootRegisterOffsetForBuiltin(builtin),
            );
        } else if object.base.is_identical_to((*this).code_object_.base)
            && Builtins::IsBuiltinId_Builtin((*this).maybe_builtin_)
        {
            // The self-reference loaded through Codevalue() may also be a builtin
            // and thus viable for a fast load.
            MacroAssembler::LoadRootRelative(
                this as *mut MacroAssembler,
                destination,
                Self::RootRegisterOffsetForBuiltin((*this).maybe_builtin_),
            );
        } else {
            rt::check!(
                Isolate::IsGeneratingEmbeddedBuiltins(Self::isolate(this)),
                V8_Fatal,
                c"isolate()->IsGeneratingEmbeddedBuiltins()"
            );
            // Ensure the given object is in the builtins constants table and fetch its
            // index.
            let builder = Isolate::builtins_constants_table_builder(Self::isolate(this));
            let index =
                BuiltinsConstantsTableBuilder::AddObject(builder, Handle::<Object>::new_T_172::<HeapObject>(object));
            // Slow load from the constants table.
            MacroAssembler::LoadFromConstantsTable(this as *mut MacroAssembler, destination, index as i32);
        }
    }

    pub unsafe fn IndirectLoadExternalReference(this: *mut Self, destination: Register, reference: ExternalReference) {
        rt::check!((*this).root_array_available_, V8_Fatal, c"root_array_available_");
        if Self::IsAddressableThroughRootRegister(Self::isolate(this), &raw const reference) {
            // Some external references can be efficiently loaded as an offset from
            // kRootRegister.
            let offset = Self::RootRegisterOffsetForExternalReference(Self::isolate(this), &raw const reference);
            MacroAssembler::LoadRootRegisterOffset(this as *mut MacroAssembler, destination, offset);
        } else {
            // Otherwise, do a memory load from the external reference table.
            MacroAssembler::LoadRootRelative(
                this as *mut MacroAssembler,
                destination,
                Self::RootRegisterOffsetForExternalReferenceTableEntry(Self::isolate(this), &raw const reference),
            );
        }
    }

    pub unsafe fn RootRegisterOffsetForRootIndex(root_index: RootIndex) -> i32 {
        IsolateData::root_slot_offset(root_index)
    }

    pub unsafe fn RootRegisterOffsetForBuiltin(builtin: Builtin) -> i32 { IsolateData::BuiltinSlotOffset(builtin) }

    /// Returns the root-relative offset to reference.address().
    pub unsafe fn RootRegisterOffsetForExternalReference(
        isolate: *mut Isolate,
        reference: *const ExternalReference,
    ) -> isize {
        if (*reference).IsIsolateFieldId() {
            return ExternalReference::offset_from_root_register(reference) as isize;
        }
        ExternalReference::address(reference).wrapping_sub(Isolate::isolate_root(isolate)) as isize
    }

    /// Returns the root-relative offset to the external reference table entry,
    /// which itself contains reference.address().
    pub unsafe fn RootRegisterOffsetForExternalReferenceTableEntry(
        isolate: *mut Isolate,
        reference: *const ExternalReference,
    ) -> i32 {
        // Encode as an index into the external reference table stored on the
        // isolate.
        rt::local!(encoder, ExternalReferenceEncoder);
        ExternalReferenceEncoder::ctor(encoder, isolate);
        let v = ExternalReferenceEncoder::Encode(encoder, ExternalReference::address(reference));
        rt::check!(!v.is_from_api(), V8_Fatal, c"!v.is_from_api()");
        IsolateData::external_reference_table_offset()
            .wrapping_add(ExternalReferenceTable::OffsetOfEntry(v.index()) as i32)
    }

    /// An address is addressable through kRootRegister if it is located within
    /// isolate->root_register_addressable_region().
    pub unsafe fn IsAddressableThroughRootRegister(isolate: *mut Isolate, reference: *const ExternalReference) -> bool {
        if (*reference).IsIsolateFieldId() {
            return true;
        }
        if isolate.is_null() {
            return false;
        }
        let address = ExternalReference::address(reference);
        Isolate::root_register_addressable_region(isolate).contains(address)
    }

    pub unsafe fn ReadOnlyRootPtr_Isolate_ptr(index: RootIndex, isolate: *mut Isolate) -> u32 {
        let obj = Isolate::root(isolate, index);
        rt::check!(IsHeapObject(obj), V8_Fatal, c"IsHeapObject(obj)");
        V8HeapCompressionSchemeImpl::<MainCage>::CompressObject(obj.base.ptr())
    }

    pub unsafe fn ReadOnlyRootPtr(this: *mut Self, index: RootIndex) -> u32 {
        Self::ReadOnlyRootPtr_Isolate_ptr(index, (*this).isolate_)
    }
}

/// Common base class for platform-specific MacroAssemblers containing
/// platform-independent bits.
/// TODO(victorgomes): We should use LocalIsolate instead of Isolate in the
/// methods of this class.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerBase {
    pub base: Assembler,
    pub isolate_: *mut Isolate,
    /// This handle will be patched with the code object on installation.
    pub code_object_: Handle<HeapObject>,
    /// Whether kRootRegister has been initialized.
    pub root_array_available_: bool,
    /// Emit a C call to abort instead of a runtime call.
    pub hard_abort_: bool,
    pub has_frame_: bool,
    /// The sandboxing mode of the generated code.
    ///
    /// By default, we assume that the generated code runs sandboxed (e.g. when
    /// generating JS- or Wasm code at runtime) but we will update this for
    /// example when generating code for an unsandboxed builtin.
    pub sandboxing_mode_: CodeSandboxingMode,
    /// May be set while generating builtins.
    pub maybe_builtin_: Builtin,
    pub comment_depth_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerBase_vtable {
    pub destroy: unsafe fn(*mut MacroAssemblerBase),
    pub delete: unsafe fn(*mut MacroAssemblerBase),
    pub AbortedCodeGeneration: unsafe fn(*mut MacroAssemblerBase),
    pub PatchInHeapNumberRequest: unsafe fn(*mut MacroAssemblerBase, usize, usize),
    pub LoadFromConstantsTable: unsafe fn(*mut MacroAssemblerBase, u8, i32),
    pub LoadRootRegisterOffset: unsafe fn(*mut MacroAssemblerBase, u8, isize),
    pub LoadRootRelative: unsafe fn(*mut MacroAssemblerBase, u8, i32),
    pub StoreRootRelative: unsafe fn(*mut MacroAssemblerBase, i32, u8),
    pub LoadRoot: unsafe fn(*mut MacroAssemblerBase, u8, RootIndex),
}

pub static MacroAssemblerBase_VTABLE: rt::Const<(rt::VTable<MacroAssemblerBase_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MacroAssemblerBase_vtable {
            destroy: MacroAssemblerBase::dtor,
            delete: |p0| unsafe {
                MacroAssemblerBase::dtor(p0);
                Malloced::op_delete(p0 as *mut rt::c_void);
            },
            AbortedCodeGeneration: |p0| unsafe { AssemblerBase::AbortedCodeGeneration(p0 as *mut AssemblerBase) },
            PatchInHeapNumberRequest: |p0, p1, p2| unsafe {
                Assembler::PatchInHeapNumberRequest(p0 as *mut Assembler, p1, rt::same_bytes(p2))
            },
            LoadFromConstantsTable: |p0, p1, p2| rt::pure_virtual(),
            LoadRootRegisterOffset: |p0, p1, p2| rt::pure_virtual(),
            LoadRootRelative: |p0, p1, p2| rt::pure_virtual(),
            StoreRootRelative: |p0, p1, p2| rt::pure_virtual(),
            LoadRoot: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

impl MacroAssemblerBase {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Assembler::dtor(this as *mut Assembler); }

    /// Constructors are declared public to inherit them in derived classes
    /// with `using` directive.
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        create_code_object: StrongAlias<CodeObjectRequiredTag, bool>,
        mut buffer: unique_ptr_AssemblerBuffer,
    ) {
        let _buffer = rt::guard(&raw mut buffer);
        Self::ctor_AssemblerOptions_ref(
            this,
            isolate,
            &AssemblerOptions::Default_(isolate),
            create_code_object,
            unique_ptr_AssemblerBuffer::new(&raw mut buffer),
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_Isolate_ptr_variant_Zone_ptr_AccountingAllocato_a9a45(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: variant_Zone_ptr_AccountingAllocator_ptr,
        create_code_object: StrongAlias<CodeObjectRequiredTag, bool>,
        mut buffer: unique_ptr_AssemblerBuffer,
    ) {
        let _buffer = rt::guard(&raw mut buffer);
        Self::internal_ctor_Isolate_ptr_variant_Zone_ptr_AccountingAllocato_4597b(
            this,
            isolate,
            zone,
            AssemblerOptions::Default_(isolate),
            create_code_object,
            unique_ptr_AssemblerBuffer::new(&raw mut buffer),
        );
    }

    /// For isolate-less users.
    #[inline]
    pub unsafe fn ctor_variant_Zone_ptr_AccountingAllocator_ptr_Assemb(
        this: *mut Self,
        zone: variant_Zone_ptr_AccountingAllocator_ptr,
        options: AssemblerOptions,
        create_code_object: StrongAlias<CodeObjectRequiredTag, bool>,
        mut buffer: unique_ptr_AssemblerBuffer,
    ) {
        let _buffer = rt::guard(&raw mut buffer);
        Self::internal_ctor_Isolate_ptr_variant_Zone_ptr_AccountingAllocato_4597b(
            this,
            std::ptr::null_mut::<Isolate>(),
            zone,
            options,
            create_code_object,
            unique_ptr_AssemblerBuffer::new(&raw mut buffer),
        );
    }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate_ }

    #[inline]
    pub unsafe fn CodeObject(this: *const Self) -> Handle<HeapObject> { (*this).code_object_ }

    #[inline]
    pub unsafe fn root_array_available(this: *const Self) -> bool { (*this).root_array_available_ }

    #[inline]
    pub unsafe fn set_root_array_available(this: *mut Self, v: bool) { (*this).root_array_available_ = v; }

    #[inline]
    pub unsafe fn should_abort_hard(this: *const Self) -> bool { (*this).hard_abort_ }

    #[inline]
    pub unsafe fn set_abort_hard(this: *mut Self, v: bool) { (*this).hard_abort_ = v; }

    /// Must be called before generating any code as this affects the sandboxing
    /// mode of the generated code.
    #[inline]
    pub unsafe fn set_builtin(this: *mut Self, builtin: Builtin) {
        (*this).maybe_builtin_ = builtin;
        if builtin != builtin::NoBuiltinId {
            (*this).sandboxing_mode_ = Builtins::SandboxingModeOf(builtin);
        }
    }

    #[inline]
    pub unsafe fn builtin(this: *const Self) -> Builtin { (*this).maybe_builtin_ }

    /// Returns the sandboxing mode of the code being assembled.
    #[inline]
    pub unsafe fn sandboxing_mode(this: *const Self) -> CodeSandboxingMode { (*this).sandboxing_mode_ }

    /// Changes the current sandboxing mode.
    ///
    /// This is used by builtins that need to transition the sandboxing mode for
    /// their execution, such as JSEntry (which changes from unsandboxed to
    /// sandboxed execution mode). It should not be used by any other builtins.
    #[inline]
    pub unsafe fn SetSandboxingModeForCurrentBuiltin(this: *mut Self, mode: CodeSandboxingMode) {
        (*this).sandboxing_mode_ = mode;
    }

    #[inline]
    pub unsafe fn set_has_frame(this: *mut Self, v: bool) { (*this).has_frame_ = v; }

    #[inline]
    pub unsafe fn has_frame(this: *const Self) -> bool { (*this).has_frame_ }

    #[inline]
    pub unsafe fn CanBeImmediate(index: RootIndex) -> bool { RootsTable::IsReadOnly(index) }
}

/// Avoids emitting calls to the {Builtin::kAbort} builtin when emitting
/// debug code during the lifetime of this scope object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HardAbortScope {
    pub assembler_: *mut MacroAssemblerBase,
    pub old_value_: bool,
}

impl rt::Destroy for HardAbortScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut HardAbortScope) { HardAbortScope::dtor(this) }
}

impl HardAbortScope {
    #[inline]
    pub unsafe fn new(assembler: *mut MacroAssemblerBase) -> Self {
        let this = Self { assembler_: assembler, old_value_: MacroAssemblerBase::should_abort_hard(assembler) };
        MacroAssemblerBase::set_abort_hard(this.assembler_, true);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MacroAssemblerBase::set_abort_hard((*this).assembler_, (*this).old_value_); }
}
