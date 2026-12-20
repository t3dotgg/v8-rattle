// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/casting.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::d8::copies::src::handles::handles::{
    DirectHandle_CppGCManaged_AsyncHooksWrap, DirectHandle_CppGCManaged_ModuleEmbedderData,
    DirectHandle_CppGCManaged_Worker, UncheckedCast_10a8, UncheckedCast_5821, UncheckedCast_68e5,
    UncheckedCast_CppGCManaged_Worker_Object_DirectHandle_Object, UncheckedCast_JSBoundFunction_aad4,
    UncheckedCast_JSFunction_0c15, UncheckedCast_JSGlobalProxy_JSReceiver, UncheckedCast_ef37,
};
use crate::src::d8::copies::src::objects::tagged::{
    Tagged_CppGCManaged_AsyncHooksWrap, Tagged_CppGCManaged_ModuleEmbedderData, Tagged_CppGCManaged_Worker,
};
use crate::src::handles::handles::{
    DirectHandle_JSGlobalProxy, DirectHandle_JSReceiver, DirectHandle_Object, Handle_JSBoundFunction,
    Handle_JSFunction, Handle_JSWrappedFunction, Handle_Object, Handle_bce9,
};
use crate::src::objects::tagged::{Tagged_9a5c, Tagged_CppGCManagedBase, Tagged_JSCallable};

// `UncheckedCast<T>(value)` casts `value` to a tagged object of type `T`,
// without checking the type of value.
#[inline]
pub unsafe fn UncheckedCast_9987(value: Tagged_CppGCManagedBase) -> Tagged_CppGCManaged_ModuleEmbedderData {
    Tagged_CppGCManaged_ModuleEmbedderData::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_4da5(value: Tagged_CppGCManagedBase) -> Tagged_CppGCManaged_AsyncHooksWrap {
    Tagged_CppGCManaged_AsyncHooksWrap::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_a460(value: Tagged_CppGCManagedBase) -> Tagged_CppGCManaged_Worker {
    Tagged_CppGCManaged_Worker::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_4b41(value: Tagged_JSCallable) -> Tagged_9a5c { Tagged_9a5c::new(value.base.base.ptr()) }

// `Cast<T>(value)` casts `value` to a tagged object of type `T`, with a debug
// check that `value` is a tagged object of type `T`. Null-valued holders are
// allowed. Down-casts to trusted objects are not allowed to prevent mistakes.
#[inline]
pub unsafe fn Cast_464d(value: Tagged_CppGCManagedBase, loc: SourceLocation) -> Tagged_CppGCManaged_ModuleEmbedderData {
    UncheckedCast_9987(value)
}

#[inline]
pub unsafe fn Cast_14d4(
    value: DirectHandle_Object,
    loc: SourceLocation,
) -> DirectHandle_CppGCManaged_ModuleEmbedderData {
    UncheckedCast_10a8(value)
}

#[inline]
pub unsafe fn Cast_2499(value: Tagged_CppGCManagedBase, loc: SourceLocation) -> Tagged_CppGCManaged_AsyncHooksWrap {
    UncheckedCast_4da5(value)
}

#[inline]
pub unsafe fn Cast_ee3b(value: DirectHandle_Object, loc: SourceLocation) -> DirectHandle_CppGCManaged_AsyncHooksWrap {
    UncheckedCast_ef37(value)
}

#[inline]
pub unsafe fn Cast_de51(value: Tagged_CppGCManagedBase, loc: SourceLocation) -> Tagged_CppGCManaged_Worker {
    UncheckedCast_a460(value)
}

#[inline]
pub unsafe fn Cast_28e4(value: DirectHandle_Object, loc: SourceLocation) -> DirectHandle_CppGCManaged_Worker {
    UncheckedCast_CppGCManaged_Worker_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_JSBoundFunction_dbd9(value: Handle_bce9, loc: SourceLocation) -> Handle_JSBoundFunction {
    UncheckedCast_JSBoundFunction_aad4(value)
}

#[inline]
pub unsafe fn Cast_JSFunction_da6d(value: Handle_bce9, loc: SourceLocation) -> Handle_JSFunction {
    UncheckedCast_JSFunction_0c15(value)
}

#[inline]
pub unsafe fn Cast_7a25(value: Handle_Object, loc: SourceLocation) -> Handle_bce9 { UncheckedCast_5821(value) }

#[inline]
pub unsafe fn Cast_aea0(value: Tagged_JSCallable, loc: SourceLocation) -> Tagged_9a5c { UncheckedCast_4b41(value) }

#[inline]
pub unsafe fn Cast_JSGlobalProxy_2804(
    value: DirectHandle_JSReceiver,
    loc: SourceLocation,
) -> DirectHandle_JSGlobalProxy {
    UncheckedCast_JSGlobalProxy_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_c63e(value: Handle_bce9, loc: SourceLocation) -> Handle_JSWrappedFunction {
    UncheckedCast_68e5(value)
}
