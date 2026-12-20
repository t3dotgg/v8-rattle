// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ast/modules.cc, src/ast/modules.h

use crate::include::v8_callbacks::ModuleImportPhase;
use crate::lib::map::{
    MapAstRawString, MapSourceTextModuleDescriptorEntryAstRawString,
    MapSourceTextModuleDescriptorEntryAstRawStringComparer, MapSourceTextModuleDescriptorEntryAstRawStringComparer_2,
    MultimapSourceTextModuleDescriptorEntry, __map_const_iterator, __map_iterator, ne, ne_tree_const_iterator,
};
use crate::lib::set::SetAstModuleRequest;
use crate::lib::tree::{
    TreeConstIteratorAstModuleRequest, TreeConstIteratorAstRawStringAstRawString,
    TreeConstIteratorAstRawStringSourceTextModuleDescriptorEntry_2, TreeIteratorSourceTextModuleDescriptorEntry,
    TreeIteratorSourceTextModuleDescriptorEntry_2, TreeNodeSourceTextModuleDescriptorEntry,
    TreeNodeSourceTextModuleDescriptorEntry_2, __tree_node,
};
use crate::lib::utility::{PairAstRawStringPtr, make_pair, pair};
use crate::opaque::ValueTypeAstRawString;
use crate::src::ast::ast_source_ranges::Construct;
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::ast::scopes::{ModuleScope, Scope};
use crate::src::ast::variables::Variable;
use crate::src::base::logging::v8_fatal;
use crate::src::common::globals::{AllocationHint, AllocationType};
use crate::src::common::message_template::MessageTemplate;
use crate::src::copies::zone::zone_containers::ZoneMultimap;
use crate::src::execution::isolate::Factory;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{
    DirectHandle, DirectHandleUndefinedString, DirectHandle_3, Handle, HandleUndefinedString, Handle_2, IndirectHandle,
};
use crate::src::heap::factory::AllocateRaw;
use crate::src::heap::factory_base::{FactoryBase, Isolate, NewFixedArray, ReadOnlyRoots, UndefinedValue};
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::{ModuleRequest, SourceTextModuleInfo, SourceTextModuleInfoEntry};
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::tagged::{TaggedObject, TaggedSmi};
use crate::src::parsing::import_attributes::ImportAttributes;
use crate::src::parsing::pending_compilation_error_handler::PendingCompilationErrorHandler;
use crate::src::parsing::scanner::ScannerLocation;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    ZoneMapSourceTextModuleDescriptorEntryAstRawString, ZoneMapSourceTextModuleDescriptorEntryAstRawStringComparer,
    ZoneMapSourceTextModuleDescriptorEntryAstRawStringComparer_2, ZoneSetAstModuleRequest, ZoneVector,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleDescriptor {
    pub module_requests: ZoneSetAstModuleRequest,
    pub special_exports: ZoneVector<*const SourceTextModuleDescriptorEntry>,
    pub namespace_imports: ZoneMapSourceTextModuleDescriptorEntryAstRawStringComparer,
    pub regular_exports: ZoneMultimap,
    pub regular_imports: ZoneMapSourceTextModuleDescriptorEntryAstRawStringComparer_2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleDescriptorEntry {
    pub location: ScannerLocation,
    pub export_name: *const AstRawString,
    pub local_name: *const AstRawString,
    pub import_name: *const AstRawString,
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
            export_name: std::ptr::null::<AstRawString>(),
            local_name: std::ptr::null::<AstRawString>(),
            import_name: std::ptr::null::<AstRawString>(),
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
    pub specifier: *const AstRawString,
    pub phase: ModuleImportPhase,
    pub import_attributes: *const ImportAttributes,
    /// The JS source code position of the request, used for reporting errors.
    pub position: i32,
    /// The index at which we will place the request in SourceTextModuleInfo's
    /// module_requests FixedArray.
    pub index: i32,
}

impl AstModuleRequest {
    #[inline]
    pub unsafe fn new(
        specifier: *const AstRawString,
        phase: ModuleImportPhase,
        import_attributes: *const ImportAttributes,
        position: i32,
        index: i32,
    ) -> Self {
        Self { specifier, phase, import_attributes, position, index }
    }

    #[inline]
    pub unsafe fn specifier(this: *const Self) -> *const AstRawString { (*this).specifier }

    #[inline]
    pub unsafe fn import_attributes(this: *const Self) -> *const ImportAttributes { (*this).import_attributes }

    #[inline]
    pub unsafe fn phase(this: *const Self) -> ModuleImportPhase { (*this).phase }

    #[inline]
    pub unsafe fn position(this: *const Self) -> i32 { (*this).position }

    #[inline]
    pub unsafe fn index(this: *const Self) -> i32 { (*this).index }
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
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        ZoneSetAstModuleRequest::construct(&raw mut (*this).module_requests, zone);
        (*this).special_exports = ZoneVector::<*const SourceTextModuleDescriptorEntry>::new(zone);
        ZoneMapSourceTextModuleDescriptorEntryAstRawStringComparer::construct(&raw mut (*this).namespace_imports, zone);
        ZoneMultimap::construct(&raw mut (*this).regular_exports, zone);
        ZoneMapSourceTextModuleDescriptorEntryAstRawStringComparer_2::construct(&raw mut (*this).regular_imports, zone);
    }

    /// Module requests.
    #[inline]
    pub unsafe fn module_requests(this: *const Self) -> *const ZoneSetAstModuleRequest {
        &raw const (*this).module_requests
    }

    /// Namespace imports.
    #[inline]
    pub unsafe fn namespace_imports(
        this: *const Self,
    ) -> *const ZoneMapSourceTextModuleDescriptorEntryAstRawStringComparer {
        &raw const (*this).namespace_imports
    }

    /// All the remaining imports, indexed by local name.
    #[inline]
    pub unsafe fn regular_imports(
        this: *const Self,
    ) -> *const ZoneMapSourceTextModuleDescriptorEntryAstRawStringComparer_2 {
        &raw const (*this).regular_imports
    }

    /// Star exports and explicitly indirect exports.
    #[inline]
    pub unsafe fn special_exports(this: *const Self) -> *const ZoneVector<*const SourceTextModuleDescriptorEntry> {
        &raw const (*this).special_exports
    }

    /// All the remaining exports, indexed by local name.
    /// After canonicalization (see Validate), these are exactly the local exports.
    #[inline]
    pub unsafe fn regular_exports(this: *const Self) -> *const ZoneMultimap { &raw const (*this).regular_exports }

    #[inline]
    pub unsafe fn add_regular_export(this: *mut Self, mut entry: *mut SourceTextModuleDescriptorEntry) {
        MultimapSourceTextModuleDescriptorEntry::emplace::<
            *mut *const AstRawString,
            *mut *mut SourceTextModuleDescriptorEntry,
            *mut *mut SourceTextModuleDescriptorEntry,
        >(&raw mut (*this).regular_exports.base, &raw mut (*entry).local_name, &raw mut entry);
    }

    #[inline]
    pub unsafe fn add_special_export(this: *mut Self, entry: *const SourceTextModuleDescriptorEntry, zone: *mut Zone) {
        ZoneVector::<*const SourceTextModuleDescriptorEntry>::push_back(
            &raw mut (*this).special_exports,
            &raw const entry,
        );
    }

    #[inline]
    pub unsafe fn add_regular_import(this: *mut Self, mut entry: *mut SourceTextModuleDescriptorEntry) -> bool {
        MapSourceTextModuleDescriptorEntryAstRawStringComparer_2::emplace::<
            *mut *const AstRawString,
            *mut *mut SourceTextModuleDescriptorEntry,
            *mut *const AstRawString,
            *mut *mut SourceTextModuleDescriptorEntry,
            (),
            (),
        >(&raw mut (*this).regular_imports.base, &raw mut (*entry).local_name, &raw mut entry)
        .second
    }

    #[inline]
    pub unsafe fn add_namespace_import(
        this: *mut Self,
        mut entry: *const SourceTextModuleDescriptorEntry,
        zone: *mut Zone,
    ) -> bool {
        MapSourceTextModuleDescriptorEntryAstRawStringComparer::emplace::<
            *const *const AstRawString,
            *mut *const SourceTextModuleDescriptorEntry,
            *const *const AstRawString,
            *mut *const SourceTextModuleDescriptorEntry,
            (),
            (),
        >(&raw mut (*this).namespace_imports.base, &raw const (*entry).local_name, &raw mut entry)
        .second
    }

    #[inline]
    pub unsafe fn add_module_request(
        this: *mut Self,
        specifier: *const AstRawString,
        import_phase: ModuleImportPhase,
        import_attributes: *const ImportAttributes,
        specifier_loc: ScannerLocation,
        zone: *mut Zone,
    ) -> i32 {
        let module_requests_count = SetAstModuleRequest::size(&raw const (*this).module_requests.base) as i32;
        let it = SetAstModuleRequest::insert_move_move_2::<
            __tree_node<*const AstModuleRequest, *const AstModuleRequest>,
            (),
            (),
            (),
        >(
            &raw mut (*this).module_requests.base,
            &mut (Zone::make::<AstModuleRequest>(
                zone,
                AstModuleRequest::new(
                    specifier,
                    import_phase,
                    import_attributes,
                    specifier_loc.beg_pos,
                    module_requests_count,
                ),
            ) as *const AstModuleRequest),
        )
        .first;
        AstModuleRequest::index(*TreeConstIteratorAstModuleRequest::deref::<*const AstModuleRequest>(&raw const it))
    }
}

impl Construct for SourceTextModuleDescriptor {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, zone: *mut Zone) { SourceTextModuleDescriptor::construct(this, zone) }
}

pub trait Call<T>: Sized {
    unsafe fn call(this: *const Self, lhs: *const T, rhs: *const T) -> bool;
}

impl AstRawStringComparer {
    pub unsafe fn call(this: *const Self, lhs: *const AstRawString, rhs: *const AstRawString) -> bool {
        AstRawString::compare(lhs, rhs) < 0
    }
}

impl Call<AstRawString> for AstRawStringComparer {
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs: *const AstRawString, rhs: *const AstRawString) -> bool {
        AstRawStringComparer::call(this, lhs, rhs)
    }
}

impl ModuleRequestComparer {
    pub unsafe fn call(this: *const Self, lhs: *const AstModuleRequest, rhs: *const AstModuleRequest) -> bool {
        let specifier_comparison =
            AstRawString::compare(AstModuleRequest::specifier(lhs), AstModuleRequest::specifier(rhs));
        if specifier_comparison != 0 {
            return specifier_comparison < 0;
        }
        let mut lhs_it = MapAstRawString::cbegin(&raw const (*AstModuleRequest::import_attributes(lhs)).base.base);
        let mut rhs_it = MapAstRawString::cbegin(&raw const (*AstModuleRequest::import_attributes(rhs)).base.base);
        while ne_tree_const_iterator::<
            *const AstRawString,
            pair<*const AstRawString, ScannerLocation>,
            __tree_node<ValueTypeAstRawString, PairAstRawStringPtr>,
        >(lhs_it, MapAstRawString::cend(&raw const (*AstModuleRequest::import_attributes(lhs)).base.base))
            && ne_tree_const_iterator::<
                *const AstRawString,
                pair<*const AstRawString, ScannerLocation>,
                __tree_node<ValueTypeAstRawString, PairAstRawStringPtr>,
            >(
                rhs_it, MapAstRawString::cend(&raw const (*AstModuleRequest::import_attributes(rhs)).base.base)
            )
        {
            let assertion_key_comparison = AstRawString::compare(
                (*__map_const_iterator::<TreeConstIteratorAstRawStringAstRawString>::arrow(&raw const lhs_it)).first,
                (*__map_const_iterator::<TreeConstIteratorAstRawStringAstRawString>::arrow(&raw const rhs_it)).first,
            );
            if assertion_key_comparison != 0 {
                return assertion_key_comparison < 0;
            }
            let assertion_value_comparison = AstRawString::compare(
                (*__map_const_iterator::<TreeConstIteratorAstRawStringAstRawString>::arrow(&raw const lhs_it))
                    .second
                    .first,
                (*__map_const_iterator::<TreeConstIteratorAstRawStringAstRawString>::arrow(&raw const rhs_it))
                    .second
                    .first,
            );
            if assertion_value_comparison != 0 {
                return assertion_value_comparison < 0;
            }
            __map_const_iterator::<TreeConstIteratorAstRawStringAstRawString>::inc(&raw mut lhs_it);
            __map_const_iterator::<TreeConstIteratorAstRawStringAstRawString>::inc(&raw mut rhs_it);
        }
        if MapAstRawString::size(&raw const (*AstModuleRequest::import_attributes(lhs)).base.base)
            != MapAstRawString::size(&raw const (*AstModuleRequest::import_attributes(rhs)).base.base)
        {
            return MapAstRawString::size(&raw const (*AstModuleRequest::import_attributes(lhs)).base.base)
                < MapAstRawString::size(&raw const (*AstModuleRequest::import_attributes(rhs)).base.base);
        }
        if AstModuleRequest::phase(lhs) != AstModuleRequest::phase(rhs) {
            return (AstModuleRequest::phase(lhs) as i32) < AstModuleRequest::phase(rhs) as i32;
        }
        false
    }
}

impl Call<AstModuleRequest> for ModuleRequestComparer {
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs: *const AstModuleRequest, rhs: *const AstModuleRequest) -> bool {
        ModuleRequestComparer::call(this, lhs, rhs)
    }
}

impl SourceTextModuleDescriptor {
    // The following Add* methods are high-level convenience functions for use by
    // the parser.

    /// import x from "foo.js";
    /// import {x} from "foo.js";
    /// import {x as y} from "foo.js";
    pub unsafe fn add_import(
        this: *mut Self,
        import_name: *const AstRawString,
        local_name: *const AstRawString,
        specifier: *const AstRawString,
        import_phase: ModuleImportPhase,
        import_attributes: *const ImportAttributes,
        loc: ScannerLocation,
        specifier_loc: ScannerLocation,
        zone: *mut Zone,
    ) -> bool {
        let entry = Zone::make::<SourceTextModuleDescriptorEntry>(zone, SourceTextModuleDescriptorEntry::new(loc));
        (*entry).local_name = local_name;
        (*entry).import_name = import_name;
        (*entry).module_request =
            Self::add_module_request(this, specifier, import_phase, import_attributes, specifier_loc, zone);
        Self::add_regular_import(this, entry)
    }

    /// import * as x from "foo.js";
    pub unsafe fn add_star_import(
        this: *mut Self,
        local_name: *const AstRawString,
        specifier: *const AstRawString,
        import_phase: ModuleImportPhase,
        import_attributes: *const ImportAttributes,
        loc: ScannerLocation,
        specifier_loc: ScannerLocation,
        zone: *mut Zone,
    ) -> bool {
        let entry = Zone::make::<SourceTextModuleDescriptorEntry>(zone, SourceTextModuleDescriptorEntry::new(loc));
        (*entry).local_name = local_name;
        (*entry).module_request =
            Self::add_module_request(this, specifier, import_phase, import_attributes, specifier_loc, zone);
        Self::add_namespace_import(this, entry, zone)
    }

    /// import "foo.js";
    /// import {} from "foo.js";
    /// export {} from "foo.js";  (sic!)
    pub unsafe fn add_empty_import(
        this: *mut Self,
        specifier: *const AstRawString,
        import_attributes: *const ImportAttributes,
        specifier_loc: ScannerLocation,
        zone: *mut Zone,
    ) {
        Self::add_module_request(
            this,
            specifier,
            ModuleImportPhase::Evaluation,
            import_attributes,
            specifier_loc,
            zone,
        );
    }

    /// export {x};
    /// export {x as y};
    /// export VariableStatement
    /// export Declaration
    /// export default ...
    pub unsafe fn add_export(
        this: *mut Self,
        local_name: *const AstRawString,
        export_name: *const AstRawString,
        loc: ScannerLocation,
        zone: *mut Zone,
    ) {
        let entry = Zone::make::<SourceTextModuleDescriptorEntry>(zone, SourceTextModuleDescriptorEntry::new(loc));
        (*entry).export_name = export_name;
        (*entry).local_name = local_name;
        Self::add_regular_export(this, entry);
    }

    /// export {x} from "foo.js";
    /// export {x as y} from "foo.js";
    pub unsafe fn add_export_ast_raw_string(
        this: *mut Self,
        import_name: *const AstRawString,
        export_name: *const AstRawString,
        specifier: *const AstRawString,
        import_attributes: *const ImportAttributes,
        loc: ScannerLocation,
        specifier_loc: ScannerLocation,
        zone: *mut Zone,
    ) {
        let entry = Zone::make::<SourceTextModuleDescriptorEntry>(zone, SourceTextModuleDescriptorEntry::new(loc));
        (*entry).export_name = export_name;
        (*entry).import_name = import_name;
        (*entry).module_request = Self::add_module_request(
            this,
            specifier,
            ModuleImportPhase::Evaluation,
            import_attributes,
            specifier_loc,
            zone,
        );
        Self::add_special_export(this, entry, zone);
    }

    /// export * from "foo.js";
    pub unsafe fn add_star_export(
        this: *mut Self,
        specifier: *const AstRawString,
        import_attributes: *const ImportAttributes,
        loc: ScannerLocation,
        specifier_loc: ScannerLocation,
        zone: *mut Zone,
    ) {
        let entry = Zone::make::<SourceTextModuleDescriptorEntry>(zone, SourceTextModuleDescriptorEntry::new(loc));
        (*entry).module_request = Self::add_module_request(
            this,
            specifier,
            ModuleImportPhase::Evaluation,
            import_attributes,
            specifier_loc,
            zone,
        );
        Self::add_special_export(this, entry, zone);
    }
}

pub unsafe fn to_string_or_undefined<IsolateT: Copy, T: Copy>(
    isolate: *mut IsolateT,
    s: *const AstRawString,
) -> HandleUndefinedString
where
    FactoryBase<T>: UndefinedValue,
    IsolateT: Factory<T>,
{
    if s.is_null() {
        return HandleUndefinedString::from_handle::<Undefined>(<FactoryBase<T> as UndefinedValue>::undefined_value(
            <IsolateT as Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
        ));
    }
    HandleUndefinedString::from_handle::<InternalizedString>(AstRawString::string(s))
}

impl AstModuleRequest {
    pub unsafe fn serialize<IsolateT: Copy, T: Copy>(
        this: *const Self,
        isolate: *mut IsolateT,
    ) -> DirectHandle<ModuleRequest>
    where
        FactoryBase<T>: NewFixedArray + ReadOnlyRoots + Isolate<IsolateT>,
        IsolateT: Factory<T>,
        DirectHandle<ModuleRequest>: IndirectHandle<IsolateT, ModuleRequest>,
        T: AllocateRaw,
        *const ModuleRequest: DirectHandle_3<IsolateT, ModuleRequest>,
    {
        // The import attributes will be stored in this array in the form:
        // [key1, value1, location1, key2, value2, location2, ...]
        let import_attributes_array =
            DirectHandle::<FixedArray>::from_handle(<FactoryBase<T> as NewFixedArray>::new_fixed_array(
                <IsolateT as Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
                MapAstRawString::size(&raw const (*Self::import_attributes(this)).base.base)
                    .wrapping_mul(ModuleRequest::ATTRIBUTE_ENTRY_SIZE) as u32,
                AllocationType::Old,
                AllocationHint::new(),
            ));
        let raw_import_attributes = import_attributes_array.deref();
        let mut i: i32 = 0;
        let mut iter = MapAstRawString::cbegin(&raw const (*Self::import_attributes(this)).base.base);
        while ne_tree_const_iterator::<
            *const AstRawString,
            pair<*const AstRawString, ScannerLocation>,
            __tree_node<ValueTypeAstRawString, PairAstRawStringPtr>,
        >(iter, MapAstRawString::cend(&raw const (*Self::import_attributes(this)).base.base))
        {
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                raw_import_attributes.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i as u32,
                TaggedObject::from_tagged_impl(
                    AstRawString::string(
                        (*__map_const_iterator::<TreeConstIteratorAstRawStringAstRawString>::arrow(&raw const iter))
                            .first,
                    )
                    .deref()
                    .base
                    .base,
                ),
                DEFAULT_MODE,
            );
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                raw_import_attributes.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i.wrapping_add(1) as u32,
                TaggedObject::from_tagged_impl(
                    AstRawString::string(
                        (*__map_const_iterator::<TreeConstIteratorAstRawStringAstRawString>::arrow(&raw const iter))
                            .second
                            .first,
                    )
                    .deref()
                    .base
                    .base,
                ),
                DEFAULT_MODE,
            );
            <TaggedArrayBase<FixedArray, Object>>::set(
                raw_import_attributes.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i.wrapping_add(2) as u32,
                Smi::from_int(
                    (*__map_const_iterator::<TreeConstIteratorAstRawStringAstRawString>::arrow(&raw const iter))
                        .second
                        .second
                        .beg_pos,
                ),
            );
            __map_const_iterator::<TreeConstIteratorAstRawStringAstRawString>::inc(&raw mut iter);
            i = i.wrapping_add(ModuleRequest::ATTRIBUTE_ENTRY_SIZE as i32);
        }
        DirectHandle::from_handle(ModuleRequest::make::<IsolateT, T>(
            isolate,
            DirectHandle::<String>::from_handle_internalized_string(AstRawString::string(Self::specifier(this))),
            (*this).phase,
            import_attributes_array,
            Self::position(this),
        ))
    }
}

impl SourceTextModuleDescriptorEntry {
    pub unsafe fn serialize<IsolateT: Copy, T: Copy>(
        this: *const Self,
        isolate: *mut IsolateT,
    ) -> DirectHandle<SourceTextModuleInfoEntry>
    where
        DirectHandle<SourceTextModuleInfoEntry>: IndirectHandle<IsolateT, SourceTextModuleInfoEntry>,
        T: AllocateRaw,
        FactoryBase<T>: ReadOnlyRoots + Isolate<IsolateT> + UndefinedValue,
        *const SourceTextModuleInfoEntry: DirectHandle_3<IsolateT, SourceTextModuleInfoEntry>,
        IsolateT: Factory<T>,
    {
        // TODO(neis): Check earlier?
        rt::check!(Smi::is_valid::<i32>((*this).module_request), v8_fatal, c"Smi::IsValid(module_request)");
        DirectHandle::from_handle(SourceTextModuleInfoEntry::make::<IsolateT, T>(
            isolate,
            DirectHandleUndefinedString::from_handle(to_string_or_undefined::<IsolateT, T>(
                isolate,
                (*this).export_name,
            )),
            DirectHandleUndefinedString::from_handle(to_string_or_undefined::<IsolateT, T>(
                isolate,
                (*this).local_name,
            )),
            DirectHandleUndefinedString::from_handle(to_string_or_undefined::<IsolateT, T>(
                isolate,
                (*this).import_name,
            )),
            (*this).module_request,
            (*this).cell_index,
            (*this).location.beg_pos,
            (*this).location.end_pos,
        ))
    }
}

impl SourceTextModuleDescriptor {
    pub unsafe fn serialize_regular_exports<IsolateT: Copy, T: Copy>(
        this: *const Self,
        isolate: *mut IsolateT,
        zone: *mut Zone,
    ) -> DirectHandle<FixedArray>
    where
        FactoryBase<T>: NewFixedArray,
        IsolateT: Factory<T>,
        TaggedSmi: Handle_2<IsolateT, Smi>,
    {
        // We serialize regular exports in a way that lets us later iterate over their
        // local names and for each local name immediately access all its export
        // names.  (Regular exports have neither import name nor module request.)

        let mut data = ZoneVector::<Handle<Object>>::with_size(
            (SourceTextModuleInfo::REGULAR_EXPORT_LENGTH as usize)
                .wrapping_mul(MultimapSourceTextModuleDescriptorEntry::size(&raw const (*this).regular_exports.base)),
            zone,
        );
        let mut index: i32 = 0;
        let mut it = MultimapSourceTextModuleDescriptorEntry::begin_const(&raw const (*this).regular_exports.base);
        while ne_tree_const_iterator::<
            *const AstRawString,
            *mut SourceTextModuleDescriptorEntry,
            TreeNodeSourceTextModuleDescriptorEntry_2,
        >(it, MultimapSourceTextModuleDescriptorEntry::end_const(&raw const (*this).regular_exports.base))
        {
            // Find out how many export names this local name has.
            let mut next = it;
            let mut count: i32 = 0;
            loop {
                __map_const_iterator::<TreeConstIteratorAstRawStringSourceTextModuleDescriptorEntry_2>::inc(
                    &raw mut next,
                );
                count = count.wrapping_add(1);
                if !(ne_tree_const_iterator::<*const AstRawString, *mut SourceTextModuleDescriptorEntry, TreeNodeSourceTextModuleDescriptorEntry_2>(next, MultimapSourceTextModuleDescriptorEntry::end_const(&raw const (*this).regular_exports.base)) && (*__map_const_iterator::<TreeConstIteratorAstRawStringSourceTextModuleDescriptorEntry_2>::arrow(&raw const next)).first == (*__map_const_iterator::<TreeConstIteratorAstRawStringSourceTextModuleDescriptorEntry_2>::arrow(&raw const it)).first) {
                    break;
                }
            }
            let export_names = <FactoryBase<T> as NewFixedArray>::new_fixed_array(
                <IsolateT as Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
                count as u32,
                AllocationType::Old,
                AllocationHint::new(),
            );
            *ZoneVector::<Handle<Object>>::index(
                &raw mut data,
                (index as u32 + SourceTextModuleInfo::REGULAR_EXPORT_LOCAL_NAME_OFFSET) as usize,
            ) = Handle::<Object>::from_handle::<InternalizedString>(AstRawString::string(
                (*(*__map_const_iterator::<TreeConstIteratorAstRawStringSourceTextModuleDescriptorEntry_2>::arrow(
                    &raw const it,
                ))
                .second)
                    .local_name,
            ));
            *ZoneVector::<Handle<Object>>::index(
                &raw mut data,
                (index as u32).wrapping_add(SourceTextModuleInfo::REGULAR_EXPORT_CELL_INDEX_OFFSET) as usize,
            ) = Handle::<Object>::from_handle::<Smi>(<TaggedSmi as Handle_2<IsolateT, Smi>>::handle(
                Smi::from_int(
                    (*(*__map_const_iterator::<TreeConstIteratorAstRawStringSourceTextModuleDescriptorEntry_2>::arrow(
                        &raw const it,
                    ))
                    .second)
                        .cell_index,
                ),
                isolate,
            ));
            *ZoneVector::<Handle<Object>>::index(
                &raw mut data,
                (index as u32).wrapping_add(SourceTextModuleInfo::REGULAR_EXPORT_EXPORT_NAMES_OFFSET) as usize,
            ) = Handle::<Object>::from_handle::<FixedArray>(export_names);
            index = index.wrapping_add(SourceTextModuleInfo::REGULAR_EXPORT_LENGTH as i32);
            // Collect the export names.
            let mut i: i32 = 0;
            while ne_tree_const_iterator::<
                *const AstRawString,
                *mut SourceTextModuleDescriptorEntry,
                TreeNodeSourceTextModuleDescriptorEntry_2,
            >(it, next)
            {
                <TaggedArrayBase<FixedArray, Object>>::set_value(export_names.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>, i as u32, TaggedObject::from_tagged_impl(AstRawString::string((*(*__map_const_iterator::<TreeConstIteratorAstRawStringSourceTextModuleDescriptorEntry_2>::arrow(&raw const it)).second).export_name).deref().base.base), DEFAULT_MODE);
                i = i.wrapping_add(1);
                __map_const_iterator::<TreeConstIteratorAstRawStringSourceTextModuleDescriptorEntry_2>::inc(
                    &raw mut it,
                );
            }
            // Continue with the next distinct key.
        }
        ZoneVector::<Handle<Object>>::resize_usize_3(&raw mut data, index as usize);
        // We cannot create the FixedArray earlier because we only now know the
        // precise size.
        let result = DirectHandle::<FixedArray>::from_handle(<FactoryBase<T> as NewFixedArray>::new_fixed_array(
            <IsolateT as Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
            index as u32,
            AllocationType::Old,
            AllocationHint::new(),
        ));
        for i in 0..index {
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                result.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i as u32,
                (*ZoneVector::<Handle<Object>>::index(&raw mut data, i as usize)).deref_object(),
                DEFAULT_MODE,
            );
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
    pub unsafe fn make_indirect_exports_explicit(this: *mut Self, mut zone: *mut Zone) {
        let mut it = MultimapSourceTextModuleDescriptorEntry::begin(&raw mut (*this).regular_exports.base);
        while ne::<*const AstRawString, *mut SourceTextModuleDescriptorEntry, TreeNodeSourceTextModuleDescriptorEntry_2>(
            it,
            MultimapSourceTextModuleDescriptorEntry::end(&raw mut (*this).regular_exports.base),
        ) {
            let mut entry =
                (*__map_iterator::<TreeIteratorSourceTextModuleDescriptorEntry_2>::arrow(&raw const it)).second;
            let re_export = MakeIndirectExportsExplicitClosure {
                entry: &raw mut entry,
                this_: this,
                zone: &raw mut zone,
                it: &raw mut it,
            };
            let import = MapSourceTextModuleDescriptorEntryAstRawStringComparer_2::find(
                &raw mut (*this).regular_imports.base,
                &raw const (*entry).local_name,
            );
            if ne::<*const AstRawString, *mut SourceTextModuleDescriptorEntry, TreeNodeSourceTextModuleDescriptorEntry_2>(
                import,
                MapSourceTextModuleDescriptorEntryAstRawStringComparer_2::end(&raw mut (*this).regular_imports.base),
            ) {
                MakeIndirectExportsExplicitClosure::call(
                    &raw const re_export,
                    (*__map_iterator::<TreeIteratorSourceTextModuleDescriptorEntry_2>::arrow(&raw const import)).second,
                );
            } else {
                let ns_import = MapSourceTextModuleDescriptorEntryAstRawStringComparer::find(
                    &raw mut (*this).namespace_imports.base,
                    &raw const (*entry).local_name,
                );
                if (*V8_FLAGS.p()).js_esm_ns_reexport.to_bool()
                    && ne::<
                        *const AstRawString,
                        *const SourceTextModuleDescriptorEntry,
                        TreeNodeSourceTextModuleDescriptorEntry,
                    >(
                        ns_import,
                        MapSourceTextModuleDescriptorEntryAstRawStringComparer::end(
                            &raw mut (*this).namespace_imports.base,
                        ),
                    )
                {
                    // Found a namespace re-export.
                    MakeIndirectExportsExplicitClosure::call(
                        &raw const re_export,
                        (*__map_iterator::<TreeIteratorSourceTextModuleDescriptorEntry>::arrow(&raw const ns_import))
                            .second,
                    );
                } else {
                    __map_iterator::<TreeIteratorSourceTextModuleDescriptorEntry_2>::post_inc(&raw mut it, 0);
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeIndirectExportsExplicitClosure {
    pub entry: *mut *mut SourceTextModuleDescriptorEntry,
    pub this_: *mut SourceTextModuleDescriptor,
    pub zone: *mut *mut Zone,
    pub it: *mut __map_iterator<TreeIteratorSourceTextModuleDescriptorEntry_2>,
}

impl MakeIndirectExportsExplicitClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, import_entry: *const SourceTextModuleDescriptorEntry) {
        // Found an indirect export.  Patch export entry and move it from regular
        // to special.
        (**(*this).entry).import_name = (*import_entry).import_name;
        (**(*this).entry).module_request = (*import_entry).module_request;
        // Hack: When the indirect export cannot be resolved, we want the error
        // message to point at the import statement, not at the export statement.
        // Therefore we overwrite [entry]'s location here.  Note that Validate()
        // has already checked for duplicate exports, so it's guaranteed that we
        // won't need to report any error pointing at the (now lost) export
        // location.
        (**(*this).entry).location = (*import_entry).location;
        (**(*this).entry).local_name = std::ptr::null::<AstRawString>();
        SourceTextModuleDescriptor::add_special_export((*this).this_, *(*this).entry, *(*this).zone);
        *(*this).it = MultimapSourceTextModuleDescriptorEntry::erase::<()>(
            &raw mut (*(*this).this_).regular_exports.base,
            *(*this).it,
        );
    }
}

impl SourceTextModuleDescriptor {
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
    pub unsafe fn assign_cell_indices(this: *mut Self) {
        let mut export_index: i32 = 1;
        let mut it = MultimapSourceTextModuleDescriptorEntry::begin(&raw mut (*this).regular_exports.base);
        while ne::<*const AstRawString, *mut SourceTextModuleDescriptorEntry, TreeNodeSourceTextModuleDescriptorEntry_2>(
            it,
            MultimapSourceTextModuleDescriptorEntry::end(&raw mut (*this).regular_exports.base),
        ) {
            let current_key =
                (*__map_iterator::<TreeIteratorSourceTextModuleDescriptorEntry_2>::arrow(&raw const it)).first;
            // This local name may be exported under multiple export names.  Assign the
            // same index to each such entry.
            loop {
                let entry =
                    (*__map_iterator::<TreeIteratorSourceTextModuleDescriptorEntry_2>::arrow(&raw const it)).second;
                (*entry).cell_index = export_index;
                __map_iterator::<TreeIteratorSourceTextModuleDescriptorEntry_2>::post_inc(&raw mut it, 0);
                if !(ne::<
                    *const AstRawString,
                    *mut SourceTextModuleDescriptorEntry,
                    TreeNodeSourceTextModuleDescriptorEntry_2,
                >(
                    it, MultimapSourceTextModuleDescriptorEntry::end(&raw mut (*this).regular_exports.base)
                ) && (*__map_iterator::<TreeIteratorSourceTextModuleDescriptorEntry_2>::arrow(&raw const it))
                    .first
                    == current_key)
                {
                    break;
                }
            }
            export_index = export_index.wrapping_add(1);
        }
        let mut import_index: i32 = -1;
        let mut begin =
            MapSourceTextModuleDescriptorEntryAstRawStringComparer_2::begin(&raw mut (*this).regular_imports.base);
        let end = MapSourceTextModuleDescriptorEntryAstRawStringComparer_2::end(&raw mut (*this).regular_imports.base);
        while ne::<*const AstRawString, *mut SourceTextModuleDescriptorEntry, TreeNodeSourceTextModuleDescriptorEntry_2>(
            begin, end,
        ) {
            let elem = __map_iterator::<TreeIteratorSourceTextModuleDescriptorEntry_2>::deref(&raw const begin)
                as *const pair<*const AstRawString, *mut SourceTextModuleDescriptorEntry>;
            let entry = (*elem).second;
            (*entry).cell_index = import_index;
            import_index = import_index.wrapping_sub(1);
            __map_iterator::<TreeIteratorSourceTextModuleDescriptorEntry_2>::inc(&raw mut begin);
        }
    }
}

pub unsafe fn better_duplicate(
    candidate: *const SourceTextModuleDescriptorEntry,
    export_names: *mut ZoneMapSourceTextModuleDescriptorEntryAstRawString,
    mut current_duplicate: *const SourceTextModuleDescriptorEntry,
) -> *const SourceTextModuleDescriptorEntry {
    let insert_result = MapSourceTextModuleDescriptorEntryAstRawString::insert_pair::<(), ()>(
        export_names as *mut MapSourceTextModuleDescriptorEntryAstRawString,
        &mut make_pair::<*const AstRawString, *const SourceTextModuleDescriptorEntry>(
            (*candidate).export_name,
            candidate,
        ),
    );
    if insert_result.second {
        return current_duplicate;
    }
    if current_duplicate.is_null() {
        current_duplicate =
            (*__map_iterator::<TreeIteratorSourceTextModuleDescriptorEntry>::arrow(&raw const insert_result.first))
                .second;
    }
    if (*candidate).location.beg_pos > (*current_duplicate).location.beg_pos { candidate } else { current_duplicate }
}

impl SourceTextModuleDescriptor {
    /// If there are multiple export entries with the same export name, return the
    /// last of them (in source order).  Otherwise return nullptr.
    pub unsafe fn find_duplicate_export(this: *const Self, zone: *mut Zone) -> *const SourceTextModuleDescriptorEntry {
        let mut duplicate: *const SourceTextModuleDescriptorEntry = std::ptr::null::<SourceTextModuleDescriptorEntry>();
        rt::object!(export_names = ZoneMapSourceTextModuleDescriptorEntryAstRawString::construct(zone));
        let mut begin = MultimapSourceTextModuleDescriptorEntry::begin_const(&raw const (*this).regular_exports.base);
        let end = MultimapSourceTextModuleDescriptorEntry::end_const(&raw const (*this).regular_exports.base);
        while ne_tree_const_iterator::<
            *const AstRawString,
            *mut SourceTextModuleDescriptorEntry,
            TreeNodeSourceTextModuleDescriptorEntry_2,
        >(begin, end)
        {
            let elem = __map_const_iterator::<TreeConstIteratorAstRawStringSourceTextModuleDescriptorEntry_2>::deref(
                &raw const begin,
            );
            duplicate = better_duplicate((*elem).second, export_names, duplicate);
            __map_const_iterator::<TreeConstIteratorAstRawStringSourceTextModuleDescriptorEntry_2>::inc(&raw mut begin);
        }
        for entry in rt::values(
            ZoneVector::<*const SourceTextModuleDescriptorEntry>::begin_const(&raw const (*this).special_exports),
            ZoneVector::<*const SourceTextModuleDescriptorEntry>::end_const(&raw const (*this).special_exports),
        ) {
            if (*entry).export_name.is_null() {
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
        this: *mut Self,
        module_scope: *mut ModuleScope,
        error_handler: *mut PendingCompilationErrorHandler,
        zone: *mut Zone,
    ) -> bool {
        // Report error iff there are duplicate exports.
        let entry = Self::find_duplicate_export(this, zone);
        if !entry.is_null() {
            PendingCompilationErrorHandler::report_message_at_ast_raw_string(
                error_handler,
                (*entry).location.beg_pos,
                (*entry).location.end_pos,
                MessageTemplate::DuplicateExport,
                (*entry).export_name,
            );
            return false;
        }
        // Report error iff there are exports of non-existent local names.
        let mut begin = MultimapSourceTextModuleDescriptorEntry::begin(&raw mut (*this).regular_exports.base);
        let end = MultimapSourceTextModuleDescriptorEntry::end(&raw mut (*this).regular_exports.base);
        while ne::<*const AstRawString, *mut SourceTextModuleDescriptorEntry, TreeNodeSourceTextModuleDescriptorEntry_2>(
            begin, end,
        ) {
            let elem = __map_iterator::<TreeIteratorSourceTextModuleDescriptorEntry_2>::deref(&raw const begin)
                as *const pair<*const AstRawString, *mut SourceTextModuleDescriptorEntry>;
            let entry = (*elem).second as *const SourceTextModuleDescriptorEntry;
            let var = Scope::lookup_local(module_scope as *mut Scope, (*entry).local_name);
            if var.is_null() {
                PendingCompilationErrorHandler::report_message_at_ast_raw_string(
                    error_handler,
                    (*entry).location.beg_pos,
                    (*entry).location.end_pos,
                    MessageTemplate::ModuleExportUndefined,
                    (*entry).local_name,
                );
                return false;
            }
            Variable::set_is_used(var);
            __map_iterator::<TreeIteratorSourceTextModuleDescriptorEntry_2>::inc(&raw mut begin);
        }
        Self::make_indirect_exports_explicit(this, zone);
        Self::assign_cell_indices(this);
        true
    }
}
