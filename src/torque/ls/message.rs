// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/ls/message.h

use std::marker::PhantomData;
use std::ptr;
use crate::lib::map::{JsonObject, ne_tree_const_iterator};
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::tree::TreeNodeJsonValue;
use crate::lib::vector::JsonArray;
use crate::src::base::logging::{check, v8_fatal};
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::source_positions::{SourceFileMap, SourcePosition};
use rt::{Place as _, Ptr, Text as _};

/// Base class for Messages and Objects that are backed by either a
/// JsonValue or a reference to a JsonObject.
/// Helper methods are used by macros to implement typed accessors.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseJsonAccessor {
    pub vptr: Ptr<rt::Table>,
}

impl BaseJsonAccessor {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(BASE_JSON_ACCESSOR_VTABLE)) } }

    #[inline]
    pub unsafe fn get_object<T: Copy>(&self, ret: Ptr<T>, property: Ptr<string>)
    where
        T: New,
    {
        *ret.m() = <T as New>::new(self.get_object_property(property));
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn has_property(&self, property: Ptr<string>) -> bool { self.object().count::<()>(property) > 0 }

    #[inline]
    pub unsafe fn set_null(&self, property: Ptr<string>) {
        {
            rt::temp!(t, JsonValue);
            JsonValue::json_null(t.p());
            let a = t.live();
            self.object_mut().index_copy_string(property).assign_move(a);
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn is_null(&self, property: Ptr<string>) -> bool {
        self.has_property(property) && self.object().at_string(property).tag == JsonValue::IS_NULL
    }

    #[inline(always)]
    pub unsafe fn object(&self) -> Ptr<JsonObject> {
        Ptr::new(((*self.p().cast::<Ptr<BaseJsonAccessorVtable>>()).object)(self.p().raw()))
    }

    #[inline(always)]
    pub unsafe fn object_mut(&self) -> Ptr<JsonObject> {
        Ptr::new(((*self.p().cast::<Ptr<BaseJsonAccessorVtable>>()).object_2)(self.p().raw()))
    }

    #[inline]
    pub unsafe fn get_object_property(&self, property: Ptr<string>) -> Ptr<JsonObject> {
        if !self.object_mut().index_copy_string(property).is_object() {
            {
                rt::temp!(t, JsonObject);
                rt::temp!(t_2, JsonValue);
                JsonValue::from_json_object(t_2.p(), {
                    t.p().construct();
                    t.live()
                });
                let a = t_2.live();
                self.object_mut().index_copy_string(property).assign_move(a);
            }
        }
        self.object_mut().index_copy_string(property).to_object_mut()
    }

    #[inline]
    pub unsafe fn get_array_property(&self, property: Ptr<string>) -> Ptr<JsonArray> {
        if !self.object_mut().index_copy_string(property).is_array() {
            {
                rt::temp!(t, JsonArray);
                rt::temp!(t_2, JsonValue);
                JsonValue::from_json_array(t_2.p(), {
                    *t.p().m() = JsonArray::new();
                    t.live()
                });
                let a = t_2.live();
                self.object_mut().index_copy_string(property).assign_move(a);
            }
        }
        self.object_mut().index_copy_string(property).to_array_mut()
    }

    #[inline]
    pub unsafe fn add_object_element_to_array_property(&self, property: Ptr<string>) -> Ptr<JsonObject> {
        let array: Ptr<JsonArray> = self.get_array_property(property);
        {
            rt::temp!(t, JsonObject);
            rt::temp!(t_2, JsonValue);
            array.push_back_move_5({
                JsonValue::from_json_object(t_2.p(), {
                    t.p().construct();
                    t.live()
                });
                t_2.live()
            });
        }
        array.back_mut().to_object_mut()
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
    type_info: BASE_JSON_ACCESSOR_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: BaseJsonAccessorVtable { object: |p0| rt::pure_virtual(), object_2: |p0| rt::pure_virtual() },
},));

pub trait New: Sized {
    unsafe fn new(p1: Ptr<JsonObject>) -> Self;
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

rt::derives!(Message, base: BaseJsonAccessor);

impl Message {
    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.value.assign_move(other.value.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(MESSAGE_VTABLE));
        self.value.destroy();
    }

    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<BaseJsonAccessor>().m() = BaseJsonAccessor::new();
        self.m().vptr = Ptr::new(rt::table!(MESSAGE_VTABLE));
        self.m().value = JsonValue::new();

        {
            rt::temp!(t, JsonObject);
            rt::temp!(t_2, JsonValue);
            self.value.assign_move({
                JsonValue::from_json_object(t_2.p(), {
                    t.p().construct();
                    t.live()
                });
                t_2.live()
            });
        }
        self.set_jsonrpc(Ptr::to(&mut rt::scoped(string::with_value(c"2.0".p(), rt::zeroed!(allocator<i8>))).0));
    }

    #[inline]
    pub unsafe fn construct_with_value(&self, value: Ptr<JsonValue>) {
        *self.p().cast::<BaseJsonAccessor>().m() = BaseJsonAccessor::new();
        self.m().vptr = Ptr::new(rt::table!(MESSAGE_VTABLE));
        self.m().value = JsonValue::new_move(value);
        check!(self.value.tag == JsonValue::OBJECT, c"value_.tag == JsonValue::OBJECT");
    }

    #[inline]
    pub unsafe fn get_json_value(&self) -> Ptr<JsonValue> { self.value.p() }

    #[inline]
    pub unsafe fn set_jsonrpc(&self, str_: Ptr<string>) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, string);
            JsonValue::from_string(t.p(), str_);
            let a = t.live();
            self.object_mut()
                .index_json_value({
                    *t_2.p().m() = string::with_value(c"jsonrpc".p(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                })
                .assign_move(a);
        }
    }

    #[inline]
    pub unsafe fn object(&self) -> Ptr<JsonObject> { self.value.to_object() }

    #[inline]
    pub unsafe fn object_mut(&self) -> Ptr<JsonObject> { self.value.to_object_mut() }
}

pub static MESSAGE_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque2ls7MessageE",
    BASE_JSON_ACCESSOR_TYPE_INFO.p().raw() as *const rt::TypeInfo,
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MessageVtable {
    pub object: unsafe fn(*const Message) -> *const JsonObject,
    pub object_2: unsafe fn(*mut Message) -> *mut JsonObject,
}

impl rt::Destroy for Message {
    #[inline(always)]
    unsafe fn destroy(this: *mut Message) { Message::destroy(&*this) }
}

pub static MESSAGE_VTABLE: rt::Const<(rt::VTable<MessageVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: MESSAGE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: MessageVtable {
        object: |p0| unsafe {
            let p_ = (*p0).object();
            p_.raw() as *const JsonObject
        },
        object_2: |p0| unsafe {
            let p_ = (*p0).object_mut();
            p_.raw()
        },
    },
},));

/// Base class for complex type that might be part of a Message.
/// Instead of creating theses directly, use the accessors on the
/// root Message or a parent object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NestedJsonAccessor {
    pub base: BaseJsonAccessor,
    pub object: Ptr<JsonObject>,
}

rt::derives!(NestedJsonAccessor, base: BaseJsonAccessor);

impl NestedJsonAccessor {
    #[inline]
    pub unsafe fn new(object: Ptr<JsonObject>) -> Self {
        let mut this = Self { base: BaseJsonAccessor::new(), object };
        this.vptr = Ptr::new(rt::table!(NESTED_JSON_ACCESSOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn object(&self) -> Ptr<JsonObject> { self.object }

    #[inline]
    pub unsafe fn object_mut(&self) -> Ptr<JsonObject> { self.object }
}

pub static NESTED_JSON_ACCESSOR_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls18NestedJsonAccessorE",
        BASE_JSON_ACCESSOR_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NestedJsonAccessorVtable {
    pub object: unsafe fn(*const NestedJsonAccessor) -> *const JsonObject,
    pub object_2: unsafe fn(*mut NestedJsonAccessor) -> *mut JsonObject,
}

pub static NESTED_JSON_ACCESSOR_VTABLE: rt::Const<(rt::VTable<NestedJsonAccessorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: NESTED_JSON_ACCESSOR_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: NestedJsonAccessorVtable {
            object: |p0| unsafe {
                let p_ = (*p0).object();
                p_.raw() as *const JsonObject
            },
            object_2: |p0| unsafe {
                let p_ = (*p0).object_mut();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitializeParams {
    pub base: NestedJsonAccessor,
}

rt::derives!(InitializeParams, base: NestedJsonAccessor);

impl InitializeParams {
    #[inline]
    pub unsafe fn new(p1: Ptr<JsonObject>) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.vptr = Ptr::new(rt::table!(INITIALIZE_PARAMS_VTABLE));
        this
    }
}

rt::forward!(InitializeParams as New: new(p1: Ptr<JsonObject>) -> Self = Self::new);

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
        object: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut NestedJsonAccessor).object();
            p_.raw() as *const JsonObject
        },
        object_2: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut NestedJsonAccessor).object_mut();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FileListParams {
    pub base: NestedJsonAccessor,
}

rt::derives!(FileListParams, base: NestedJsonAccessor);

impl FileListParams {
    #[inline]
    pub unsafe fn new(p1: Ptr<JsonObject>) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.vptr = Ptr::new(rt::table!(FILE_LIST_PARAMS_VTABLE));
        this
    }
}

rt::forward!(FileListParams as New: new(p1: Ptr<JsonObject>) -> Self = Self::new);

pub static FILE_LIST_PARAMS_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls14FileListParamsE",
        NESTED_JSON_ACCESSOR_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FileListParamsVtable {
    pub object: unsafe fn(*const FileListParams) -> *const JsonObject,
    pub object_2: unsafe fn(*mut FileListParams) -> *mut JsonObject,
}

pub static FILE_LIST_PARAMS_VTABLE: rt::Const<(rt::VTable<FileListParamsVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: FILE_LIST_PARAMS_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: FileListParamsVtable {
        object: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut NestedJsonAccessor).object();
            p_.raw() as *const JsonObject
        },
        object_2: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut NestedJsonAccessor).object_mut();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FileSystemWatcher {
    pub base: NestedJsonAccessor,
}

rt::derives!(FileSystemWatcher, base: NestedJsonAccessor);

impl FileSystemWatcher {
    #[inline]
    pub unsafe fn new(p1: Ptr<JsonObject>) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.vptr = Ptr::new(rt::table!(FILE_SYSTEM_WATCHER_VTABLE));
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
    pub unsafe fn set_glob_pattern(&self, str_: Ptr<string>) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, string);
            JsonValue::from_string(t.p(), str_);
            let a = t.live();
            self.object_mut()
                .index_json_value({
                    *t_2.p().m() = string::with_value(c"globPattern".p(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                })
                .assign_move(a);
        }
    }

    #[inline]
    pub unsafe fn set_kind(&self, n: i32) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, string);
            JsonValue::from(t.p(), n as f64);
            let a = t.live();
            self.object_mut()
                .index_json_value({
                    *t_2.p().m() = string::with_value(c"kind".p(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                })
                .assign_move(a);
        }
    }
}

pub static FILE_SYSTEM_WATCHER_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls17FileSystemWatcherE",
        NESTED_JSON_ACCESSOR_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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
        type_info: FILE_SYSTEM_WATCHER_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: FileSystemWatcherVtable {
            object: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut NestedJsonAccessor).object();
                p_.raw() as *const JsonObject
            },
            object_2: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut NestedJsonAccessor).object_mut();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DidChangeWatchedFilesRegistrationOptions {
    pub base: NestedJsonAccessor,
}

rt::derives!(DidChangeWatchedFilesRegistrationOptions, base: NestedJsonAccessor);

impl DidChangeWatchedFilesRegistrationOptions {
    #[inline]
    pub unsafe fn new(p1: Ptr<JsonObject>) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.vptr = Ptr::new(rt::table!(DID_CHANGE_WATCHED_FILES_REGISTRATION_OPTIONS_VTABLE));
        this
    }
}

rt::forward!(DidChangeWatchedFilesRegistrationOptions as New: new(p1: Ptr<JsonObject>) -> Self = Self::new);

impl DidChangeWatchedFilesRegistrationOptions {
    #[inline]
    pub unsafe fn add_watchers(&self, ret: Ptr<FileSystemWatcher>) {
        let new_element: Ptr<JsonObject> = self.add_object_element_to_array_property(Ptr::to(
            &mut rt::scoped(string::with_value(c"watchers".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        *ret.m() = FileSystemWatcher::new(new_element);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn watchers_size(&self) -> usize {
        self.get_array_property(Ptr::to(
            &mut rt::scoped(string::with_value(c"watchers".p(), rt::zeroed!(allocator<i8>))).0,
        ))
        .size()
    }
}

pub static DID_CHANGE_WATCHED_FILES_REGISTRATION_OPTIONS_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls40DidChangeWatchedFilesRegistrationOptionsE",
        NESTED_JSON_ACCESSOR_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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
    type_info: DID_CHANGE_WATCHED_FILES_REGISTRATION_OPTIONS_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: DidChangeWatchedFilesRegistrationOptionsVtable {
        object: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut NestedJsonAccessor).object();
            p_.raw() as *const JsonObject
        },
        object_2: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut NestedJsonAccessor).object_mut();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DidChangeWatchedFilesParams {
    pub base: NestedJsonAccessor,
}

rt::derives!(DidChangeWatchedFilesParams, base: NestedJsonAccessor);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TextDocumentSyncOptions {
    pub base: NestedJsonAccessor,
}

rt::derives!(TextDocumentSyncOptions, base: NestedJsonAccessor);

impl TextDocumentSyncOptions {
    #[inline]
    pub unsafe fn new(p1: Ptr<JsonObject>) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.vptr = Ptr::new(rt::table!(TEXT_DOCUMENT_SYNC_OPTIONS_VTABLE));
        this
    }
}

rt::forward!(TextDocumentSyncOptions as New: new(p1: Ptr<JsonObject>) -> Self = Self::new);

pub static TEXT_DOCUMENT_SYNC_OPTIONS_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls23TextDocumentSyncOptionsE",
        NESTED_JSON_ACCESSOR_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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
        type_info: TEXT_DOCUMENT_SYNC_OPTIONS_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: TextDocumentSyncOptionsVtable {
            object: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut NestedJsonAccessor).object();
                p_.raw() as *const JsonObject
            },
            object_2: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut NestedJsonAccessor).object_mut();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ServerCapabilities {
    pub base: NestedJsonAccessor,
}

rt::derives!(ServerCapabilities, base: NestedJsonAccessor);

impl ServerCapabilities {
    #[inline]
    pub unsafe fn new(p1: Ptr<JsonObject>) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.vptr = Ptr::new(rt::table!(SERVER_CAPABILITIES_VTABLE));
        this
    }
}

rt::forward!(ServerCapabilities as New: new(p1: Ptr<JsonObject>) -> Self = Self::new);

impl ServerCapabilities {
    #[inline]
    pub unsafe fn text_document_sync(&self, ret: Ptr<TextDocumentSyncOptions>) {
        self.get_object::<TextDocumentSyncOptions>(
            ret,
            Ptr::to(&mut rt::scoped(string::with_value(c"textDocumentSync".p(), rt::zeroed!(allocator<i8>))).0),
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn definition_provider(&self) -> bool {
        self.object().at_i8::<19>(Ptr::new(rt::literal(b"definitionProvider\0"))).to_bool()
    }

    #[inline]
    pub unsafe fn set_definition_provider(&self, b: bool) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, string);
            JsonValue::from_bool(t.p(), b);
            let a = t.live();
            self.object_mut()
                .index_json_value({
                    *t_2.p().m() = string::with_value(c"definitionProvider".p(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                })
                .assign_move(a);
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn document_symbol_provider(&self) -> bool {
        self.object().at_i8::<23>(Ptr::new(rt::literal(b"documentSymbolProvider\0"))).to_bool()
    }

    #[inline]
    pub unsafe fn set_document_symbol_provider(&self, b: bool) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, string);
            JsonValue::from_bool(t.p(), b);
            let a = t.live();
            self.object_mut()
                .index_json_value({
                    *t_2.p().m() = string::with_value(c"documentSymbolProvider".p(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                })
                .assign_move(a);
        }
    }
}

pub static SERVER_CAPABILITIES_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls18ServerCapabilitiesE",
        NESTED_JSON_ACCESSOR_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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
        type_info: SERVER_CAPABILITIES_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: ServerCapabilitiesVtable {
            object: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut NestedJsonAccessor).object();
                p_.raw() as *const JsonObject
            },
            object_2: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut NestedJsonAccessor).object_mut();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitializeResult {
    pub base: NestedJsonAccessor,
}

rt::derives!(InitializeResult, base: NestedJsonAccessor);

impl InitializeResult {
    #[inline]
    pub unsafe fn new(p1: Ptr<JsonObject>) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.vptr = Ptr::new(rt::table!(INITIALIZE_RESULT_VTABLE));
        this
    }
}

rt::forward!(InitializeResult as New: new(p1: Ptr<JsonObject>) -> Self = Self::new);

impl InitializeResult {
    #[inline]
    pub unsafe fn capabilities(&self, ret: Ptr<ServerCapabilities>) {
        self.get_object::<ServerCapabilities>(
            ret,
            Ptr::to(&mut rt::scoped(string::with_value(c"capabilities".p(), rt::zeroed!(allocator<i8>))).0),
        );
    }
}

pub static INITIALIZE_RESULT_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls16InitializeResultE",
        NESTED_JSON_ACCESSOR_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitializeResultVtable {
    pub object: unsafe fn(*const InitializeResult) -> *const JsonObject,
    pub object_2: unsafe fn(*mut InitializeResult) -> *mut JsonObject,
}

pub static INITIALIZE_RESULT_VTABLE: rt::Const<(rt::VTable<InitializeResultVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: INITIALIZE_RESULT_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: InitializeResultVtable {
        object: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut NestedJsonAccessor).object();
            p_.raw() as *const JsonObject
        },
        object_2: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut NestedJsonAccessor).object_mut();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration {
    pub base: NestedJsonAccessor,
}

rt::derives!(Registration, base: NestedJsonAccessor);

impl Registration {
    #[inline]
    pub unsafe fn new(p1: Ptr<JsonObject>) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.vptr = Ptr::new(rt::table!(REGISTRATION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn set_id(&self, str_: Ptr<string>) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, string);
            JsonValue::from_string(t.p(), str_);
            let a = t.live();
            self.object_mut()
                .index_json_value({
                    *t_2.p().m() = string::with_value(c"id".p(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                })
                .assign_move(a);
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn method(&self) -> Ptr<string> {
        self.object().at_i8::<7>(Ptr::new(rt::literal(b"method\0"))).to_string()
    }

    #[inline]
    pub unsafe fn set_method(&self, str_: Ptr<string>) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, string);
            JsonValue::from_string(t.p(), str_);
            let a = t.live();
            self.object_mut()
                .index_json_value({
                    *t_2.p().m() = string::with_value(c"method".p(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                })
                .assign_move(a);
        }
    }

    #[inline]
    pub unsafe fn register_options(&self, ret: Ptr<DidChangeWatchedFilesRegistrationOptions>) {
        self.get_object::<DidChangeWatchedFilesRegistrationOptions>(
            ret,
            Ptr::to(&mut rt::scoped(string::with_value(c"registerOptions".p(), rt::zeroed!(allocator<i8>))).0),
        );
    }
}

pub static REGISTRATION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls12RegistrationE",
        NESTED_JSON_ACCESSOR_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationVtable {
    pub object: unsafe fn(*const Registration) -> *const JsonObject,
    pub object_2: unsafe fn(*mut Registration) -> *mut JsonObject,
}

pub static REGISTRATION_VTABLE: rt::Const<(rt::VTable<RegistrationVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: REGISTRATION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: RegistrationVtable {
        object: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut NestedJsonAccessor).object();
            p_.raw() as *const JsonObject
        },
        object_2: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut NestedJsonAccessor).object_mut();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationParams {
    pub base: NestedJsonAccessor,
}

rt::derives!(RegistrationParams, base: NestedJsonAccessor);

impl RegistrationParams {
    #[inline]
    pub unsafe fn new(p1: Ptr<JsonObject>) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.vptr = Ptr::new(rt::table!(REGISTRATION_PARAMS_VTABLE));
        this
    }
}

rt::forward!(RegistrationParams as New: new(p1: Ptr<JsonObject>) -> Self = Self::new);

impl RegistrationParams {
    #[inline]
    pub unsafe fn add_registrations(&self, ret: Ptr<Registration>) {
        let new_element: Ptr<JsonObject> = self.add_object_element_to_array_property(Ptr::to(
            &mut rt::scoped(string::with_value(c"registrations".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        *ret.m() = Registration::new(new_element);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn registrations(&self, ret: Ptr<Registration>, idx: usize) {
        rt::check!(idx < self.registrations_size(), v8_fatal, c"idx < registrations_size()");
        *ret.m() = {
            Registration::new(
                self.get_array_property(Ptr::to(
                    &mut rt::scoped(string::with_value(c"registrations".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .index_mut(idx)
                .to_object_mut(),
            )
        };
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn registrations_size(&self) -> usize {
        self.get_array_property(Ptr::to(
            &mut rt::scoped(string::with_value(c"registrations".p(), rt::zeroed!(allocator<i8>))).0,
        ))
        .size()
    }
}

pub static REGISTRATION_PARAMS_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls18RegistrationParamsE",
        NESTED_JSON_ACCESSOR_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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
        type_info: REGISTRATION_PARAMS_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: RegistrationParamsVtable {
            object: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut NestedJsonAccessor).object();
                p_.raw() as *const JsonObject
            },
            object_2: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut NestedJsonAccessor).object_mut();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonPosition {
    pub base: NestedJsonAccessor,
}

rt::derives!(JsonPosition, base: NestedJsonAccessor);

impl JsonPosition {
    #[inline]
    pub unsafe fn new(p1: Ptr<JsonObject>) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.vptr = Ptr::new(rt::table!(JSON_POSITION_VTABLE));
        this
    }
}

rt::forward!(JsonPosition as New: new(p1: Ptr<JsonObject>) -> Self = Self::new);

impl JsonPosition {
    #[inline]
    pub unsafe fn line(&self) -> i32 {
        rt::f64_to_i32(self.object().at_i8_2::<5>(Ptr::new(rt::literal(b"line\0"))).to_number())
    }

    #[inline]
    pub unsafe fn set_line(&self, n: i32) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, string);
            JsonValue::from(t.p(), n as f64);
            let a = t.live();
            self.object_mut()
                .index_json_value({
                    *t_2.p().m() = string::with_value(c"line".p(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                })
                .assign_move(a);
        }
    }

    #[inline]
    pub unsafe fn character(&self) -> i32 {
        rt::f64_to_i32(self.object().at_i8_2::<10>(Ptr::new(rt::literal(b"character\0"))).to_number())
    }

    #[inline]
    pub unsafe fn set_character(&self, n: i32) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, string);
            JsonValue::from(t.p(), n as f64);
            let a = t.live();
            self.object_mut()
                .index_json_value({
                    *t_2.p().m() = string::with_value(c"character".p(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                })
                .assign_move(a);
        }
    }
}

pub static JSON_POSITION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls12JsonPositionE",
        NESTED_JSON_ACCESSOR_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonPositionVtable {
    pub object: unsafe fn(*const JsonPosition) -> *const JsonObject,
    pub object_2: unsafe fn(*mut JsonPosition) -> *mut JsonObject,
}

pub static JSON_POSITION_VTABLE: rt::Const<(rt::VTable<JsonPositionVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: JSON_POSITION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: JsonPositionVtable {
        object: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut NestedJsonAccessor).object();
            p_.raw() as *const JsonObject
        },
        object_2: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut NestedJsonAccessor).object_mut();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Range {
    pub base: NestedJsonAccessor,
}

rt::derives!(Range, base: NestedJsonAccessor);

impl Range {
    #[inline]
    pub unsafe fn new(p1: Ptr<JsonObject>) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.vptr = Ptr::new(rt::table!(RANGE_VTABLE));
        this
    }
}

rt::forward!(Range as New: new(p1: Ptr<JsonObject>) -> Self = Self::new);

impl Range {
    #[inline]
    pub unsafe fn start(&self, ret: Ptr<JsonPosition>) {
        self.get_object::<JsonPosition>(
            ret,
            Ptr::to(&mut rt::scoped(string::with_value(c"start".p(), rt::zeroed!(allocator<i8>))).0),
        );
    }

    #[inline]
    pub unsafe fn end(&self, ret: Ptr<JsonPosition>) {
        self.get_object::<JsonPosition>(
            ret,
            Ptr::to(&mut rt::scoped(string::with_value(c"end".p(), rt::zeroed!(allocator<i8>))).0),
        );
    }
}

pub static RANGE_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque2ls5RangeE",
    NESTED_JSON_ACCESSOR_TYPE_INFO.p().raw() as *const rt::TypeInfo,
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RangeVtable {
    pub object: unsafe fn(*const Range) -> *const JsonObject,
    pub object_2: unsafe fn(*mut Range) -> *mut JsonObject,
}

pub static RANGE_VTABLE: rt::Const<(rt::VTable<RangeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: RANGE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: RangeVtable {
        object: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut NestedJsonAccessor).object();
            p_.raw() as *const JsonObject
        },
        object_2: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut NestedJsonAccessor).object_mut();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Location {
    pub base: NestedJsonAccessor,
}

rt::derives!(Location, base: NestedJsonAccessor);

impl Location {
    #[inline]
    pub unsafe fn new(p1: Ptr<JsonObject>) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.vptr = Ptr::new(rt::table!(LOCATION_VTABLE));
        this
    }
}

rt::forward!(Location as New: new(p1: Ptr<JsonObject>) -> Self = Self::new);

impl Location {
    #[inline]
    pub unsafe fn set_uri(&self, str_: Ptr<string>) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, string);
            JsonValue::from_string(t.p(), str_);
            let a = t.live();
            self.object_mut()
                .index_json_value({
                    *t_2.p().m() = string::with_value(c"uri".p(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                })
                .assign_move(a);
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn uri(&self) -> Ptr<string> { self.object().at_i8::<4>(Ptr::new(rt::literal(b"uri\0"))).to_string() }

    #[inline]
    pub unsafe fn range(&self, ret: Ptr<Range>) {
        self.get_object::<Range>(
            ret,
            Ptr::to(&mut rt::scoped(string::with_value(c"range".p(), rt::zeroed!(allocator<i8>))).0),
        );
    }

    #[inline]
    pub unsafe fn set_to(&self, position: SourcePosition) {
        {
            rt::temp!(t, string);
            self.set_uri({
                SourceFileMap::absolute_path(t.p(), position.source);
                t.live()
            });
        }
        {
            let mut t = rt::room!(Range);
            let mut t_2 = rt::room!(JsonPosition);
            ({
                ({
                    self.range(t.p());
                    t.p()
                })
                .start(t_2.p());
                t_2.p()
            })
            .set_line(position.start.line);
        }
        {
            let mut t = rt::room!(Range);
            let mut t_2 = rt::room!(JsonPosition);
            ({
                ({
                    self.range(t.p());
                    t.p()
                })
                .start(t_2.p());
                t_2.p()
            })
            .set_character(position.start.column);
        }
        {
            let mut t = rt::room!(Range);
            let mut t_2 = rt::room!(JsonPosition);
            ({
                ({
                    self.range(t.p());
                    t.p()
                })
                .end(t_2.p());
                t_2.p()
            })
            .set_line(position.end.line);
        }
        {
            let mut t = rt::room!(Range);
            let mut t_2 = rt::room!(JsonPosition);
            ({
                ({
                    self.range(t.p());
                    t.p()
                })
                .end(t_2.p());
                t_2.p()
            })
            .set_character(position.end.column);
        }
    }
}

pub static LOCATION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque2ls8LocationE",
    NESTED_JSON_ACCESSOR_TYPE_INFO.p().raw() as *const rt::TypeInfo,
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocationVtable {
    pub object: unsafe fn(*const Location) -> *const JsonObject,
    pub object_2: unsafe fn(*mut Location) -> *mut JsonObject,
}

pub static LOCATION_VTABLE: rt::Const<(rt::VTable<LocationVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: LOCATION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: LocationVtable {
        object: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut NestedJsonAccessor).object();
            p_.raw() as *const JsonObject
        },
        object_2: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut NestedJsonAccessor).object_mut();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TextDocumentIdentifier {
    pub base: NestedJsonAccessor,
}

rt::derives!(TextDocumentIdentifier, base: NestedJsonAccessor);

impl TextDocumentIdentifier {
    #[inline]
    pub unsafe fn new(p1: Ptr<JsonObject>) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.vptr = Ptr::new(rt::table!(TEXT_DOCUMENT_IDENTIFIER_VTABLE));
        this
    }
}

rt::forward!(TextDocumentIdentifier as New: new(p1: Ptr<JsonObject>) -> Self = Self::new);

impl TextDocumentIdentifier {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn set_uri(&self, str_: Ptr<string>) {
        rt::object!(t = JsonValue::from_string(str_));
        rt::temp!(t_2, string);
        self.object_mut()
            .index_2({
                *t_2.p().m() = string::with_value(c"uri".p(), rt::zeroed!(allocator<i8>));
                t_2.live()
            })
            .assign_move(t);
    }

    #[inline]
    pub unsafe fn uri(&self) -> Ptr<string> { self.object().at_i8_2::<4>(Ptr::new(rt::literal(b"uri\0"))).to_string() }
}

pub static TEXT_DOCUMENT_IDENTIFIER_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls22TextDocumentIdentifierE",
        NESTED_JSON_ACCESSOR_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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
        type_info: TEXT_DOCUMENT_IDENTIFIER_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: TextDocumentIdentifierVtable {
            object: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut NestedJsonAccessor).object();
                p_.raw() as *const JsonObject
            },
            object_2: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut NestedJsonAccessor).object_mut();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TextDocumentPositionParams {
    pub base: NestedJsonAccessor,
}

rt::derives!(TextDocumentPositionParams, base: NestedJsonAccessor);

impl TextDocumentPositionParams {
    #[inline]
    pub unsafe fn new(p1: Ptr<JsonObject>) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.vptr = Ptr::new(rt::table!(TEXT_DOCUMENT_POSITION_PARAMS_VTABLE));
        this
    }
}

rt::forward!(TextDocumentPositionParams as New: new(p1: Ptr<JsonObject>) -> Self = Self::new);

impl TextDocumentPositionParams {
    #[inline]
    pub unsafe fn text_document(&self, ret: Ptr<TextDocumentIdentifier>) {
        self.get_object::<TextDocumentIdentifier>(
            ret,
            Ptr::to(&mut rt::scoped(string::with_value(c"textDocument".p(), rt::zeroed!(allocator<i8>))).0),
        );
    }

    #[inline]
    pub unsafe fn position(&self, ret: Ptr<JsonPosition>) {
        self.get_object::<JsonPosition>(
            ret,
            Ptr::to(&mut rt::scoped(string::with_value(c"position".p(), rt::zeroed!(allocator<i8>))).0),
        );
    }
}

pub static TEXT_DOCUMENT_POSITION_PARAMS_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls26TextDocumentPositionParamsE",
        NESTED_JSON_ACCESSOR_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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
        type_info: TEXT_DOCUMENT_POSITION_PARAMS_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: TextDocumentPositionParamsVtable {
            object: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut NestedJsonAccessor).object();
                p_.raw() as *const JsonObject
            },
            object_2: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut NestedJsonAccessor).object_mut();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Diagnostic {
    pub base: NestedJsonAccessor,
}

rt::derives!(Diagnostic, base: NestedJsonAccessor);

impl Diagnostic {
    #[inline]
    pub unsafe fn new(p1: Ptr<JsonObject>) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.vptr = Ptr::new(rt::table!(DIAGNOSTIC_VTABLE));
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
    pub unsafe fn range(&self, ret: Ptr<Range>) {
        self.get_object::<Range>(
            ret,
            Ptr::to(&mut rt::scoped(string::with_value(c"range".p(), rt::zeroed!(allocator<i8>))).0),
        );
    }

    #[inline]
    pub unsafe fn set_severity(&self, n: i32) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, string);
            JsonValue::from(t.p(), n as f64);
            let a = t.live();
            self.object_mut()
                .index_json_value({
                    *t_2.p().m() = string::with_value(c"severity".p(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                })
                .assign_move(a);
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn severity(&self) -> i32 {
        rt::f64_to_i32(self.object().at_i8::<9>(Ptr::new(rt::literal(b"severity\0"))).to_number())
    }

    #[inline]
    pub unsafe fn set_source(&self, str_: Ptr<string>) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, string);
            JsonValue::from_string(t.p(), str_);
            let a = t.live();
            self.object_mut()
                .index_json_value({
                    *t_2.p().m() = string::with_value(c"source".p(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                })
                .assign_move(a);
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn message(&self) -> Ptr<string> {
        self.object().at_i8::<8>(Ptr::new(rt::literal(b"message\0"))).to_string()
    }

    #[inline]
    pub unsafe fn set_message(&self, str_: Ptr<string>) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, string);
            JsonValue::from_string(t.p(), str_);
            let a = t.live();
            self.object_mut()
                .index_json_value({
                    *t_2.p().m() = string::with_value(c"message".p(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                })
                .assign_move(a);
        }
    }
}

pub static DIAGNOSTIC_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls10DiagnosticE",
        NESTED_JSON_ACCESSOR_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiagnosticVtable {
    pub object: unsafe fn(*const Diagnostic) -> *const JsonObject,
    pub object_2: unsafe fn(*mut Diagnostic) -> *mut JsonObject,
}

pub static DIAGNOSTIC_VTABLE: rt::Const<(rt::VTable<DiagnosticVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: DIAGNOSTIC_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: DiagnosticVtable {
        object: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut NestedJsonAccessor).object();
            p_.raw() as *const JsonObject
        },
        object_2: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut NestedJsonAccessor).object_mut();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PublishDiagnosticsParams {
    pub base: NestedJsonAccessor,
}

rt::derives!(PublishDiagnosticsParams, base: NestedJsonAccessor);

impl PublishDiagnosticsParams {
    #[inline]
    pub unsafe fn new(p1: Ptr<JsonObject>) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.vptr = Ptr::new(rt::table!(PUBLISH_DIAGNOSTICS_PARAMS_VTABLE));
        this
    }
}

rt::forward!(PublishDiagnosticsParams as New: new(p1: Ptr<JsonObject>) -> Self = Self::new);

impl PublishDiagnosticsParams {
    #[inline]
    pub unsafe fn set_uri(&self, str_: Ptr<string>) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, string);
            JsonValue::from_string(t.p(), str_);
            let a = t.live();
            self.object_mut()
                .index_json_value({
                    *t_2.p().m() = string::with_value(c"uri".p(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                })
                .assign_move(a);
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn uri(&self) -> Ptr<string> { self.object().at_i8::<4>(Ptr::new(rt::literal(b"uri\0"))).to_string() }

    #[inline]
    pub unsafe fn add_diagnostics(&self, ret: Ptr<Diagnostic>) {
        let new_element: Ptr<JsonObject> = self.add_object_element_to_array_property(Ptr::to(
            &mut rt::scoped(string::with_value(c"diagnostics".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        *ret.m() = Diagnostic::new(new_element);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn diagnostics(&self, ret: Ptr<Diagnostic>, idx: usize) {
        rt::check!(idx < self.diagnostics_size(), v8_fatal, c"idx < diagnostics_size()");
        *ret.m() = {
            Diagnostic::new(
                self.get_array_property(Ptr::to(
                    &mut rt::scoped(string::with_value(c"diagnostics".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .index_mut(idx)
                .to_object_mut(),
            )
        };
    }

    #[inline]
    pub unsafe fn diagnostics_size(&self) -> usize {
        self.get_array_property(Ptr::to(
            &mut rt::scoped(string::with_value(c"diagnostics".p(), rt::zeroed!(allocator<i8>))).0,
        ))
        .size()
    }
}

pub static PUBLISH_DIAGNOSTICS_PARAMS_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls24PublishDiagnosticsParamsE",
        NESTED_JSON_ACCESSOR_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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
        type_info: PUBLISH_DIAGNOSTICS_PARAMS_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: PublishDiagnosticsParamsVtable {
            object: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut NestedJsonAccessor).object();
                p_.raw() as *const JsonObject
            },
            object_2: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut NestedJsonAccessor).object_mut();
                p_.raw()
            },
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

rt::derives!(DocumentSymbolParams, base: NestedJsonAccessor);

impl DocumentSymbolParams {
    #[inline]
    pub unsafe fn new(p1: Ptr<JsonObject>) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.vptr = Ptr::new(rt::table!(DOCUMENT_SYMBOL_PARAMS_VTABLE));
        this
    }
}

rt::forward!(DocumentSymbolParams as New: new(p1: Ptr<JsonObject>) -> Self = Self::new);

impl DocumentSymbolParams {
    #[inline]
    pub unsafe fn text_document(&self, ret: Ptr<TextDocumentIdentifier>) {
        self.get_object::<TextDocumentIdentifier>(
            ret,
            Ptr::to(&mut rt::scoped(string::with_value(c"textDocument".p(), rt::zeroed!(allocator<i8>))).0),
        );
    }
}

pub static DOCUMENT_SYMBOL_PARAMS_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls20DocumentSymbolParamsE",
        NESTED_JSON_ACCESSOR_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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
        type_info: DOCUMENT_SYMBOL_PARAMS_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: DocumentSymbolParamsVtable {
            object: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut NestedJsonAccessor).object();
                p_.raw() as *const JsonObject
            },
            object_2: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut NestedJsonAccessor).object_mut();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SymbolInformation {
    pub base: NestedJsonAccessor,
}

rt::derives!(SymbolInformation, base: NestedJsonAccessor);

impl SymbolInformation {
    #[inline]
    pub unsafe fn new(p1: Ptr<JsonObject>) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.vptr = Ptr::new(rt::table!(SYMBOL_INFORMATION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn set_name(&self, str_: Ptr<string>) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, string);
            JsonValue::from_string(t.p(), str_);
            let a = t.live();
            self.object_mut()
                .index_json_value({
                    *t_2.p().m() = string::with_value(c"name".p(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                })
                .assign_move(a);
        }
    }

    #[inline]
    pub unsafe fn set_kind(&self, n: i32) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, string);
            JsonValue::from(t.p(), n as f64);
            let a = t.live();
            self.object_mut()
                .index_json_value({
                    *t_2.p().m() = string::with_value(c"kind".p(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                })
                .assign_move(a);
        }
    }

    #[inline]
    pub unsafe fn location(&self, ret: Ptr<Location>) {
        self.get_object::<Location>(
            ret,
            Ptr::to(&mut rt::scoped(string::with_value(c"location".p(), rt::zeroed!(allocator<i8>))).0),
        );
    }
}

pub static SYMBOL_INFORMATION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls17SymbolInformationE",
        NESTED_JSON_ACCESSOR_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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
        type_info: SYMBOL_INFORMATION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: SymbolInformationVtable {
            object: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut NestedJsonAccessor).object();
                p_.raw() as *const JsonObject
            },
            object_2: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut NestedJsonAccessor).object_mut();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Request<T> {
    pub base: Message,
    pub _of: PhantomData<T>,
}

rt::derives!([T: Copy] Request<T>, base: Message);

impl<T: Copy> Request<T> {
    #[inline]
    pub unsafe fn destroy(&self) { Message::destroy(self); }

    #[inline]
    pub unsafe fn id(&self) -> i32 {
        rt::f64_to_i32(self.object().at_i8_2::<3>(Ptr::new(rt::literal(b"id\0"))).to_number())
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn set_id(&self, n: i32) {
        rt::object!(t = JsonValue::from(n as f64));
        rt::temp!(t_2, string);
        self.object_mut()
            .index_2({
                *t_2.p().m() = string::with_value(c"id".p(), rt::zeroed!(allocator<i8>));
                t_2.live()
            })
            .assign_move(t);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn set_method(&self, str_: Ptr<string>) {
        rt::object!(t = JsonValue::from_string(str_));
        rt::temp!(t_2, string);
        self.object_mut()
            .index_2({
                *t_2.p().m() = string::with_value(c"method".p(), rt::zeroed!(allocator<i8>));
                t_2.live()
            })
            .assign_move(t);
    }

    #[inline]
    pub unsafe fn method(&self) -> Ptr<string> {
        self.object().at_i8::<7>(Ptr::new(rt::literal(b"method\0"))).to_string()
    }

    #[inline]
    pub unsafe fn set_method_2(&self, str_: Ptr<string>) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, string);
            JsonValue::from_string(t.p(), str_);
            let a = t.live();
            self.object_mut()
                .index_json_value({
                    *t_2.p().m() = string::with_value(c"method".p(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                })
                .assign_move(a);
        }
    }

    #[inline]
    pub unsafe fn params(&self, ret: Ptr<T>)
    where
        T: New,
    {
        self.get_object::<T>(
            ret,
            Ptr::to(&mut rt::scoped(string::with_value(c"params".p(), rt::zeroed!(allocator<i8>))).0),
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

impl Request<bool> {
    #[inline]
    pub unsafe fn new(value: Ptr<JsonValue>) -> Self {
        let mut this = Self { base: rt::room!(Message), _of: PhantomData };
        Message::construct_with_value(&this, Ptr::to(&mut rt::scoped(JsonValue::new_move(value)).0));
        this.vptr = Ptr::new(rt::table!(REQUEST_BOOL_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn has_method(&self) -> bool {
        ne_tree_const_iterator::<string, JsonValue, TreeNodeJsonValue>(
            self.object().find_less_i8(Ptr::new(rt::literal(b"method\0"))),
            self.object().end(),
        )
    }

    #[inline]
    pub unsafe fn method_bool(&self) -> Ptr<string> {
        self.object().at_i8_2::<7>(Ptr::new(rt::literal(b"method\0"))).to_string()
    }
}

impl DidChangeWatchedFilesNotification {
    #[inline]
    pub unsafe fn new(value: Ptr<JsonValue>) -> Self {
        let mut this = Self { base: rt::room!(Message), _of: PhantomData };
        Message::construct_with_value(&this, Ptr::to(&mut rt::scoped(JsonValue::new_move(value)).0));
        this.vptr = Ptr::new(rt::table!(REQUEST_DID_CHANGE_WATCHED_FILES_PARAMS_VTABLE));
        this
    }
}

impl DocumentSymbolRequest {
    #[inline]
    pub unsafe fn new(value: Ptr<JsonValue>) -> Self {
        let mut this = Self { base: rt::room!(Message), _of: PhantomData };
        Message::construct_with_value(&this, Ptr::to(&mut rt::scoped(JsonValue::new_move(value)).0));
        this.vptr = Ptr::new(rt::table!(REQUEST_DOCUMENT_SYMBOL_PARAMS_VTABLE));
        this
    }
}

impl TorqueFileListNotification {
    #[inline]
    pub unsafe fn new(value: Ptr<JsonValue>) -> Self {
        let mut this = Self { base: rt::room!(Message), _of: PhantomData };
        Message::construct_with_value(&this, Ptr::to(&mut rt::scoped(JsonValue::new_move(value)).0));
        this.vptr = Ptr::new(rt::table!(REQUEST_FILE_LIST_PARAMS_VTABLE));
        this
    }
}

impl InitializeRequest {
    #[inline]
    pub unsafe fn new(value: Ptr<JsonValue>) -> Self {
        let mut this = Self { base: rt::room!(Message), _of: PhantomData };
        Message::construct_with_value(&this, Ptr::to(&mut rt::scoped(JsonValue::new_move(value)).0));
        this.vptr = Ptr::new(rt::table!(REQUEST_INITIALIZE_PARAMS_VTABLE));
        this
    }
}

impl GotoDefinitionRequest {
    #[inline]
    pub unsafe fn new(value: Ptr<JsonValue>) -> Self {
        let mut this = Self { base: rt::room!(Message), _of: PhantomData };
        Message::construct_with_value(&this, Ptr::to(&mut rt::scoped(JsonValue::new_move(value)).0));
        this.vptr = Ptr::new(rt::table!(REQUEST_TEXT_DOCUMENT_POSITION_PARAMS_VTABLE));
        this
    }
}

impl PublishDiagnosticsNotification {
    #[inline]
    pub unsafe fn construct(&self) {
        Message::construct(self);
        self.m().vptr = Ptr::new(rt::table!(REQUEST_PUBLISH_DIAGNOSTICS_PARAMS_VTABLE));
    }
}

impl RegistrationRequest {
    #[inline]
    pub unsafe fn construct(&self) {
        Message::construct(self);
        self.m().vptr = Ptr::new(rt::table!(REQUEST_REGISTRATION_PARAMS_VTABLE));
    }

    #[inline]
    pub unsafe fn set_id_2(&self, n: i32) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, string);
            JsonValue::from(t.p(), n as f64);
            let a = t.live();
            self.p()
                .cast::<Message>()
                .object_mut()
                .index_json_value({
                    *t_2.p().m() = string::with_value(c"id".p(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                })
                .assign_move(a);
        }
    }
}

pub static REQUEST_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque2ls7RequestIbEE",
    MESSAGE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
));

pub static REQUEST_2_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque2ls7RequestINS2_27DidChangeWatchedFilesParamsEEE",
    MESSAGE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
));

pub static REQUEST_3_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque2ls7RequestINS2_20DocumentSymbolParamsEEE",
    MESSAGE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
));

pub static REQUEST_4_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque2ls7RequestINS2_14FileListParamsEEE",
    MESSAGE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
));

pub static REQUEST_5_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque2ls7RequestINS2_16InitializeParamsEEE",
    MESSAGE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
));

pub static REQUEST_6_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque2ls7RequestINS2_24PublishDiagnosticsParamsEEE",
    MESSAGE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
));

pub static REQUEST_7_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque2ls7RequestINS2_18RegistrationParamsEEE",
    MESSAGE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
));

pub static REQUEST_8_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque2ls7RequestINS2_26TextDocumentPositionParamsEEE",
    MESSAGE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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
    unsafe fn destroy(this: *mut Request<T>) { Request::<T>::destroy(&*this) }
}

pub static REQUEST_BOOL_VTABLE: rt::Const<(rt::VTable<RequestVtable<bool>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: REQUEST_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: RequestVtable::<bool> {
        object: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Message).object();
            p_.raw() as *const JsonObject
        },
        object_2: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Message).object_mut();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub type DidChangeWatchedFilesNotificationVtable = RequestVtable<DidChangeWatchedFilesParams>;

pub static REQUEST_DID_CHANGE_WATCHED_FILES_PARAMS_VTABLE: rt::Const<(
    rt::VTable<DidChangeWatchedFilesNotificationVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: REQUEST_2_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: DidChangeWatchedFilesNotificationVtable {
        object: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Message).object();
            p_.raw() as *const JsonObject
        },
        object_2: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Message).object_mut();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub type DocumentSymbolRequestVtable = RequestVtable<DocumentSymbolParams>;

pub static REQUEST_DOCUMENT_SYMBOL_PARAMS_VTABLE: rt::Const<(rt::VTable<DocumentSymbolRequestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: REQUEST_3_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: DocumentSymbolRequestVtable {
            object: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Message).object();
                p_.raw() as *const JsonObject
            },
            object_2: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Message).object_mut();
                p_.raw()
            },
            _of: PhantomData,
        },
    },));

pub type TorqueFileListNotificationVtable = RequestVtable<FileListParams>;

pub static REQUEST_FILE_LIST_PARAMS_VTABLE: rt::Const<(rt::VTable<TorqueFileListNotificationVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: REQUEST_4_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: TorqueFileListNotificationVtable {
            object: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Message).object();
                p_.raw() as *const JsonObject
            },
            object_2: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Message).object_mut();
                p_.raw()
            },
            _of: PhantomData,
        },
    },));

pub type InitializeRequestVtable = RequestVtable<InitializeParams>;

pub static REQUEST_INITIALIZE_PARAMS_VTABLE: rt::Const<(rt::VTable<InitializeRequestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: REQUEST_5_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: InitializeRequestVtable {
            object: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Message).object();
                p_.raw() as *const JsonObject
            },
            object_2: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Message).object_mut();
                p_.raw()
            },
            _of: PhantomData,
        },
    },));

pub type PublishDiagnosticsNotificationVtable = RequestVtable<PublishDiagnosticsParams>;

pub static REQUEST_PUBLISH_DIAGNOSTICS_PARAMS_VTABLE: rt::Const<(rt::VTable<PublishDiagnosticsNotificationVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: REQUEST_6_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: PublishDiagnosticsNotificationVtable {
            object: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Message).object();
                p_.raw() as *const JsonObject
            },
            object_2: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Message).object_mut();
                p_.raw()
            },
            _of: PhantomData,
        },
    },));

pub type RegistrationRequestVtable = RequestVtable<RegistrationParams>;

pub static REQUEST_REGISTRATION_PARAMS_VTABLE: rt::Const<(rt::VTable<RegistrationRequestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: REQUEST_7_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: RegistrationRequestVtable {
            object: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Message).object();
                p_.raw() as *const JsonObject
            },
            object_2: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Message).object_mut();
                p_.raw()
            },
            _of: PhantomData,
        },
    },));

pub type GotoDefinitionRequestVtable = RequestVtable<TextDocumentPositionParams>;

pub static REQUEST_TEXT_DOCUMENT_POSITION_PARAMS_VTABLE: rt::Const<(rt::VTable<GotoDefinitionRequestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: REQUEST_8_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: GotoDefinitionRequestVtable {
            object: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Message).object();
                p_.raw() as *const JsonObject
            },
            object_2: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Message).object_mut();
                p_.raw()
            },
            _of: PhantomData,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Response<T> {
    pub base: Message,
    pub _of: PhantomData<T>,
}

rt::derives!([T: Copy] Response<T>, base: Message);

pub type InitializeResponse = Response<InitializeResult>;

impl<T: Copy> Response<T> {
    #[inline]
    pub unsafe fn destroy(&self) { Message::destroy(self); }

    #[inline]
    pub unsafe fn id(&self) -> i32 {
        rt::f64_to_i32(self.object().at_i8::<3>(Ptr::new(rt::literal(b"id\0"))).to_number())
    }

    #[inline]
    pub unsafe fn set_id(&self, n: i32) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, string);
            JsonValue::from(t.p(), n as f64);
            let a = t.live();
            self.object_mut()
                .index_json_value({
                    *t_2.p().m() = string::with_value(c"id".p(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                })
                .assign_move(a);
        }
    }

    #[inline]
    pub unsafe fn result(&self, ret: Ptr<T>)
    where
        T: New,
    {
        self.get_object::<T>(
            ret,
            Ptr::to(&mut rt::scoped(string::with_value(c"result".p(), rt::zeroed!(allocator<i8>))).0),
        );
    }
}

pub type GotoDefinitionResponse = Response<Location>;

impl InitializeResponse {
    #[inline]
    pub unsafe fn construct(&self) {
        Message::construct(self);
        self.m().vptr = Ptr::new(rt::table!(RESPONSE_INITIALIZE_RESULT_VTABLE));
    }
}

impl GotoDefinitionResponse {
    #[inline]
    pub unsafe fn construct(&self) {
        Message::construct(self);
        self.m().vptr = Ptr::new(rt::table!(RESPONSE_LOCATION_VTABLE));
    }
}

pub static RESPONSE_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque2ls8ResponseINS2_16InitializeResultEEE",
    MESSAGE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
));

pub static RESPONSE_2_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls8ResponseINS2_8LocationEEE",
        MESSAGE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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
    unsafe fn destroy(this: *mut Response<T>) { Response::<T>::destroy(&*this) }
}

pub static RESPONSE_INITIALIZE_RESULT_VTABLE: rt::Const<(rt::VTable<InitializeResponseVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: RESPONSE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: InitializeResponseVtable {
            object: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Message).object();
                p_.raw() as *const JsonObject
            },
            object_2: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Message).object_mut();
                p_.raw()
            },
            _of: PhantomData,
        },
    },));

pub type GotoDefinitionResponseVtable = ResponseVtable<Location>;

pub static RESPONSE_LOCATION_VTABLE: rt::Const<(rt::VTable<GotoDefinitionResponseVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: RESPONSE_2_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: GotoDefinitionResponseVtable {
            object: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Message).object();
                p_.raw() as *const JsonObject
            },
            object_2: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Message).object_mut();
                p_.raw()
            },
            _of: PhantomData,
        },
    },));

/// Same as "Response" but the result is T[] instead of T.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DocumentSymbolResponse {
    pub base: Message,
}

rt::derives!(DocumentSymbolResponse, base: Message);

impl DocumentSymbolResponse {
    #[inline]
    pub unsafe fn destroy(&self) { Message::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        Message::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DOCUMENT_SYMBOL_RESPONSE_VTABLE));
    }

    #[inline]
    pub unsafe fn set_id(&self, n: i32) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, string);
            JsonValue::from(t.p(), n as f64);
            let a = t.live();
            self.object_mut()
                .index_json_value({
                    *t_2.p().m() = string::with_value(c"id".p(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                })
                .assign_move(a);
        }
    }

    #[inline]
    pub unsafe fn add_result(&self, ret: Ptr<SymbolInformation>) {
        let new_element: Ptr<JsonObject> = self.add_object_element_to_array_property(Ptr::to(
            &mut rt::scoped(string::with_value(c"result".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        *ret.m() = SymbolInformation::new(new_element);
    }

    #[inline]
    pub unsafe fn result_size(&self) -> usize {
        self.get_array_property(Ptr::to(
            &mut rt::scoped(string::with_value(c"result".p(), rt::zeroed!(allocator<i8>))).0,
        ))
        .size()
    }
}

pub static DOCUMENT_SYMBOL_RESPONSE_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls19ResponseArrayResultINS2_17SymbolInformationEEE",
        MESSAGE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DocumentSymbolResponseVtable {
    pub object: unsafe fn(*const DocumentSymbolResponse) -> *const JsonObject,
    pub object_2: unsafe fn(*mut DocumentSymbolResponse) -> *mut JsonObject,
}

impl rt::Destroy for DocumentSymbolResponse {
    #[inline(always)]
    unsafe fn destroy(this: *mut DocumentSymbolResponse) { DocumentSymbolResponse::destroy(&*this) }
}

pub static DOCUMENT_SYMBOL_RESPONSE_VTABLE: rt::Const<(rt::VTable<DocumentSymbolResponseVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: DOCUMENT_SYMBOL_RESPONSE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: DocumentSymbolResponseVtable {
            object: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Message).object();
                p_.raw() as *const JsonObject
            },
            object_2: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Message).object_mut();
                p_.raw()
            },
        },
    },));
