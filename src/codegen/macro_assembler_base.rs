// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/macro-assembler-base.cc, src/codegen/macro-assembler-base.h

use std::ptr;
use crate::builtin_definitions::builtin;
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::variant::{UnionZone, __traits_2, variant_3};
use crate::src::base::logging::check;
use crate::src::base::strong_alias::CodeObjectRequired;
use crate::src::builtins::builtins::{Builtin, Builtins};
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
use crate::src::handles::handles::{Handle, Handle_2};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::object_predicates::is_heap_object;
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex, RootsTable};
use crate::src::sandbox::code_sandboxing_mode::CodeSandboxingMode;
use crate::src::snapshot::embedded::embedded_data::EmbeddedData;
use crate::src::utils::allocation::Malloced;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

/// Common base class for platform-specific MacroAssemblers containing
/// platform-independent bits.
/// TODO(victorgomes): We should use LocalIsolate instead of Isolate in the
/// methods of this class.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerBase {
    pub base: Assembler,
    pub isolate: Ptr<Isolate>,
    /// This handle will be patched with the code object on installation.
    pub code_object: Handle_2<HeapObject>,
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

rt::derives!(MacroAssemblerBase, base: Assembler);

impl MacroAssemblerBase {
    #[inline]
    pub unsafe fn destroy(&self) { Assembler::destroy(self); }

    /// Constructors are declared public to inherit them in derived classes
    /// with `using` directive.
    #[inline]
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        create_code_object: CodeObjectRequired,
        mut buffer: unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>,
    ) {
        let _buffer = rt::guard(buffer.p());
        self.construct_with_options(
            isolate,
            Ptr::to(&mut AssemblerOptions::default(isolate)),
            create_code_object,
            unique_ptr::new_move(buffer.p()),
        );
    }

    #[inline]
    pub unsafe fn construct_with_zone(
        &self,
        isolate: Ptr<Isolate>,
        zone: variant_3<__traits_2<Ptr<Zone>, Ptr<AccountingAllocator>>, UnionZone>,
        create_code_object: CodeObjectRequired,
        mut buffer: unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>,
    ) {
        let _buffer = rt::guard(buffer.p());
        self.construct_with_zone_and_options(
            isolate,
            zone,
            AssemblerOptions::default(isolate),
            create_code_object,
            unique_ptr::new_move(buffer.p()),
        );
    }

    /// For isolate-less users.
    #[inline]
    pub unsafe fn construct_with_zone_and_zone(
        &self,
        zone: variant_3<__traits_2<Ptr<Zone>, Ptr<AccountingAllocator>>, UnionZone>,
        options: AssemblerOptions,
        create_code_object: CodeObjectRequired,
        mut buffer: unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>,
    ) {
        let _buffer = rt::guard(buffer.p());
        self.construct_with_zone_and_options(
            Ptr::null(),
            zone,
            options,
            create_code_object,
            unique_ptr::new_move(buffer.p()),
        );
    }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.isolate }

    #[inline]
    // DCHECK(!code_object.is_null());
    pub unsafe fn code_object(&self) -> Handle_2<HeapObject> { self.code_object }

    #[inline]
    pub unsafe fn root_array_available(&self) -> bool { self.root_array_available }

    #[inline]
    pub unsafe fn set_root_array_available(&self, v: bool) { self.m().root_array_available = v; }

    #[inline]
    pub unsafe fn should_abort_hard(&self) -> bool { self.hard_abort }

    #[inline]
    pub unsafe fn set_abort_hard(&self, v: bool) { self.m().hard_abort = v; }

    /// Must be called before generating any code as this affects the sandboxing
    /// mode of the generated code.
    #[inline]
    pub unsafe fn set_builtin(&self, builtin: Builtin) {
        rt::dcheck!(AssemblerBase::pc_offset(self) == 0);
        self.m().maybe_builtin = builtin;
        if builtin != builtin::NoBuiltinId {
            self.m().sandboxing_mode = Builtins::SandboxingModeOf(builtin);
        }
    }

    #[inline]
    pub unsafe fn builtin(&self) -> Builtin { self.maybe_builtin }

    /// Returns the sandboxing mode of the code being assembled.
    #[inline]
    pub unsafe fn sandboxing_mode(&self) -> CodeSandboxingMode { self.sandboxing_mode }

    /// Changes the current sandboxing mode.
    ///
    /// This is used by builtins that need to transition the sandboxing mode for
    /// their execution, such as js_entry (which changes from unsandboxed to
    /// sandboxed execution mode). It should not be used by any other builtins.
    #[inline]
    pub unsafe fn set_sandboxing_mode_for_current_builtin(&self, mode: CodeSandboxingMode) {
        rt::dcheck!(self.maybe_builtin != builtin::NoBuiltinId);
        self.m().sandboxing_mode = mode;
    }

    #[inline]
    pub unsafe fn set_has_frame(&self, v: bool) { self.m().has_frame = v; }

    #[inline]
    pub unsafe fn has_frame(&self) -> bool { self.has_frame }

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
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                Malloced::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            aborted_code_generation: |p0| unsafe { Ptr::new(p0 as *mut AssemblerBase).aborted_code_generation() },
            patch_in_heap_number_request: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Assembler).patch_in_heap_number_request(p1, rt::same_bytes(p2))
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
    pub assembler: Ptr<MacroAssemblerBase>,
    pub old_value: bool,
}

impl HardAbortScope {
    #[inline]
    pub unsafe fn new(assembler: Ptr<MacroAssemblerBase>) -> Self {
        let this = Self { assembler, old_value: assembler.should_abort_hard() };
        this.assembler.set_abort_hard(true);
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.assembler.set_abort_hard(self.old_value); }
}

impl rt::Destroy for HardAbortScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut HardAbortScope) { HardAbortScope::destroy(&*this) }
}

impl MacroAssemblerBase {
    pub unsafe fn construct_with_options(
        &self,
        isolate: Ptr<Isolate>,
        options: Ptr<AssemblerOptions>,
        create_code_object: CodeObjectRequired,
        mut buffer: unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>,
    ) {
        let _buffer = rt::guard(buffer.p());
        self.construct_with_zone_and_options(
            isolate,
            variant_3::new::<_, Ptr<AccountingAllocator>>(isolate.allocator()),
            *options,
            create_code_object,
            unique_ptr::new_move(buffer.p()),
        );
    }

    pub unsafe fn construct_with_zone_and_options(
        &self,
        isolate: Ptr<Isolate>,
        zone: variant_3<__traits_2<Ptr<Zone>, Ptr<AccountingAllocator>>, UnionZone>,
        options: AssemblerOptions,
        create_code_object: CodeObjectRequired,
        mut buffer: unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>,
    ) {
        let _buffer = rt::guard(buffer.p());
        Assembler::construct_zone(self, zone.p(), options.p(), unique_ptr::new_move(buffer.p()));
        self.m().vptr = Ptr::new(rt::table!(MACRO_ASSEMBLER_BASE_VTABLE));
        self.m().isolate = isolate;
        self.m().code_object = Handle_2::<HeapObject>::new();
        self.m().root_array_available = true;
        self.m().hard_abort = false;
        self.m().has_frame = false;
        self.m().sandboxing_mode = CodeSandboxingMode::Sandboxed;
        self.m().maybe_builtin = builtin::NoBuiltinId;
        self.m().comment_depth = 0;
        if *create_code_object.to_ref() {
            self.m().code_object = Handle_2::<HeapObject>::make_heap_object(
                ReadOnlyRoots::from_isolate(isolate).self_reference_marker().base.base,
                isolate,
            );
        }
    }

    pub unsafe fn builtin_entry(&self, builtin: Builtin) -> usize {
        rt::dcheck!(Builtins::IsBuiltinId(builtin));
        if !self.isolate.is_null() {
            let entry = *self.isolate.builtin_entry_table().offset(Builtins::ToInt(builtin) as isize);
            rt::dcheck!(entry == EmbeddedData::from_blob_with_isolate(self.isolate).instruction_start_of(builtin));
            return entry;
        }
        let d = EmbeddedData::from_blob();
        d.instruction_start_of(builtin)
    }

    /// Loads the given constant or external reference without embedding its direct
    /// pointer. The produced code is isolate-independent.
    pub unsafe fn indirect_load_constant(&self, destination: Register, object: Handle_2<HeapObject>) {
        check!(self.root_array_available, c"root_array_available_");
        // Before falling back to the (fairly slow) lookup from the constants table,
        // check if any of the fast paths can be applied.

        let mut builtin: Builtin = 0;
        let mut root_index = RootIndex::UndefinedValue;
        if self.isolate().roots_table().is_root_handle(object, root_index.p()) {
            // Roots are loaded relative to the root register.
            self.p().cast::<MacroAssembler>().load_root(destination, root_index);
        } else if self.isolate().builtins().IsBuiltinHandle(object, builtin.p()) {
            // Similar to roots, builtins may be loaded from the builtins table.
            self.p()
                .cast::<MacroAssembler>()
                .load_root_relative(destination, Self::root_register_offset_for_builtin(builtin));
        } else if object.base.is_identical_to_handle_base(self.code_object.base)
            && Builtins::IsBuiltinId(self.maybe_builtin)
        {
            // The self-reference loaded through Codevalue() may also be a builtin
            // and thus viable for a fast load.
            self.p()
                .cast::<MacroAssembler>()
                .load_root_relative(destination, Self::root_register_offset_for_builtin(self.maybe_builtin));
        } else {
            check!(self.isolate().is_generating_embedded_builtins(), c"isolate()->IsGeneratingEmbeddedBuiltins()");
            // Ensure the given object is in the builtins constants table and fetch its
            // index.
            let builder = self.isolate().builtins_constants_table_builder();
            let index = builder.add_object(Handle::from_handle(object));
            // Slow load from the constants table.
            self.p().cast::<MacroAssembler>().load_from_constants_table(destination, index as i32);
        }
    }

    pub unsafe fn indirect_load_external_reference(&self, destination: Register, reference: ExternalReference) {
        check!(self.root_array_available, c"root_array_available_");
        if Self::is_addressable_through_root_register(self.isolate(), reference.p()) {
            // Some external references can be efficiently loaded as an offset from
            // ROOT_REGISTER.
            let offset = Self::root_register_offset_for_external_reference(self.isolate(), reference.p());
            self.p().cast::<MacroAssembler>().load_root_register_offset(destination, offset);
        } else {
            // Otherwise, do a memory load from the external reference table.
            self.p().cast::<MacroAssembler>().load_root_relative(
                destination,
                Self::root_register_offset_for_external_reference_table_entry(self.isolate(), reference.p()),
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
        isolate: Ptr<Isolate>,
        reference: Ptr<ExternalReference>,
    ) -> isize {
        if reference.is_isolate_field_id() {
            return reference.offset_from_root_register() as isize;
        }
        reference.address().wrapping_sub(isolate.isolate_root()) as isize
    }

    /// Returns the root-relative offset to the external reference table entry,
    /// which itself contains reference.address().
    pub unsafe fn root_register_offset_for_external_reference_table_entry(
        isolate: Ptr<Isolate>,
        reference: Ptr<ExternalReference>,
    ) -> i32 {
        // Encode as an index into the external reference table stored on the
        // isolate.
        rt::local!(encoder = ExternalReferenceEncoder::construct(isolate));
        let v = encoder.encode(reference.address());
        check!(!v.is_from_api(), c"!v.is_from_api()");
        IsolateData::external_reference_table_offset()
            .wrapping_add(ExternalReferenceTable::offset_of_entry(v.index()) as i32)
    }

    /// An address is addressable through ROOT_REGISTER if it is located within
    /// isolate->root_register_addressable_region().
    pub unsafe fn is_addressable_through_root_register(
        isolate: Ptr<Isolate>,
        reference: Ptr<ExternalReference>,
    ) -> bool {
        if reference.is_isolate_field_id() {
            return true;
        }
        if isolate.is_null() {
            return false;
        }
        let address = reference.address();
        isolate.root_register_addressable_region().contains(address)
    }

    pub unsafe fn read_only_root_ptr_with_isolate(index: RootIndex, isolate: Ptr<Isolate>) -> u32 {
        rt::dcheck!(Self::can_be_immediate(index));
        let obj = isolate.root(index);
        check!(is_heap_object(obj), c"IsHeapObject(obj)");
        V8HeapCompressionScheme::compress_object(obj.ptr())
    }

    pub unsafe fn read_only_root_ptr(&self, index: RootIndex) -> u32 {
        Self::read_only_root_ptr_with_isolate(index, self.isolate)
    }
}
