// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/ls/message.h

use std::marker::PhantomData;
use std::ptr;
use crate::include::v8_maybe::Dtor;
use crate::lib::map::{JsonObject, ne_tree_const_iterator};
use crate::lib::memory::{allocator, unique_ptr_2};
use crate::lib::string::string;
use crate::lib::tree::{TreeNodeJsonValue, __tree_node_destructor};
use crate::lib::vector::JsonArray;
use crate::src::base::lazy_instance::Construct;
use crate::src::base::logging::{check, v8_fatal};
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::source_positions::{SourceFileMap, SourcePosition};
#[cfg(feature = "unittests")]
use crate::lib::map::LazySynthThreeWayComparatorJsonValueString;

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
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(BASE_JSON_ACCESSOR_VTABLE) } }

    #[inline]
    pub unsafe fn get_object<T: Copy>(ret: *mut T, this: *mut Self, property: *const string)
    where
        T: New,
    {
        *ret = <T as New>::new(Self::get_object_property(this, property));
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn has_property(this: *const Self, property: *const string) -> bool {
        JsonObject::count::<()>(Self::object(this), property) > 0
    }

    #[inline]
    pub unsafe fn set_null(this: *mut Self, property: *const string) {
        {
            rt::temp!(t, JsonValue);
            JsonValue::json_null(t.p());
            let a = t.live();
            JsonValue::assign_move(JsonObject::index_copy_string(Self::object_mut(this), property), a);
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn is_null(this: *const Self, property: *const string) -> bool {
        Self::has_property(this, property)
            && (*JsonObject::at_string(Self::object(this), property)).tag == JsonValue::IS_NULL
    }

    #[inline(always)]
    pub unsafe fn object(this: *const Self) -> *const JsonObject {
        ((**(this as *const *const BaseJsonAccessorVtable)).object)(this)
    }

    #[inline(always)]
    pub unsafe fn object_mut(this: *mut Self) -> *mut JsonObject {
        ((**(this as *const *const BaseJsonAccessorVtable)).object_2)(this)
    }

    #[inline]
    pub unsafe fn get_object_property(this: *mut Self, property: *const string) -> *mut JsonObject {
        if !JsonValue::is_object(JsonObject::index_copy_string(Self::object_mut(this), property)) {
            {
                rt::temp!(t, JsonObject);
                rt::temp!(t_2, JsonValue);
                JsonValue::from_json_object(t_2.p(), {
                    JsonObject::construct(t.p());
                    t.live()
                });
                let a = t_2.live();
                JsonValue::assign_move(JsonObject::index_copy_string(Self::object_mut(this), property), a);
            }
        }
        JsonValue::to_object_mut(JsonObject::index_copy_string(Self::object_mut(this), property))
    }

    #[inline]
    pub unsafe fn get_array_property(this: *mut Self, property: *const string) -> *mut JsonArray {
        if !JsonValue::is_array(JsonObject::index_copy_string(Self::object_mut(this), property)) {
            {
                rt::temp!(t, JsonArray);
                rt::temp!(t_2, JsonValue);
                JsonValue::from_json_array(t_2.p(), {
                    *t.p() = JsonArray::new();
                    t.live()
                });
                let a = t_2.live();
                JsonValue::assign_move(JsonObject::index_copy_string(Self::object_mut(this), property), a);
            }
        }
        JsonValue::to_array_mut(JsonObject::index_copy_string(Self::object_mut(this), property))
    }

    #[inline]
    pub unsafe fn add_object_element_to_array_property(this: *mut Self, property: *const string) -> *mut JsonObject {
        let array: *mut JsonArray = Self::get_array_property(this, property);
        {
            rt::temp!(t, JsonObject);
            rt::temp!(t_2, JsonValue);
            JsonArray::push_back_move_7(array, {
                JsonValue::from_json_object(t_2.p(), {
                    JsonObject::construct(t.p());
                    t.live()
                });
                t_2.live()
            });
        }
        JsonValue::to_object_mut(JsonArray::back_mut_json_value(array))
    }
}

pub static BASE_JSON_ACCESSOR_TYPE_INFO: rt::Const<rt::TypeInfo> =
    rt::Const::new(rt::TypeInfo::new(c"N2v88internal6torque2ls16BaseJsonAccessorE"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseJsonAccessorVtable {
    pub object: unsafe fn(*const BaseJsonAccessor) -> *const JsonObject,
    pub object_2: unsafe fn(*mut BaseJsonAccessor) -> *mut JsonObject,
}

pub static BASE_JSON_ACCESSOR_VTABLE: rt::Const<(rt::VTable<BaseJsonAccessorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: BASE_JSON_ACCESSOR_TYPE_INFO.p(),
    slots: BaseJsonAccessorVtable { object: |p0| rt::pure_virtual(), object_2: |p0| rt::pure_virtual() },
},));

pub trait New: Sized {
    unsafe fn new(p1: *mut JsonObject) -> Self;
}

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
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        JsonValue::assign_move(&raw mut (*this).value, &raw mut (*other).value);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(MESSAGE_VTABLE);
        JsonValue::destroy(&raw mut (*this).value);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut BaseJsonAccessor) = BaseJsonAccessor::new();
        (*this).base.vptr = rt::table!(MESSAGE_VTABLE);
        (*this).value = JsonValue::new();

        {
            rt::temp!(t, JsonObject);
            rt::temp!(t_2, JsonValue);
            JsonValue::assign_move(&raw mut (*this).value, {
                JsonValue::from_json_object(t_2.p(), {
                    JsonObject::construct(t.p());
                    t.live()
                });
                t_2.live()
            });
        }
        Self::set_jsonrpc(this, &rt::scoped(string::with_value(c"2.0".as_ptr(), rt::zeroed!(allocator<i8>))).0);
    }

    #[inline]
    pub unsafe fn construct_with_value(this: *mut Self, value: *mut JsonValue) {
        *(this as *mut BaseJsonAccessor) = BaseJsonAccessor::new();
        (*this).base.vptr = rt::table!(MESSAGE_VTABLE);
        (*this).value = JsonValue::new_move(value);
        check!((*this).value.tag == JsonValue::OBJECT, c"value_.tag == JsonValue::OBJECT");
    }

    #[inline]
    pub unsafe fn get_json_value(this: *mut Self) -> *mut JsonValue { &raw mut (*this).value }

    #[inline]
    pub unsafe fn set_jsonrpc(this: *mut Self, str_: *const string) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, string);
            JsonValue::from_string(t.p(), str_);
            let a = t.live();
            JsonValue::assign_move(
                JsonObject::index_json_value(Self::object_mut(this), {
                    *t_2.p() = string::with_value(c"jsonrpc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                }),
                a,
            );
        }
    }

    #[inline]
    pub unsafe fn object(this: *const Self) -> *const JsonObject { JsonValue::to_object(&raw const (*this).value) }

    #[inline]
    pub unsafe fn object_mut(this: *mut Self) -> *mut JsonObject { JsonValue::to_object_mut(&raw mut (*this).value) }
}

pub static MESSAGE_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque2ls7MessageE", BASE_JSON_ACCESSOR_TYPE_INFO.p()));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MessageVtable {
    pub object: unsafe fn(*const Message) -> *const JsonObject,
    pub object_2: unsafe fn(*mut Message) -> *mut JsonObject,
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
    pub object: *mut JsonObject,
}

impl NestedJsonAccessor {
    #[inline]
    pub unsafe fn new(object: *mut JsonObject) -> Self {
        let mut this = Self { base: BaseJsonAccessor::new(), object };
        this.base.vptr = rt::table!(NESTED_JSON_ACCESSOR_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn object(this: *const Self) -> *const JsonObject { (*this).object }

    #[inline]
    pub unsafe fn object_mut(this: *mut Self) -> *mut JsonObject { (*this).object }
}

pub static NESTED_JSON_ACCESSOR_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque2ls18NestedJsonAccessorE", BASE_JSON_ACCESSOR_TYPE_INFO.p()),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NestedJsonAccessorVtable {
    pub object: unsafe fn(*const NestedJsonAccessor) -> *const JsonObject,
    pub object_2: unsafe fn(*mut NestedJsonAccessor) -> *mut JsonObject,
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

impl InitializeParams {
    #[inline]
    pub unsafe fn new(p1: *mut JsonObject) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.base.base.vptr = rt::table!(INITIALIZE_PARAMS_VTABLE);
        this
    }
}

rt::forward!(InitializeParams as New: new(p1: *mut JsonObject) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitializeParamsVtable {
    pub object: unsafe fn(*const InitializeParams) -> *const JsonObject,
    pub object_2: unsafe fn(*mut InitializeParams) -> *mut JsonObject,
}

pub static INITIALIZE_PARAMS_VTABLE: rt::Const<(rt::VTable<InitializeParamsVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
    pub unsafe fn new(p1: *mut JsonObject) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.base.base.vptr = rt::table!(FILE_LIST_PARAMS_VTABLE);
        this
    }
}

rt::forward!(FileListParams as New: new(p1: *mut JsonObject) -> Self = Self::new);

pub static FILE_LIST_PARAMS_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls14FileListParamsE",
        NESTED_JSON_ACCESSOR_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FileListParamsVtable {
    pub object: unsafe fn(*const FileListParams) -> *const JsonObject,
    pub object_2: unsafe fn(*mut FileListParams) -> *mut JsonObject,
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
    pub unsafe fn new(p1: *mut JsonObject) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.base.base.vptr = rt::table!(FILE_SYSTEM_WATCHER_VTABLE);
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
    pub unsafe fn set_glob_pattern(this: *mut Self, str_: *const string) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, string);
            JsonValue::from_string(t.p(), str_);
            let a = t.live();
            JsonValue::assign_move(
                JsonObject::index_json_value(NestedJsonAccessor::object_mut(this as *mut NestedJsonAccessor), {
                    *t_2.p() = string::with_value(c"globPattern".as_ptr(), rt::zeroed!(allocator<i8>));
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
            rt::temp!(t_2, string);
            JsonValue::from(t.p(), n as f64);
            let a = t.live();
            JsonValue::assign_move(
                JsonObject::index_json_value(NestedJsonAccessor::object_mut(this as *mut NestedJsonAccessor), {
                    *t_2.p() = string::with_value(c"kind".as_ptr(), rt::zeroed!(allocator<i8>));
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
    pub object: unsafe fn(*const FileSystemWatcher) -> *const JsonObject,
    pub object_2: unsafe fn(*mut FileSystemWatcher) -> *mut JsonObject,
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
    pub unsafe fn new(p1: *mut JsonObject) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.base.base.vptr = rt::table!(DID_CHANGE_WATCHED_FILES_REGISTRATION_OPTIONS_VTABLE);
        this
    }
}

rt::forward!(DidChangeWatchedFilesRegistrationOptions as New: new(p1: *mut JsonObject) -> Self = Self::new);

impl DidChangeWatchedFilesRegistrationOptions {
    #[inline]
    pub unsafe fn add_watchers(ret: *mut FileSystemWatcher, this: *mut Self) {
        let new_element: *mut JsonObject = BaseJsonAccessor::add_object_element_to_array_property(
            &raw mut (*this).base.base,
            &rt::scoped(string::with_value(c"watchers".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        *ret = FileSystemWatcher::new(new_element);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn watchers_size(this: *mut Self) -> usize {
        JsonArray::size(BaseJsonAccessor::get_array_property(
            &raw mut (*this).base.base,
            &rt::scoped(string::with_value(c"watchers".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        ))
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
    pub object: unsafe fn(*const DidChangeWatchedFilesRegistrationOptions) -> *const JsonObject,
    pub object_2: unsafe fn(*mut DidChangeWatchedFilesRegistrationOptions) -> *mut JsonObject,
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
    pub unsafe fn new(p1: *mut JsonObject) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.base.base.vptr = rt::table!(TEXT_DOCUMENT_SYNC_OPTIONS_VTABLE);
        this
    }
}

rt::forward!(TextDocumentSyncOptions as New: new(p1: *mut JsonObject) -> Self = Self::new);

pub static TEXT_DOCUMENT_SYNC_OPTIONS_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls23TextDocumentSyncOptionsE",
        NESTED_JSON_ACCESSOR_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TextDocumentSyncOptionsVtable {
    pub object: unsafe fn(*const TextDocumentSyncOptions) -> *const JsonObject,
    pub object_2: unsafe fn(*mut TextDocumentSyncOptions) -> *mut JsonObject,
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
    pub unsafe fn new(p1: *mut JsonObject) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.base.base.vptr = rt::table!(SERVER_CAPABILITIES_VTABLE);
        this
    }
}

rt::forward!(ServerCapabilities as New: new(p1: *mut JsonObject) -> Self = Self::new);

impl ServerCapabilities {
    #[inline]
    pub unsafe fn text_document_sync(ret: *mut TextDocumentSyncOptions, this: *mut Self) {
        BaseJsonAccessor::get_object(
            ret,
            &raw mut (*this).base.base,
            &rt::scoped(string::with_value(c"textDocumentSync".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn definition_provider(this: *const Self) -> bool {
        JsonValue::to_bool(JsonObject::at_i8(
            NestedJsonAccessor::object(this as *const NestedJsonAccessor),
            rt::literal(b"definitionProvider\0"),
        ))
    }

    #[inline]
    pub unsafe fn set_definition_provider(this: *mut Self, b: bool) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, string);
            JsonValue::from_bool(t.p(), b);
            let a = t.live();
            JsonValue::assign_move(
                JsonObject::index_json_value(NestedJsonAccessor::object_mut(this as *mut NestedJsonAccessor), {
                    *t_2.p() = string::with_value(c"definitionProvider".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                }),
                a,
            );
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn document_symbol_provider(this: *const Self) -> bool {
        JsonValue::to_bool(JsonObject::at_i8(
            NestedJsonAccessor::object(this as *const NestedJsonAccessor),
            rt::literal(b"documentSymbolProvider\0"),
        ))
    }

    #[inline]
    pub unsafe fn set_document_symbol_provider(this: *mut Self, b: bool) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, string);
            JsonValue::from_bool(t.p(), b);
            let a = t.live();
            JsonValue::assign_move(
                JsonObject::index_json_value(NestedJsonAccessor::object_mut(this as *mut NestedJsonAccessor), {
                    *t_2.p() = string::with_value(c"documentSymbolProvider".as_ptr(), rt::zeroed!(allocator<i8>));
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
    pub object: unsafe fn(*const ServerCapabilities) -> *const JsonObject,
    pub object_2: unsafe fn(*mut ServerCapabilities) -> *mut JsonObject,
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
    pub unsafe fn new(p1: *mut JsonObject) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.base.base.vptr = rt::table!(INITIALIZE_RESULT_VTABLE);
        this
    }
}

rt::forward!(InitializeResult as New: new(p1: *mut JsonObject) -> Self = Self::new);

impl InitializeResult {
    #[inline]
    pub unsafe fn capabilities(ret: *mut ServerCapabilities, this: *mut Self) {
        BaseJsonAccessor::get_object(
            ret,
            &raw mut (*this).base.base,
            &rt::scoped(string::with_value(c"capabilities".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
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
    pub object: unsafe fn(*const InitializeResult) -> *const JsonObject,
    pub object_2: unsafe fn(*mut InitializeResult) -> *mut JsonObject,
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
    pub unsafe fn new(p1: *mut JsonObject) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.base.base.vptr = rt::table!(REGISTRATION_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn set_id(this: *mut Self, str_: *const string) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, string);
            JsonValue::from_string(t.p(), str_);
            let a = t.live();
            JsonValue::assign_move(
                JsonObject::index_json_value(NestedJsonAccessor::object_mut(this as *mut NestedJsonAccessor), {
                    *t_2.p() = string::with_value(c"id".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                }),
                a,
            );
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn method(this: *const Self) -> *const string {
        JsonValue::to_string(JsonObject::at_i8(
            NestedJsonAccessor::object(this as *const NestedJsonAccessor),
            rt::literal(b"method\0"),
        ))
    }

    #[inline]
    pub unsafe fn set_method(this: *mut Self, str_: *const string) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, string);
            JsonValue::from_string(t.p(), str_);
            let a = t.live();
            JsonValue::assign_move(
                JsonObject::index_json_value(NestedJsonAccessor::object_mut(this as *mut NestedJsonAccessor), {
                    *t_2.p() = string::with_value(c"method".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                }),
                a,
            );
        }
    }

    #[inline]
    pub unsafe fn register_options(ret: *mut DidChangeWatchedFilesRegistrationOptions, this: *mut Self) {
        BaseJsonAccessor::get_object(
            ret,
            &raw mut (*this).base.base,
            &rt::scoped(string::with_value(c"registerOptions".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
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
    pub object: unsafe fn(*const Registration) -> *const JsonObject,
    pub object_2: unsafe fn(*mut Registration) -> *mut JsonObject,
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
    pub unsafe fn new(p1: *mut JsonObject) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.base.base.vptr = rt::table!(REGISTRATION_PARAMS_VTABLE);
        this
    }
}

rt::forward!(RegistrationParams as New: new(p1: *mut JsonObject) -> Self = Self::new);

impl RegistrationParams {
    #[inline]
    pub unsafe fn add_registrations(ret: *mut Registration, this: *mut Self) {
        let new_element: *mut JsonObject = BaseJsonAccessor::add_object_element_to_array_property(
            &raw mut (*this).base.base,
            &rt::scoped(string::with_value(c"registrations".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        *ret = Registration::new(new_element);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn registrations(ret: *mut Registration, this: *mut Self, idx: usize) {
        rt::check!(idx < Self::registrations_size(this), v8_fatal, c"idx < registrations_size()");
        *ret = {
            Registration::new(JsonValue::to_object_mut(JsonArray::index_mut(
                BaseJsonAccessor::get_array_property(
                    &raw mut (*this).base.base,
                    &rt::scoped(string::with_value(c"registrations".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                ),
                idx,
            )))
        };
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn registrations_size(this: *mut Self) -> usize {
        JsonArray::size(BaseJsonAccessor::get_array_property(
            &raw mut (*this).base.base,
            &rt::scoped(string::with_value(c"registrations".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        ))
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
    pub object: unsafe fn(*const RegistrationParams) -> *const JsonObject,
    pub object_2: unsafe fn(*mut RegistrationParams) -> *mut JsonObject,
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
    pub unsafe fn new(p1: *mut JsonObject) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.base.base.vptr = rt::table!(JSON_POSITION_VTABLE);
        this
    }
}

rt::forward!(JsonPosition as New: new(p1: *mut JsonObject) -> Self = Self::new);

impl JsonPosition {
    #[inline]
    pub unsafe fn line(this: *const Self) -> i32 {
        rt::f64_to_i32(JsonValue::to_number(JsonObject::at_i8_2(
            NestedJsonAccessor::object(this as *const NestedJsonAccessor),
            rt::literal(b"line\0"),
        )))
    }

    #[inline]
    pub unsafe fn set_line(this: *mut Self, n: i32) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, string);
            JsonValue::from(t.p(), n as f64);
            let a = t.live();
            JsonValue::assign_move(
                JsonObject::index_json_value(NestedJsonAccessor::object_mut(this as *mut NestedJsonAccessor), {
                    *t_2.p() = string::with_value(c"line".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                }),
                a,
            );
        }
    }

    #[inline]
    pub unsafe fn character(this: *const Self) -> i32 {
        rt::f64_to_i32(JsonValue::to_number(JsonObject::at_i8_2(
            NestedJsonAccessor::object(this as *const NestedJsonAccessor),
            rt::literal(b"character\0"),
        )))
    }

    #[inline]
    pub unsafe fn set_character(this: *mut Self, n: i32) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, string);
            JsonValue::from(t.p(), n as f64);
            let a = t.live();
            JsonValue::assign_move(
                JsonObject::index_json_value(NestedJsonAccessor::object_mut(this as *mut NestedJsonAccessor), {
                    *t_2.p() = string::with_value(c"character".as_ptr(), rt::zeroed!(allocator<i8>));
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
    pub object: unsafe fn(*const JsonPosition) -> *const JsonObject,
    pub object_2: unsafe fn(*mut JsonPosition) -> *mut JsonObject,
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
    pub unsafe fn new(p1: *mut JsonObject) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.base.base.vptr = rt::table!(RANGE_VTABLE);
        this
    }
}

rt::forward!(Range as New: new(p1: *mut JsonObject) -> Self = Self::new);

impl Range {
    #[inline]
    pub unsafe fn start(ret: *mut JsonPosition, this: *mut Self) {
        BaseJsonAccessor::get_object(
            ret,
            &raw mut (*this).base.base,
            &rt::scoped(string::with_value(c"start".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
    }

    #[inline]
    pub unsafe fn end(ret: *mut JsonPosition, this: *mut Self) {
        BaseJsonAccessor::get_object(
            ret,
            &raw mut (*this).base.base,
            &rt::scoped(string::with_value(c"end".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
    }
}

pub static RANGE_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque2ls5RangeE",
    NESTED_JSON_ACCESSOR_TYPE_INFO.p() as *const rt::TypeInfo,
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RangeVtable {
    pub object: unsafe fn(*const Range) -> *const JsonObject,
    pub object_2: unsafe fn(*mut Range) -> *mut JsonObject,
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
    pub unsafe fn new(p1: *mut JsonObject) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.base.base.vptr = rt::table!(LOCATION_VTABLE);
        this
    }
}

rt::forward!(Location as New: new(p1: *mut JsonObject) -> Self = Self::new);

impl Location {
    #[inline]
    pub unsafe fn set_uri(this: *mut Self, str_: *const string) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, string);
            JsonValue::from_string(t.p(), str_);
            let a = t.live();
            JsonValue::assign_move(
                JsonObject::index_json_value(NestedJsonAccessor::object_mut(this as *mut NestedJsonAccessor), {
                    *t_2.p() = string::with_value(c"uri".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                }),
                a,
            );
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn uri(this: *const Self) -> *const string {
        JsonValue::to_string(JsonObject::at_i8(
            NestedJsonAccessor::object(this as *const NestedJsonAccessor),
            rt::literal(b"uri\0"),
        ))
    }

    #[inline]
    pub unsafe fn range(ret: *mut Range, this: *mut Self) {
        BaseJsonAccessor::get_object(
            ret,
            &raw mut (*this).base.base,
            &rt::scoped(string::with_value(c"range".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
    }

    #[inline]
    pub unsafe fn set_to(this: *mut Self, position: SourcePosition) {
        {
            rt::temp!(t, string);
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
    pub object: unsafe fn(*const Location) -> *const JsonObject,
    pub object_2: unsafe fn(*mut Location) -> *mut JsonObject,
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
    pub unsafe fn new(p1: *mut JsonObject) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.base.base.vptr = rt::table!(TEXT_DOCUMENT_IDENTIFIER_VTABLE);
        this
    }
}

rt::forward!(TextDocumentIdentifier as New: new(p1: *mut JsonObject) -> Self = Self::new);

impl TextDocumentIdentifier {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn set_uri(this: *mut Self, str_: *const string) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, string);
            JsonValue::from_string(t.p(), str_);
            let a = t.live();
            JsonValue::assign_move(
                JsonObject::index::<
                    unique_ptr_2<TreeNodeJsonValue, __tree_node_destructor<allocator<TreeNodeJsonValue>>>,
                    (),
                    LazySynthThreeWayComparatorJsonValueString,
                >(NestedJsonAccessor::object_mut(this as *mut NestedJsonAccessor), {
                    *t_2.p() = string::with_value(c"uri".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                }),
                a,
            );
        }
    }

    #[inline]
    pub unsafe fn uri(this: *const Self) -> *const string {
        JsonValue::to_string(JsonObject::at_i8_2(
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
    pub object: unsafe fn(*const TextDocumentIdentifier) -> *const JsonObject,
    pub object_2: unsafe fn(*mut TextDocumentIdentifier) -> *mut JsonObject,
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
    pub unsafe fn new(p1: *mut JsonObject) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.base.base.vptr = rt::table!(TEXT_DOCUMENT_POSITION_PARAMS_VTABLE);
        this
    }
}

rt::forward!(TextDocumentPositionParams as New: new(p1: *mut JsonObject) -> Self = Self::new);

impl TextDocumentPositionParams {
    #[inline]
    pub unsafe fn text_document(ret: *mut TextDocumentIdentifier, this: *mut Self) {
        BaseJsonAccessor::get_object(
            ret,
            &raw mut (*this).base.base,
            &rt::scoped(string::with_value(c"textDocument".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
    }

    #[inline]
    pub unsafe fn position(ret: *mut JsonPosition, this: *mut Self) {
        BaseJsonAccessor::get_object(
            ret,
            &raw mut (*this).base.base,
            &rt::scoped(string::with_value(c"position".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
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
    pub object: unsafe fn(*const TextDocumentPositionParams) -> *const JsonObject,
    pub object_2: unsafe fn(*mut TextDocumentPositionParams) -> *mut JsonObject,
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
    pub unsafe fn new(p1: *mut JsonObject) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.base.base.vptr = rt::table!(DIAGNOSTIC_VTABLE);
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
        BaseJsonAccessor::get_object(
            ret,
            &raw mut (*this).base.base,
            &rt::scoped(string::with_value(c"range".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
    }

    #[inline]
    pub unsafe fn set_severity(this: *mut Self, n: i32) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, string);
            JsonValue::from(t.p(), n as f64);
            let a = t.live();
            JsonValue::assign_move(
                JsonObject::index_json_value(NestedJsonAccessor::object_mut(this as *mut NestedJsonAccessor), {
                    *t_2.p() = string::with_value(c"severity".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                }),
                a,
            );
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn severity(this: *const Self) -> i32 {
        rt::f64_to_i32(JsonValue::to_number(JsonObject::at_i8(
            NestedJsonAccessor::object(this as *const NestedJsonAccessor),
            rt::literal(b"severity\0"),
        )))
    }

    #[inline]
    pub unsafe fn set_source(this: *mut Self, str_: *const string) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, string);
            JsonValue::from_string(t.p(), str_);
            let a = t.live();
            JsonValue::assign_move(
                JsonObject::index_json_value(NestedJsonAccessor::object_mut(this as *mut NestedJsonAccessor), {
                    *t_2.p() = string::with_value(c"source".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                }),
                a,
            );
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn message(this: *const Self) -> *const string {
        JsonValue::to_string(JsonObject::at_i8(
            NestedJsonAccessor::object(this as *const NestedJsonAccessor),
            rt::literal(b"message\0"),
        ))
    }

    #[inline]
    pub unsafe fn set_message(this: *mut Self, str_: *const string) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, string);
            JsonValue::from_string(t.p(), str_);
            let a = t.live();
            JsonValue::assign_move(
                JsonObject::index_json_value(NestedJsonAccessor::object_mut(this as *mut NestedJsonAccessor), {
                    *t_2.p() = string::with_value(c"message".as_ptr(), rt::zeroed!(allocator<i8>));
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
    pub object: unsafe fn(*const Diagnostic) -> *const JsonObject,
    pub object_2: unsafe fn(*mut Diagnostic) -> *mut JsonObject,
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
    pub unsafe fn new(p1: *mut JsonObject) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.base.base.vptr = rt::table!(PUBLISH_DIAGNOSTICS_PARAMS_VTABLE);
        this
    }
}

rt::forward!(PublishDiagnosticsParams as New: new(p1: *mut JsonObject) -> Self = Self::new);

impl PublishDiagnosticsParams {
    #[inline]
    pub unsafe fn set_uri(this: *mut Self, str_: *const string) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, string);
            JsonValue::from_string(t.p(), str_);
            let a = t.live();
            JsonValue::assign_move(
                JsonObject::index_json_value(NestedJsonAccessor::object_mut(this as *mut NestedJsonAccessor), {
                    *t_2.p() = string::with_value(c"uri".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                }),
                a,
            );
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn uri(this: *const Self) -> *const string {
        JsonValue::to_string(JsonObject::at_i8(
            NestedJsonAccessor::object(this as *const NestedJsonAccessor),
            rt::literal(b"uri\0"),
        ))
    }

    #[inline]
    pub unsafe fn add_diagnostics(ret: *mut Diagnostic, this: *mut Self) {
        let new_element: *mut JsonObject = BaseJsonAccessor::add_object_element_to_array_property(
            &raw mut (*this).base.base,
            &rt::scoped(string::with_value(c"diagnostics".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        *ret = Diagnostic::new(new_element);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn diagnostics(ret: *mut Diagnostic, this: *mut Self, idx: usize) {
        rt::check!(idx < Self::diagnostics_size(this), v8_fatal, c"idx < diagnostics_size()");
        *ret = {
            Diagnostic::new(JsonValue::to_object_mut(JsonArray::index_mut(
                BaseJsonAccessor::get_array_property(
                    &raw mut (*this).base.base,
                    &rt::scoped(string::with_value(c"diagnostics".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                ),
                idx,
            )))
        };
    }

    #[inline]
    pub unsafe fn diagnostics_size(this: *mut Self) -> usize {
        JsonArray::size(BaseJsonAccessor::get_array_property(
            &raw mut (*this).base.base,
            &rt::scoped(string::with_value(c"diagnostics".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        ))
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
    pub object: unsafe fn(*const PublishDiagnosticsParams) -> *const JsonObject,
    pub object_2: unsafe fn(*mut PublishDiagnosticsParams) -> *mut JsonObject,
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
    pub unsafe fn new(p1: *mut JsonObject) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.base.base.vptr = rt::table!(DOCUMENT_SYMBOL_PARAMS_VTABLE);
        this
    }
}

rt::forward!(DocumentSymbolParams as New: new(p1: *mut JsonObject) -> Self = Self::new);

impl DocumentSymbolParams {
    #[inline]
    pub unsafe fn text_document(ret: *mut TextDocumentIdentifier, this: *mut Self) {
        BaseJsonAccessor::get_object(
            ret,
            &raw mut (*this).base.base,
            &rt::scoped(string::with_value(c"textDocument".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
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
    pub object: unsafe fn(*const DocumentSymbolParams) -> *const JsonObject,
    pub object_2: unsafe fn(*mut DocumentSymbolParams) -> *mut JsonObject,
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
    pub unsafe fn new(p1: *mut JsonObject) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.base.base.vptr = rt::table!(SYMBOL_INFORMATION_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn set_name(this: *mut Self, str_: *const string) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, string);
            JsonValue::from_string(t.p(), str_);
            let a = t.live();
            JsonValue::assign_move(
                JsonObject::index_json_value(NestedJsonAccessor::object_mut(this as *mut NestedJsonAccessor), {
                    *t_2.p() = string::with_value(c"name".as_ptr(), rt::zeroed!(allocator<i8>));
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
            rt::temp!(t_2, string);
            JsonValue::from(t.p(), n as f64);
            let a = t.live();
            JsonValue::assign_move(
                JsonObject::index_json_value(NestedJsonAccessor::object_mut(this as *mut NestedJsonAccessor), {
                    *t_2.p() = string::with_value(c"kind".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                }),
                a,
            );
        }
    }

    #[inline]
    pub unsafe fn location(ret: *mut Location, this: *mut Self) {
        BaseJsonAccessor::get_object(
            ret,
            &raw mut (*this).base.base,
            &rt::scoped(string::with_value(c"location".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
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
    pub object: unsafe fn(*const SymbolInformation) -> *const JsonObject,
    pub object_2: unsafe fn(*mut SymbolInformation) -> *mut JsonObject,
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
pub struct Request<T> {
    pub base: Message,
    pub _of: PhantomData<T>,
}

impl<T: Copy> Request<T> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Message::destroy(this as *mut Message); }

    #[inline]
    pub unsafe fn id(this: *const Self) -> i32 {
        rt::f64_to_i32(JsonValue::to_number(JsonObject::at_i8_2(
            Message::object(this as *const Message),
            rt::literal(b"id\0"),
        )))
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn set_id(this: *mut Self, n: i32) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, string);
            JsonValue::from(t.p(), n as f64);
            let a = t.live();
            JsonValue::assign_move(
                JsonObject::index::<
                    unique_ptr_2<TreeNodeJsonValue, __tree_node_destructor<allocator<TreeNodeJsonValue>>>,
                    (),
                    LazySynthThreeWayComparatorJsonValueString,
                >(Message::object_mut(this as *mut Message), {
                    *t_2.p() = string::with_value(c"id".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                }),
                a,
            );
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn set_method(this: *mut Self, str_: *const string) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, string);
            JsonValue::from_string(t.p(), str_);
            let a = t.live();
            JsonValue::assign_move(
                JsonObject::index::<
                    unique_ptr_2<TreeNodeJsonValue, __tree_node_destructor<allocator<TreeNodeJsonValue>>>,
                    (),
                    LazySynthThreeWayComparatorJsonValueString,
                >(Message::object_mut(this as *mut Message), {
                    *t_2.p() = string::with_value(c"method".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                }),
                a,
            );
        }
    }

    #[inline]
    pub unsafe fn method(this: *const Self) -> *const string {
        JsonValue::to_string(JsonObject::at_i8(Message::object(this as *const Message), rt::literal(b"method\0")))
    }

    #[inline]
    pub unsafe fn set_method_2(this: *mut Self, str_: *const string) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, string);
            JsonValue::from_string(t.p(), str_);
            let a = t.live();
            JsonValue::assign_move(
                JsonObject::index_json_value(Message::object_mut(this as *mut Message), {
                    *t_2.p() = string::with_value(c"method".as_ptr(), rt::zeroed!(allocator<i8>));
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
        BaseJsonAccessor::get_object(
            ret,
            this as *mut BaseJsonAccessor,
            &rt::scoped(string::with_value(c"params".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
    }
}

pub type DidChangeWatchedFilesNotification = Request<DidChangeWatchedFilesParams>;

pub type DocumentSymbolRequest = Request<DocumentSymbolParams>;

pub type TorqueFileListNotification = Request<FileListParams>;

pub type InitializeRequest = Request<InitializeParams>;

pub type PublishDiagnosticsNotification = Request<PublishDiagnosticsParams>;

pub type RegistrationRequest = Request<RegistrationParams>;

pub type GotoDefinitionRequest = Request<TextDocumentPositionParams>;

impl<T: Copy> Dtor<(), (), (), 0, 0, 0> for Request<T> {
    #[inline(always)]
    unsafe fn dtor(this: *mut Self) { Request::<T>::destroy(this) }
}

impl Request<bool> {
    #[inline]
    pub unsafe fn new(value: *mut JsonValue) -> Self {
        let mut this = Self { base: rt::room!(Message), _of: PhantomData };
        Message::construct_with_value(&raw mut this as *mut Message, &mut rt::scoped(JsonValue::new_move(value)).0);
        this.base.base.vptr = rt::table!(REQUEST_BOOL_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn has_method(this: *const Self) -> bool {
        ne_tree_const_iterator::<string, JsonValue, TreeNodeJsonValue>(
            JsonObject::find_less_i8(Message::object(this as *const Message), rt::literal(b"method\0")),
            JsonObject::end(Message::object(this as *const Message)),
        )
    }

    #[inline]
    pub unsafe fn method_bool(this: *const Self) -> *const string {
        JsonValue::to_string(JsonObject::at_i8_2(Message::object(this as *const Message), rt::literal(b"method\0")))
    }
}

impl DidChangeWatchedFilesNotification {
    #[inline]
    pub unsafe fn new(value: *mut JsonValue) -> Self {
        let mut this = Self { base: rt::room!(Message), _of: PhantomData };
        Message::construct_with_value(&raw mut this as *mut Message, &mut rt::scoped(JsonValue::new_move(value)).0);
        this.base.base.vptr = rt::table!(REQUEST_DID_CHANGE_WATCHED_FILES_PARAMS_VTABLE);
        this
    }
}

impl DocumentSymbolRequest {
    #[inline]
    pub unsafe fn new(value: *mut JsonValue) -> Self {
        let mut this = Self { base: rt::room!(Message), _of: PhantomData };
        Message::construct_with_value(&raw mut this as *mut Message, &mut rt::scoped(JsonValue::new_move(value)).0);
        this.base.base.vptr = rt::table!(REQUEST_DOCUMENT_SYMBOL_PARAMS_VTABLE);
        this
    }
}

impl TorqueFileListNotification {
    #[inline]
    pub unsafe fn new(value: *mut JsonValue) -> Self {
        let mut this = Self { base: rt::room!(Message), _of: PhantomData };
        Message::construct_with_value(&raw mut this as *mut Message, &mut rt::scoped(JsonValue::new_move(value)).0);
        this.base.base.vptr = rt::table!(REQUEST_FILE_LIST_PARAMS_VTABLE);
        this
    }
}

impl InitializeRequest {
    #[inline]
    pub unsafe fn new(value: *mut JsonValue) -> Self {
        let mut this = Self { base: rt::room!(Message), _of: PhantomData };
        Message::construct_with_value(&raw mut this as *mut Message, &mut rt::scoped(JsonValue::new_move(value)).0);
        this.base.base.vptr = rt::table!(REQUEST_INITIALIZE_PARAMS_VTABLE);
        this
    }
}

impl GotoDefinitionRequest {
    #[inline]
    pub unsafe fn new(value: *mut JsonValue) -> Self {
        let mut this = Self { base: rt::room!(Message), _of: PhantomData };
        Message::construct_with_value(&raw mut this as *mut Message, &mut rt::scoped(JsonValue::new_move(value)).0);
        this.base.base.vptr = rt::table!(REQUEST_TEXT_DOCUMENT_POSITION_PARAMS_VTABLE);
        this
    }
}

impl PublishDiagnosticsNotification {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Message::construct(this as *mut Message);
        (*this).base.base.vptr = rt::table!(REQUEST_PUBLISH_DIAGNOSTICS_PARAMS_VTABLE);
    }

    #[inline]
    pub unsafe fn params_publish_diagnostics_params(ret: *mut PublishDiagnosticsParams, this: *mut Self) {
        BaseJsonAccessor::get_object(
            ret,
            this as *mut BaseJsonAccessor,
            &rt::scoped(string::with_value(c"params".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
    }
}

impl RegistrationRequest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Message::construct(this as *mut Message);
        (*this).base.base.vptr = rt::table!(REQUEST_REGISTRATION_PARAMS_VTABLE);
    }

    #[inline]
    pub unsafe fn set_id_2(this: *mut Self, n: i32) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, string);
            JsonValue::from(t.p(), n as f64);
            let a = t.live();
            JsonValue::assign_move(
                JsonObject::index_json_value(Message::object_mut(this as *mut Message), {
                    *t_2.p() = string::with_value(c"id".as_ptr(), rt::zeroed!(allocator<i8>));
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
pub struct RequestVtable<T> {
    pub object: unsafe fn(*const Request<T>) -> *const JsonObject,
    pub object_2: unsafe fn(*mut Request<T>) -> *mut JsonObject,
    pub _of: PhantomData<T>,
}

impl<T: Copy> rt::Destroy for Request<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Request<T>) { Request::destroy(this) }
}

pub static REQUEST_BOOL_VTABLE: rt::Const<(rt::VTable<RequestVtable<bool>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: REQUEST_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: RequestVtable::<bool> {
        object: |p0| unsafe { Message::object(p0 as *const Message) },
        object_2: |p0| unsafe { Message::object_mut(p0 as *mut Message) },
        _of: PhantomData,
    },
},));

pub type DidChangeWatchedFilesNotificationVtable = RequestVtable<DidChangeWatchedFilesParams>;

pub static REQUEST_DID_CHANGE_WATCHED_FILES_PARAMS_VTABLE: rt::Const<(
    rt::VTable<DidChangeWatchedFilesNotificationVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: REQUEST_2_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: DidChangeWatchedFilesNotificationVtable {
        object: |p0| unsafe { Message::object(p0 as *const Message) },
        object_2: |p0| unsafe { Message::object_mut(p0 as *mut Message) },
        _of: PhantomData,
    },
},));

pub type DocumentSymbolRequestVtable = RequestVtable<DocumentSymbolParams>;

pub static REQUEST_DOCUMENT_SYMBOL_PARAMS_VTABLE: rt::Const<(rt::VTable<DocumentSymbolRequestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: REQUEST_3_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: DocumentSymbolRequestVtable {
            object: |p0| unsafe { Message::object(p0 as *const Message) },
            object_2: |p0| unsafe { Message::object_mut(p0 as *mut Message) },
            _of: PhantomData,
        },
    },));

pub type TorqueFileListNotificationVtable = RequestVtable<FileListParams>;

pub static REQUEST_FILE_LIST_PARAMS_VTABLE: rt::Const<(rt::VTable<TorqueFileListNotificationVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: REQUEST_4_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: TorqueFileListNotificationVtable {
            object: |p0| unsafe { Message::object(p0 as *const Message) },
            object_2: |p0| unsafe { Message::object_mut(p0 as *mut Message) },
            _of: PhantomData,
        },
    },));

pub type InitializeRequestVtable = RequestVtable<InitializeParams>;

pub static REQUEST_INITIALIZE_PARAMS_VTABLE: rt::Const<(rt::VTable<InitializeRequestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: REQUEST_5_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: InitializeRequestVtable {
            object: |p0| unsafe { Message::object(p0 as *const Message) },
            object_2: |p0| unsafe { Message::object_mut(p0 as *mut Message) },
            _of: PhantomData,
        },
    },));

pub type PublishDiagnosticsNotificationVtable = RequestVtable<PublishDiagnosticsParams>;

pub static REQUEST_PUBLISH_DIAGNOSTICS_PARAMS_VTABLE: rt::Const<(rt::VTable<PublishDiagnosticsNotificationVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: REQUEST_6_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: PublishDiagnosticsNotificationVtable {
            object: |p0| unsafe { Message::object(p0 as *const Message) },
            object_2: |p0| unsafe { Message::object_mut(p0 as *mut Message) },
            _of: PhantomData,
        },
    },));

pub type RegistrationRequestVtable = RequestVtable<RegistrationParams>;

pub static REQUEST_REGISTRATION_PARAMS_VTABLE: rt::Const<(rt::VTable<RegistrationRequestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: REQUEST_7_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: RegistrationRequestVtable {
            object: |p0| unsafe { Message::object(p0 as *const Message) },
            object_2: |p0| unsafe { Message::object_mut(p0 as *mut Message) },
            _of: PhantomData,
        },
    },));

pub type GotoDefinitionRequestVtable = RequestVtable<TextDocumentPositionParams>;

pub static REQUEST_TEXT_DOCUMENT_POSITION_PARAMS_VTABLE: rt::Const<(rt::VTable<GotoDefinitionRequestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: REQUEST_8_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: GotoDefinitionRequestVtable {
            object: |p0| unsafe { Message::object(p0 as *const Message) },
            object_2: |p0| unsafe { Message::object_mut(p0 as *mut Message) },
            _of: PhantomData,
        },
    },));

rt::forward!(PublishDiagnosticsNotification as Construct: construct(this: *mut Self) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Response<T> {
    pub base: Message,
    pub _of: PhantomData<T>,
}

pub type InitializeResponse = Response<InitializeResult>;

impl<T: Copy> Response<T> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Message::destroy(this as *mut Message); }

    #[inline]
    pub unsafe fn id(this: *const Self) -> i32 {
        rt::f64_to_i32(JsonValue::to_number(JsonObject::at_i8(
            Message::object(this as *const Message),
            rt::literal(b"id\0"),
        )))
    }

    #[inline]
    pub unsafe fn set_id(this: *mut Self, n: i32) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, string);
            JsonValue::from(t.p(), n as f64);
            let a = t.live();
            JsonValue::assign_move(
                JsonObject::index_json_value(Message::object_mut(this as *mut Message), {
                    *t_2.p() = string::with_value(c"id".as_ptr(), rt::zeroed!(allocator<i8>));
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
        BaseJsonAccessor::get_object(
            ret,
            this as *mut BaseJsonAccessor,
            &rt::scoped(string::with_value(c"result".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
    }
}

pub type GotoDefinitionResponse = Response<Location>;

impl InitializeResponse {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Message::construct(this as *mut Message);
        (*this).base.base.vptr = rt::table!(RESPONSE_INITIALIZE_RESULT_VTABLE);
    }
}

impl GotoDefinitionResponse {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Message::construct(this as *mut Message);
        (*this).base.base.vptr = rt::table!(RESPONSE_LOCATION_VTABLE);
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
pub struct ResponseVtable<T> {
    pub object: unsafe fn(*const Response<T>) -> *const JsonObject,
    pub object_2: unsafe fn(*mut Response<T>) -> *mut JsonObject,
    pub _of: PhantomData<T>,
}

pub type InitializeResponseVtable = ResponseVtable<InitializeResult>;

impl<T: Copy> rt::Destroy for Response<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Response<T>) { Response::destroy(this) }
}

pub static RESPONSE_INITIALIZE_RESULT_VTABLE: rt::Const<(rt::VTable<InitializeResponseVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: RESPONSE_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: InitializeResponseVtable {
            object: |p0| unsafe { Message::object(p0 as *const Message) },
            object_2: |p0| unsafe { Message::object_mut(p0 as *mut Message) },
            _of: PhantomData,
        },
    },));

pub type GotoDefinitionResponseVtable = ResponseVtable<Location>;

pub static RESPONSE_LOCATION_VTABLE: rt::Const<(rt::VTable<GotoDefinitionResponseVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: RESPONSE_2_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: GotoDefinitionResponseVtable {
            object: |p0| unsafe { Message::object(p0 as *const Message) },
            object_2: |p0| unsafe { Message::object_mut(p0 as *mut Message) },
            _of: PhantomData,
        },
    },));

/// Same as "Response" but the result is T[] instead of T.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DocumentSymbolResponse {
    pub base: Message,
}

impl DocumentSymbolResponse {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Message::destroy(this as *mut Message); }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Message::construct(this as *mut Message);
        (*this).base.base.vptr = rt::table!(DOCUMENT_SYMBOL_RESPONSE_VTABLE);
    }

    #[inline]
    pub unsafe fn set_id(this: *mut Self, n: i32) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, string);
            JsonValue::from(t.p(), n as f64);
            let a = t.live();
            JsonValue::assign_move(
                JsonObject::index_json_value(Message::object_mut(this as *mut Message), {
                    *t_2.p() = string::with_value(c"id".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                }),
                a,
            );
        }
    }

    #[inline]
    pub unsafe fn add_result(ret: *mut SymbolInformation, this: *mut Self) {
        let new_element: *mut JsonObject = BaseJsonAccessor::add_object_element_to_array_property(
            this as *mut BaseJsonAccessor,
            &rt::scoped(string::with_value(c"result".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        *ret = SymbolInformation::new(new_element);
    }

    #[inline]
    pub unsafe fn result_size(this: *mut Self) -> usize {
        JsonArray::size(BaseJsonAccessor::get_array_property(
            this as *mut BaseJsonAccessor,
            &rt::scoped(string::with_value(c"result".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        ))
    }
}

pub static DOCUMENT_SYMBOL_RESPONSE_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls19ResponseArrayResultINS2_17SymbolInformationEEE",
        MESSAGE_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DocumentSymbolResponseVtable {
    pub object: unsafe fn(*const DocumentSymbolResponse) -> *const JsonObject,
    pub object_2: unsafe fn(*mut DocumentSymbolResponse) -> *mut JsonObject,
}

impl rt::Destroy for DocumentSymbolResponse {
    #[inline(always)]
    unsafe fn destroy(this: *mut DocumentSymbolResponse) { DocumentSymbolResponse::destroy(this) }
}

pub static DOCUMENT_SYMBOL_RESPONSE_VTABLE: rt::Const<(rt::VTable<DocumentSymbolResponseVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: DOCUMENT_SYMBOL_RESPONSE_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: DocumentSymbolResponseVtable {
            object: |p0| unsafe { Message::object(p0 as *const Message) },
            object_2: |p0| unsafe { Message::object_mut(p0 as *mut Message) },
        },
    },));
