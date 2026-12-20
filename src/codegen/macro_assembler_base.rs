// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/macro-assembler-base.cc, src/codegen/macro-assembler-base.h

use std::ptr;
use crate::builtin_definitions::builtin;
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::variant::{UnionZone, __traits, variant_2};
use crate::src::base::logging::check;
use crate::src::base::strong_alias::CodeObjectRequired;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::builtins::constants_table_builder::BuiltinsConstantsTableBuilder;
use crate::src::codegen::assembler::{AssemblerBase, AssemblerBuffer, AssemblerOptions};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::external_reference_encoder::ExternalReferenceEncoder;
use crate::src::codegen::external_reference_table::ExternalReferenceTable;
use crate::src::codegen::x64::assembler_x64::Assembler;
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::codegen::x64::register_x64::Register;
use crate::src::common::ptr_compr::V8HeapCompressionScheme;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::handles::handles::Handle;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::object_predicates::is_heap_object;
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex, RootsTable};
use crate::src::sandbox::code_sandboxing_mode::CodeSandboxingMode;
use crate::src::snapshot::embedded::embedded_data::EmbeddedData;
use crate::src::utils::allocation::Malloced;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;

/// Common base class for platform-specific MacroAssemblers containing
/// platform-independent bits.
/// TODO(victorgomes): We should use LocalIsolate instead of Isolate in the
/// methods of this class.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerBase {
    pub base: Assembler,
    pub isolate: *mut Isolate,
    /// This handle will be patched with the code object on installation.
    pub code_object: Handle<HeapObject>,
    /// Whether ROOT_REGISTER has been initialized.
    pub root_array_available: bool,
    /// Emit a C call to abort instead of a runtime call.
    pub hard_abort: bool,
    pub has_frame: bool,
    /// The sandboxing mode of the generated code.
    ///
    /// By default, we assume that the generated code runs sandboxed (e.g. when
    /// generating JS- or Wasm code at runtime) but we will update this for
    /// example when generating code for an unsandboxed builtin.
    pub sandboxing_mode: CodeSandboxingMode,
    /// May be set while generating builtins.
    pub maybe_builtin: Builtin,
    pub comment_depth: i32,
}

impl MacroAssemblerBase {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Assembler::destroy(this as *mut Assembler); }

    /// Constructors are declared public to inherit them in derived classes
    /// with `using` directive.
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        create_code_object: CodeObjectRequired,
        mut buffer: unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>,
    ) {
        let _buffer = rt::guard(&raw mut buffer);
        Self::construct_with_options(
            this,
            isolate,
            &AssemblerOptions::default(isolate),
            create_code_object,
            unique_ptr::new_move(&raw mut buffer),
        );
    }

    #[inline]
    pub unsafe fn construct_with_zone(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: variant_2<__traits<*mut Zone, *mut AccountingAllocator>, UnionZone>,
        create_code_object: CodeObjectRequired,
        mut buffer: unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>,
    ) {
        let _buffer = rt::guard(&raw mut buffer);
        Self::construct_with_zone_and_options(
            this,
            isolate,
            zone,
            AssemblerOptions::default(isolate),
            create_code_object,
            unique_ptr::new_move(&raw mut buffer),
        );
    }

    /// For isolate-less users.
    #[inline]
    pub unsafe fn construct_with_zone_and_zone(
        this: *mut Self,
        zone: variant_2<__traits<*mut Zone, *mut AccountingAllocator>, UnionZone>,
        options: AssemblerOptions,
        create_code_object: CodeObjectRequired,
        mut buffer: unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>,
    ) {
        let _buffer = rt::guard(&raw mut buffer);
        Self::construct_with_zone_and_options(
            this,
            ptr::null_mut(),
            zone,
            options,
            create_code_object,
            unique_ptr::new_move(&raw mut buffer),
        );
    }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate }

    #[inline]
    // DCHECK(!code_object.is_null());
    pub unsafe fn code_object(this: *const Self) -> Handle<HeapObject> { (*this).code_object }

    #[inline]
    pub unsafe fn root_array_available(this: *const Self) -> bool { (*this).root_array_available }

    #[inline]
    pub unsafe fn set_root_array_available(this: *mut Self, v: bool) { (*this).root_array_available = v; }

    #[inline]
    pub unsafe fn should_abort_hard(this: *const Self) -> bool { (*this).hard_abort }

    #[inline]
    pub unsafe fn set_abort_hard(this: *mut Self, v: bool) { (*this).hard_abort = v; }

    /// Must be called before generating any code as this affects the sandboxing
    /// mode of the generated code.
    #[inline]
    pub unsafe fn set_builtin(this: *mut Self, builtin: Builtin) {
        rt::dcheck!(AssemblerBase::pc_offset(this as *const AssemblerBase) == 0);
        (*this).maybe_builtin = builtin;
        if builtin != builtin::NoBuiltinId {
            (*this).sandboxing_mode = Builtins::SandboxingModeOf(builtin);
        }
    }

    #[inline]
    pub unsafe fn builtin(this: *const Self) -> Builtin { (*this).maybe_builtin }

    /// Returns the sandboxing mode of the code being assembled.
    #[inline]
    pub unsafe fn sandboxing_mode(this: *const Self) -> CodeSandboxingMode { (*this).sandboxing_mode }

    /// Changes the current sandboxing mode.
    ///
    /// This is used by builtins that need to transition the sandboxing mode for
    /// their execution, such as js_entry (which changes from unsandboxed to
    /// sandboxed execution mode). It should not be used by any other builtins.
    #[inline]
    pub unsafe fn set_sandboxing_mode_for_current_builtin(this: *mut Self, mode: CodeSandboxingMode) {
        rt::dcheck!((*this).maybe_builtin != builtin::NoBuiltinId);
        (*this).sandboxing_mode = mode;
    }

    #[inline]
    pub unsafe fn set_has_frame(this: *mut Self, v: bool) { (*this).has_frame = v; }

    #[inline]
    pub unsafe fn has_frame(this: *const Self) -> bool { (*this).has_frame }

    #[inline]
    pub unsafe fn can_be_immediate(index: RootIndex) -> bool { RootsTable::is_read_only(index) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerBaseVtable {
    pub destroy: unsafe fn(*mut MacroAssemblerBase),
    pub delete: unsafe fn(*mut MacroAssemblerBase),
    pub aborted_code_generation: unsafe fn(*mut MacroAssemblerBase),
    pub patch_in_heap_number_request: unsafe fn(*mut MacroAssemblerBase, usize, usize),
    pub load_from_constants_table: unsafe fn(*mut MacroAssemblerBase, u8, i32),
    pub load_root_register_offset: unsafe fn(*mut MacroAssemblerBase, u8, isize),
    pub load_root_relative: unsafe fn(*mut MacroAssemblerBase, u8, i32),
    pub store_root_relative: unsafe fn(*mut MacroAssemblerBase, i32, u8),
    pub load_root: unsafe fn(*mut MacroAssemblerBase, u8, u16),
}

pub static MACRO_ASSEMBLER_BASE_VTABLE: rt::Const<(rt::VTable<MacroAssemblerBaseVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MacroAssemblerBaseVtable {
            destroy: MacroAssemblerBase::destroy,
            delete: |p0| unsafe {
                MacroAssemblerBase::destroy(p0);
                Malloced::operator_delete(p0 as *mut rt::c_void);
            },
            aborted_code_generation: |p0| unsafe { AssemblerBase::aborted_code_generation(p0 as *mut AssemblerBase) },
            patch_in_heap_number_request: |p0, p1, p2| unsafe {
                Assembler::patch_in_heap_number_request(p0 as *mut Assembler, p1, rt::same_bytes(p2))
            },
            load_from_constants_table: |p0, p1, p2| rt::pure_virtual(),
            load_root_register_offset: |p0, p1, p2| rt::pure_virtual(),
            load_root_relative: |p0, p1, p2| rt::pure_virtual(),
            store_root_relative: |p0, p1, p2| rt::pure_virtual(),
            load_root: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

/// Avoids emitting calls to the {Builtin::kAbort} builtin when emitting
/// debug code during the lifetime of this scope object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HardAbortScope {
    pub assembler: *mut MacroAssemblerBase,
    pub old_value: bool,
}

impl HardAbortScope {
    #[inline]
    pub unsafe fn new(assembler: *mut MacroAssemblerBase) -> Self {
        let this = Self { assembler, old_value: MacroAssemblerBase::should_abort_hard(assembler) };
        MacroAssemblerBase::set_abort_hard(this.assembler, true);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MacroAssemblerBase::set_abort_hard((*this).assembler, (*this).old_value); }
}

impl rt::Destroy for HardAbortScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut HardAbortScope) { HardAbortScope::destroy(this) }
}

impl MacroAssemblerBase {
    pub unsafe fn construct_with_options(
        this: *mut Self,
        isolate: *mut Isolate,
        options: *const AssemblerOptions,
        create_code_object: CodeObjectRequired,
        mut buffer: unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>,
    ) {
        let _buffer = rt::guard(&raw mut buffer);
        Self::construct_with_zone_and_options(
            this,
            isolate,
            variant_2::new::<_, *mut AccountingAllocator>(Isolate::allocator(isolate)),
            *options,
            create_code_object,
            unique_ptr::new_move(&raw mut buffer),
        );
    }

    pub unsafe fn construct_with_zone_and_options(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: variant_2<__traits<*mut Zone, *mut AccountingAllocator>, UnionZone>,
        options: AssemblerOptions,
        create_code_object: CodeObjectRequired,
        mut buffer: unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>,
    ) {
        let _buffer = rt::guard(&raw mut buffer);
        Assembler::construct_zone(
            this as *mut Assembler,
            &raw const zone,
            &raw const options,
            unique_ptr::new_move(&raw mut buffer),
        );
        (*this).base.base.vptr = rt::table!(MACRO_ASSEMBLER_BASE_VTABLE);
        (*this).isolate = isolate;
        (*this).code_object = Handle::new();
        (*this).root_array_available = true;
        (*this).hard_abort = false;
        (*this).has_frame = false;
        (*this).sandboxing_mode = CodeSandboxingMode::Sandboxed;
        (*this).maybe_builtin = builtin::NoBuiltinId;
        (*this).comment_depth = 0;
        if *CodeObjectRequired::to_ref(&raw const create_code_object) {
            (*this).code_object = Handle::<HeapObject>::make_heap_object(
                ReadOnlyRoots::from_isolate(isolate).self_reference_marker().base.base,
                isolate,
            );
        }
    }

    pub unsafe fn builtin_entry(this: *mut Self, builtin: Builtin) -> usize {
        rt::dcheck!(Builtins::IsBuiltinId(builtin));
        if !(*this).isolate.is_null() {
            let entry = *Isolate::builtin_entry_table((*this).isolate).offset(Builtins::ToInt(builtin) as isize);
            rt::dcheck!(
                entry
                    == EmbeddedData::instruction_start_of(
                        &EmbeddedData::from_blob_with_isolate((*this).isolate),
                        builtin
                    )
            );
            return entry;
        }
        let d = EmbeddedData::from_blob();
        EmbeddedData::instruction_start_of(&raw const d, builtin)
    }

    /// Loads the given constant or external reference without embedding its direct
    /// pointer. The produced code is isolate-independent.
    pub unsafe fn indirect_load_constant(this: *mut Self, destination: Register, object: Handle<HeapObject>) {
        check!((*this).root_array_available, c"root_array_available_");
        // Before falling back to the (fairly slow) lookup from the constants table,
        // check if any of the fast paths can be applied.

        let mut builtin: Builtin = 0;
        let mut root_index = RootIndex::UndefinedValue;
        if RootsTable::is_root_handle(Isolate::roots_table(Self::isolate(this)), object, &raw mut root_index) {
            // Roots are loaded relative to the root register.
            MacroAssembler::load_root(this as *mut MacroAssembler, destination, root_index);
        } else if Builtins::IsBuiltinHandle(Isolate::builtins(Self::isolate(this)), object, &raw mut builtin) {
            // Similar to roots, builtins may be loaded from the builtins table.
            MacroAssembler::load_root_relative(
                this as *mut MacroAssembler,
                destination,
                Self::root_register_offset_for_builtin(builtin),
            );
        } else if object.base.is_identical_to_handle_base((*this).code_object.base)
            && Builtins::IsBuiltinId((*this).maybe_builtin)
        {
            // The self-reference loaded through Codevalue() may also be a builtin
            // and thus viable for a fast load.
            MacroAssembler::load_root_relative(
                this as *mut MacroAssembler,
                destination,
                Self::root_register_offset_for_builtin((*this).maybe_builtin),
            );
        } else {
            check!(
                Isolate::is_generating_embedded_builtins(Self::isolate(this)),
                c"isolate()->IsGeneratingEmbeddedBuiltins()"
            );
            // Ensure the given object is in the builtins constants table and fetch its
            // index.
            let builder = Isolate::builtins_constants_table_builder(Self::isolate(this));
            let index = BuiltinsConstantsTableBuilder::add_object(builder, Handle::from_handle(object));
            // Slow load from the constants table.
            MacroAssembler::load_from_constants_table(this as *mut MacroAssembler, destination, index as i32);
        }
    }

    pub unsafe fn indirect_load_external_reference(
        this: *mut Self,
        destination: Register,
        reference: ExternalReference,
    ) {
        check!((*this).root_array_available, c"root_array_available_");
        if Self::is_addressable_through_root_register(Self::isolate(this), &raw const reference) {
            // Some external references can be efficiently loaded as an offset from
            // ROOT_REGISTER.
            let offset = Self::root_register_offset_for_external_reference(Self::isolate(this), &raw const reference);
            MacroAssembler::load_root_register_offset(this as *mut MacroAssembler, destination, offset);
        } else {
            // Otherwise, do a memory load from the external reference table.
            MacroAssembler::load_root_relative(
                this as *mut MacroAssembler,
                destination,
                Self::root_register_offset_for_external_reference_table_entry(
                    Self::isolate(this),
                    &raw const reference,
                ),
            );
        }
    }

    pub unsafe fn root_register_offset_for_root_index(root_index: RootIndex) -> i32 {
        IsolateData::root_slot_offset(root_index)
    }

    pub unsafe fn root_register_offset_for_builtin(builtin: Builtin) -> i32 {
        IsolateData::builtin_slot_offset(builtin)
    }

    /// Returns the root-relative offset to reference.address().
    pub unsafe fn root_register_offset_for_external_reference(
        isolate: *mut Isolate,
        reference: *const ExternalReference,
    ) -> isize {
        if (*reference).is_isolate_field_id() {
            return ExternalReference::offset_from_root_register(reference) as isize;
        }
        ExternalReference::address(reference).wrapping_sub(Isolate::isolate_root(isolate)) as isize
    }

    /// Returns the root-relative offset to the external reference table entry,
    /// which itself contains reference.address().
    pub unsafe fn root_register_offset_for_external_reference_table_entry(
        isolate: *mut Isolate,
        reference: *const ExternalReference,
    ) -> i32 {
        // Encode as an index into the external reference table stored on the
        // isolate.
        rt::local!(encoder = ExternalReferenceEncoder::construct(isolate));
        let v = ExternalReferenceEncoder::encode(encoder, ExternalReference::address(reference));
        check!(!v.is_from_api(), c"!v.is_from_api()");
        IsolateData::external_reference_table_offset()
            .wrapping_add(ExternalReferenceTable::offset_of_entry(v.index()) as i32)
    }

    /// An address is addressable through ROOT_REGISTER if it is located within
    /// isolate->root_register_addressable_region().
    pub unsafe fn is_addressable_through_root_register(
        isolate: *mut Isolate,
        reference: *const ExternalReference,
    ) -> bool {
        if (*reference).is_isolate_field_id() {
            return true;
        }
        if isolate.is_null() {
            return false;
        }
        let address = ExternalReference::address(reference);
        Isolate::root_register_addressable_region(isolate).contains(address)
    }

    pub unsafe fn read_only_root_ptr_with_isolate(index: RootIndex, isolate: *mut Isolate) -> u32 {
        rt::dcheck!(Self::can_be_immediate(index));
        let obj = Isolate::root(isolate, index);
        check!(is_heap_object(obj), c"IsHeapObject(obj)");
        V8HeapCompressionScheme::compress_object(obj.base.ptr())
    }

    pub unsafe fn read_only_root_ptr(this: *mut Self, index: RootIndex) -> u32 {
        Self::read_only_root_ptr_with_isolate(index, (*this).isolate)
    }
}
