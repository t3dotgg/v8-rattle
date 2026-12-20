// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/ls/message.h

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::src::base::logging::V8_Fatal;
use crate::src::torque::copies::lib::__vector::vector::JsonArray;
use crate::src::torque::copies::lib::map::{JsonObject, op_ne___map_const_iterator_6acf_ref};
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::source_positions::{SourceFileMap, SourcePosition};

pub static BaseJsonAccessor_TYPE_INFO: rt::Const<rt::TypeInfo> =
    rt::Const::new(rt::TypeInfo::new(c"N2v88internal6torque2ls16BaseJsonAccessorE"));

// Base class for Messages and Objects that are backed by either a
// JsonValue or a reference to a JsonObject.
// Helper methods are used by macros to implement typed accessors.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseJsonAccessor_vtable {
    pub object: unsafe fn(*const BaseJsonAccessor) -> *const JsonObject,
    pub object_2: unsafe fn(*mut BaseJsonAccessor) -> *mut JsonObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseJsonAccessor {
    pub vptr: *const rt::Table,
}

pub static BaseJsonAccessor_VTABLE: rt::Const<(rt::VTable<BaseJsonAccessor_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: BaseJsonAccessor_TYPE_INFO.p(),
    slots: BaseJsonAccessor_vtable { object: |p0| rt::pure_virtual(), object_2: |p0| rt::pure_virtual() },
},));

impl BaseJsonAccessor {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const BaseJsonAccessor_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn GetObject_2864(
        ret: *mut DidChangeWatchedFilesRegistrationOptions,
        this: *mut Self,
        property: *const string,
    ) {
        *ret = DidChangeWatchedFilesRegistrationOptions::new(Self::GetObjectProperty(this, property));
    }

    #[inline]
    pub unsafe fn GetObject_DocumentSymbolParams(
        ret: *mut DocumentSymbolParams,
        this: *mut Self,
        property: *const string,
    ) {
        *ret = DocumentSymbolParams::new(Self::GetObjectProperty(this, property));
    }

    #[inline]
    pub unsafe fn GetObject_FileListParams(ret: *mut FileListParams, this: *mut Self, property: *const string) {
        *ret = FileListParams::new(Self::GetObjectProperty(this, property));
    }

    #[inline]
    pub unsafe fn GetObject_InitializeResult(ret: *mut InitializeResult, this: *mut Self, property: *const string) {
        *ret = InitializeResult::new(Self::GetObjectProperty(this, property));
    }

    #[inline]
    pub unsafe fn GetObject_JsonPosition(ret: *mut JsonPosition, this: *mut Self, property: *const string) {
        *ret = JsonPosition::new(Self::GetObjectProperty(this, property));
    }

    #[inline]
    pub unsafe fn GetObject_Location(ret: *mut Location, this: *mut Self, property: *const string) {
        *ret = Location::new(Self::GetObjectProperty(this, property));
    }

    #[inline]
    pub unsafe fn GetObject_PublishDiagnosticsParams(
        ret: *mut PublishDiagnosticsParams,
        this: *mut Self,
        property: *const string,
    ) {
        *ret = PublishDiagnosticsParams::new(Self::GetObjectProperty(this, property));
    }

    #[inline]
    pub unsafe fn GetObject_Range(ret: *mut Range, this: *mut Self, property: *const string) {
        *ret = Range::new(Self::GetObjectProperty(this, property));
    }

    #[inline]
    pub unsafe fn GetObject_RegistrationParams(ret: *mut RegistrationParams, this: *mut Self, property: *const string) {
        *ret = RegistrationParams::new(Self::GetObjectProperty(this, property));
    }

    #[inline]
    pub unsafe fn GetObject_ServerCapabilities(ret: *mut ServerCapabilities, this: *mut Self, property: *const string) {
        *ret = ServerCapabilities::new(Self::GetObjectProperty(this, property));
    }

    #[inline]
    pub unsafe fn GetObject_TextDocumentIdentifier(
        ret: *mut TextDocumentIdentifier,
        this: *mut Self,
        property: *const string,
    ) {
        *ret = TextDocumentIdentifier::new(Self::GetObjectProperty(this, property));
    }

    #[inline]
    pub unsafe fn GetObject_TextDocumentPositionParams(
        ret: *mut TextDocumentPositionParams,
        this: *mut Self,
        property: *const string,
    ) {
        *ret = TextDocumentPositionParams::new(Self::GetObjectProperty(this, property));
    }

    #[inline]
    pub unsafe fn GetObject_TextDocumentSyncOptions(
        ret: *mut TextDocumentSyncOptions,
        this: *mut Self,
        property: *const string,
    ) {
        *ret = TextDocumentSyncOptions::new(Self::GetObjectProperty(this, property));
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn HasProperty(this: *const Self, property: *const string) -> bool {
        JsonObject::count(((**(this as *const *const BaseJsonAccessor_vtable)).object)(this), property) > 0
    }

    #[inline]
    pub unsafe fn SetNull(this: *mut Self, property: *const string) {
        {
            rt::temp!(t_1, JsonValue);
            JsonValue::JsonNull(t_1.p());
            let a_2 = t_1.live();
            JsonValue::op_assign(
                JsonObject::__Cr_op_index_string_ref_4071e(
                    ((**(this as *const *const BaseJsonAccessor_vtable)).object_2)(this),
                    property,
                ),
                a_2,
            )
        };
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn IsNull(this: *const Self, property: *const string) -> bool {
        Self::HasProperty(this, property)
            && (*JsonObject::at(((**(this as *const *const BaseJsonAccessor_vtable)).object)(this), property)).tag
                as i32
                == JsonValue::IS_NULL as i32
    }

    #[inline]
    pub unsafe fn GetObjectProperty(this: *mut Self, property: *const string) -> *mut JsonObject {
        if !JsonValue::IsObject(JsonObject::__Cr_op_index_string_ref_4071e(
            ((**(this as *const *const BaseJsonAccessor_vtable)).object_2)(this),
            property,
        )) {
            {
                rt::temp!(t_2, JsonObject);
                rt::temp!(t_1, JsonValue);
                JsonValue::From_JsonObject(t_1.p(), {
                    JsonObject::ctor(t_2.p());
                    t_2.live()
                });
                let a_3 = t_1.live();
                JsonValue::op_assign(
                    JsonObject::__Cr_op_index_string_ref_4071e(
                        ((**(this as *const *const BaseJsonAccessor_vtable)).object_2)(this),
                        property,
                    ),
                    a_3,
                )
            };
        }
        JsonValue::ToObject(JsonObject::__Cr_op_index_string_ref_4071e(
            ((**(this as *const *const BaseJsonAccessor_vtable)).object_2)(this),
            property,
        ))
    }

    #[inline]
    pub unsafe fn GetArrayProperty(this: *mut Self, property: *const string) -> *mut JsonArray {
        if !JsonValue::IsArray(JsonObject::__Cr_op_index_string_ref_4071e(
            ((**(this as *const *const BaseJsonAccessor_vtable)).object_2)(this),
            property,
        )) {
            {
                rt::temp!(t_3, JsonArray);
                rt::temp!(t_1, JsonValue);
                JsonValue::From_JsonArray(t_1.p(), {
                    *t_3.p() = JsonArray::new();
                    t_3.live()
                });
                let a_2 = t_1.live();
                JsonValue::op_assign(
                    JsonObject::__Cr_op_index_string_ref_4071e(
                        ((**(this as *const *const BaseJsonAccessor_vtable)).object_2)(this),
                        property,
                    ),
                    a_2,
                )
            };
        }
        JsonValue::ToArray(JsonObject::__Cr_op_index_string_ref_4071e(
            ((**(this as *const *const BaseJsonAccessor_vtable)).object_2)(this),
            property,
        ))
    }

    #[inline]
    pub unsafe fn AddObjectElementToArrayProperty(this: *mut Self, property: *const string) -> *mut JsonObject {
        let array: *mut JsonArray = Self::GetArrayProperty(this, property);
        {
            rt::temp!(t_2, JsonObject);
            rt::temp!(t_1, JsonValue);
            JsonArray::push_back(array, {
                JsonValue::From_JsonObject(t_1.p(), {
                    JsonObject::ctor(t_2.p());
                    t_2.live()
                });
                t_1.live()
            });
        }
        JsonValue::ToObject(JsonArray::back(array))
    }
}

pub static Message_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque2ls7MessageE", BaseJsonAccessor_TYPE_INFO.p()));

// Base class for Requests, Responses and Notifications.
// In contrast to "BaseObject", a Message owns the backing JsonValue of the
// whole object tree; i.e. value_ serves as root.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Message {
    pub base: BaseJsonAccessor,
    pub value_: JsonValue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Message_vtable {
    pub object: unsafe fn(*const Message) -> *const JsonObject,
    pub object_2: unsafe fn(*mut Message) -> *mut JsonObject,
}

impl rt::Destroy for Message {
    #[inline(always)]
    unsafe fn destroy(this: *mut Message) { Message::dtor(this) }
}

pub static Message_VTABLE: rt::Const<(rt::VTable<Message_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: Message_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: Message_vtable { object: Message::object_const, object_2: Message::object },
},));

impl Message {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        JsonValue::op_assign(&raw mut (*this).value_, &raw mut (*p1).value_);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const Message_VTABLE.0.0.slots as *const rt::Table;
        JsonValue::dtor(&raw mut (*this).value_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut BaseJsonAccessor) = BaseJsonAccessor::new();
        (*this).base.vptr = &raw const Message_VTABLE.0.0.slots as *const rt::Table;
        JsonValue::ctor(&raw mut (*this).value_);
        {
            rt::temp!(t_2, JsonObject);
            rt::temp!(t_1, JsonValue);
            JsonValue::op_assign(&raw mut (*this).value_, {
                JsonValue::From_JsonObject(t_1.p(), {
                    JsonObject::ctor(t_2.p());
                    t_2.live()
                });
                t_1.live()
            })
        };
        {
            rt::temp!(t_3, string);
            Self::set_jsonrpc(this, {
                string::ctor_0(t_3.p(), c"2.0".as_ptr(), rt::zeroed!(allocator_i8));
                t_3.live()
            });
        }
    }

    #[inline]
    pub unsafe fn ctor_JsonValue(this: *mut Self, value: *mut JsonValue) {
        *(this as *mut BaseJsonAccessor) = BaseJsonAccessor::new();
        (*this).base.vptr = &raw const Message_VTABLE.0.0.slots as *const rt::Table;
        JsonValue::ctor_JsonValue_ref(&raw mut (*this).value_, value);
        rt::check!((*this).value_.tag as i32 == JsonValue::OBJECT as i32, V8_Fatal, c"value_.tag == JsonValue::OBJECT");
    }

    #[inline]
    pub unsafe fn GetJsonValue(this: *mut Self) -> *mut JsonValue { &raw mut (*this).value_ }

    #[inline]
    pub unsafe fn set_jsonrpc(this: *mut Self, str_: *const string) {
        {
            rt::temp!(t_1, JsonValue);
            rt::temp!(t_3, string);
            JsonValue::From_string_ref(t_1.p(), str_);
            let a_2 = t_1.live();
            JsonValue::op_assign(
                JsonObject::__Cr_op_index_string_ref_b3dc1(Self::object(this), {
                    string::ctor_0(t_3.p(), c"jsonrpc".as_ptr(), rt::zeroed!(allocator_i8));
                    t_3.live()
                }),
                a_2,
            )
        };
    }

    #[inline]
    pub unsafe fn object_const(this: *const Self) -> *const JsonObject {
        JsonValue::ToObject_const(&raw const (*this).value_)
    }

    #[inline]
    pub unsafe fn object(this: *mut Self) -> *mut JsonObject { JsonValue::ToObject(&raw mut (*this).value_) }
}

pub static NestedJsonAccessor_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque2ls18NestedJsonAccessorE", BaseJsonAccessor_TYPE_INFO.p()),
);

// Base class for complex type that might be part of a Message.
// Instead of creating theses directly, use the accessors on the
// root Message or a parent object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NestedJsonAccessor {
    pub base: BaseJsonAccessor,
    pub object_: *mut JsonObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NestedJsonAccessor_vtable {
    pub object: unsafe fn(*const NestedJsonAccessor) -> *const JsonObject,
    pub object_2: unsafe fn(*mut NestedJsonAccessor) -> *mut JsonObject,
}

pub static NestedJsonAccessor_VTABLE: rt::Const<(rt::VTable<NestedJsonAccessor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: NestedJsonAccessor_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: NestedJsonAccessor_vtable {
            object: NestedJsonAccessor::object_const,
            object_2: NestedJsonAccessor::object,
        },
    },));

impl NestedJsonAccessor {
    #[inline]
    pub unsafe fn new(object: *mut JsonObject) -> Self {
        let mut this = Self { base: BaseJsonAccessor::new(), object_: object };
        this.base.vptr = &raw const NestedJsonAccessor_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn object_const(this: *const Self) -> *const JsonObject { (*this).object_ }

    #[inline]
    pub unsafe fn object(this: *mut Self) -> *mut JsonObject { (*this).object_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitializeParams {
    pub base: NestedJsonAccessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitializeParams_vtable {
    pub object: unsafe fn(*const InitializeParams) -> *const JsonObject,
    pub object_2: unsafe fn(*mut InitializeParams) -> *mut JsonObject,
}

pub static InitializeParams_VTABLE: rt::Const<(rt::VTable<InitializeParams_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InitializeParams_vtable {
        object: |p0| unsafe { NestedJsonAccessor::object_const(p0 as *const NestedJsonAccessor) },
        object_2: |p0| unsafe { NestedJsonAccessor::object(p0 as *mut NestedJsonAccessor) },
    },
},));

impl InitializeParams {
    #[inline]
    pub unsafe fn new(p1: *mut JsonObject) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.base.base.vptr = &raw const InitializeParams_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static FileListParams_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls14FileListParamsE",
        NestedJsonAccessor_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FileListParams {
    pub base: NestedJsonAccessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FileListParams_vtable {
    pub object: unsafe fn(*const FileListParams) -> *const JsonObject,
    pub object_2: unsafe fn(*mut FileListParams) -> *mut JsonObject,
}

pub static FileListParams_VTABLE: rt::Const<(rt::VTable<FileListParams_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: FileListParams_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: FileListParams_vtable {
        object: |p0| unsafe { NestedJsonAccessor::object_const(p0 as *const NestedJsonAccessor) },
        object_2: |p0| unsafe { NestedJsonAccessor::object(p0 as *mut NestedJsonAccessor) },
    },
},));

impl FileListParams {
    #[inline]
    pub unsafe fn new(p1: *mut JsonObject) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.base.base.vptr = &raw const FileListParams_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static FileSystemWatcher_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls17FileSystemWatcherE",
        NestedJsonAccessor_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FileSystemWatcher {
    pub base: NestedJsonAccessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FileSystemWatcher_vtable {
    pub object: unsafe fn(*const FileSystemWatcher) -> *const JsonObject,
    pub object_2: unsafe fn(*mut FileSystemWatcher) -> *mut JsonObject,
}

pub static FileSystemWatcher_VTABLE: rt::Const<(rt::VTable<FileSystemWatcher_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: FileSystemWatcher_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: FileSystemWatcher_vtable {
            object: |p0| unsafe { NestedJsonAccessor::object_const(p0 as *const NestedJsonAccessor) },
            object_2: |p0| unsafe { NestedJsonAccessor::object(p0 as *mut NestedJsonAccessor) },
        },
    },));

impl FileSystemWatcher {
    #[inline]
    pub unsafe fn new(p1: *mut JsonObject) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.base.base.vptr = &raw const FileSystemWatcher_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn set_globPattern(this: *mut Self, str_: *const string) {
        {
            rt::temp!(t_1, JsonValue);
            rt::temp!(t_3, string);
            JsonValue::From_string_ref(t_1.p(), str_);
            let a_2 = t_1.live();
            JsonValue::op_assign(
                JsonObject::__Cr_op_index_string_ref_b3dc1(
                    NestedJsonAccessor::object(this as *mut NestedJsonAccessor),
                    {
                        string::ctor_0(t_3.p(), c"globPattern".as_ptr(), rt::zeroed!(allocator_i8));
                        t_3.live()
                    },
                ),
                a_2,
            )
        };
    }

    #[inline]
    pub unsafe fn set_kind(this: *mut Self, n: i32) {
        {
            rt::temp!(t_1, JsonValue);
            rt::temp!(t_3, string);
            JsonValue::From(t_1.p(), n as f64);
            let a_2 = t_1.live();
            JsonValue::op_assign(
                JsonObject::__Cr_op_index_string_ref_b3dc1(
                    NestedJsonAccessor::object(this as *mut NestedJsonAccessor),
                    {
                        string::ctor_0(t_3.p(), c"kind".as_ptr(), rt::zeroed!(allocator_i8));
                        t_3.live()
                    },
                ),
                a_2,
            )
        };
    }
}

pub type FileSystemWatcher_WatchKind = u32;
impl FileSystemWatcher {
    pub const kCreate: FileSystemWatcher_WatchKind = 1;
    pub const kChange: FileSystemWatcher_WatchKind = 2;
    pub const kDelete: FileSystemWatcher_WatchKind = 4;
    pub const kAll: FileSystemWatcher_WatchKind =
        FileSystemWatcher::kCreate | FileSystemWatcher::kChange | FileSystemWatcher::kDelete;
}

pub static DidChangeWatchedFilesRegistrationOptions_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls40DidChangeWatchedFilesRegistrationOptionsE",
        NestedJsonAccessor_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DidChangeWatchedFilesRegistrationOptions {
    pub base: NestedJsonAccessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DidChangeWatchedFilesRegistrationOptions_vtable {
    pub object: unsafe fn(*const DidChangeWatchedFilesRegistrationOptions) -> *const JsonObject,
    pub object_2: unsafe fn(*mut DidChangeWatchedFilesRegistrationOptions) -> *mut JsonObject,
}

pub static DidChangeWatchedFilesRegistrationOptions_VTABLE: rt::Const<(
    rt::VTable<DidChangeWatchedFilesRegistrationOptions_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: DidChangeWatchedFilesRegistrationOptions_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: DidChangeWatchedFilesRegistrationOptions_vtable {
        object: |p0| unsafe { NestedJsonAccessor::object_const(p0 as *const NestedJsonAccessor) },
        object_2: |p0| unsafe { NestedJsonAccessor::object(p0 as *mut NestedJsonAccessor) },
    },
},));

impl DidChangeWatchedFilesRegistrationOptions {
    #[inline]
    pub unsafe fn new(p1: *mut JsonObject) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.base.base.vptr = &raw const DidChangeWatchedFilesRegistrationOptions_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn add_watchers(ret: *mut FileSystemWatcher, this: *mut Self) {
        let new_element: *mut JsonObject = {
            rt::temp!(t_1, string);
            BaseJsonAccessor::AddObjectElementToArrayProperty(&raw mut (*this).base.base, {
                string::ctor_0(t_1.p(), c"watchers".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            })
        };
        *ret = FileSystemWatcher::new(new_element);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn watchers_size(this: *mut Self) -> usize {
        rt::temp!(t_1, string);
        string::ctor_0(t_1.p(), c"watchers".as_ptr(), rt::zeroed!(allocator_i8));
        JsonArray::__Cr_size_const_fc8c0(BaseJsonAccessor::GetArrayProperty(&raw mut (*this).base.base, t_1.live()))
    }
}

pub static TextDocumentSyncOptions_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls23TextDocumentSyncOptionsE",
        NestedJsonAccessor_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TextDocumentSyncOptions {
    pub base: NestedJsonAccessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TextDocumentSyncOptions_vtable {
    pub object: unsafe fn(*const TextDocumentSyncOptions) -> *const JsonObject,
    pub object_2: unsafe fn(*mut TextDocumentSyncOptions) -> *mut JsonObject,
}

pub static TextDocumentSyncOptions_VTABLE: rt::Const<(rt::VTable<TextDocumentSyncOptions_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: TextDocumentSyncOptions_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: TextDocumentSyncOptions_vtable {
            object: |p0| unsafe { NestedJsonAccessor::object_const(p0 as *const NestedJsonAccessor) },
            object_2: |p0| unsafe { NestedJsonAccessor::object(p0 as *mut NestedJsonAccessor) },
        },
    },));

impl TextDocumentSyncOptions {
    #[inline]
    pub unsafe fn new(p1: *mut JsonObject) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.base.base.vptr = &raw const TextDocumentSyncOptions_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static ServerCapabilities_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls18ServerCapabilitiesE",
        NestedJsonAccessor_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ServerCapabilities {
    pub base: NestedJsonAccessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ServerCapabilities_vtable {
    pub object: unsafe fn(*const ServerCapabilities) -> *const JsonObject,
    pub object_2: unsafe fn(*mut ServerCapabilities) -> *mut JsonObject,
}

pub static ServerCapabilities_VTABLE: rt::Const<(rt::VTable<ServerCapabilities_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ServerCapabilities_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ServerCapabilities_vtable {
            object: |p0| unsafe { NestedJsonAccessor::object_const(p0 as *const NestedJsonAccessor) },
            object_2: |p0| unsafe { NestedJsonAccessor::object(p0 as *mut NestedJsonAccessor) },
        },
    },));

impl ServerCapabilities {
    #[inline]
    pub unsafe fn new(p1: *mut JsonObject) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.base.base.vptr = &raw const ServerCapabilities_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn textDocumentSync(ret: *mut TextDocumentSyncOptions, this: *mut Self) {
        {
            rt::temp!(t_1, string);
            BaseJsonAccessor::GetObject_TextDocumentSyncOptions(ret, &raw mut (*this).base.base, {
                string::ctor_0(t_1.p(), c"textDocumentSync".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn definitionProvider(this: *const Self) -> bool {
        JsonValue::ToBool(JsonObject::__Cr_at_i8_array_ref_0_i8_array_ref_const_1162_f9a28(
            NestedJsonAccessor::object_const(this as *const NestedJsonAccessor),
            c"definitionProvider".as_ptr() as *const [i8; 19],
        ))
    }

    #[inline]
    pub unsafe fn set_definitionProvider(this: *mut Self, b: bool) {
        {
            rt::temp!(t_1, JsonValue);
            rt::temp!(t_3, string);
            JsonValue::From_bool(t_1.p(), b);
            let a_2 = t_1.live();
            JsonValue::op_assign(
                JsonObject::__Cr_op_index_string_ref_b3dc1(
                    NestedJsonAccessor::object(this as *mut NestedJsonAccessor),
                    {
                        string::ctor_0(t_3.p(), c"definitionProvider".as_ptr(), rt::zeroed!(allocator_i8));
                        t_3.live()
                    },
                ),
                a_2,
            )
        };
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn documentSymbolProvider(this: *const Self) -> bool {
        JsonValue::ToBool(JsonObject::__Cr_at_i8_array_ref_0_i8_array_ref_const_1162_5e04c(
            NestedJsonAccessor::object_const(this as *const NestedJsonAccessor),
            c"documentSymbolProvider".as_ptr() as *const [i8; 23],
        ))
    }

    #[inline]
    pub unsafe fn set_documentSymbolProvider(this: *mut Self, b: bool) {
        {
            rt::temp!(t_1, JsonValue);
            rt::temp!(t_3, string);
            JsonValue::From_bool(t_1.p(), b);
            let a_2 = t_1.live();
            JsonValue::op_assign(
                JsonObject::__Cr_op_index_string_ref_b3dc1(
                    NestedJsonAccessor::object(this as *mut NestedJsonAccessor),
                    {
                        string::ctor_0(t_3.p(), c"documentSymbolProvider".as_ptr(), rt::zeroed!(allocator_i8));
                        t_3.live()
                    },
                ),
                a_2,
            )
        };
    }
}

pub static InitializeResult_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls16InitializeResultE",
        NestedJsonAccessor_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitializeResult {
    pub base: NestedJsonAccessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitializeResult_vtable {
    pub object: unsafe fn(*const InitializeResult) -> *const JsonObject,
    pub object_2: unsafe fn(*mut InitializeResult) -> *mut JsonObject,
}

pub static InitializeResult_VTABLE: rt::Const<(rt::VTable<InitializeResult_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: InitializeResult_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: InitializeResult_vtable {
        object: |p0| unsafe { NestedJsonAccessor::object_const(p0 as *const NestedJsonAccessor) },
        object_2: |p0| unsafe { NestedJsonAccessor::object(p0 as *mut NestedJsonAccessor) },
    },
},));

impl InitializeResult {
    #[inline]
    pub unsafe fn new(p1: *mut JsonObject) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.base.base.vptr = &raw const InitializeResult_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn capabilities(ret: *mut ServerCapabilities, this: *mut Self) {
        {
            rt::temp!(t_1, string);
            BaseJsonAccessor::GetObject_ServerCapabilities(ret, &raw mut (*this).base.base, {
                string::ctor_0(t_1.p(), c"capabilities".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
    }
}

pub static Registration_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls12RegistrationE",
        NestedJsonAccessor_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration {
    pub base: NestedJsonAccessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration_vtable {
    pub object: unsafe fn(*const Registration) -> *const JsonObject,
    pub object_2: unsafe fn(*mut Registration) -> *mut JsonObject,
}

pub static Registration_VTABLE: rt::Const<(rt::VTable<Registration_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: Registration_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: Registration_vtable {
        object: |p0| unsafe { NestedJsonAccessor::object_const(p0 as *const NestedJsonAccessor) },
        object_2: |p0| unsafe { NestedJsonAccessor::object(p0 as *mut NestedJsonAccessor) },
    },
},));

impl Registration {
    #[inline]
    pub unsafe fn new(p1: *mut JsonObject) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.base.base.vptr = &raw const Registration_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn set_id(this: *mut Self, str_: *const string) {
        {
            rt::temp!(t_1, JsonValue);
            rt::temp!(t_3, string);
            JsonValue::From_string_ref(t_1.p(), str_);
            let a_2 = t_1.live();
            JsonValue::op_assign(
                JsonObject::__Cr_op_index_string_ref_b3dc1(
                    NestedJsonAccessor::object(this as *mut NestedJsonAccessor),
                    {
                        string::ctor_0(t_3.p(), c"id".as_ptr(), rt::zeroed!(allocator_i8));
                        t_3.live()
                    },
                ),
                a_2,
            )
        };
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn method(this: *const Self) -> *const string {
        JsonValue::ToString(JsonObject::__Cr_at_i8_array_ref_0_i8_array_ref_const_1162_18b18(
            NestedJsonAccessor::object_const(this as *const NestedJsonAccessor),
            c"method".as_ptr() as *const [i8; 7],
        ))
    }

    #[inline]
    pub unsafe fn set_method(this: *mut Self, str_: *const string) {
        {
            rt::temp!(t_1, JsonValue);
            rt::temp!(t_3, string);
            JsonValue::From_string_ref(t_1.p(), str_);
            let a_2 = t_1.live();
            JsonValue::op_assign(
                JsonObject::__Cr_op_index_string_ref_b3dc1(
                    NestedJsonAccessor::object(this as *mut NestedJsonAccessor),
                    {
                        string::ctor_0(t_3.p(), c"method".as_ptr(), rt::zeroed!(allocator_i8));
                        t_3.live()
                    },
                ),
                a_2,
            )
        };
    }

    #[inline]
    pub unsafe fn registerOptions_a6bc(ret: *mut DidChangeWatchedFilesRegistrationOptions, this: *mut Self) {
        {
            rt::temp!(t_1, string);
            BaseJsonAccessor::GetObject_2864(ret, &raw mut (*this).base.base, {
                string::ctor_0(t_1.p(), c"registerOptions".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
    }
}

pub static RegistrationParams_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls18RegistrationParamsE",
        NestedJsonAccessor_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationParams {
    pub base: NestedJsonAccessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationParams_vtable {
    pub object: unsafe fn(*const RegistrationParams) -> *const JsonObject,
    pub object_2: unsafe fn(*mut RegistrationParams) -> *mut JsonObject,
}

pub static RegistrationParams_VTABLE: rt::Const<(rt::VTable<RegistrationParams_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: RegistrationParams_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: RegistrationParams_vtable {
            object: |p0| unsafe { NestedJsonAccessor::object_const(p0 as *const NestedJsonAccessor) },
            object_2: |p0| unsafe { NestedJsonAccessor::object(p0 as *mut NestedJsonAccessor) },
        },
    },));

impl RegistrationParams {
    #[inline]
    pub unsafe fn new(p1: *mut JsonObject) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.base.base.vptr = &raw const RegistrationParams_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn add_registrations(ret: *mut Registration, this: *mut Self) {
        let new_element: *mut JsonObject = {
            rt::temp!(t_1, string);
            BaseJsonAccessor::AddObjectElementToArrayProperty(&raw mut (*this).base.base, {
                string::ctor_0(t_1.p(), c"registrations".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            })
        };
        *ret = Registration::new(new_element);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn registrations(ret: *mut Registration, this: *mut Self, idx: usize) {
        rt::check!(idx < Self::registrations_size(this), V8_Fatal, c"idx < registrations_size()");
        *ret = {
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), c"registrations".as_ptr(), rt::zeroed!(allocator_i8));
            Registration::new(JsonValue::ToObject(JsonArray::op_index(
                BaseJsonAccessor::GetArrayProperty(&raw mut (*this).base.base, t_1.live()),
                idx,
            )))
        };
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn registrations_size(this: *mut Self) -> usize {
        rt::temp!(t_1, string);
        string::ctor_0(t_1.p(), c"registrations".as_ptr(), rt::zeroed!(allocator_i8));
        JsonArray::__Cr_size_const_fc8c0(BaseJsonAccessor::GetArrayProperty(&raw mut (*this).base.base, t_1.live()))
    }
}

pub static JsonPosition_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls12JsonPositionE",
        NestedJsonAccessor_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonPosition {
    pub base: NestedJsonAccessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonPosition_vtable {
    pub object: unsafe fn(*const JsonPosition) -> *const JsonObject,
    pub object_2: unsafe fn(*mut JsonPosition) -> *mut JsonObject,
}

pub static JsonPosition_VTABLE: rt::Const<(rt::VTable<JsonPosition_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: JsonPosition_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: JsonPosition_vtable {
        object: |p0| unsafe { NestedJsonAccessor::object_const(p0 as *const NestedJsonAccessor) },
        object_2: |p0| unsafe { NestedJsonAccessor::object(p0 as *mut NestedJsonAccessor) },
    },
},));

impl JsonPosition {
    #[inline]
    pub unsafe fn new(p1: *mut JsonObject) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.base.base.vptr = &raw const JsonPosition_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn line(this: *const Self) -> i32 {
        rt::f64_to_i32(JsonValue::ToNumber(JsonObject::__Cr_at_i8_array_ref_0_i8_array_ref_const_1162_5778e(
            NestedJsonAccessor::object_const(this as *const NestedJsonAccessor),
            c"line".as_ptr() as *const [i8; 5],
        )))
    }

    #[inline]
    pub unsafe fn set_line(this: *mut Self, n: i32) {
        {
            rt::temp!(t_1, JsonValue);
            rt::temp!(t_3, string);
            JsonValue::From(t_1.p(), n as f64);
            let a_2 = t_1.live();
            JsonValue::op_assign(
                JsonObject::__Cr_op_index_string_ref_b3dc1(
                    NestedJsonAccessor::object(this as *mut NestedJsonAccessor),
                    {
                        string::ctor_0(t_3.p(), c"line".as_ptr(), rt::zeroed!(allocator_i8));
                        t_3.live()
                    },
                ),
                a_2,
            )
        };
    }

    #[inline]
    pub unsafe fn character(this: *const Self) -> i32 {
        rt::f64_to_i32(JsonValue::ToNumber(JsonObject::__Cr_at_i8_array_ref_0_i8_array_ref_const_1162_f30e8(
            NestedJsonAccessor::object_const(this as *const NestedJsonAccessor),
            c"character".as_ptr() as *const [i8; 10],
        )))
    }

    #[inline]
    pub unsafe fn set_character(this: *mut Self, n: i32) {
        {
            rt::temp!(t_1, JsonValue);
            rt::temp!(t_3, string);
            JsonValue::From(t_1.p(), n as f64);
            let a_2 = t_1.live();
            JsonValue::op_assign(
                JsonObject::__Cr_op_index_string_ref_b3dc1(
                    NestedJsonAccessor::object(this as *mut NestedJsonAccessor),
                    {
                        string::ctor_0(t_3.p(), c"character".as_ptr(), rt::zeroed!(allocator_i8));
                        t_3.live()
                    },
                ),
                a_2,
            )
        };
    }
}

pub static Range_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque2ls5RangeE",
    NestedJsonAccessor_TYPE_INFO.p() as *const rt::TypeInfo,
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Range {
    pub base: NestedJsonAccessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Range_vtable {
    pub object: unsafe fn(*const Range) -> *const JsonObject,
    pub object_2: unsafe fn(*mut Range) -> *mut JsonObject,
}

pub static Range_VTABLE: rt::Const<(rt::VTable<Range_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: Range_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: Range_vtable {
        object: |p0| unsafe { NestedJsonAccessor::object_const(p0 as *const NestedJsonAccessor) },
        object_2: |p0| unsafe { NestedJsonAccessor::object(p0 as *mut NestedJsonAccessor) },
    },
},));

impl Range {
    #[inline]
    pub unsafe fn new(p1: *mut JsonObject) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.base.base.vptr = &raw const Range_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn start(ret: *mut JsonPosition, this: *mut Self) {
        {
            rt::temp!(t_1, string);
            BaseJsonAccessor::GetObject_JsonPosition(ret, &raw mut (*this).base.base, {
                string::ctor_0(t_1.p(), c"start".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn end(ret: *mut JsonPosition, this: *mut Self) {
        {
            rt::temp!(t_1, string);
            BaseJsonAccessor::GetObject_JsonPosition(ret, &raw mut (*this).base.base, {
                string::ctor_0(t_1.p(), c"end".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
    }
}

pub static Location_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque2ls8LocationE",
    NestedJsonAccessor_TYPE_INFO.p() as *const rt::TypeInfo,
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Location {
    pub base: NestedJsonAccessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Location_vtable {
    pub object: unsafe fn(*const Location) -> *const JsonObject,
    pub object_2: unsafe fn(*mut Location) -> *mut JsonObject,
}

pub static Location_VTABLE: rt::Const<(rt::VTable<Location_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: Location_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: Location_vtable {
        object: |p0| unsafe { NestedJsonAccessor::object_const(p0 as *const NestedJsonAccessor) },
        object_2: |p0| unsafe { NestedJsonAccessor::object(p0 as *mut NestedJsonAccessor) },
    },
},));

impl Location {
    #[inline]
    pub unsafe fn new(p1: *mut JsonObject) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.base.base.vptr = &raw const Location_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn set_uri(this: *mut Self, str_: *const string) {
        {
            rt::temp!(t_1, JsonValue);
            rt::temp!(t_3, string);
            JsonValue::From_string_ref(t_1.p(), str_);
            let a_2 = t_1.live();
            JsonValue::op_assign(
                JsonObject::__Cr_op_index_string_ref_b3dc1(
                    NestedJsonAccessor::object(this as *mut NestedJsonAccessor),
                    {
                        string::ctor_0(t_3.p(), c"uri".as_ptr(), rt::zeroed!(allocator_i8));
                        t_3.live()
                    },
                ),
                a_2,
            )
        };
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn uri(this: *const Self) -> *const string {
        JsonValue::ToString(JsonObject::__Cr_at_i8_array_ref_0_i8_array_ref_const_1162_f6c0f(
            NestedJsonAccessor::object_const(this as *const NestedJsonAccessor),
            c"uri".as_ptr() as *const [i8; 4],
        ))
    }

    #[inline]
    pub unsafe fn range(ret: *mut Range, this: *mut Self) {
        {
            rt::temp!(t_1, string);
            BaseJsonAccessor::GetObject_Range(ret, &raw mut (*this).base.base, {
                string::ctor_0(t_1.p(), c"range".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn SetTo(this: *mut Self, position: SourcePosition) {
        {
            rt::temp!(t_1, string);
            Self::set_uri(this, {
                SourceFileMap::AbsolutePath(t_1.p(), position.source);
                t_1.live()
            });
        }
        {
            let mut t_3 = rt::room!(Range);
            let mut t_2 = rt::room!(JsonPosition);
            JsonPosition::set_line(
                {
                    Range::start(&raw mut t_2, {
                        Self::range(&raw mut t_3, this);
                        &raw mut t_3
                    });
                    &raw mut t_2
                },
                position.start.line,
            );
        }
        {
            let mut t_5 = rt::room!(Range);
            let mut t_4 = rt::room!(JsonPosition);
            JsonPosition::set_character(
                {
                    Range::start(&raw mut t_4, {
                        Self::range(&raw mut t_5, this);
                        &raw mut t_5
                    });
                    &raw mut t_4
                },
                position.start.column,
            );
        }
        {
            let mut t_7 = rt::room!(Range);
            let mut t_6 = rt::room!(JsonPosition);
            JsonPosition::set_line(
                {
                    Range::end(&raw mut t_6, {
                        Self::range(&raw mut t_7, this);
                        &raw mut t_7
                    });
                    &raw mut t_6
                },
                position.end.line,
            );
        }
        {
            let mut t_9 = rt::room!(Range);
            let mut t_8 = rt::room!(JsonPosition);
            JsonPosition::set_character(
                {
                    Range::end(&raw mut t_8, {
                        Self::range(&raw mut t_9, this);
                        &raw mut t_9
                    });
                    &raw mut t_8
                },
                position.end.column,
            );
        }
    }
}

pub static TextDocumentIdentifier_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls22TextDocumentIdentifierE",
        NestedJsonAccessor_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TextDocumentIdentifier {
    pub base: NestedJsonAccessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TextDocumentIdentifier_vtable {
    pub object: unsafe fn(*const TextDocumentIdentifier) -> *const JsonObject,
    pub object_2: unsafe fn(*mut TextDocumentIdentifier) -> *mut JsonObject,
}

pub static TextDocumentIdentifier_VTABLE: rt::Const<(rt::VTable<TextDocumentIdentifier_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: TextDocumentIdentifier_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: TextDocumentIdentifier_vtable {
            object: |p0| unsafe { NestedJsonAccessor::object_const(p0 as *const NestedJsonAccessor) },
            object_2: |p0| unsafe { NestedJsonAccessor::object(p0 as *mut NestedJsonAccessor) },
        },
    },));

impl TextDocumentIdentifier {
    #[inline]
    pub unsafe fn new(p1: *mut JsonObject) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.base.base.vptr = &raw const TextDocumentIdentifier_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn set_uri(this: *mut Self, str_: *const string) {
        {
            rt::temp!(t_1, JsonValue);
            rt::temp!(t_3, string);
            JsonValue::From_string_ref(t_1.p(), str_);
            let a_2 = t_1.live();
            JsonValue::op_assign(
                JsonObject::__Cr_op_index_string_ref_47bde(
                    NestedJsonAccessor::object(this as *mut NestedJsonAccessor),
                    {
                        string::ctor_0(t_3.p(), c"uri".as_ptr(), rt::zeroed!(allocator_i8));
                        t_3.live()
                    },
                ),
                a_2,
            )
        };
    }

    #[inline]
    pub unsafe fn uri(this: *const Self) -> *const string {
        JsonValue::ToString(JsonObject::__Cr_at_i8_array_ref_0_i8_array_ref_const_1162_7817b(
            NestedJsonAccessor::object_const(this as *const NestedJsonAccessor),
            c"uri".as_ptr() as *const [i8; 4],
        ))
    }
}

pub static TextDocumentPositionParams_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls26TextDocumentPositionParamsE",
        NestedJsonAccessor_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TextDocumentPositionParams {
    pub base: NestedJsonAccessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TextDocumentPositionParams_vtable {
    pub object: unsafe fn(*const TextDocumentPositionParams) -> *const JsonObject,
    pub object_2: unsafe fn(*mut TextDocumentPositionParams) -> *mut JsonObject,
}

pub static TextDocumentPositionParams_VTABLE: rt::Const<(rt::VTable<TextDocumentPositionParams_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: TextDocumentPositionParams_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: TextDocumentPositionParams_vtable {
            object: |p0| unsafe { NestedJsonAccessor::object_const(p0 as *const NestedJsonAccessor) },
            object_2: |p0| unsafe { NestedJsonAccessor::object(p0 as *mut NestedJsonAccessor) },
        },
    },));

impl TextDocumentPositionParams {
    #[inline]
    pub unsafe fn new(p1: *mut JsonObject) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.base.base.vptr = &raw const TextDocumentPositionParams_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn textDocument(ret: *mut TextDocumentIdentifier, this: *mut Self) {
        {
            rt::temp!(t_1, string);
            BaseJsonAccessor::GetObject_TextDocumentIdentifier(ret, &raw mut (*this).base.base, {
                string::ctor_0(t_1.p(), c"textDocument".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn position(ret: *mut JsonPosition, this: *mut Self) {
        {
            rt::temp!(t_1, string);
            BaseJsonAccessor::GetObject_JsonPosition(ret, &raw mut (*this).base.base, {
                string::ctor_0(t_1.p(), c"position".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
    }
}

pub static Diagnostic_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls10DiagnosticE",
        NestedJsonAccessor_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Diagnostic {
    pub base: NestedJsonAccessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Diagnostic_vtable {
    pub object: unsafe fn(*const Diagnostic) -> *const JsonObject,
    pub object_2: unsafe fn(*mut Diagnostic) -> *mut JsonObject,
}

pub static Diagnostic_VTABLE: rt::Const<(rt::VTable<Diagnostic_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: Diagnostic_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: Diagnostic_vtable {
        object: |p0| unsafe { NestedJsonAccessor::object_const(p0 as *const NestedJsonAccessor) },
        object_2: |p0| unsafe { NestedJsonAccessor::object(p0 as *mut NestedJsonAccessor) },
    },
},));

impl Diagnostic {
    #[inline]
    pub unsafe fn new(p1: *mut JsonObject) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.base.base.vptr = &raw const Diagnostic_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub type Diagnostic_DiagnosticSeverity = u32;
impl Diagnostic {
    pub const kError: Diagnostic_DiagnosticSeverity = 1;
    pub const kWarning: Diagnostic_DiagnosticSeverity = 2;
    pub const kInformation: Diagnostic_DiagnosticSeverity = 3;
    pub const kHint: Diagnostic_DiagnosticSeverity = 4;

    #[inline]
    pub unsafe fn range(ret: *mut Range, this: *mut Self) {
        {
            rt::temp!(t_1, string);
            BaseJsonAccessor::GetObject_Range(ret, &raw mut (*this).base.base, {
                string::ctor_0(t_1.p(), c"range".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn set_severity(this: *mut Self, n: i32) {
        {
            rt::temp!(t_1, JsonValue);
            rt::temp!(t_3, string);
            JsonValue::From(t_1.p(), n as f64);
            let a_2 = t_1.live();
            JsonValue::op_assign(
                JsonObject::__Cr_op_index_string_ref_b3dc1(
                    NestedJsonAccessor::object(this as *mut NestedJsonAccessor),
                    {
                        string::ctor_0(t_3.p(), c"severity".as_ptr(), rt::zeroed!(allocator_i8));
                        t_3.live()
                    },
                ),
                a_2,
            )
        };
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn severity(this: *const Self) -> i32 {
        rt::f64_to_i32(JsonValue::ToNumber(JsonObject::__Cr_at_i8_array_ref_0_i8_array_ref_const_1162_91e10(
            NestedJsonAccessor::object_const(this as *const NestedJsonAccessor),
            c"severity".as_ptr() as *const [i8; 9],
        )))
    }

    #[inline]
    pub unsafe fn set_source(this: *mut Self, str_: *const string) {
        {
            rt::temp!(t_1, JsonValue);
            rt::temp!(t_3, string);
            JsonValue::From_string_ref(t_1.p(), str_);
            let a_2 = t_1.live();
            JsonValue::op_assign(
                JsonObject::__Cr_op_index_string_ref_b3dc1(
                    NestedJsonAccessor::object(this as *mut NestedJsonAccessor),
                    {
                        string::ctor_0(t_3.p(), c"source".as_ptr(), rt::zeroed!(allocator_i8));
                        t_3.live()
                    },
                ),
                a_2,
            )
        };
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn message(this: *const Self) -> *const string {
        JsonValue::ToString(JsonObject::__Cr_at_i8_array_ref_0_i8_array_ref_const_1162_db492(
            NestedJsonAccessor::object_const(this as *const NestedJsonAccessor),
            c"message".as_ptr() as *const [i8; 8],
        ))
    }

    #[inline]
    pub unsafe fn set_message(this: *mut Self, str_: *const string) {
        {
            rt::temp!(t_1, JsonValue);
            rt::temp!(t_3, string);
            JsonValue::From_string_ref(t_1.p(), str_);
            let a_2 = t_1.live();
            JsonValue::op_assign(
                JsonObject::__Cr_op_index_string_ref_b3dc1(
                    NestedJsonAccessor::object(this as *mut NestedJsonAccessor),
                    {
                        string::ctor_0(t_3.p(), c"message".as_ptr(), rt::zeroed!(allocator_i8));
                        t_3.live()
                    },
                ),
                a_2,
            )
        };
    }
}

pub static PublishDiagnosticsParams_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls24PublishDiagnosticsParamsE",
        NestedJsonAccessor_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PublishDiagnosticsParams {
    pub base: NestedJsonAccessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PublishDiagnosticsParams_vtable {
    pub object: unsafe fn(*const PublishDiagnosticsParams) -> *const JsonObject,
    pub object_2: unsafe fn(*mut PublishDiagnosticsParams) -> *mut JsonObject,
}

pub static PublishDiagnosticsParams_VTABLE: rt::Const<(rt::VTable<PublishDiagnosticsParams_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: PublishDiagnosticsParams_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: PublishDiagnosticsParams_vtable {
            object: |p0| unsafe { NestedJsonAccessor::object_const(p0 as *const NestedJsonAccessor) },
            object_2: |p0| unsafe { NestedJsonAccessor::object(p0 as *mut NestedJsonAccessor) },
        },
    },));

impl PublishDiagnosticsParams {
    #[inline]
    pub unsafe fn new(p1: *mut JsonObject) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.base.base.vptr = &raw const PublishDiagnosticsParams_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn set_uri(this: *mut Self, str_: *const string) {
        {
            rt::temp!(t_1, JsonValue);
            rt::temp!(t_3, string);
            JsonValue::From_string_ref(t_1.p(), str_);
            let a_2 = t_1.live();
            JsonValue::op_assign(
                JsonObject::__Cr_op_index_string_ref_b3dc1(
                    NestedJsonAccessor::object(this as *mut NestedJsonAccessor),
                    {
                        string::ctor_0(t_3.p(), c"uri".as_ptr(), rt::zeroed!(allocator_i8));
                        t_3.live()
                    },
                ),
                a_2,
            )
        };
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn uri(this: *const Self) -> *const string {
        JsonValue::ToString(JsonObject::__Cr_at_i8_array_ref_0_i8_array_ref_const_1162_f6c0f(
            NestedJsonAccessor::object_const(this as *const NestedJsonAccessor),
            c"uri".as_ptr() as *const [i8; 4],
        ))
    }

    #[inline]
    pub unsafe fn add_diagnostics(ret: *mut Diagnostic, this: *mut Self) {
        let new_element: *mut JsonObject = {
            rt::temp!(t_1, string);
            BaseJsonAccessor::AddObjectElementToArrayProperty(&raw mut (*this).base.base, {
                string::ctor_0(t_1.p(), c"diagnostics".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            })
        };
        *ret = Diagnostic::new(new_element);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn diagnostics(ret: *mut Diagnostic, this: *mut Self, idx: usize) {
        rt::check!(idx < Self::diagnostics_size(this), V8_Fatal, c"idx < diagnostics_size()");
        *ret = {
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), c"diagnostics".as_ptr(), rt::zeroed!(allocator_i8));
            Diagnostic::new(JsonValue::ToObject(JsonArray::op_index(
                BaseJsonAccessor::GetArrayProperty(&raw mut (*this).base.base, t_1.live()),
                idx,
            )))
        };
    }

    #[inline]
    pub unsafe fn diagnostics_size(this: *mut Self) -> usize {
        rt::temp!(t_1, string);
        JsonArray::__Cr_size_const_03cf1(BaseJsonAccessor::GetArrayProperty(&raw mut (*this).base.base, {
            string::ctor_0(t_1.p(), c"diagnostics".as_ptr(), rt::zeroed!(allocator_i8));
            t_1.live()
        }))
    }
}

pub type SymbolKind = u32;
pub const kFile: SymbolKind = 1;
pub const kNamespace: SymbolKind = 3;
pub const kClass: SymbolKind = 5;
pub const kMethod: SymbolKind = 6;
pub const kProperty: SymbolKind = 7;
pub const kField: SymbolKind = 8;
pub const kConstructor: SymbolKind = 9;
pub const kFunction: SymbolKind = 12;
pub const kVariable: SymbolKind = 13;
pub const kConstant: SymbolKind = 14;
pub const kStruct: SymbolKind = 23;

pub static DocumentSymbolParams_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls20DocumentSymbolParamsE",
        NestedJsonAccessor_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DocumentSymbolParams {
    pub base: NestedJsonAccessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DocumentSymbolParams_vtable {
    pub object: unsafe fn(*const DocumentSymbolParams) -> *const JsonObject,
    pub object_2: unsafe fn(*mut DocumentSymbolParams) -> *mut JsonObject,
}

pub static DocumentSymbolParams_VTABLE: rt::Const<(rt::VTable<DocumentSymbolParams_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: DocumentSymbolParams_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: DocumentSymbolParams_vtable {
            object: |p0| unsafe { NestedJsonAccessor::object_const(p0 as *const NestedJsonAccessor) },
            object_2: |p0| unsafe { NestedJsonAccessor::object(p0 as *mut NestedJsonAccessor) },
        },
    },));

impl DocumentSymbolParams {
    #[inline]
    pub unsafe fn new(p1: *mut JsonObject) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.base.base.vptr = &raw const DocumentSymbolParams_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn textDocument(ret: *mut TextDocumentIdentifier, this: *mut Self) {
        {
            rt::temp!(t_1, string);
            BaseJsonAccessor::GetObject_TextDocumentIdentifier(ret, &raw mut (*this).base.base, {
                string::ctor_0(t_1.p(), c"textDocument".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
    }
}

pub static SymbolInformation_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls17SymbolInformationE",
        NestedJsonAccessor_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SymbolInformation {
    pub base: NestedJsonAccessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SymbolInformation_vtable {
    pub object: unsafe fn(*const SymbolInformation) -> *const JsonObject,
    pub object_2: unsafe fn(*mut SymbolInformation) -> *mut JsonObject,
}

pub static SymbolInformation_VTABLE: rt::Const<(rt::VTable<SymbolInformation_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: SymbolInformation_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: SymbolInformation_vtable {
            object: |p0| unsafe { NestedJsonAccessor::object_const(p0 as *const NestedJsonAccessor) },
            object_2: |p0| unsafe { NestedJsonAccessor::object(p0 as *mut NestedJsonAccessor) },
        },
    },));

impl SymbolInformation {
    #[inline]
    pub unsafe fn new(p1: *mut JsonObject) -> Self {
        let mut this = Self { base: NestedJsonAccessor::new(p1) };
        this.base.base.vptr = &raw const SymbolInformation_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn set_name(this: *mut Self, str_: *const string) {
        {
            rt::temp!(t_1, JsonValue);
            rt::temp!(t_3, string);
            JsonValue::From_string_ref(t_1.p(), str_);
            let a_2 = t_1.live();
            JsonValue::op_assign(
                JsonObject::__Cr_op_index_string_ref_b3dc1(
                    NestedJsonAccessor::object(this as *mut NestedJsonAccessor),
                    {
                        string::ctor_0(t_3.p(), c"name".as_ptr(), rt::zeroed!(allocator_i8));
                        t_3.live()
                    },
                ),
                a_2,
            )
        };
    }

    #[inline]
    pub unsafe fn set_kind(this: *mut Self, n: i32) {
        {
            rt::temp!(t_1, JsonValue);
            rt::temp!(t_3, string);
            JsonValue::From(t_1.p(), n as f64);
            let a_2 = t_1.live();
            JsonValue::op_assign(
                JsonObject::__Cr_op_index_string_ref_b3dc1(
                    NestedJsonAccessor::object(this as *mut NestedJsonAccessor),
                    {
                        string::ctor_0(t_3.p(), c"kind".as_ptr(), rt::zeroed!(allocator_i8));
                        t_3.live()
                    },
                ),
                a_2,
            )
        };
    }

    #[inline]
    pub unsafe fn location(ret: *mut Location, this: *mut Self) {
        {
            rt::temp!(t_1, string);
            BaseJsonAccessor::GetObject_Location(ret, &raw mut (*this).base.base, {
                string::ctor_0(t_1.p(), c"location".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
    }
}

pub static Request_bool_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque2ls7RequestIbEE", Message_TYPE_INFO.p() as *const rt::TypeInfo),
);

pub static DidChangeWatchedFilesNotification_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls7RequestINS2_27DidChangeWatchedFilesParamsEEE",
        Message_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

pub static DocumentSymbolRequest_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls7RequestINS2_20DocumentSymbolParamsEEE",
        Message_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

pub static TorqueFileListNotification_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls7RequestINS2_14FileListParamsEEE",
        Message_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

pub static InitializeRequest_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls7RequestINS2_16InitializeParamsEEE",
        Message_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

pub static PublishDiagnosticsNotification_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls7RequestINS2_24PublishDiagnosticsParamsEEE",
        Message_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

pub static RegistrationRequest_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls7RequestINS2_18RegistrationParamsEEE",
        Message_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

pub static GotoDefinitionRequest_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls7RequestINS2_26TextDocumentPositionParamsEEE",
        Message_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Request_bool {
    pub base: Message,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Request_bool_vtable {
    pub object: unsafe fn(*const Request_bool) -> *const JsonObject,
    pub object_2: unsafe fn(*mut Request_bool) -> *mut JsonObject,
}

impl rt::Destroy for Request_bool {
    #[inline(always)]
    unsafe fn destroy(this: *mut Request_bool) { Request_bool::dtor(this) }
}

pub static Request_bool_VTABLE: rt::Const<(rt::VTable<Request_bool_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: Request_bool_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: Request_bool_vtable {
        object: |p0| unsafe { Message::object_const(p0 as *const Message) },
        object_2: |p0| unsafe { Message::object(p0 as *mut Message) },
    },
},));

impl Request_bool {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Message::dtor(this as *mut Message); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DidChangeWatchedFilesNotification {
    pub base: Message,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DidChangeWatchedFilesNotification_vtable {
    pub object: unsafe fn(*const DidChangeWatchedFilesNotification) -> *const JsonObject,
    pub object_2: unsafe fn(*mut DidChangeWatchedFilesNotification) -> *mut JsonObject,
}

impl rt::Destroy for DidChangeWatchedFilesNotification {
    #[inline(always)]
    unsafe fn destroy(this: *mut DidChangeWatchedFilesNotification) { DidChangeWatchedFilesNotification::dtor(this) }
}

pub static DidChangeWatchedFilesNotification_VTABLE: rt::Const<
    (rt::VTable<DidChangeWatchedFilesNotification_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: DidChangeWatchedFilesNotification_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: DidChangeWatchedFilesNotification_vtable {
        object: |p0| unsafe { Message::object_const(p0 as *const Message) },
        object_2: |p0| unsafe { Message::object(p0 as *mut Message) },
    },
},));

impl DidChangeWatchedFilesNotification {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Message::dtor(this as *mut Message); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DocumentSymbolRequest {
    pub base: Message,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DocumentSymbolRequest_vtable {
    pub object: unsafe fn(*const DocumentSymbolRequest) -> *const JsonObject,
    pub object_2: unsafe fn(*mut DocumentSymbolRequest) -> *mut JsonObject,
}

impl rt::Destroy for DocumentSymbolRequest {
    #[inline(always)]
    unsafe fn destroy(this: *mut DocumentSymbolRequest) { DocumentSymbolRequest::dtor(this) }
}

pub static DocumentSymbolRequest_VTABLE: rt::Const<(rt::VTable<DocumentSymbolRequest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: DocumentSymbolRequest_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: DocumentSymbolRequest_vtable {
            object: |p0| unsafe { Message::object_const(p0 as *const Message) },
            object_2: |p0| unsafe { Message::object(p0 as *mut Message) },
        },
    },));

impl DocumentSymbolRequest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Message::dtor(this as *mut Message); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueFileListNotification {
    pub base: Message,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueFileListNotification_vtable {
    pub object: unsafe fn(*const TorqueFileListNotification) -> *const JsonObject,
    pub object_2: unsafe fn(*mut TorqueFileListNotification) -> *mut JsonObject,
}

impl rt::Destroy for TorqueFileListNotification {
    #[inline(always)]
    unsafe fn destroy(this: *mut TorqueFileListNotification) { TorqueFileListNotification::dtor(this) }
}

pub static TorqueFileListNotification_VTABLE: rt::Const<(rt::VTable<TorqueFileListNotification_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: TorqueFileListNotification_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: TorqueFileListNotification_vtable {
            object: |p0| unsafe { Message::object_const(p0 as *const Message) },
            object_2: |p0| unsafe { Message::object(p0 as *mut Message) },
        },
    },));

impl TorqueFileListNotification {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Message::dtor(this as *mut Message); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitializeRequest {
    pub base: Message,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitializeRequest_vtable {
    pub object: unsafe fn(*const InitializeRequest) -> *const JsonObject,
    pub object_2: unsafe fn(*mut InitializeRequest) -> *mut JsonObject,
}

impl rt::Destroy for InitializeRequest {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitializeRequest) { InitializeRequest::dtor(this) }
}

pub static InitializeRequest_VTABLE: rt::Const<(rt::VTable<InitializeRequest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: InitializeRequest_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: InitializeRequest_vtable {
            object: |p0| unsafe { Message::object_const(p0 as *const Message) },
            object_2: |p0| unsafe { Message::object(p0 as *mut Message) },
        },
    },));

impl InitializeRequest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Message::dtor(this as *mut Message); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PublishDiagnosticsNotification {
    pub base: Message,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PublishDiagnosticsNotification_vtable {
    pub object: unsafe fn(*const PublishDiagnosticsNotification) -> *const JsonObject,
    pub object_2: unsafe fn(*mut PublishDiagnosticsNotification) -> *mut JsonObject,
}

impl rt::Destroy for PublishDiagnosticsNotification {
    #[inline(always)]
    unsafe fn destroy(this: *mut PublishDiagnosticsNotification) { PublishDiagnosticsNotification::dtor(this) }
}

pub static PublishDiagnosticsNotification_VTABLE: rt::Const<(rt::VTable<PublishDiagnosticsNotification_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: PublishDiagnosticsNotification_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: PublishDiagnosticsNotification_vtable {
            object: |p0| unsafe { Message::object_const(p0 as *const Message) },
            object_2: |p0| unsafe { Message::object(p0 as *mut Message) },
        },
    },));

impl PublishDiagnosticsNotification {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Message::dtor(this as *mut Message); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationRequest {
    pub base: Message,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationRequest_vtable {
    pub object: unsafe fn(*const RegistrationRequest) -> *const JsonObject,
    pub object_2: unsafe fn(*mut RegistrationRequest) -> *mut JsonObject,
}

impl rt::Destroy for RegistrationRequest {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationRequest) { RegistrationRequest::dtor(this) }
}

pub static RegistrationRequest_VTABLE: rt::Const<(rt::VTable<RegistrationRequest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: RegistrationRequest_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: RegistrationRequest_vtable {
            object: |p0| unsafe { Message::object_const(p0 as *const Message) },
            object_2: |p0| unsafe { Message::object(p0 as *mut Message) },
        },
    },));

impl RegistrationRequest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Message::dtor(this as *mut Message); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GotoDefinitionRequest {
    pub base: Message,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GotoDefinitionRequest_vtable {
    pub object: unsafe fn(*const GotoDefinitionRequest) -> *const JsonObject,
    pub object_2: unsafe fn(*mut GotoDefinitionRequest) -> *mut JsonObject,
}

impl rt::Destroy for GotoDefinitionRequest {
    #[inline(always)]
    unsafe fn destroy(this: *mut GotoDefinitionRequest) { GotoDefinitionRequest::dtor(this) }
}

pub static GotoDefinitionRequest_VTABLE: rt::Const<(rt::VTable<GotoDefinitionRequest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: GotoDefinitionRequest_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: GotoDefinitionRequest_vtable {
            object: |p0| unsafe { Message::object_const(p0 as *const Message) },
            object_2: |p0| unsafe { Message::object(p0 as *mut Message) },
        },
    },));

impl GotoDefinitionRequest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Message::dtor(this as *mut Message); }
}

impl Request_bool {
    #[inline]
    pub unsafe fn ctor_JsonValue(this: *mut Self, value: *mut JsonValue) {
        {
            rt::temp!(t_1, JsonValue);
            Message::ctor_JsonValue(this as *mut Message, {
                JsonValue::ctor_JsonValue_ref(t_1.p(), value);
                t_1.live()
            });
        }
        (*this).base.base.vptr = &raw const Request_bool_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl DidChangeWatchedFilesNotification {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, value: *mut JsonValue) {
        {
            rt::temp!(t_1, JsonValue);
            Message::ctor_JsonValue(this as *mut Message, {
                JsonValue::ctor_JsonValue_ref(t_1.p(), value);
                t_1.live()
            });
        }
        (*this).base.base.vptr = &raw const DidChangeWatchedFilesNotification_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl DocumentSymbolRequest {
    #[inline]
    pub unsafe fn ctor_JsonValue(this: *mut Self, value: *mut JsonValue) {
        {
            rt::temp!(t_1, JsonValue);
            Message::ctor_JsonValue(this as *mut Message, {
                JsonValue::ctor_JsonValue_ref(t_1.p(), value);
                t_1.live()
            });
        }
        (*this).base.base.vptr = &raw const DocumentSymbolRequest_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl TorqueFileListNotification {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, value: *mut JsonValue) {
        {
            rt::temp!(t_1, JsonValue);
            Message::ctor_JsonValue(this as *mut Message, {
                JsonValue::ctor_JsonValue_ref(t_1.p(), value);
                t_1.live()
            });
        }
        (*this).base.base.vptr = &raw const TorqueFileListNotification_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl InitializeRequest {
    #[inline]
    pub unsafe fn ctor_JsonValue(this: *mut Self, value: *mut JsonValue) {
        {
            rt::temp!(t_1, JsonValue);
            Message::ctor_JsonValue(this as *mut Message, {
                JsonValue::ctor_JsonValue_ref(t_1.p(), value);
                t_1.live()
            });
        }
        (*this).base.base.vptr = &raw const InitializeRequest_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl GotoDefinitionRequest {
    #[inline]
    pub unsafe fn ctor_JsonValue(this: *mut Self, value: *mut JsonValue) {
        {
            rt::temp!(t_1, JsonValue);
            Message::ctor_JsonValue(this as *mut Message, {
                JsonValue::ctor_JsonValue_ref(t_1.p(), value);
                t_1.live()
            });
        }
        (*this).base.base.vptr = &raw const GotoDefinitionRequest_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl PublishDiagnosticsNotification {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Message::ctor(this as *mut Message);
        (*this).base.base.vptr = &raw const PublishDiagnosticsNotification_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl RegistrationRequest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Message::ctor(this as *mut Message);
        (*this).base.base.vptr = &raw const RegistrationRequest_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl Request_bool {
    #[inline]
    pub unsafe fn id(this: *const Self) -> i32 {
        rt::f64_to_i32(JsonValue::ToNumber(JsonObject::__Cr_at_i8_array_ref_0_i8_array_ref_const_1162_731ee(
            Message::object_const(this as *const Message),
            c"id".as_ptr() as *const [i8; 3],
        )))
    }
}

impl DocumentSymbolRequest {
    #[inline]
    pub unsafe fn id(this: *const Self) -> i32 {
        rt::f64_to_i32(JsonValue::ToNumber(JsonObject::__Cr_at_i8_array_ref_0_i8_array_ref_const_1162_731ee(
            Message::object_const(this as *const Message),
            c"id".as_ptr() as *const [i8; 3],
        )))
    }
}

impl InitializeRequest {
    #[inline]
    pub unsafe fn id(this: *const Self) -> i32 {
        rt::f64_to_i32(JsonValue::ToNumber(JsonObject::__Cr_at_i8_array_ref_0_i8_array_ref_const_1162_731ee(
            Message::object_const(this as *const Message),
            c"id".as_ptr() as *const [i8; 3],
        )))
    }
}

impl RegistrationRequest {
    #[inline]
    pub unsafe fn set_id(this: *mut Self, n: i32) {
        {
            rt::temp!(t_1, JsonValue);
            rt::temp!(t_3, string);
            JsonValue::From(t_1.p(), n as f64);
            let a_2 = t_1.live();
            JsonValue::op_assign(
                JsonObject::__Cr_op_index_string_ref_b3dc1(Message::object(this as *mut Message), {
                    string::ctor_0(t_3.p(), c"id".as_ptr(), rt::zeroed!(allocator_i8));
                    t_3.live()
                }),
                a_2,
            )
        };
    }
}

impl GotoDefinitionRequest {
    #[inline]
    pub unsafe fn id(this: *const Self) -> i32 {
        rt::f64_to_i32(JsonValue::ToNumber(JsonObject::__Cr_at_i8_array_ref_0_i8_array_ref_const_1162_731ee(
            Message::object_const(this as *const Message),
            c"id".as_ptr() as *const [i8; 3],
        )))
    }
}

impl Request_bool {
    #[inline]
    pub unsafe fn has_method(this: *const Self) -> bool {
        op_ne___map_const_iterator_6acf_ref(
            JsonObject::find_i8_array_less_string_0(
                Message::object_const(this as *const Message),
                c"method".as_ptr() as *const [i8; 7],
            ),
            JsonObject::end(Message::object_const(this as *const Message)),
        )
    }

    #[inline]
    pub unsafe fn method(this: *const Self) -> *const string {
        JsonValue::ToString(JsonObject::__Cr_at_i8_array_ref_0_i8_array_ref_const_1162_b35cd(
            Message::object_const(this as *const Message),
            c"method".as_ptr() as *const [i8; 7],
        ))
    }
}

impl PublishDiagnosticsNotification {
    #[inline]
    pub unsafe fn set_method(this: *mut Self, str_: *const string) {
        {
            rt::temp!(t_1, JsonValue);
            rt::temp!(t_3, string);
            JsonValue::From_string_ref(t_1.p(), str_);
            let a_2 = t_1.live();
            JsonValue::op_assign(
                JsonObject::__Cr_op_index_string_ref_b3dc1(Message::object(this as *mut Message), {
                    string::ctor_0(t_3.p(), c"method".as_ptr(), rt::zeroed!(allocator_i8));
                    t_3.live()
                }),
                a_2,
            )
        };
    }
}

impl RegistrationRequest {
    #[inline]
    pub unsafe fn set_method(this: *mut Self, str_: *const string) {
        {
            rt::temp!(t_1, JsonValue);
            rt::temp!(t_3, string);
            JsonValue::From_string_ref(t_1.p(), str_);
            let a_2 = t_1.live();
            JsonValue::op_assign(
                JsonObject::__Cr_op_index_string_ref_b3dc1(Message::object(this as *mut Message), {
                    string::ctor_0(t_3.p(), c"method".as_ptr(), rt::zeroed!(allocator_i8));
                    t_3.live()
                }),
                a_2,
            )
        };
    }
}

impl DocumentSymbolRequest {
    #[inline]
    pub unsafe fn params(ret: *mut DocumentSymbolParams, this: *mut Self) {
        {
            rt::temp!(t_1, string);
            BaseJsonAccessor::GetObject_DocumentSymbolParams(ret, this as *mut BaseJsonAccessor, {
                string::ctor_0(t_1.p(), c"params".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
    }
}

impl TorqueFileListNotification {
    #[inline]
    pub unsafe fn params(ret: *mut FileListParams, this: *mut Self) {
        {
            rt::temp!(t_1, string);
            BaseJsonAccessor::GetObject_FileListParams(ret, this as *mut BaseJsonAccessor, {
                string::ctor_0(t_1.p(), c"params".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
    }
}

impl PublishDiagnosticsNotification {
    #[inline]
    pub unsafe fn params(ret: *mut PublishDiagnosticsParams, this: *mut Self) {
        {
            rt::temp!(t_1, string);
            BaseJsonAccessor::GetObject_PublishDiagnosticsParams(ret, this as *mut BaseJsonAccessor, {
                string::ctor_0(t_1.p(), c"params".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
    }
}

impl RegistrationRequest {
    #[inline]
    pub unsafe fn params(ret: *mut RegistrationParams, this: *mut Self) {
        {
            rt::temp!(t_1, string);
            BaseJsonAccessor::GetObject_RegistrationParams(ret, this as *mut BaseJsonAccessor, {
                string::ctor_0(t_1.p(), c"params".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
    }
}

impl GotoDefinitionRequest {
    #[inline]
    pub unsafe fn params(ret: *mut TextDocumentPositionParams, this: *mut Self) {
        {
            rt::temp!(t_1, string);
            BaseJsonAccessor::GetObject_TextDocumentPositionParams(ret, this as *mut BaseJsonAccessor, {
                string::ctor_0(t_1.p(), c"params".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
    }
}

pub static InitializeResponse_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls8ResponseINS2_16InitializeResultEEE",
        Message_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

pub static GotoDefinitionResponse_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls8ResponseINS2_8LocationEEE",
        Message_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitializeResponse {
    pub base: Message,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitializeResponse_vtable {
    pub object: unsafe fn(*const InitializeResponse) -> *const JsonObject,
    pub object_2: unsafe fn(*mut InitializeResponse) -> *mut JsonObject,
}

impl rt::Destroy for InitializeResponse {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitializeResponse) { InitializeResponse::dtor(this) }
}

pub static InitializeResponse_VTABLE: rt::Const<(rt::VTable<InitializeResponse_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: InitializeResponse_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: InitializeResponse_vtable {
            object: |p0| unsafe { Message::object_const(p0 as *const Message) },
            object_2: |p0| unsafe { Message::object(p0 as *mut Message) },
        },
    },));

impl InitializeResponse {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Message::dtor(this as *mut Message); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GotoDefinitionResponse {
    pub base: Message,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GotoDefinitionResponse_vtable {
    pub object: unsafe fn(*const GotoDefinitionResponse) -> *const JsonObject,
    pub object_2: unsafe fn(*mut GotoDefinitionResponse) -> *mut JsonObject,
}

impl rt::Destroy for GotoDefinitionResponse {
    #[inline(always)]
    unsafe fn destroy(this: *mut GotoDefinitionResponse) { GotoDefinitionResponse::dtor(this) }
}

pub static GotoDefinitionResponse_VTABLE: rt::Const<(rt::VTable<GotoDefinitionResponse_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: GotoDefinitionResponse_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: GotoDefinitionResponse_vtable {
            object: |p0| unsafe { Message::object_const(p0 as *const Message) },
            object_2: |p0| unsafe { Message::object(p0 as *mut Message) },
        },
    },));

impl GotoDefinitionResponse {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Message::dtor(this as *mut Message); }
}

impl InitializeResponse {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Message::ctor(this as *mut Message);
        (*this).base.base.vptr = &raw const InitializeResponse_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl GotoDefinitionResponse {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Message::ctor(this as *mut Message);
        (*this).base.base.vptr = &raw const GotoDefinitionResponse_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl InitializeResponse {
    #[inline]
    pub unsafe fn set_id(this: *mut Self, n: i32) {
        {
            rt::temp!(t_1, JsonValue);
            rt::temp!(t_3, string);
            JsonValue::From(t_1.p(), n as f64);
            let a_2 = t_1.live();
            JsonValue::op_assign(
                JsonObject::__Cr_op_index_string_ref_b3dc1(Message::object(this as *mut Message), {
                    string::ctor_0(t_3.p(), c"id".as_ptr(), rt::zeroed!(allocator_i8));
                    t_3.live()
                }),
                a_2,
            )
        };
    }
}

impl GotoDefinitionResponse {
    #[inline]
    pub unsafe fn set_id(this: *mut Self, n: i32) {
        {
            rt::temp!(t_1, JsonValue);
            rt::temp!(t_3, string);
            JsonValue::From(t_1.p(), n as f64);
            let a_2 = t_1.live();
            JsonValue::op_assign(
                JsonObject::__Cr_op_index_string_ref_b3dc1(Message::object(this as *mut Message), {
                    string::ctor_0(t_3.p(), c"id".as_ptr(), rt::zeroed!(allocator_i8));
                    t_3.live()
                }),
                a_2,
            )
        };
    }
}

impl InitializeResponse {
    #[inline]
    pub unsafe fn result(ret: *mut InitializeResult, this: *mut Self) {
        {
            rt::temp!(t_1, string);
            BaseJsonAccessor::GetObject_InitializeResult(ret, this as *mut BaseJsonAccessor, {
                string::ctor_0(t_1.p(), c"result".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
    }
}

impl GotoDefinitionResponse {
    #[inline]
    pub unsafe fn result(ret: *mut Location, this: *mut Self) {
        {
            rt::temp!(t_1, string);
            BaseJsonAccessor::GetObject_Location(ret, this as *mut BaseJsonAccessor, {
                string::ctor_0(t_1.p(), c"result".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
    }
}

pub static DocumentSymbolResponse_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque2ls19ResponseArrayResultINS2_17SymbolInformationEEE",
        Message_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

// Same as "Response" but the result is T[] instead of T.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DocumentSymbolResponse {
    pub base: Message,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DocumentSymbolResponse_vtable {
    pub object: unsafe fn(*const DocumentSymbolResponse) -> *const JsonObject,
    pub object_2: unsafe fn(*mut DocumentSymbolResponse) -> *mut JsonObject,
}

impl rt::Destroy for DocumentSymbolResponse {
    #[inline(always)]
    unsafe fn destroy(this: *mut DocumentSymbolResponse) { DocumentSymbolResponse::dtor(this) }
}

pub static DocumentSymbolResponse_VTABLE: rt::Const<(rt::VTable<DocumentSymbolResponse_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: DocumentSymbolResponse_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: DocumentSymbolResponse_vtable {
            object: |p0| unsafe { Message::object_const(p0 as *const Message) },
            object_2: |p0| unsafe { Message::object(p0 as *mut Message) },
        },
    },));

impl DocumentSymbolResponse {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Message::dtor(this as *mut Message); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Message::ctor(this as *mut Message);
        (*this).base.base.vptr = &raw const DocumentSymbolResponse_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn set_id(this: *mut Self, n: i32) {
        {
            rt::temp!(t_1, JsonValue);
            rt::temp!(t_3, string);
            JsonValue::From(t_1.p(), n as f64);
            let a_2 = t_1.live();
            JsonValue::op_assign(
                JsonObject::__Cr_op_index_string_ref_b3dc1(Message::object(this as *mut Message), {
                    string::ctor_0(t_3.p(), c"id".as_ptr(), rt::zeroed!(allocator_i8));
                    t_3.live()
                }),
                a_2,
            )
        };
    }

    #[inline]
    pub unsafe fn add_result(ret: *mut SymbolInformation, this: *mut Self) {
        let new_element: *mut JsonObject = {
            rt::temp!(t_1, string);
            BaseJsonAccessor::AddObjectElementToArrayProperty(this as *mut BaseJsonAccessor, {
                string::ctor_0(t_1.p(), c"result".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            })
        };
        *ret = SymbolInformation::new(new_element);
    }

    #[inline]
    pub unsafe fn result_size(this: *mut Self) -> usize {
        rt::temp!(t_1, string);
        JsonArray::__Cr_size_const_03cf1(BaseJsonAccessor::GetArrayProperty(this as *mut BaseJsonAccessor, {
            string::ctor_0(t_1.p(), c"result".as_ptr(), rt::zeroed!(allocator_i8));
            t_1.live()
        }))
    }
}
