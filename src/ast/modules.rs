// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ast/modules.cc, src/ast/modules.h

use crate::include::v8_callbacks::ModuleImportPhase;
use crate::lib::functional::less;
use crate::lib::map::{MapAstRawString, ne, ne_tree_const_iterator};
use crate::lib::set::SetAstModuleRequest;
use crate::lib::utility::make_pair;
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::ast::scopes::ModuleScope;
use crate::src::base::logging::v8_fatal;
use crate::src::common::globals::{AllocationHint, AllocationType};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, DirectHandleString, Handle, Handle_2, handle, handle_local_isolate};
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::{ModuleRequest, SourceTextModuleInfo, SourceTextModuleInfoEntry};
use crate::src::objects::string::String;
use crate::src::objects::tagged::TaggedObject;
use crate::src::objects::union::Union;
use crate::src::parsing::import_attributes::ImportAttributes;
use crate::src::parsing::pending_compilation_error_handler::PendingCompilationErrorHandler;
use crate::src::parsing::scanner::ScannerLocation;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneMap, ZoneMultimap, ZoneSetAstModuleRequest, ZoneVector};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleDescriptor {
    pub module_requests: ZoneSetAstModuleRequest,
    pub special_exports: ZoneVector<Ptr<SourceTextModuleDescriptorEntry>>,
    pub namespace_imports: ZoneMap<Ptr<AstRawString>, Ptr<SourceTextModuleDescriptorEntry>, AstRawStringComparer>,
    pub regular_exports: ZoneMultimap,
    pub regular_imports: ZoneMap<Ptr<AstRawString>, Ptr<SourceTextModuleDescriptorEntry>, AstRawStringComparer>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleDescriptorEntry {
    pub location: ScannerLocation,
    pub export_name: Ptr<AstRawString>,
    pub local_name: Ptr<AstRawString>,
    pub import_name: Ptr<AstRawString>,
    /// The module_request value records the order in which modules are
    /// requested. It also functions as an index into the SourceTextModuleInfo's
    /// array of module specifiers and into the Module's array of requested
    /// modules.  A negative value means no module request.
    pub module_request: i32,
    /// Import/export entries that are associated with a MODULE-allocated
    /// variable (i.e. regular_imports and regular_exports after Validate) use
    /// the cell_index value to encode the location of their cell.  During
    /// variable allocation, this will be be copied into the variable's index
    /// field.
    /// Entries that are not associated with a MODULE-allocated variable have
    /// get_cell_index_kind(cell_index) == kInvalid.
    pub cell_index: i32,
}

impl SourceTextModuleDescriptorEntry {
    /// TODO(neis): Remove local_name component?
    #[inline]
    pub unsafe fn new(loc: ScannerLocation) -> Self {
        Self {
            location: loc,
            export_name: Ptr::null(),
            local_name: Ptr::null(),
            import_name: Ptr::null(),
            module_request: -1,
            cell_index: 0,
        }
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CellIndexKind {
    Invalid,
    Export,
    Import,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstModuleRequest {
    pub specifier: Ptr<AstRawString>,
    pub phase: ModuleImportPhase,
    pub import_attributes: Ptr<ImportAttributes>,
    /// The JS source code position of the request, used for reporting errors.
    pub position: i32,
    /// The index at which we will place the request in SourceTextModuleInfo's
    /// module_requests FixedArray.
    pub index: i32,
}

impl AstModuleRequest {
    #[inline]
    pub unsafe fn new(
        specifier: Ptr<AstRawString>,
        phase: ModuleImportPhase,
        import_attributes: Ptr<ImportAttributes>,
        position: i32,
        index: i32,
    ) -> Self {
        Self { specifier, phase, import_attributes, position, index }
    }

    #[inline]
    pub unsafe fn specifier(&self) -> Ptr<AstRawString> { self.specifier }

    #[inline]
    pub unsafe fn import_attributes(&self) -> Ptr<ImportAttributes> { self.import_attributes }

    #[inline]
    pub unsafe fn phase(&self) -> ModuleImportPhase { self.phase }

    #[inline]
    pub unsafe fn position(&self) -> i32 { self.position }

    #[inline]
    pub unsafe fn index(&self) -> i32 { self.index }
}

/// Custom content-based comparer for the below maps, to keep them stable
/// across parses.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstRawStringComparer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleRequestComparer {
    pub _empty: u8,
}

impl SourceTextModuleDescriptor {
    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>) {
        self.module_requests.construct(zone);
        self.m().special_exports = ZoneVector::<Ptr<SourceTextModuleDescriptorEntry>>::new(zone);
        self.namespace_imports.construct(zone);
        self.regular_exports.construct(zone);
        self.regular_imports.construct(zone);
    }

    /// Module requests.
    #[inline]
    pub unsafe fn module_requests(&self) -> Ptr<ZoneSetAstModuleRequest> { self.module_requests.p() }

    /// Namespace imports.
    #[inline]
    pub unsafe fn namespace_imports(
        &self,
    ) -> Ptr<ZoneMap<Ptr<AstRawString>, Ptr<SourceTextModuleDescriptorEntry>, AstRawStringComparer>> {
        self.namespace_imports.p()
    }

    /// All the remaining imports, indexed by local name.
    #[inline]
    pub unsafe fn regular_imports(
        &self,
    ) -> Ptr<ZoneMap<Ptr<AstRawString>, Ptr<SourceTextModuleDescriptorEntry>, AstRawStringComparer>> {
        self.regular_imports.p()
    }

    /// Star exports and explicitly indirect exports.
    #[inline]
    pub unsafe fn special_exports(&self) -> Ptr<ZoneVector<Ptr<SourceTextModuleDescriptorEntry>>> {
        self.special_exports.p()
    }

    /// All the remaining exports, indexed by local name.
    /// After canonicalization (see Validate), these are exactly the local exports.
    #[inline]
    pub unsafe fn regular_exports(&self) -> Ptr<ZoneMultimap> { self.regular_exports.p() }

    #[inline]
    pub unsafe fn add_regular_export(&self, mut entry: Ptr<SourceTextModuleDescriptorEntry>) {
        rt::dcheck!(!entry.export_name.is_null());
        rt::dcheck!(!entry.local_name.is_null());
        rt::dcheck!(entry.import_name.is_null());
        rt::dcheck!(entry.module_request < 0);
        self.regular_exports.emplace(entry.local_name.p(), entry.p());
    }

    #[inline]
    pub unsafe fn add_special_export(&self, entry: Ptr<SourceTextModuleDescriptorEntry>, zone: Ptr<Zone>) {
        rt::dcheck!(entry.local_name.is_null());
        rt::dcheck!(0 <= entry.module_request);
        self.special_exports.push_back_copy(entry.p());
    }

    #[inline]
    // DCHECK_NOT_NULL(entry->import_name);
    // DCHECK_NOT_NULL(entry->local_name);
    // DCHECK_NULL(entry->export_name);
    // DCHECK_LE(0, entry->module_request);
    pub unsafe fn add_regular_import(&self, mut entry: Ptr<SourceTextModuleDescriptorEntry>) -> bool {
        self.regular_imports.emplace_ref(entry.local_name.p(), entry.p()).second
    }

    #[inline]
    // DCHECK_NULL(entry->import_name);
    // DCHECK_NULL(entry->export_name);
    // DCHECK_NOT_NULL(entry->local_name);
    // DCHECK_LE(0, entry->module_request);
    pub unsafe fn add_namespace_import(
        &self,
        mut entry: Ptr<SourceTextModuleDescriptorEntry>,
        zone: Ptr<Zone>,
    ) -> bool {
        self.namespace_imports.emplace_ref(entry.local_name.p(), entry.p()).second
    }

    #[inline]
    pub unsafe fn add_module_request(
        &self,
        specifier: Ptr<AstRawString>,
        import_phase: ModuleImportPhase,
        import_attributes: Ptr<ImportAttributes>,
        specifier_loc: ScannerLocation,
        zone: Ptr<Zone>,
    ) -> i32 {
        rt::dcheck!(!specifier.is_null());
        let module_requests_count = SetAstModuleRequest::size(&self.module_requests) as i32;
        let it = SetAstModuleRequest::insert(
            &self.module_requests,
            Ptr::to(&mut zone.make(AstModuleRequest::new(
                specifier,
                import_phase,
                import_attributes,
                specifier_loc.beg_pos,
                module_requests_count,
            ))),
        )
        .first;
        (*it.deref()).index()
    }
}

impl AstRawStringComparer {
    pub unsafe fn call(&self, lhs: Ptr<AstRawString>, rhs: Ptr<AstRawString>) -> bool {
        AstRawString::compare(lhs, rhs) < 0
    }
}

impl ModuleRequestComparer {
    pub unsafe fn call(&self, lhs: Ptr<AstModuleRequest>, rhs: Ptr<AstModuleRequest>) -> bool {
        let specifier_comparison = AstRawString::compare(lhs.specifier(), rhs.specifier());
        if specifier_comparison != 0 {
            return specifier_comparison < 0;
        }
        let lhs_it = MapAstRawString::cbegin(&*lhs.import_attributes());
        let rhs_it = MapAstRawString::cbegin(&*rhs.import_attributes());
        while ne_tree_const_iterator(lhs_it, MapAstRawString::cend(&*lhs.import_attributes()))
            && ne_tree_const_iterator(rhs_it, MapAstRawString::cend(&*rhs.import_attributes()))
        {
            let assertion_key_comparison = AstRawString::compare(lhs_it.first, rhs_it.first);
            if assertion_key_comparison != 0 {
                return assertion_key_comparison < 0;
            }
            let assertion_value_comparison = AstRawString::compare(lhs_it.second.first, rhs_it.second.first);
            if assertion_value_comparison != 0 {
                return assertion_value_comparison < 0;
            }
            lhs_it.inc();
            rhs_it.inc();
        }
        if MapAstRawString::size(&*lhs.import_attributes()) != MapAstRawString::size(&*rhs.import_attributes()) {
            return MapAstRawString::size(&*lhs.import_attributes()) < MapAstRawString::size(&*rhs.import_attributes());
        }
        if lhs.phase() != rhs.phase() {
            return (lhs.phase() as i32) < rhs.phase() as i32;
        }
        false
    }
}

impl SourceTextModuleDescriptor {
    // The following Add* methods are high-level convenience functions for use by
    // the parser.

    /// import x from "foo.js";
    /// import {x} from "foo.js";
    /// import {x as y} from "foo.js";
    pub unsafe fn add_import(
        &self,
        import_name: Ptr<AstRawString>,
        local_name: Ptr<AstRawString>,
        specifier: Ptr<AstRawString>,
        import_phase: ModuleImportPhase,
        import_attributes: Ptr<ImportAttributes>,
        loc: ScannerLocation,
        specifier_loc: ScannerLocation,
        zone: Ptr<Zone>,
    ) -> bool {
        let entry = zone.make(SourceTextModuleDescriptorEntry::new(loc));
        entry.m().local_name = local_name;
        entry.m().import_name = import_name;
        entry.m().module_request =
            self.add_module_request(specifier, import_phase, import_attributes, specifier_loc, zone);
        self.add_regular_import(entry)
    }

    /// import * as x from "foo.js";
    pub unsafe fn add_star_import(
        &self,
        local_name: Ptr<AstRawString>,
        specifier: Ptr<AstRawString>,
        import_phase: ModuleImportPhase,
        import_attributes: Ptr<ImportAttributes>,
        loc: ScannerLocation,
        specifier_loc: ScannerLocation,
        zone: Ptr<Zone>,
    ) -> bool {
        let entry = zone.make(SourceTextModuleDescriptorEntry::new(loc));
        entry.m().local_name = local_name;
        entry.m().module_request =
            self.add_module_request(specifier, import_phase, import_attributes, specifier_loc, zone);
        self.add_namespace_import(entry, zone)
    }

    /// import "foo.js";
    /// import {} from "foo.js";
    /// export {} from "foo.js";  (sic!)
    pub unsafe fn add_empty_import(
        &self,
        specifier: Ptr<AstRawString>,
        import_attributes: Ptr<ImportAttributes>,
        specifier_loc: ScannerLocation,
        zone: Ptr<Zone>,
    ) {
        self.add_module_request(specifier, ModuleImportPhase::Evaluation, import_attributes, specifier_loc, zone);
    }

    /// export {x};
    /// export {x as y};
    /// export VariableStatement
    /// export Declaration
    /// export default ...
    pub unsafe fn add_export(
        &self,
        local_name: Ptr<AstRawString>,
        export_name: Ptr<AstRawString>,
        loc: ScannerLocation,
        zone: Ptr<Zone>,
    ) {
        let entry = zone.make(SourceTextModuleDescriptorEntry::new(loc));
        entry.m().export_name = export_name;
        entry.m().local_name = local_name;
        self.add_regular_export(entry);
    }

    /// export {x} from "foo.js";
    /// export {x as y} from "foo.js";
    pub unsafe fn add_export_ast_raw_string(
        &self,
        import_name: Ptr<AstRawString>,
        export_name: Ptr<AstRawString>,
        specifier: Ptr<AstRawString>,
        import_attributes: Ptr<ImportAttributes>,
        loc: ScannerLocation,
        specifier_loc: ScannerLocation,
        zone: Ptr<Zone>,
    ) {
        rt::dcheck!(!import_name.is_null());
        rt::dcheck!(!export_name.is_null());
        let entry = zone.make(SourceTextModuleDescriptorEntry::new(loc));
        entry.m().export_name = export_name;
        entry.m().import_name = import_name;
        entry.m().module_request =
            self.add_module_request(specifier, ModuleImportPhase::Evaluation, import_attributes, specifier_loc, zone);
        self.add_special_export(entry, zone);
    }

    /// export * from "foo.js";
    pub unsafe fn add_star_export(
        &self,
        specifier: Ptr<AstRawString>,
        import_attributes: Ptr<ImportAttributes>,
        loc: ScannerLocation,
        specifier_loc: ScannerLocation,
        zone: Ptr<Zone>,
    ) {
        let entry = zone.make(SourceTextModuleDescriptorEntry::new(loc));
        entry.m().module_request =
            self.add_module_request(specifier, ModuleImportPhase::Evaluation, import_attributes, specifier_loc, zone);
        self.add_special_export(entry, zone);
    }
}

pub unsafe fn to_string_or_undefined_isolate(
    isolate: Ptr<Isolate>,
    s: Ptr<AstRawString>,
) -> Handle<Union<String, Undefined>> {
    if s.is_null() {
        return Handle::from_handle(isolate.factory().undefined_value());
    }
    Handle::from_handle(s.string())
}

pub unsafe fn to_string_or_undefined_local_isolate(
    isolate: Ptr<LocalIsolate>,
    s: Ptr<AstRawString>,
) -> Handle<Union<String, Undefined>> {
    if s.is_null() {
        return Handle::from_handle(isolate.factory().undefined_value());
    }
    Handle::from_handle(s.string())
}

rt::forward!(Ptr<Isolate> as ToStringOrUndefined: to_string_or_undefined(isolate: Self, s: Ptr<AstRawString>) -> Handle<Union<String, Undefined>> = to_string_or_undefined_isolate);
rt::forward!(Ptr<LocalIsolate> as ToStringOrUndefined: to_string_or_undefined(isolate: Self, s: Ptr<AstRawString>) -> Handle<Union<String, Undefined>> = to_string_or_undefined_local_isolate);

impl AstModuleRequest {
    pub unsafe fn serialize_isolate(&self, isolate: Ptr<Isolate>) -> DirectHandle<ModuleRequest> {
        // The import attributes will be stored in this array in the form:
        // [key1, value1, location1, key2, value2, location2, ...]
        let import_attributes_array = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
            MapAstRawString::size(&*self.import_attributes()).wrapping_mul(ModuleRequest::ATTRIBUTE_ENTRY_SIZE) as u32,
            AllocationType::Old,
            AllocationHint::new(),
        ));
        let raw_import_attributes = import_attributes_array.deref();
        let mut i: i32 = 0;
        let iter = MapAstRawString::cbegin(&*self.import_attributes());
        while ne_tree_const_iterator(iter, MapAstRawString::cend(&*self.import_attributes())) {
            raw_import_attributes.set_value(
                i as u32,
                TaggedObject::from_tagged_impl(iter.first.string().deref().base.base),
                DEFAULT_MODE,
            );
            raw_import_attributes.set_value(
                i.wrapping_add(1) as u32,
                TaggedObject::from_tagged_impl(iter.second.first.string().deref().base.base),
                DEFAULT_MODE,
            );
            raw_import_attributes.set(i.wrapping_add(2) as u32, Smi::from_int(iter.second.second.beg_pos));
            iter.inc();
            i = i.wrapping_add(ModuleRequest::ATTRIBUTE_ENTRY_SIZE as i32);
        }
        DirectHandle::from_handle(ModuleRequest::make_isolate(
            isolate,
            DirectHandle::from_handle_internalized_string(self.specifier().string()),
            self.phase,
            import_attributes_array,
            self.position(),
        ))
    }

    pub unsafe fn serialize_local_isolate(&self, isolate: Ptr<LocalIsolate>) -> DirectHandle<ModuleRequest> {
        // The import attributes will be stored in this array in the form:
        // [key1, value1, location1, key2, value2, location2, ...]
        let import_attributes_array = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
            MapAstRawString::size(&*self.import_attributes()).wrapping_mul(ModuleRequest::ATTRIBUTE_ENTRY_SIZE) as u32,
            AllocationType::Old,
            AllocationHint::new(),
        ));
        let raw_import_attributes = import_attributes_array.deref();
        let mut i: i32 = 0;
        let iter = MapAstRawString::cbegin(&*self.import_attributes());
        while ne_tree_const_iterator(iter, MapAstRawString::cend(&*self.import_attributes())) {
            raw_import_attributes.set_value(
                i as u32,
                TaggedObject::from_tagged_impl(iter.first.string().deref().base.base),
                DEFAULT_MODE,
            );
            raw_import_attributes.set_value(
                i.wrapping_add(1) as u32,
                TaggedObject::from_tagged_impl(iter.second.first.string().deref().base.base),
                DEFAULT_MODE,
            );
            raw_import_attributes.set(i.wrapping_add(2) as u32, Smi::from_int(iter.second.second.beg_pos));
            iter.inc();
            i = i.wrapping_add(ModuleRequest::ATTRIBUTE_ENTRY_SIZE as i32);
        }
        DirectHandle::from_handle(ModuleRequest::make_local_isolate(
            isolate,
            DirectHandle::from_handle_internalized_string(self.specifier().string()),
            self.phase,
            import_attributes_array,
            self.position(),
        ))
    }
}

pub trait ToStringOrUndefined: Sized {
    unsafe fn to_string_or_undefined(isolate: Self, s: Ptr<AstRawString>) -> Handle<Union<String, Undefined>>;
}

impl SourceTextModuleDescriptorEntry {
    pub unsafe fn serialize<IsolateT: Copy>(&self, isolate: Ptr<IsolateT>) -> DirectHandle<SourceTextModuleInfoEntry>
    where
        SourceTextModuleInfoEntry: Make<IsolateT>,
        Ptr<IsolateT>: ToStringOrUndefined,
    {
        // TODO(neis): Check earlier?
        rt::check!(Smi::is_valid(self.module_request), v8_fatal, c"Smi::IsValid(module_request)");
        DirectHandle::from_handle(<SourceTextModuleInfoEntry as Make<IsolateT>>::make(
            isolate,
            DirectHandleString::from_handle(<Ptr<IsolateT> as ToStringOrUndefined>::to_string_or_undefined(
                isolate,
                self.export_name,
            )),
            DirectHandleString::from_handle(<Ptr<IsolateT> as ToStringOrUndefined>::to_string_or_undefined(
                isolate,
                self.local_name,
            )),
            DirectHandleString::from_handle(<Ptr<IsolateT> as ToStringOrUndefined>::to_string_or_undefined(
                isolate,
                self.import_name,
            )),
            self.module_request,
            self.cell_index,
            self.location.beg_pos,
            self.location.end_pos,
        ))
    }
}

pub trait Make<IsolateT>: Sized {
    unsafe fn make(
        isolate: Ptr<IsolateT>,
        export_name: DirectHandleString,
        local_name: DirectHandleString,
        import_name: DirectHandleString,
        module_request: i32,
        cell_index: i32,
        beg_pos: i32,
        end_pos: i32,
    ) -> Handle_2<SourceTextModuleInfoEntry>;
}

impl SourceTextModuleDescriptor {
    pub unsafe fn serialize_regular_exports_isolate(
        &self,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
    ) -> DirectHandle<FixedArray> {
        // We serialize regular exports in a way that lets us later iterate over their
        // local names and for each local name immediately access all its export
        // names.  (Regular exports have neither import name nor module request.)

        let data = ZoneVector::<Handle<Object>>::with_size(
            (SourceTextModuleInfo::REGULAR_EXPORT_LENGTH as usize).wrapping_mul(self.regular_exports.size()),
            zone,
        );
        let mut index: i32 = 0;
        let it = self.regular_exports.begin();
        while ne_tree_const_iterator(it, self.regular_exports.end()) {
            // Find out how many export names this local name has.
            let next = it;
            let mut count: i32 = 0;
            loop {
                // DCHECK_EQ(it->second->local_name, next->second->local_name);
                // DCHECK_EQ(it->second->cell_index, next->second->cell_index);
                next.inc();
                count = count.wrapping_add(1);
                if !(ne_tree_const_iterator(next, self.regular_exports.end()) && next.first == it.first) {
                    break;
                }
            }
            let export_names =
                isolate.factory().new_fixed_array(count as u32, AllocationType::Old, AllocationHint::new());
            *data.index_mut((index as u32 + SourceTextModuleInfo::REGULAR_EXPORT_LOCAL_NAME_OFFSET) as usize).m() =
                Handle::from_handle(it.second.local_name.string());
            *data
                .index_mut((index as u32).wrapping_add(SourceTextModuleInfo::REGULAR_EXPORT_CELL_INDEX_OFFSET) as usize)
                .m() = Handle::from_handle_smi(handle(Smi::from_int(it.second.cell_index), isolate));
            *data
                .index_mut(
                    (index as u32).wrapping_add(SourceTextModuleInfo::REGULAR_EXPORT_EXPORT_NAMES_OFFSET) as usize
                )
                .m() = Handle::from_handle(export_names);
            index = index.wrapping_add(SourceTextModuleInfo::REGULAR_EXPORT_LENGTH as i32);
            // Collect the export names.
            let mut i: i32 = 0;
            while ne_tree_const_iterator(it, next) {
                export_names.set_value(
                    i as u32,
                    TaggedObject::from_tagged_impl(it.second.export_name.string().deref().base.base),
                    DEFAULT_MODE,
                );
                i = i.wrapping_add(1);
                it.inc();
            }
            // DCHECK_EQ(i, count);
            // Continue with the next distinct key.
            // DCHECK(it == next);
        }
        // DCHECK_LE(index, static_cast<int>(data.size()));
        data.resize(index as usize);
        // We cannot create the FixedArray earlier because we only now know the
        // precise size.
        let result = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
            index as u32,
            AllocationType::Old,
            AllocationHint::new(),
        ));
        for i in 0..index {
            result.set_value(i as u32, (*data.index_mut(i as usize)).deref_object(), DEFAULT_MODE);
        }
        result
    }

    pub unsafe fn serialize_regular_exports_local_isolate(
        &self,
        isolate: Ptr<LocalIsolate>,
        zone: Ptr<Zone>,
    ) -> DirectHandle<FixedArray> {
        // We serialize regular exports in a way that lets us later iterate over their
        // local names and for each local name immediately access all its export
        // names.  (Regular exports have neither import name nor module request.)

        let data = ZoneVector::<Handle<Object>>::with_size(
            (SourceTextModuleInfo::REGULAR_EXPORT_LENGTH as usize).wrapping_mul(self.regular_exports.size()),
            zone,
        );
        let mut index: i32 = 0;
        let it = self.regular_exports.begin();
        while ne_tree_const_iterator(it, self.regular_exports.end()) {
            // Find out how many export names this local name has.
            let next = it;
            let mut count: i32 = 0;
            loop {
                // DCHECK_EQ(it->second->local_name, next->second->local_name);
                // DCHECK_EQ(it->second->cell_index, next->second->cell_index);
                next.inc();
                count = count.wrapping_add(1);
                if !(ne_tree_const_iterator(next, self.regular_exports.end()) && next.first == it.first) {
                    break;
                }
            }
            let export_names =
                isolate.factory().new_fixed_array(count as u32, AllocationType::Old, AllocationHint::new());
            *data.index_mut((index as u32 + SourceTextModuleInfo::REGULAR_EXPORT_LOCAL_NAME_OFFSET) as usize).m() =
                Handle::from_handle(it.second.local_name.string());
            *data
                .index_mut((index as u32).wrapping_add(SourceTextModuleInfo::REGULAR_EXPORT_CELL_INDEX_OFFSET) as usize)
                .m() = Handle::from_handle_smi(handle_local_isolate(Smi::from_int(it.second.cell_index), isolate));
            *data
                .index_mut(
                    (index as u32).wrapping_add(SourceTextModuleInfo::REGULAR_EXPORT_EXPORT_NAMES_OFFSET) as usize
                )
                .m() = Handle::from_handle(export_names);
            index = index.wrapping_add(SourceTextModuleInfo::REGULAR_EXPORT_LENGTH as i32);
            // Collect the export names.
            let mut i: i32 = 0;
            while ne_tree_const_iterator(it, next) {
                export_names.set_value(
                    i as u32,
                    TaggedObject::from_tagged_impl(it.second.export_name.string().deref().base.base),
                    DEFAULT_MODE,
                );
                i = i.wrapping_add(1);
                it.inc();
            }
            // DCHECK_EQ(i, count);
            // Continue with the next distinct key.
            // DCHECK(it == next);
        }
        // DCHECK_LE(index, static_cast<int>(data.size()));
        data.resize(index as usize);
        // We cannot create the FixedArray earlier because we only now know the
        // precise size.
        let result = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
            index as u32,
            AllocationType::Old,
            AllocationHint::new(),
        ));
        for i in 0..index {
            result.set_value(i as u32, (*data.index_mut(i as usize)).deref_object(), DEFAULT_MODE);
        }
        result
    }

    /// Find any implicitly indirect exports and make them explicit.
    ///
    /// An explicitly indirect export is an export entry arising from an export
    /// statement of the following form:
    ///   export {a as c} from "X";
    /// An implicitly indirect export corresponds to
    ///   export {b as c};
    /// in the presence of an import statement of the form
    ///   import {a as b} from "X";
    /// This function finds such implicitly indirect export entries and rewrites
    /// them by filling in the import name and module request, as well as nulling
    /// out the local name.  Effectively, it turns
    ///   import {a as b} from "X"; export {b as c};
    /// into:
    ///   import {a as b} from "X"; export {a as c} from "X";
    /// (The import entry is never deleted.)
    pub unsafe fn make_indirect_exports_explicit(&self, zone: Ptr<Zone>) {
        let mut it = self.regular_exports.begin_mut();
        while ne(it, self.regular_exports.end_mut()) {
            let entry = it.second;
            rt::dcheck!(!entry.local_name.is_null());
            let re_export = {
                let it = it.p();
                move |import_entry: Ptr<SourceTextModuleDescriptorEntry>| {
                    // Found an indirect export.  Patch export entry and move it from regular
                    // to special.
                    rt::dcheck!(entry.import_name.is_null());
                    rt::dcheck!(entry.module_request < 0);
                    rt::dcheck!(0 <= import_entry.module_request);
                    // DCHECK_LT(import_entry->module_request, static_cast<int>(module_requests.size()));
                    entry.m().import_name = import_entry.import_name;
                    entry.m().module_request = import_entry.module_request;
                    // Hack: When the indirect export cannot be resolved, we want the error
                    // message to point at the import statement, not at the export statement.
                    // Therefore we overwrite [entry]'s location here.  Note that Validate()
                    // has already checked for duplicate exports, so it's guaranteed that we
                    // won't need to report any error pointing at the (now lost) export
                    // location.
                    entry.m().location = import_entry.location;
                    entry.m().local_name = Ptr::null();
                    self.add_special_export(entry, zone);
                    *it.m() = self.regular_exports.erase(*it);
                }
            };
            let import = self.regular_imports.find_mut(entry.local_name.p());
            if ne(import, self.regular_imports.end_mut()) {
                re_export(import.second);
            } else {
                let ns_import = self.namespace_imports.find_mut(entry.local_name.p());
                if V8_FLAGS.js_esm_ns_reexport.to_value() && ne(ns_import, self.namespace_imports.end_mut()) {
                    // Found a namespace re-export.
                    re_export(ns_import.arrow().second);
                } else {
                    it.post_inc(0);
                }
            }
        }
    }

    pub unsafe fn get_cell_index_kind(cell_index: i32) -> CellIndexKind {
        if cell_index > 0 {
            return CellIndexKind::Export;
        }
        if cell_index < 0 {
            return CellIndexKind::Import;
        }
        CellIndexKind::Invalid
    }

    /// Assign a cell_index of -1,-2,... to regular imports.
    /// Assign a cell_index of +1,+2,... to regular (local) exports.
    /// Assign a cell_index of 0 to anything else.
    pub unsafe fn assign_cell_indices(&self) {
        let mut export_index: i32 = 1;
        let it = self.regular_exports.begin_mut();
        while ne(it, self.regular_exports.end_mut()) {
            let current_key = it.first;
            // This local name may be exported under multiple export names.  Assign the
            // same index to each such entry.
            loop {
                let entry = it.second;
                rt::dcheck!(!entry.local_name.is_null());
                rt::dcheck!(entry.import_name.is_null());
                rt::dcheck!(entry.module_request < 0);
                rt::dcheck!(entry.cell_index == 0);
                entry.m().cell_index = export_index;
                it.post_inc(0);
                if !(ne(it, self.regular_exports.end_mut()) && it.first == current_key) {
                    break;
                }
            }
            export_index = export_index.wrapping_add(1);
        }
        let mut import_index: i32 = -1;
        let begin = self.regular_imports.begin_mut();
        let end = self.regular_imports.end_mut();
        while ne(begin, end) {
            let elem = begin.deref();
            let entry = elem.second;
            rt::dcheck!(!entry.local_name.is_null());
            rt::dcheck!(!entry.import_name.is_null());
            rt::dcheck!(0 <= entry.module_request);
            rt::dcheck!(entry.cell_index == 0);
            entry.m().cell_index = import_index;
            import_index = import_index.wrapping_sub(1);
            begin.inc();
        }
    }
}

pub unsafe fn better_duplicate(
    candidate: Ptr<SourceTextModuleDescriptorEntry>,
    export_names: Ptr<ZoneMap<Ptr<AstRawString>, Ptr<SourceTextModuleDescriptorEntry>, less<Ptr<AstRawString>>>>,
    mut current_duplicate: Ptr<SourceTextModuleDescriptorEntry>,
) -> Ptr<SourceTextModuleDescriptorEntry> {
    rt::dcheck!(!candidate.export_name.is_null());
    rt::dcheck!(candidate.location.is_valid());
    let insert_result = export_names.insert(Ptr::to(&mut make_pair::<
        Ptr<Ptr<AstRawString>>,
        Ptr<Ptr<SourceTextModuleDescriptorEntry>>,
        _,
        _,
        Ptr<AstRawString>,
        Ptr<SourceTextModuleDescriptorEntry>,
    >(candidate.export_name, candidate)));
    if insert_result.second {
        return current_duplicate;
    }
    if current_duplicate.is_null() {
        current_duplicate = insert_result.first.arrow().second;
    }
    if candidate.location.beg_pos > current_duplicate.location.beg_pos { candidate } else { current_duplicate }
}

impl SourceTextModuleDescriptor {
    /// If there are multiple export entries with the same export name, return the
    /// last of them (in source order).  Otherwise return nullptr.
    pub unsafe fn find_duplicate_export(&self, zone: Ptr<Zone>) -> Ptr<SourceTextModuleDescriptorEntry> {
        let mut duplicate: Ptr<SourceTextModuleDescriptorEntry> = Ptr::null();
        rt::object!(
            export_names =
                ZoneMap::<Ptr<AstRawString>, Ptr<SourceTextModuleDescriptorEntry>, less<Ptr<AstRawString>>>::construct(
                    zone
                )
        );
        let begin = self.regular_exports.begin();
        let end = self.regular_exports.end();
        while ne_tree_const_iterator(begin, end) {
            let elem = begin.deref();
            duplicate = better_duplicate(elem.second, export_names, duplicate);
            begin.inc();
        }
        for entry in rt::values(self.special_exports.begin(), self.special_exports.end()) {
            if entry.export_name.is_null() {
                // Star export.
                continue;
            }
            duplicate = better_duplicate(entry, export_names, duplicate);
        }
        duplicate
    }

    /// Check if module is well-formed and report error if not.
    /// Also canonicalize indirect exports.
    pub unsafe fn validate(
        &self,
        module_scope: Ptr<ModuleScope>,
        error_handler: Ptr<PendingCompilationErrorHandler>,
        zone: Ptr<Zone>,
    ) -> bool {
        rt::dcheck!(self.p() == module_scope.module());
        rt::dcheck!(!error_handler.is_null());
        // Report error iff there are duplicate exports.
        let entry = self.find_duplicate_export(zone);
        if !entry.is_null() {
            error_handler.report_message_at_ast_raw_string(
                entry.location.beg_pos,
                entry.location.end_pos,
                MessageTemplate::DuplicateExport,
                entry.export_name,
            );
            return false;
        }
        // Report error iff there are exports of non-existent local names.
        let begin = self.regular_exports.begin_mut();
        let end = self.regular_exports.end_mut();
        while ne(begin, end) {
            let elem = begin.deref();
            let entry = elem.second;
            rt::dcheck!(!entry.local_name.is_null());
            let var = module_scope.lookup_local(entry.local_name);
            if var.is_null() {
                error_handler.report_message_at_ast_raw_string(
                    entry.location.beg_pos,
                    entry.location.end_pos,
                    MessageTemplate::ModuleExportUndefined,
                    entry.local_name,
                );
                return false;
            }
            var.set_is_used();
            begin.inc();
        }
        self.make_indirect_exports_explicit(zone);
        self.assign_cell_indices();
        true
    }
}
