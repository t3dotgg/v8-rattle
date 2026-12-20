// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/ls/message.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser::Construct;
use crate::lib::map::{MapJsonValue, ne_tree_const_iterator};
use crate::lib::memory::allocator;
use crate::lib::string::basic_string;
use crate::lib::tree::__tree_node;
use crate::lib::utility::PairStringBasicStringConstJsonValue;
use crate::lib::vector::VectorJsonValue_2;
use crate::opaque::ValueTypeJsonValue;
use crate::src::base::logging::{check, v8_fatal};
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::source_positions::{SourceFileMap, SourcePosition};

/// Base class for Messages and Objects that are backed by either a
/// JsonValue or a reference to a JsonObject.
/// Helper methods are used by macros to implement typed accessors.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseJsonAccessor {
    pub vptr: *const rt::Table,
}

impl BaseJsonAccessor {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const BASE_JSON_ACCESSOR_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn get_object<T: Copy>(ret: *mut T, this: *mut Self, property: *const basic_string<i8>)
    where
        T: New,
    {
        *ret = <T as New>::new(Self::get_object_property(this, property));
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn has_property(this: *const Self, property: *const basic_string<i8>) -> bool {
        MapJsonValue::count_json_value(((**(this as *const *const BaseJsonAccessorVtable)).object)(this), property) > 0
    }

    #[inline]
    pub unsafe fn set_null(this: *mut Self, property: *const basic_string<i8>) {
        {
            rt::temp!(t, JsonValue);
            JsonValue::json_null(t.p());
            let a = t.live();
            JsonValue::assign_move(
                MapJsonValue::index_string_basic_string(
                    ((**(this as *const *const BaseJsonAccessorVtable)).object_2)(this),
                    property,
                ),
                a,
            );
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn is_null(this: *const Self, property: *const basic_string<i8>) -> bool {
        Self::has_property(this, property)
            && (*MapJsonValue::at_string(((**(this as *const *const BaseJsonAccessorVtable)).object)(this), property))
                .tag
                == JsonValue::IS_NULL
    }

    #[inline]
    pub unsafe fn get_object_property(this: *mut Self, property: *const basic_string<i8>) -> *mut MapJsonValue {
        if !JsonValue::is_object(MapJsonValue::index_string_basic_string(
            ((**(this as *const *const BaseJsonAccessorVtable)).object_2)(this),
            property,
        )) {
            {
                rt::temp!(t, MapJsonValue);
                rt::temp!(t_2, JsonValue);
                JsonValue::from_json_object(t_2.p(), {
                    MapJsonValue::construct(t.p());
                    t.live()
                });
                let a = t_2.live();
                JsonValue::assign_move(
                    MapJsonValue::index_string_basic_string(
                        ((**(this as *const *const BaseJsonAccessorVtable)).object_2)(this),
                        property,
                    ),
                    a,
                );
            }
        }
        JsonValue::to_object_mut(MapJsonValue::index_string_basic_string(
            ((**(this as *const *const BaseJsonAccessorVtable)).object_2)(this),
            property,
        ))
    }

    #[inline]
    pub unsafe fn get_array_property(this: *mut Self, property: *const basic_string<i8>) -> *mut VectorJsonValue_2 {
        if !JsonValue::is_array(MapJsonValue::index_string_basic_string(
            ((**(this as *const *const BaseJsonAccessorVtable)).object_2)(this),
            property,
        )) {
            {
                rt::temp!(t, VectorJsonValue_2);
                rt::temp!(t_2, JsonValue);
                JsonValue::from_json_array(t_2.p(), {
                    *t.p() = VectorJsonValue_2::new();
                    t.live()
                });
                let a = t_2.live();
                JsonValue::assign_move(
                    MapJsonValue::index_string_basic_string(
                        ((**(this as *const *const BaseJsonAccessorVtable)).object_2)(this),
                        property,
                    ),
                    a,
                );
            }
        }
        JsonValue::to_array_mut(MapJsonValue::index_string_basic_string(
            ((**(this as *const *const BaseJsonAccessorVtable)).object_2)(this),
            property,
        ))
    }

    #[inline]
    pub unsafe fn add_object_element_to_array_property(
        this: *mut Self,
        property: *const basic_string<i8>,
    ) -> *mut MapJsonValue {
        let array: *mut VectorJsonValue_2 = Self::get_array_property(this, property);
        {
            rt::temp!(t, MapJsonValue);
            rt::temp!(t_2, JsonValue);
            VectorJsonValue_2::push_back_move_move_10(array, {
                JsonValue::from_json_object(t_2.p(), {
                    MapJsonValue::construct(t.p());
                    t.live()
                });
                t_2.live()
            });
        }
        JsonValue::to_object_mut(VectorJsonValue_2::back(array))
    }
}

pub static BASE_JSON_ACCESSOR_TYPE_INFO: rt::Const<rt::TypeInfo> =
    rt::Const::new(rt::TypeInfo::new(c"N2v88internal6torque2ls16BaseJsonAccessorE"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseJsonAccessorVtable {
    pub object: unsafe fn(*const BaseJsonAccessor) -> *const MapJsonValue,
    pub object_2: unsafe fn(*mut BaseJsonAccessor) -> *mut MapJsonValue,
}

pub static BASE_JSON_ACCESSOR_VTABLE: rt::Const<(rt::VTable<BaseJsonAccessorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: BASE_JSON_ACCESSOR_TYPE_INFO.p(),
    slots: BaseJsonAccessorVtable { object: |p0| rt::pure_virtual(), object_2: |p0| rt::pure_virtual() },
},));

/// Base class for Requests, Responses and Notifications.
/// In contrast to "BaseObject", a Message owns the backing JsonValue of the
/// whole object tree; i.e. value serves as root.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Message {
    pub base: BaseJsonAccessor,
    pub value: JsonValue,
}

impl Message {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        JsonValue::assign_move(&raw mut (*this).value, &raw mut (*p1).value);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MESSAGE_VTABLE.0.0.slots as *const rt::Table;
        JsonValue::destroy(&raw mut (*this).value);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut BaseJsonAccessor) = BaseJsonAccessor::new();
        (*this).base.vptr = &raw const MESSAGE_VTABLE.0.0.slots as *const rt::Table;
        JsonValue::construct(&raw mut (*this).value);

        {
            rt::temp!(t, MapJsonValue);
            rt::temp!(t_2, JsonValue);
            JsonValue::assign_move(&raw mut (*this).value, {
                JsonValue::from_json_object(t_2.p(), {
                    MapJsonValue::construct(t.p());
                    t.live()
                });
                t_2.live()
            });
        }
        {
            rt::temp!(t, basic_string<i8>);
            Self::set_jsonrpc(this, {
                <basic_string<i8>>::construct_with_s(t.p(), c"2.0".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
        }
    }

    #[inline]
    pub unsafe fn construct_with_value(this: *mut Self, value: *mut JsonValue) {
        *(this as *mut BaseJsonAccessor) = BaseJsonAccessor::new();
        (*this).base.vptr = &raw const MESSAGE_VTABLE.0.0.slots as *const rt::Table;
        JsonValue::construct_move(&raw mut (*this).value, value);
        check!((*this).value.tag == JsonValue::OBJECT, c"value_.tag == JsonValue::OBJECT");
    }

    #[inline]
    pub unsafe fn get_json_value(this: *mut Self) -> *mut JsonValue { &raw mut (*this).value }

    #[inline]
    pub unsafe fn set_jsonrpc(this: *mut Self, str_: *const basic_string<i8>) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, basic_string<i8>);
            JsonValue::from_string(t.p(), str_);
            let a = t.live();
            JsonValue::assign_move(
                MapJsonValue::index_move_json_value(Self::object_mut(this), {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"jsonrpc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                }),
                a,
            );
        }
    }

    #[inline]
    pub unsafe fn object(this: *const Self) -> *const MapJsonValue { JsonValue::to_object(&raw const (*this).value) }

    #[inline]
    pub unsafe fn object_mut(this: *mut Self) -> *mut MapJsonValue { JsonValue::to_object_mut(&raw mut (*this).value) }
}

pub static MESSAGE_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque2ls7MessageE", BASE_JSON_ACCESSOR_TYPE_INFO.p()));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MessageVtable {
    pub object: unsafe fn(*const Message) -> *const MapJsonValue,
    pub object_2: unsafe fn(*mut Message) -> *mut MapJsonValue,
}

impl rt::Destroy for Message {
    #[inline(always)]
    unsafe fn destroy(this: *mut Message) { Message::destroy(this) }
}

pub static MESSAGE_VTABLE: rt::Const<(rt::VTable<MessageVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: MESSAGE_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: MessageVtable { object: Message::object, object_2: Message::object_mut },
},));

/// Base class for complex type that might be part of a Message.
/// Instead of creating theses directly, use the accessors on the
/// root Message or a parent object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NestedJsonAccessor {
    pub base: BaseJsonAccessor,
    pub object: *mut MapJsonValue,
}

impl NestedJsonAccessor {
    #[inline]
    pub unsafe fn new(object: *mut MapJsonValue) -> Self {
        let mut this = Self { base: BaseJsonAccessor::new(), object };
        this.base.vptr = &raw const NESTED_JSON_ACCESSOR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn object(this: *const Self) -> *const MapJsonValue { (*this).object }

    #[inline]
    pub unsafe fn object_mut(this: *mut Self) -> *mut MapJsonValue { (*this).object }
}

pub static NESTED_JSON_ACCESSOR_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque2ls18NestedJsonAccessorE", BASE_JSON_ACCESSOR_TYPE_INFO.p()),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NestedJsonAccessorVtable {
    pub object: unsafe fn(*const NestedJsonAccessor) -> *const MapJsonValue,
    pub object_2: unsafe fn(*mut NestedJsonAccessor) -> *mut MapJsonValue,
}

pub static NESTED_JSON_ACCESSOR_VTABLE: rt::Const<(rt::VTable<NestedJsonAccessorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: NESTED_JSON_ACCESSOR_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: NestedJsonAccessorVtable {
            object: NestedJsonAccessor::object,
            object_2: NestedJsonAccessor::object_mut,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitializeParams {
    pub base: NestedJsonAccessor,
}

pub trait New: Sized {
    unsafe fn new(p1: *mut MapJsonValue) -> Self;
}

impl InitializeParams {
    #[inline]
    pub unsafe fn new(p1: *mut MapJsonValue) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.base.base.vptr = &raw const INITIALIZE_PARAMS_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl New for InitializeParams {
    #[inline(always)]
    unsafe fn new(p1: *mut MapJsonValue) -> Self { InitializeParams::new(p1) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitializeParamsVtable {
    pub object: unsafe fn(*const InitializeParams) -> *const MapJsonValue,
    pub object_2: unsafe fn(*mut InitializeParams) -> *mut MapJsonValue,
}

pub static INITIALIZE_PARAMS_VTABLE: rt::Const<(rt::VTable<InitializeParamsVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InitializeParamsVtable {
        object: |p0| unsafe { NestedJsonAccessor::object(p0 as *const NestedJsonAccessor) },
        object_2: |p0| unsafe { NestedJsonAccessor::object_mut(p0 as *mut NestedJsonAccessor) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FileListParams {
    pub base: NestedJsonAccessor,
}

impl FileListParams {
    #[inline]
    pub unsafe fn new(p1: *mut MapJsonValue) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.base.base.vptr = &raw const FILE_LIST_PARAMS_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl New for FileListParams {
    #[inline(always)]
    unsafe fn new(p1: *mut MapJsonValue) -> Self { FileListParams::new(p1) }
}

pub static FILE_LIST_PARAMS_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls14FileListParamsE",
        NESTED_JSON_ACCESSOR_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FileListParamsVtable {
    pub object: unsafe fn(*const FileListParams) -> *const MapJsonValue,
    pub object_2: unsafe fn(*mut FileListParams) -> *mut MapJsonValue,
}

pub static FILE_LIST_PARAMS_VTABLE: rt::Const<(rt::VTable<FileListParamsVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: FILE_LIST_PARAMS_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: FileListParamsVtable {
        object: |p0| unsafe { NestedJsonAccessor::object(p0 as *const NestedJsonAccessor) },
        object_2: |p0| unsafe { NestedJsonAccessor::object_mut(p0 as *mut NestedJsonAccessor) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FileSystemWatcher {
    pub base: NestedJsonAccessor,
}

impl FileSystemWatcher {
    #[inline]
    pub unsafe fn new(p1: *mut MapJsonValue) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.base.base.vptr = &raw const FILE_SYSTEM_WATCHER_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub type WatchKind = u32;
impl FileSystemWatcher {
    pub const CREATE: WatchKind = 1;
    pub const CHANGE: WatchKind = 2;
    pub const DELETE: WatchKind = 4;
    pub const ALL: WatchKind = Self::CREATE | Self::CHANGE | Self::DELETE;

    #[inline]
    pub unsafe fn set_glob_pattern(this: *mut Self, str_: *const basic_string<i8>) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, basic_string<i8>);
            JsonValue::from_string(t.p(), str_);
            let a = t.live();
            JsonValue::assign_move(
                MapJsonValue::index_move_json_value(NestedJsonAccessor::object_mut(this as *mut NestedJsonAccessor), {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"globPattern".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                }),
                a,
            );
        }
    }

    #[inline]
    pub unsafe fn set_kind(this: *mut Self, n: i32) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, basic_string<i8>);
            JsonValue::from(t.p(), n as f64);
            let a = t.live();
            JsonValue::assign_move(
                MapJsonValue::index_move_json_value(NestedJsonAccessor::object_mut(this as *mut NestedJsonAccessor), {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"kind".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                }),
                a,
            );
        }
    }
}

pub static FILE_SYSTEM_WATCHER_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls17FileSystemWatcherE",
        NESTED_JSON_ACCESSOR_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FileSystemWatcherVtable {
    pub object: unsafe fn(*const FileSystemWatcher) -> *const MapJsonValue,
    pub object_2: unsafe fn(*mut FileSystemWatcher) -> *mut MapJsonValue,
}

pub static FILE_SYSTEM_WATCHER_VTABLE: rt::Const<(rt::VTable<FileSystemWatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: FILE_SYSTEM_WATCHER_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: FileSystemWatcherVtable {
            object: |p0| unsafe { NestedJsonAccessor::object(p0 as *const NestedJsonAccessor) },
            object_2: |p0| unsafe { NestedJsonAccessor::object_mut(p0 as *mut NestedJsonAccessor) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DidChangeWatchedFilesRegistrationOptions {
    pub base: NestedJsonAccessor,
}

impl DidChangeWatchedFilesRegistrationOptions {
    #[inline]
    pub unsafe fn new(p1: *mut MapJsonValue) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.base.base.vptr =
            &raw const DID_CHANGE_WATCHED_FILES_REGISTRATION_OPTIONS_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl New for DidChangeWatchedFilesRegistrationOptions {
    #[inline(always)]
    unsafe fn new(p1: *mut MapJsonValue) -> Self { DidChangeWatchedFilesRegistrationOptions::new(p1) }
}

impl DidChangeWatchedFilesRegistrationOptions {
    #[inline]
    pub unsafe fn add_watchers(ret: *mut FileSystemWatcher, this: *mut Self) {
        let new_element: *mut MapJsonValue = {
            rt::temp!(t, basic_string<i8>);
            BaseJsonAccessor::add_object_element_to_array_property(&raw mut (*this).base.base, {
                <basic_string<i8>>::construct_with_s(t.p(), c"watchers".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            })
        };
        *ret = FileSystemWatcher::new(new_element);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn watchers_size(this: *mut Self) -> usize {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), c"watchers".as_ptr(), rt::zeroed!(allocator<i8>));
        VectorJsonValue_2::size(BaseJsonAccessor::get_array_property(&raw mut (*this).base.base, t.live()))
    }
}

pub static DID_CHANGE_WATCHED_FILES_REGISTRATION_OPTIONS_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls40DidChangeWatchedFilesRegistrationOptionsE",
        NESTED_JSON_ACCESSOR_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DidChangeWatchedFilesRegistrationOptionsVtable {
    pub object: unsafe fn(*const DidChangeWatchedFilesRegistrationOptions) -> *const MapJsonValue,
    pub object_2: unsafe fn(*mut DidChangeWatchedFilesRegistrationOptions) -> *mut MapJsonValue,
}

pub static DID_CHANGE_WATCHED_FILES_REGISTRATION_OPTIONS_VTABLE: rt::Const<(
    rt::VTable<DidChangeWatchedFilesRegistrationOptionsVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: DID_CHANGE_WATCHED_FILES_REGISTRATION_OPTIONS_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: DidChangeWatchedFilesRegistrationOptionsVtable {
        object: |p0| unsafe { NestedJsonAccessor::object(p0 as *const NestedJsonAccessor) },
        object_2: |p0| unsafe { NestedJsonAccessor::object_mut(p0 as *mut NestedJsonAccessor) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DidChangeWatchedFilesParams {
    pub base: NestedJsonAccessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TextDocumentSyncOptions {
    pub base: NestedJsonAccessor,
}

impl TextDocumentSyncOptions {
    #[inline]
    pub unsafe fn new(p1: *mut MapJsonValue) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.base.base.vptr = &raw const TEXT_DOCUMENT_SYNC_OPTIONS_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl New for TextDocumentSyncOptions {
    #[inline(always)]
    unsafe fn new(p1: *mut MapJsonValue) -> Self { TextDocumentSyncOptions::new(p1) }
}

pub static TEXT_DOCUMENT_SYNC_OPTIONS_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls23TextDocumentSyncOptionsE",
        NESTED_JSON_ACCESSOR_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TextDocumentSyncOptionsVtable {
    pub object: unsafe fn(*const TextDocumentSyncOptions) -> *const MapJsonValue,
    pub object_2: unsafe fn(*mut TextDocumentSyncOptions) -> *mut MapJsonValue,
}

pub static TEXT_DOCUMENT_SYNC_OPTIONS_VTABLE: rt::Const<(rt::VTable<TextDocumentSyncOptionsVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: TEXT_DOCUMENT_SYNC_OPTIONS_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: TextDocumentSyncOptionsVtable {
            object: |p0| unsafe { NestedJsonAccessor::object(p0 as *const NestedJsonAccessor) },
            object_2: |p0| unsafe { NestedJsonAccessor::object_mut(p0 as *mut NestedJsonAccessor) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ServerCapabilities {
    pub base: NestedJsonAccessor,
}

impl ServerCapabilities {
    #[inline]
    pub unsafe fn new(p1: *mut MapJsonValue) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.base.base.vptr = &raw const SERVER_CAPABILITIES_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl New for ServerCapabilities {
    #[inline(always)]
    unsafe fn new(p1: *mut MapJsonValue) -> Self { ServerCapabilities::new(p1) }
}

impl ServerCapabilities {
    #[inline]
    pub unsafe fn text_document_sync(ret: *mut TextDocumentSyncOptions, this: *mut Self) {
        {
            rt::temp!(t, basic_string<i8>);
            BaseJsonAccessor::get_object::<TextDocumentSyncOptions>(ret, &raw mut (*this).base.base, {
                <basic_string<i8>>::construct_with_s(t.p(), c"textDocumentSync".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn definition_provider(this: *const Self) -> bool {
        JsonValue::to_bool(MapJsonValue::at_i8::<19>(
            NestedJsonAccessor::object(this as *const NestedJsonAccessor),
            rt::literal(b"definitionProvider\0"),
        ))
    }

    #[inline]
    pub unsafe fn set_definition_provider(this: *mut Self, b: bool) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, basic_string<i8>);
            JsonValue::from_bool(t.p(), b);
            let a = t.live();
            JsonValue::assign_move(
                MapJsonValue::index_move_json_value(NestedJsonAccessor::object_mut(this as *mut NestedJsonAccessor), {
                    <basic_string<i8>>::construct_with_s(
                        t_2.p(),
                        c"definitionProvider".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_2.live()
                }),
                a,
            );
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn document_symbol_provider(this: *const Self) -> bool {
        JsonValue::to_bool(MapJsonValue::at_i8::<23>(
            NestedJsonAccessor::object(this as *const NestedJsonAccessor),
            rt::literal(b"documentSymbolProvider\0"),
        ))
    }

    #[inline]
    pub unsafe fn set_document_symbol_provider(this: *mut Self, b: bool) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, basic_string<i8>);
            JsonValue::from_bool(t.p(), b);
            let a = t.live();
            JsonValue::assign_move(
                MapJsonValue::index_move_json_value(NestedJsonAccessor::object_mut(this as *mut NestedJsonAccessor), {
                    <basic_string<i8>>::construct_with_s(
                        t_2.p(),
                        c"documentSymbolProvider".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_2.live()
                }),
                a,
            );
        }
    }
}

pub static SERVER_CAPABILITIES_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls18ServerCapabilitiesE",
        NESTED_JSON_ACCESSOR_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ServerCapabilitiesVtable {
    pub object: unsafe fn(*const ServerCapabilities) -> *const MapJsonValue,
    pub object_2: unsafe fn(*mut ServerCapabilities) -> *mut MapJsonValue,
}

pub static SERVER_CAPABILITIES_VTABLE: rt::Const<(rt::VTable<ServerCapabilitiesVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: SERVER_CAPABILITIES_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ServerCapabilitiesVtable {
            object: |p0| unsafe { NestedJsonAccessor::object(p0 as *const NestedJsonAccessor) },
            object_2: |p0| unsafe { NestedJsonAccessor::object_mut(p0 as *mut NestedJsonAccessor) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitializeResult {
    pub base: NestedJsonAccessor,
}

impl InitializeResult {
    #[inline]
    pub unsafe fn new(p1: *mut MapJsonValue) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.base.base.vptr = &raw const INITIALIZE_RESULT_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl New for InitializeResult {
    #[inline(always)]
    unsafe fn new(p1: *mut MapJsonValue) -> Self { InitializeResult::new(p1) }
}

impl InitializeResult {
    #[inline]
    pub unsafe fn capabilities(ret: *mut ServerCapabilities, this: *mut Self) {
        {
            rt::temp!(t, basic_string<i8>);
            BaseJsonAccessor::get_object::<ServerCapabilities>(ret, &raw mut (*this).base.base, {
                <basic_string<i8>>::construct_with_s(t.p(), c"capabilities".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
        }
    }
}

pub static INITIALIZE_RESULT_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls16InitializeResultE",
        NESTED_JSON_ACCESSOR_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitializeResultVtable {
    pub object: unsafe fn(*const InitializeResult) -> *const MapJsonValue,
    pub object_2: unsafe fn(*mut InitializeResult) -> *mut MapJsonValue,
}

pub static INITIALIZE_RESULT_VTABLE: rt::Const<(rt::VTable<InitializeResultVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: INITIALIZE_RESULT_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: InitializeResultVtable {
        object: |p0| unsafe { NestedJsonAccessor::object(p0 as *const NestedJsonAccessor) },
        object_2: |p0| unsafe { NestedJsonAccessor::object_mut(p0 as *mut NestedJsonAccessor) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration {
    pub base: NestedJsonAccessor,
}

impl Registration {
    #[inline]
    pub unsafe fn new(p1: *mut MapJsonValue) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.base.base.vptr = &raw const REGISTRATION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn set_id(this: *mut Self, str_: *const basic_string<i8>) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, basic_string<i8>);
            JsonValue::from_string(t.p(), str_);
            let a = t.live();
            JsonValue::assign_move(
                MapJsonValue::index_move_json_value(NestedJsonAccessor::object_mut(this as *mut NestedJsonAccessor), {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"id".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                }),
                a,
            );
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn method(this: *const Self) -> *const basic_string<i8> {
        JsonValue::to_string(MapJsonValue::at_i8::<7>(
            NestedJsonAccessor::object(this as *const NestedJsonAccessor),
            rt::literal(b"method\0"),
        ))
    }

    #[inline]
    pub unsafe fn set_method(this: *mut Self, str_: *const basic_string<i8>) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, basic_string<i8>);
            JsonValue::from_string(t.p(), str_);
            let a = t.live();
            JsonValue::assign_move(
                MapJsonValue::index_move_json_value(NestedJsonAccessor::object_mut(this as *mut NestedJsonAccessor), {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"method".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                }),
                a,
            );
        }
    }

    #[inline]
    pub unsafe fn register_options(ret: *mut DidChangeWatchedFilesRegistrationOptions, this: *mut Self) {
        {
            rt::temp!(t, basic_string<i8>);
            BaseJsonAccessor::get_object::<DidChangeWatchedFilesRegistrationOptions>(
                ret,
                &raw mut (*this).base.base,
                {
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"registerOptions".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                },
            );
        }
    }
}

pub static REGISTRATION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls12RegistrationE",
        NESTED_JSON_ACCESSOR_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationVtable {
    pub object: unsafe fn(*const Registration) -> *const MapJsonValue,
    pub object_2: unsafe fn(*mut Registration) -> *mut MapJsonValue,
}

pub static REGISTRATION_VTABLE: rt::Const<(rt::VTable<RegistrationVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: REGISTRATION_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: RegistrationVtable {
        object: |p0| unsafe { NestedJsonAccessor::object(p0 as *const NestedJsonAccessor) },
        object_2: |p0| unsafe { NestedJsonAccessor::object_mut(p0 as *mut NestedJsonAccessor) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationParams {
    pub base: NestedJsonAccessor,
}

impl RegistrationParams {
    #[inline]
    pub unsafe fn new(p1: *mut MapJsonValue) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.base.base.vptr = &raw const REGISTRATION_PARAMS_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl New for RegistrationParams {
    #[inline(always)]
    unsafe fn new(p1: *mut MapJsonValue) -> Self { RegistrationParams::new(p1) }
}

impl RegistrationParams {
    #[inline]
    pub unsafe fn add_registrations(ret: *mut Registration, this: *mut Self) {
        let new_element: *mut MapJsonValue = {
            rt::temp!(t, basic_string<i8>);
            BaseJsonAccessor::add_object_element_to_array_property(&raw mut (*this).base.base, {
                <basic_string<i8>>::construct_with_s(t.p(), c"registrations".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            })
        };
        *ret = Registration::new(new_element);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn registrations(ret: *mut Registration, this: *mut Self, idx: usize) {
        rt::check!(idx < Self::registrations_size(this), v8_fatal, c"idx < registrations_size()");
        *ret = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"registrations".as_ptr(), rt::zeroed!(allocator<i8>));
            Registration::new(JsonValue::to_object_mut(VectorJsonValue_2::index(
                BaseJsonAccessor::get_array_property(&raw mut (*this).base.base, t.live()),
                idx,
            )))
        };
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn registrations_size(this: *mut Self) -> usize {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), c"registrations".as_ptr(), rt::zeroed!(allocator<i8>));
        VectorJsonValue_2::size(BaseJsonAccessor::get_array_property(&raw mut (*this).base.base, t.live()))
    }
}

pub static REGISTRATION_PARAMS_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls18RegistrationParamsE",
        NESTED_JSON_ACCESSOR_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationParamsVtable {
    pub object: unsafe fn(*const RegistrationParams) -> *const MapJsonValue,
    pub object_2: unsafe fn(*mut RegistrationParams) -> *mut MapJsonValue,
}

pub static REGISTRATION_PARAMS_VTABLE: rt::Const<(rt::VTable<RegistrationParamsVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: REGISTRATION_PARAMS_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: RegistrationParamsVtable {
            object: |p0| unsafe { NestedJsonAccessor::object(p0 as *const NestedJsonAccessor) },
            object_2: |p0| unsafe { NestedJsonAccessor::object_mut(p0 as *mut NestedJsonAccessor) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonPosition {
    pub base: NestedJsonAccessor,
}

impl JsonPosition {
    #[inline]
    pub unsafe fn new(p1: *mut MapJsonValue) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.base.base.vptr = &raw const JSON_POSITION_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl New for JsonPosition {
    #[inline(always)]
    unsafe fn new(p1: *mut MapJsonValue) -> Self { JsonPosition::new(p1) }
}

impl JsonPosition {
    #[inline]
    pub unsafe fn line(this: *const Self) -> i32 {
        rt::f64_to_i32(JsonValue::to_number(MapJsonValue::at_i8_2::<5>(
            NestedJsonAccessor::object(this as *const NestedJsonAccessor),
            rt::literal(b"line\0"),
        )))
    }

    #[inline]
    pub unsafe fn set_line(this: *mut Self, n: i32) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, basic_string<i8>);
            JsonValue::from(t.p(), n as f64);
            let a = t.live();
            JsonValue::assign_move(
                MapJsonValue::index_move_json_value(NestedJsonAccessor::object_mut(this as *mut NestedJsonAccessor), {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"line".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                }),
                a,
            );
        }
    }

    #[inline]
    pub unsafe fn character(this: *const Self) -> i32 {
        rt::f64_to_i32(JsonValue::to_number(MapJsonValue::at_i8_2::<10>(
            NestedJsonAccessor::object(this as *const NestedJsonAccessor),
            rt::literal(b"character\0"),
        )))
    }

    #[inline]
    pub unsafe fn set_character(this: *mut Self, n: i32) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, basic_string<i8>);
            JsonValue::from(t.p(), n as f64);
            let a = t.live();
            JsonValue::assign_move(
                MapJsonValue::index_move_json_value(NestedJsonAccessor::object_mut(this as *mut NestedJsonAccessor), {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"character".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                }),
                a,
            );
        }
    }
}

pub static JSON_POSITION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls12JsonPositionE",
        NESTED_JSON_ACCESSOR_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonPositionVtable {
    pub object: unsafe fn(*const JsonPosition) -> *const MapJsonValue,
    pub object_2: unsafe fn(*mut JsonPosition) -> *mut MapJsonValue,
}

pub static JSON_POSITION_VTABLE: rt::Const<(rt::VTable<JsonPositionVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: JSON_POSITION_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: JsonPositionVtable {
        object: |p0| unsafe { NestedJsonAccessor::object(p0 as *const NestedJsonAccessor) },
        object_2: |p0| unsafe { NestedJsonAccessor::object_mut(p0 as *mut NestedJsonAccessor) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Range {
    pub base: NestedJsonAccessor,
}

impl Range {
    #[inline]
    pub unsafe fn new(p1: *mut MapJsonValue) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.base.base.vptr = &raw const RANGE_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl New for Range {
    #[inline(always)]
    unsafe fn new(p1: *mut MapJsonValue) -> Self { Range::new(p1) }
}

impl Range {
    #[inline]
    pub unsafe fn start(ret: *mut JsonPosition, this: *mut Self) {
        {
            rt::temp!(t, basic_string<i8>);
            BaseJsonAccessor::get_object::<JsonPosition>(ret, &raw mut (*this).base.base, {
                <basic_string<i8>>::construct_with_s(t.p(), c"start".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
        }
    }

    #[inline]
    pub unsafe fn end(ret: *mut JsonPosition, this: *mut Self) {
        {
            rt::temp!(t, basic_string<i8>);
            BaseJsonAccessor::get_object::<JsonPosition>(ret, &raw mut (*this).base.base, {
                <basic_string<i8>>::construct_with_s(t.p(), c"end".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
        }
    }
}

pub static RANGE_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque2ls5RangeE",
    NESTED_JSON_ACCESSOR_TYPE_INFO.p() as *const rt::TypeInfo,
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RangeVtable {
    pub object: unsafe fn(*const Range) -> *const MapJsonValue,
    pub object_2: unsafe fn(*mut Range) -> *mut MapJsonValue,
}

pub static RANGE_VTABLE: rt::Const<(rt::VTable<RangeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: RANGE_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: RangeVtable {
        object: |p0| unsafe { NestedJsonAccessor::object(p0 as *const NestedJsonAccessor) },
        object_2: |p0| unsafe { NestedJsonAccessor::object_mut(p0 as *mut NestedJsonAccessor) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Location {
    pub base: NestedJsonAccessor,
}

impl Location {
    #[inline]
    pub unsafe fn new(p1: *mut MapJsonValue) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.base.base.vptr = &raw const LOCATION_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl New for Location {
    #[inline(always)]
    unsafe fn new(p1: *mut MapJsonValue) -> Self { Location::new(p1) }
}

impl Location {
    #[inline]
    pub unsafe fn set_uri(this: *mut Self, str_: *const basic_string<i8>) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, basic_string<i8>);
            JsonValue::from_string(t.p(), str_);
            let a = t.live();
            JsonValue::assign_move(
                MapJsonValue::index_move_json_value(NestedJsonAccessor::object_mut(this as *mut NestedJsonAccessor), {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"uri".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                }),
                a,
            );
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn uri(this: *const Self) -> *const basic_string<i8> {
        JsonValue::to_string(MapJsonValue::at_i8::<4>(
            NestedJsonAccessor::object(this as *const NestedJsonAccessor),
            rt::literal(b"uri\0"),
        ))
    }

    #[inline]
    pub unsafe fn range(ret: *mut Range, this: *mut Self) {
        {
            rt::temp!(t, basic_string<i8>);
            BaseJsonAccessor::get_object::<Range>(ret, &raw mut (*this).base.base, {
                <basic_string<i8>>::construct_with_s(t.p(), c"range".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
        }
    }

    #[inline]
    pub unsafe fn set_to(this: *mut Self, position: SourcePosition) {
        {
            rt::temp!(t, basic_string<i8>);
            Self::set_uri(this, {
                SourceFileMap::absolute_path(t.p(), position.source);
                t.live()
            });
        }
        {
            let mut t = rt::room!(Range);
            let mut t_2 = rt::room!(JsonPosition);
            JsonPosition::set_line(
                {
                    Range::start(&raw mut t_2, {
                        Self::range(&raw mut t, this);
                        &raw mut t
                    });
                    &raw mut t_2
                },
                position.start.line,
            );
        }
        {
            let mut t = rt::room!(Range);
            let mut t_2 = rt::room!(JsonPosition);
            JsonPosition::set_character(
                {
                    Range::start(&raw mut t_2, {
                        Self::range(&raw mut t, this);
                        &raw mut t
                    });
                    &raw mut t_2
                },
                position.start.column,
            );
        }
        {
            let mut t = rt::room!(Range);
            let mut t_2 = rt::room!(JsonPosition);
            JsonPosition::set_line(
                {
                    Range::end(&raw mut t_2, {
                        Self::range(&raw mut t, this);
                        &raw mut t
                    });
                    &raw mut t_2
                },
                position.end.line,
            );
        }
        {
            let mut t = rt::room!(Range);
            let mut t_2 = rt::room!(JsonPosition);
            JsonPosition::set_character(
                {
                    Range::end(&raw mut t_2, {
                        Self::range(&raw mut t, this);
                        &raw mut t
                    });
                    &raw mut t_2
                },
                position.end.column,
            );
        }
    }
}

pub static LOCATION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque2ls8LocationE",
    NESTED_JSON_ACCESSOR_TYPE_INFO.p() as *const rt::TypeInfo,
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocationVtable {
    pub object: unsafe fn(*const Location) -> *const MapJsonValue,
    pub object_2: unsafe fn(*mut Location) -> *mut MapJsonValue,
}

pub static LOCATION_VTABLE: rt::Const<(rt::VTable<LocationVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: LOCATION_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: LocationVtable {
        object: |p0| unsafe { NestedJsonAccessor::object(p0 as *const NestedJsonAccessor) },
        object_2: |p0| unsafe { NestedJsonAccessor::object_mut(p0 as *mut NestedJsonAccessor) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TextDocumentIdentifier {
    pub base: NestedJsonAccessor,
}

impl TextDocumentIdentifier {
    #[inline]
    pub unsafe fn new(p1: *mut MapJsonValue) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.base.base.vptr = &raw const TEXT_DOCUMENT_IDENTIFIER_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl New for TextDocumentIdentifier {
    #[inline(always)]
    unsafe fn new(p1: *mut MapJsonValue) -> Self { TextDocumentIdentifier::new(p1) }
}

impl TextDocumentIdentifier {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn set_uri(this: *mut Self, str_: *const basic_string<i8>) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, basic_string<i8>);
            JsonValue::from_string(t.p(), str_);
            let a = t.live();
            JsonValue::assign_move(
                MapJsonValue::index_move_2(NestedJsonAccessor::object_mut(this as *mut NestedJsonAccessor), {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"uri".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                }),
                a,
            );
        }
    }

    #[inline]
    pub unsafe fn uri(this: *const Self) -> *const basic_string<i8> {
        JsonValue::to_string(MapJsonValue::at_i8_2::<4>(
            NestedJsonAccessor::object(this as *const NestedJsonAccessor),
            rt::literal(b"uri\0"),
        ))
    }
}

pub static TEXT_DOCUMENT_IDENTIFIER_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls22TextDocumentIdentifierE",
        NESTED_JSON_ACCESSOR_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TextDocumentIdentifierVtable {
    pub object: unsafe fn(*const TextDocumentIdentifier) -> *const MapJsonValue,
    pub object_2: unsafe fn(*mut TextDocumentIdentifier) -> *mut MapJsonValue,
}

pub static TEXT_DOCUMENT_IDENTIFIER_VTABLE: rt::Const<(rt::VTable<TextDocumentIdentifierVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: TEXT_DOCUMENT_IDENTIFIER_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: TextDocumentIdentifierVtable {
            object: |p0| unsafe { NestedJsonAccessor::object(p0 as *const NestedJsonAccessor) },
            object_2: |p0| unsafe { NestedJsonAccessor::object_mut(p0 as *mut NestedJsonAccessor) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TextDocumentPositionParams {
    pub base: NestedJsonAccessor,
}

impl TextDocumentPositionParams {
    #[inline]
    pub unsafe fn new(p1: *mut MapJsonValue) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.base.base.vptr = &raw const TEXT_DOCUMENT_POSITION_PARAMS_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl New for TextDocumentPositionParams {
    #[inline(always)]
    unsafe fn new(p1: *mut MapJsonValue) -> Self { TextDocumentPositionParams::new(p1) }
}

impl TextDocumentPositionParams {
    #[inline]
    pub unsafe fn text_document(ret: *mut TextDocumentIdentifier, this: *mut Self) {
        {
            rt::temp!(t, basic_string<i8>);
            BaseJsonAccessor::get_object::<TextDocumentIdentifier>(ret, &raw mut (*this).base.base, {
                <basic_string<i8>>::construct_with_s(t.p(), c"textDocument".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
        }
    }

    #[inline]
    pub unsafe fn position(ret: *mut JsonPosition, this: *mut Self) {
        {
            rt::temp!(t, basic_string<i8>);
            BaseJsonAccessor::get_object::<JsonPosition>(ret, &raw mut (*this).base.base, {
                <basic_string<i8>>::construct_with_s(t.p(), c"position".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
        }
    }
}

pub static TEXT_DOCUMENT_POSITION_PARAMS_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls26TextDocumentPositionParamsE",
        NESTED_JSON_ACCESSOR_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TextDocumentPositionParamsVtable {
    pub object: unsafe fn(*const TextDocumentPositionParams) -> *const MapJsonValue,
    pub object_2: unsafe fn(*mut TextDocumentPositionParams) -> *mut MapJsonValue,
}

pub static TEXT_DOCUMENT_POSITION_PARAMS_VTABLE: rt::Const<(rt::VTable<TextDocumentPositionParamsVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: TEXT_DOCUMENT_POSITION_PARAMS_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: TextDocumentPositionParamsVtable {
            object: |p0| unsafe { NestedJsonAccessor::object(p0 as *const NestedJsonAccessor) },
            object_2: |p0| unsafe { NestedJsonAccessor::object_mut(p0 as *mut NestedJsonAccessor) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Diagnostic {
    pub base: NestedJsonAccessor,
}

impl Diagnostic {
    #[inline]
    pub unsafe fn new(p1: *mut MapJsonValue) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.base.base.vptr = &raw const DIAGNOSTIC_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub type DiagnosticSeverity = u32;
impl Diagnostic {
    pub const ERROR: DiagnosticSeverity = 1;
    pub const WARNING: DiagnosticSeverity = 2;
    pub const INFORMATION: DiagnosticSeverity = 3;
    pub const HINT: DiagnosticSeverity = 4;

    #[inline]
    pub unsafe fn range(ret: *mut Range, this: *mut Self) {
        {
            rt::temp!(t, basic_string<i8>);
            BaseJsonAccessor::get_object::<Range>(ret, &raw mut (*this).base.base, {
                <basic_string<i8>>::construct_with_s(t.p(), c"range".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
        }
    }

    #[inline]
    pub unsafe fn set_severity(this: *mut Self, n: i32) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, basic_string<i8>);
            JsonValue::from(t.p(), n as f64);
            let a = t.live();
            JsonValue::assign_move(
                MapJsonValue::index_move_json_value(NestedJsonAccessor::object_mut(this as *mut NestedJsonAccessor), {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"severity".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                }),
                a,
            );
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn severity(this: *const Self) -> i32 {
        rt::f64_to_i32(JsonValue::to_number(MapJsonValue::at_i8::<9>(
            NestedJsonAccessor::object(this as *const NestedJsonAccessor),
            rt::literal(b"severity\0"),
        )))
    }

    #[inline]
    pub unsafe fn set_source(this: *mut Self, str_: *const basic_string<i8>) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, basic_string<i8>);
            JsonValue::from_string(t.p(), str_);
            let a = t.live();
            JsonValue::assign_move(
                MapJsonValue::index_move_json_value(NestedJsonAccessor::object_mut(this as *mut NestedJsonAccessor), {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"source".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                }),
                a,
            );
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn message(this: *const Self) -> *const basic_string<i8> {
        JsonValue::to_string(MapJsonValue::at_i8::<8>(
            NestedJsonAccessor::object(this as *const NestedJsonAccessor),
            rt::literal(b"message\0"),
        ))
    }

    #[inline]
    pub unsafe fn set_message(this: *mut Self, str_: *const basic_string<i8>) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, basic_string<i8>);
            JsonValue::from_string(t.p(), str_);
            let a = t.live();
            JsonValue::assign_move(
                MapJsonValue::index_move_json_value(NestedJsonAccessor::object_mut(this as *mut NestedJsonAccessor), {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"message".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                }),
                a,
            );
        }
    }
}

pub static DIAGNOSTIC_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls10DiagnosticE",
        NESTED_JSON_ACCESSOR_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiagnosticVtable {
    pub object: unsafe fn(*const Diagnostic) -> *const MapJsonValue,
    pub object_2: unsafe fn(*mut Diagnostic) -> *mut MapJsonValue,
}

pub static DIAGNOSTIC_VTABLE: rt::Const<(rt::VTable<DiagnosticVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: DIAGNOSTIC_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: DiagnosticVtable {
        object: |p0| unsafe { NestedJsonAccessor::object(p0 as *const NestedJsonAccessor) },
        object_2: |p0| unsafe { NestedJsonAccessor::object_mut(p0 as *mut NestedJsonAccessor) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PublishDiagnosticsParams {
    pub base: NestedJsonAccessor,
}

impl PublishDiagnosticsParams {
    #[inline]
    pub unsafe fn new(p1: *mut MapJsonValue) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.base.base.vptr = &raw const PUBLISH_DIAGNOSTICS_PARAMS_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl New for PublishDiagnosticsParams {
    #[inline(always)]
    unsafe fn new(p1: *mut MapJsonValue) -> Self { PublishDiagnosticsParams::new(p1) }
}

impl PublishDiagnosticsParams {
    #[inline]
    pub unsafe fn set_uri(this: *mut Self, str_: *const basic_string<i8>) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, basic_string<i8>);
            JsonValue::from_string(t.p(), str_);
            let a = t.live();
            JsonValue::assign_move(
                MapJsonValue::index_move_json_value(NestedJsonAccessor::object_mut(this as *mut NestedJsonAccessor), {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"uri".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                }),
                a,
            );
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn uri(this: *const Self) -> *const basic_string<i8> {
        JsonValue::to_string(MapJsonValue::at_i8::<4>(
            NestedJsonAccessor::object(this as *const NestedJsonAccessor),
            rt::literal(b"uri\0"),
        ))
    }

    #[inline]
    pub unsafe fn add_diagnostics(ret: *mut Diagnostic, this: *mut Self) {
        let new_element: *mut MapJsonValue = {
            rt::temp!(t, basic_string<i8>);
            BaseJsonAccessor::add_object_element_to_array_property(&raw mut (*this).base.base, {
                <basic_string<i8>>::construct_with_s(t.p(), c"diagnostics".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            })
        };
        *ret = Diagnostic::new(new_element);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn diagnostics(ret: *mut Diagnostic, this: *mut Self, idx: usize) {
        rt::check!(idx < Self::diagnostics_size(this), v8_fatal, c"idx < diagnostics_size()");
        *ret = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"diagnostics".as_ptr(), rt::zeroed!(allocator<i8>));
            Diagnostic::new(JsonValue::to_object_mut(VectorJsonValue_2::index(
                BaseJsonAccessor::get_array_property(&raw mut (*this).base.base, t.live()),
                idx,
            )))
        };
    }

    #[inline]
    pub unsafe fn diagnostics_size(this: *mut Self) -> usize {
        rt::temp!(t, basic_string<i8>);
        VectorJsonValue_2::size(BaseJsonAccessor::get_array_property(&raw mut (*this).base.base, {
            <basic_string<i8>>::construct_with_s(t.p(), c"diagnostics".as_ptr(), rt::zeroed!(allocator<i8>));
            t.live()
        }))
    }
}

pub static PUBLISH_DIAGNOSTICS_PARAMS_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls24PublishDiagnosticsParamsE",
        NESTED_JSON_ACCESSOR_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PublishDiagnosticsParamsVtable {
    pub object: unsafe fn(*const PublishDiagnosticsParams) -> *const MapJsonValue,
    pub object_2: unsafe fn(*mut PublishDiagnosticsParams) -> *mut MapJsonValue,
}

pub static PUBLISH_DIAGNOSTICS_PARAMS_VTABLE: rt::Const<(rt::VTable<PublishDiagnosticsParamsVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: PUBLISH_DIAGNOSTICS_PARAMS_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: PublishDiagnosticsParamsVtable {
            object: |p0| unsafe { NestedJsonAccessor::object(p0 as *const NestedJsonAccessor) },
            object_2: |p0| unsafe { NestedJsonAccessor::object_mut(p0 as *mut NestedJsonAccessor) },
        },
    },));

pub type SymbolKind = u32;
pub const FILE: SymbolKind = 1;
pub const NAMESPACE: SymbolKind = 3;
pub const CLASS: SymbolKind = 5;
pub const METHOD: SymbolKind = 6;
pub const PROPERTY: SymbolKind = 7;
pub const FIELD: SymbolKind = 8;
pub const CONSTRUCTOR: SymbolKind = 9;
pub const FUNCTION: SymbolKind = 12;
pub const VARIABLE: SymbolKind = 13;
pub const CONSTANT: SymbolKind = 14;
pub const STRUCT: SymbolKind = 23;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DocumentSymbolParams {
    pub base: NestedJsonAccessor,
}

impl DocumentSymbolParams {
    #[inline]
    pub unsafe fn new(p1: *mut MapJsonValue) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.base.base.vptr = &raw const DOCUMENT_SYMBOL_PARAMS_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl New for DocumentSymbolParams {
    #[inline(always)]
    unsafe fn new(p1: *mut MapJsonValue) -> Self { DocumentSymbolParams::new(p1) }
}

impl DocumentSymbolParams {
    #[inline]
    pub unsafe fn text_document(ret: *mut TextDocumentIdentifier, this: *mut Self) {
        {
            rt::temp!(t, basic_string<i8>);
            BaseJsonAccessor::get_object::<TextDocumentIdentifier>(ret, &raw mut (*this).base.base, {
                <basic_string<i8>>::construct_with_s(t.p(), c"textDocument".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
        }
    }
}

pub static DOCUMENT_SYMBOL_PARAMS_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls20DocumentSymbolParamsE",
        NESTED_JSON_ACCESSOR_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DocumentSymbolParamsVtable {
    pub object: unsafe fn(*const DocumentSymbolParams) -> *const MapJsonValue,
    pub object_2: unsafe fn(*mut DocumentSymbolParams) -> *mut MapJsonValue,
}

pub static DOCUMENT_SYMBOL_PARAMS_VTABLE: rt::Const<(rt::VTable<DocumentSymbolParamsVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: DOCUMENT_SYMBOL_PARAMS_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: DocumentSymbolParamsVtable {
            object: |p0| unsafe { NestedJsonAccessor::object(p0 as *const NestedJsonAccessor) },
            object_2: |p0| unsafe { NestedJsonAccessor::object_mut(p0 as *mut NestedJsonAccessor) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SymbolInformation {
    pub base: NestedJsonAccessor,
}

impl SymbolInformation {
    #[inline]
    pub unsafe fn new(p1: *mut MapJsonValue) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.base.base.vptr = &raw const SYMBOL_INFORMATION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn set_name(this: *mut Self, str_: *const basic_string<i8>) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, basic_string<i8>);
            JsonValue::from_string(t.p(), str_);
            let a = t.live();
            JsonValue::assign_move(
                MapJsonValue::index_move_json_value(NestedJsonAccessor::object_mut(this as *mut NestedJsonAccessor), {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"name".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                }),
                a,
            );
        }
    }

    #[inline]
    pub unsafe fn set_kind(this: *mut Self, n: i32) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, basic_string<i8>);
            JsonValue::from(t.p(), n as f64);
            let a = t.live();
            JsonValue::assign_move(
                MapJsonValue::index_move_json_value(NestedJsonAccessor::object_mut(this as *mut NestedJsonAccessor), {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"kind".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                }),
                a,
            );
        }
    }

    #[inline]
    pub unsafe fn location(ret: *mut Location, this: *mut Self) {
        {
            rt::temp!(t, basic_string<i8>);
            BaseJsonAccessor::get_object::<Location>(ret, &raw mut (*this).base.base, {
                <basic_string<i8>>::construct_with_s(t.p(), c"location".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
        }
    }
}

pub static SYMBOL_INFORMATION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls17SymbolInformationE",
        NESTED_JSON_ACCESSOR_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SymbolInformationVtable {
    pub object: unsafe fn(*const SymbolInformation) -> *const MapJsonValue,
    pub object_2: unsafe fn(*mut SymbolInformation) -> *mut MapJsonValue,
}

pub static SYMBOL_INFORMATION_VTABLE: rt::Const<(rt::VTable<SymbolInformationVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: SYMBOL_INFORMATION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: SymbolInformationVtable {
            object: |p0| unsafe { NestedJsonAccessor::object(p0 as *const NestedJsonAccessor) },
            object_2: |p0| unsafe { NestedJsonAccessor::object_mut(p0 as *mut NestedJsonAccessor) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequestVtable<T> {
    pub base: Message,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> RequestVtable<T> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Message::destroy(this as *mut Message); }

    #[inline]
    pub unsafe fn id(this: *const Self) -> i32 {
        rt::f64_to_i32(JsonValue::to_number(MapJsonValue::at_i8_2::<3>(
            Message::object(this as *const Message),
            rt::literal(b"id\0"),
        )))
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn set_id(this: *mut Self, n: i32) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, basic_string<i8>);
            JsonValue::from(t.p(), n as f64);
            let a = t.live();
            JsonValue::assign_move(
                MapJsonValue::index_move_2(Message::object_mut(this as *mut Message), {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"id".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                }),
                a,
            );
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn set_method(this: *mut Self, str_: *const basic_string<i8>) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, basic_string<i8>);
            JsonValue::from_string(t.p(), str_);
            let a = t.live();
            JsonValue::assign_move(
                MapJsonValue::index_move_2(Message::object_mut(this as *mut Message), {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"method".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                }),
                a,
            );
        }
    }

    #[inline]
    pub unsafe fn method(this: *const Self) -> *const basic_string<i8> {
        JsonValue::to_string(MapJsonValue::at_i8::<7>(
            Message::object(this as *const Message),
            rt::literal(b"method\0"),
        ))
    }

    #[inline]
    pub unsafe fn set_method_2(this: *mut Self, str_: *const basic_string<i8>) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, basic_string<i8>);
            JsonValue::from_string(t.p(), str_);
            let a = t.live();
            JsonValue::assign_move(
                MapJsonValue::index_move_json_value(Message::object_mut(this as *mut Message), {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"method".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                }),
                a,
            );
        }
    }

    #[inline]
    pub unsafe fn params(ret: *mut T, this: *mut Self)
    where
        T: New,
    {
        {
            rt::temp!(t, basic_string<i8>);
            BaseJsonAccessor::get_object::<T>(ret, this as *mut BaseJsonAccessor, {
                <basic_string<i8>>::construct_with_s(t.p(), c"params".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
        }
    }
}

impl<T: Copy> Destroy<(), (), (), 0, 0, 0> for RequestVtable<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { RequestVtable::<T>::destroy(this) }
}

impl RequestVtable<bool> {
    #[inline]
    pub unsafe fn construct_with_value(this: *mut Self, value: *mut JsonValue) {
        {
            rt::temp!(t, JsonValue);
            Message::construct_with_value(this as *mut Message, {
                JsonValue::construct_move(t.p(), value);
                t.live()
            });
        }
        (*this).base.base.vptr = &raw const REQUEST_BOOL_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn has_method(this: *const Self) -> bool {
        ne_tree_const_iterator::<
            basic_string<i8>,
            JsonValue,
            __tree_node<ValueTypeJsonValue, PairStringBasicStringConstJsonValue>,
        >(
            MapJsonValue::find_const_less_i8(Message::object(this as *const Message), rt::literal(b"method\0")),
            MapJsonValue::end_const(Message::object(this as *const Message)),
        )
    }

    #[inline]
    pub unsafe fn method_bool(this: *const Self) -> *const basic_string<i8> {
        JsonValue::to_string(MapJsonValue::at_i8_2::<7>(
            Message::object(this as *const Message),
            rt::literal(b"method\0"),
        ))
    }
}

impl RequestVtable<DidChangeWatchedFilesParams> {
    #[inline]
    pub unsafe fn construct_with_value(this: *mut Self, value: *mut JsonValue) {
        {
            rt::temp!(t, JsonValue);
            Message::construct_with_value(this as *mut Message, {
                JsonValue::construct_move(t.p(), value);
                t.live()
            });
        }
        (*this).base.base.vptr =
            &raw const REQUEST_DID_CHANGE_WATCHED_FILES_PARAMS_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl RequestVtable<DocumentSymbolParams> {
    #[inline]
    pub unsafe fn construct_with_value(this: *mut Self, value: *mut JsonValue) {
        {
            rt::temp!(t, JsonValue);
            Message::construct_with_value(this as *mut Message, {
                JsonValue::construct_move(t.p(), value);
                t.live()
            });
        }
        (*this).base.base.vptr = &raw const REQUEST_DOCUMENT_SYMBOL_PARAMS_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl RequestVtable<FileListParams> {
    #[inline]
    pub unsafe fn construct_with_value(this: *mut Self, value: *mut JsonValue) {
        {
            rt::temp!(t, JsonValue);
            Message::construct_with_value(this as *mut Message, {
                JsonValue::construct_move(t.p(), value);
                t.live()
            });
        }
        (*this).base.base.vptr = &raw const REQUEST_FILE_LIST_PARAMS_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl RequestVtable<InitializeParams> {
    #[inline]
    pub unsafe fn construct_with_value(this: *mut Self, value: *mut JsonValue) {
        {
            rt::temp!(t, JsonValue);
            Message::construct_with_value(this as *mut Message, {
                JsonValue::construct_move(t.p(), value);
                t.live()
            });
        }
        (*this).base.base.vptr = &raw const REQUEST_INITIALIZE_PARAMS_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl RequestVtable<TextDocumentPositionParams> {
    #[inline]
    pub unsafe fn construct_with_value(this: *mut Self, value: *mut JsonValue) {
        {
            rt::temp!(t, JsonValue);
            Message::construct_with_value(this as *mut Message, {
                JsonValue::construct_move(t.p(), value);
                t.live()
            });
        }
        (*this).base.base.vptr = &raw const REQUEST_TEXT_DOCUMENT_POSITION_PARAMS_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl RequestVtable<PublishDiagnosticsParams> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Message::construct(this as *mut Message);
        (*this).base.base.vptr = &raw const REQUEST_PUBLISH_DIAGNOSTICS_PARAMS_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl RequestVtable<RegistrationParams> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Message::construct(this as *mut Message);
        (*this).base.base.vptr = &raw const REQUEST_REGISTRATION_PARAMS_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn set_id_2(this: *mut Self, n: i32) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, basic_string<i8>);
            JsonValue::from(t.p(), n as f64);
            let a = t.live();
            JsonValue::assign_move(
                MapJsonValue::index_move_json_value(Message::object_mut(this as *mut Message), {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"id".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                }),
                a,
            );
        }
    }
}

pub static REQUEST_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque2ls7RequestIbEE",
    MESSAGE_TYPE_INFO.p() as *const rt::TypeInfo,
));

pub static REQUEST_2_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque2ls7RequestINS2_27DidChangeWatchedFilesParamsEEE",
    MESSAGE_TYPE_INFO.p() as *const rt::TypeInfo,
));

pub static REQUEST_3_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque2ls7RequestINS2_20DocumentSymbolParamsEEE",
    MESSAGE_TYPE_INFO.p() as *const rt::TypeInfo,
));

pub static REQUEST_4_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque2ls7RequestINS2_14FileListParamsEEE",
    MESSAGE_TYPE_INFO.p() as *const rt::TypeInfo,
));

pub static REQUEST_5_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque2ls7RequestINS2_16InitializeParamsEEE",
    MESSAGE_TYPE_INFO.p() as *const rt::TypeInfo,
));

pub static REQUEST_6_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque2ls7RequestINS2_24PublishDiagnosticsParamsEEE",
    MESSAGE_TYPE_INFO.p() as *const rt::TypeInfo,
));

pub static REQUEST_7_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque2ls7RequestINS2_18RegistrationParamsEEE",
    MESSAGE_TYPE_INFO.p() as *const rt::TypeInfo,
));

pub static REQUEST_8_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque2ls7RequestINS2_26TextDocumentPositionParamsEEE",
    MESSAGE_TYPE_INFO.p() as *const rt::TypeInfo,
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequestVtable_2<T> {
    pub object: unsafe fn(*const RequestVtable<T>) -> *const MapJsonValue,
    pub object_2: unsafe fn(*mut RequestVtable<T>) -> *mut MapJsonValue,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> rt::Destroy for RequestVtable<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RequestVtable<T>) { RequestVtable::<T>::destroy(this) }
}

pub static REQUEST_BOOL_VTABLE: rt::Const<(rt::VTable<RequestVtable_2<bool>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: REQUEST_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: RequestVtable_2::<bool> {
        object: |p0| unsafe { Message::object(p0 as *const Message) },
        object_2: |p0| unsafe { Message::object_mut(p0 as *mut Message) },
        _of: std::marker::PhantomData,
    },
},));

pub static REQUEST_DID_CHANGE_WATCHED_FILES_PARAMS_VTABLE: rt::Const<(
    rt::VTable<RequestVtable_2<DidChangeWatchedFilesParams>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: REQUEST_2_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: RequestVtable_2::<DidChangeWatchedFilesParams> {
        object: |p0| unsafe { Message::object(p0 as *const Message) },
        object_2: |p0| unsafe { Message::object_mut(p0 as *mut Message) },
        _of: std::marker::PhantomData,
    },
},));

pub static REQUEST_DOCUMENT_SYMBOL_PARAMS_VTABLE: rt::Const<(rt::VTable<RequestVtable_2<DocumentSymbolParams>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: REQUEST_3_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: RequestVtable_2::<DocumentSymbolParams> {
            object: |p0| unsafe { Message::object(p0 as *const Message) },
            object_2: |p0| unsafe { Message::object_mut(p0 as *mut Message) },
            _of: std::marker::PhantomData,
        },
    },));

pub static REQUEST_FILE_LIST_PARAMS_VTABLE: rt::Const<(rt::VTable<RequestVtable_2<FileListParams>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: REQUEST_4_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: RequestVtable_2::<FileListParams> {
            object: |p0| unsafe { Message::object(p0 as *const Message) },
            object_2: |p0| unsafe { Message::object_mut(p0 as *mut Message) },
            _of: std::marker::PhantomData,
        },
    },));

pub static REQUEST_INITIALIZE_PARAMS_VTABLE: rt::Const<(rt::VTable<RequestVtable_2<InitializeParams>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: REQUEST_5_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: RequestVtable_2::<InitializeParams> {
            object: |p0| unsafe { Message::object(p0 as *const Message) },
            object_2: |p0| unsafe { Message::object_mut(p0 as *mut Message) },
            _of: std::marker::PhantomData,
        },
    },));

pub static REQUEST_PUBLISH_DIAGNOSTICS_PARAMS_VTABLE: rt::Const<(
    rt::VTable<RequestVtable_2<PublishDiagnosticsParams>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: REQUEST_6_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: RequestVtable_2::<PublishDiagnosticsParams> {
        object: |p0| unsafe { Message::object(p0 as *const Message) },
        object_2: |p0| unsafe { Message::object_mut(p0 as *mut Message) },
        _of: std::marker::PhantomData,
    },
},));

pub static REQUEST_REGISTRATION_PARAMS_VTABLE: rt::Const<(rt::VTable<RequestVtable_2<RegistrationParams>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: REQUEST_7_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: RequestVtable_2::<RegistrationParams> {
            object: |p0| unsafe { Message::object(p0 as *const Message) },
            object_2: |p0| unsafe { Message::object_mut(p0 as *mut Message) },
            _of: std::marker::PhantomData,
        },
    },));

pub static REQUEST_TEXT_DOCUMENT_POSITION_PARAMS_VTABLE: rt::Const<(
    rt::VTable<RequestVtable_2<TextDocumentPositionParams>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: REQUEST_8_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: RequestVtable_2::<TextDocumentPositionParams> {
        object: |p0| unsafe { Message::object(p0 as *const Message) },
        object_2: |p0| unsafe { Message::object_mut(p0 as *mut Message) },
        _of: std::marker::PhantomData,
    },
},));

impl Construct for RequestVtable<PublishDiagnosticsParams> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { RequestVtable::<PublishDiagnosticsParams>::construct(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Response<T> {
    pub base: Message,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> Response<T> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Message::destroy(this as *mut Message); }

    #[inline]
    pub unsafe fn id(this: *const Self) -> i32 {
        rt::f64_to_i32(JsonValue::to_number(MapJsonValue::at_i8::<3>(
            Message::object(this as *const Message),
            rt::literal(b"id\0"),
        )))
    }

    #[inline]
    pub unsafe fn set_id(this: *mut Self, n: i32) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, basic_string<i8>);
            JsonValue::from(t.p(), n as f64);
            let a = t.live();
            JsonValue::assign_move(
                MapJsonValue::index_move_json_value(Message::object_mut(this as *mut Message), {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"id".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                }),
                a,
            );
        }
    }

    #[inline]
    pub unsafe fn result(ret: *mut T, this: *mut Self)
    where
        T: New,
    {
        {
            rt::temp!(t, basic_string<i8>);
            BaseJsonAccessor::get_object::<T>(ret, this as *mut BaseJsonAccessor, {
                <basic_string<i8>>::construct_with_s(t.p(), c"result".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
        }
    }
}

impl Response<InitializeResult> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Message::construct(this as *mut Message);
        (*this).base.base.vptr = &raw const RESPONSE_INITIALIZE_RESULT_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl Response<Location> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Message::construct(this as *mut Message);
        (*this).base.base.vptr = &raw const RESPONSE_LOCATION_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static RESPONSE_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque2ls8ResponseINS2_16InitializeResultEEE",
    MESSAGE_TYPE_INFO.p() as *const rt::TypeInfo,
));

pub static RESPONSE_2_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls8ResponseINS2_8LocationEEE",
        MESSAGE_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Response_2<T> {
    pub object: unsafe fn(*const Response<T>) -> *const MapJsonValue,
    pub object_2: unsafe fn(*mut Response<T>) -> *mut MapJsonValue,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> rt::Destroy for Response<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Response<T>) { Response::<T>::destroy(this) }
}

pub static RESPONSE_INITIALIZE_RESULT_VTABLE: rt::Const<(rt::VTable<Response_2<InitializeResult>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: RESPONSE_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: Response_2::<InitializeResult> {
            object: |p0| unsafe { Message::object(p0 as *const Message) },
            object_2: |p0| unsafe { Message::object_mut(p0 as *mut Message) },
            _of: std::marker::PhantomData,
        },
    },));

pub static RESPONSE_LOCATION_VTABLE: rt::Const<(rt::VTable<Response_2<Location>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: RESPONSE_2_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: Response_2::<Location> {
        object: |p0| unsafe { Message::object(p0 as *const Message) },
        object_2: |p0| unsafe { Message::object_mut(p0 as *mut Message) },
        _of: std::marker::PhantomData,
    },
},));

/// Same as "Response" but the result is T[] instead of T.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResponseArrayResult {
    pub base: Message,
}

impl ResponseArrayResult {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Message::destroy(this as *mut Message); }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Message::construct(this as *mut Message);
        (*this).base.base.vptr = &raw const RESPONSE_ARRAY_RESULT_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn set_id(this: *mut Self, n: i32) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, basic_string<i8>);
            JsonValue::from(t.p(), n as f64);
            let a = t.live();
            JsonValue::assign_move(
                MapJsonValue::index_move_json_value(Message::object_mut(this as *mut Message), {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"id".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                }),
                a,
            );
        }
    }

    #[inline]
    pub unsafe fn add_result(ret: *mut SymbolInformation, this: *mut Self) {
        let new_element: *mut MapJsonValue = {
            rt::temp!(t, basic_string<i8>);
            BaseJsonAccessor::add_object_element_to_array_property(this as *mut BaseJsonAccessor, {
                <basic_string<i8>>::construct_with_s(t.p(), c"result".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            })
        };
        *ret = SymbolInformation::new(new_element);
    }

    #[inline]
    pub unsafe fn result_size(this: *mut Self) -> usize {
        rt::temp!(t, basic_string<i8>);
        VectorJsonValue_2::size(BaseJsonAccessor::get_array_property(this as *mut BaseJsonAccessor, {
            <basic_string<i8>>::construct_with_s(t.p(), c"result".as_ptr(), rt::zeroed!(allocator<i8>));
            t.live()
        }))
    }
}

pub static RESPONSE_ARRAY_RESULT_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls19ResponseArrayResultINS2_17SymbolInformationEEE",
        MESSAGE_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResponseArrayResultVtable {
    pub object: unsafe fn(*const ResponseArrayResult) -> *const MapJsonValue,
    pub object_2: unsafe fn(*mut ResponseArrayResult) -> *mut MapJsonValue,
}

impl rt::Destroy for ResponseArrayResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut ResponseArrayResult) { ResponseArrayResult::destroy(this) }
}

pub static RESPONSE_ARRAY_RESULT_VTABLE: rt::Const<(rt::VTable<ResponseArrayResultVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: RESPONSE_ARRAY_RESULT_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ResponseArrayResultVtable {
            object: |p0| unsafe { Message::object(p0 as *const Message) },
            object_2: |p0| unsafe { Message::object_mut(p0 as *mut Message) },
        },
    },));
