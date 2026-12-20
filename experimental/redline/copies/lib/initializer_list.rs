// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/initializer_list

use crate::experimental::redline::commands::selftest_selection::FakeComponent;
use crate::experimental::redline::copies::lib::__utility::pair::{pair_string_view_i32, pair_u32_f64};
use crate::experimental::redline::core_::builder::{JsType, KnownKey};
use crate::experimental::redline::core_::component::Component;
use crate::experimental::redline::core_::environment::{
    ArgSpec, BuiltinFunction, BuiltinGlobal, BuiltinType, NativeFunction, OptionKey,
};
use crate::experimental::redline::core_::selection::ParamSpec;
use crate::experimental::redline::engine::amplifier::{AmplifyStrategyInfo, Rule};
use crate::experimental::redline::engine::d8_flags::D8FlagProfile;
use crate::experimental::redline::fast::ast::{Expression, LogicalOp, Node, Statement, SwitchCase, UnaryOp};
use crate::experimental::redline::generators::api_generators::{ApiGenerator, Param};
use crate::experimental::redline::generators::shapes_generators::{ImitationKind, ShapesGenerator};
use crate::lib::initializer_list::{initializer_list_const_i8_ptr, initializer_list_string_view};
use crate::lib::string::string;
use crate::src::copies::lib::__utility::pair::{pair_string_view_string_view, pair_u32_u32, pair_u32_u8};
use crate::src::copies::lib::initializer_list::initializer_list_pair_string_view_string_view;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_const_Component_ptr {
    pub __begin_: *const *const Component,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_const_string_ptr {
    pub __begin_: *const *const string,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_FakeComponent_ptr {
    pub __begin_: *const *mut FakeComponent,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_ImitationKind {
    pub __begin_: *const ImitationKind,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_Param {
    pub __begin_: *const Param,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_Rule {
    pub __begin_: *const Rule,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_AmplifyStrategyInfo {
    pub __begin_: *const AmplifyStrategyInfo,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_ApiGenerator {
    pub __begin_: *const ApiGenerator,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_ArgSpec {
    pub __begin_: *const ArgSpec,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_BuiltinFunction {
    pub __begin_: *const BuiltinFunction,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_BuiltinGlobal {
    pub __begin_: *const BuiltinGlobal,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_BuiltinType {
    pub __begin_: *const BuiltinType,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_D8FlagProfile {
    pub __begin_: *const D8FlagProfile,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_JsType {
    pub __begin_: *const JsType,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_KnownKey {
    pub __begin_: *const KnownKey,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_NativeFunction {
    pub __begin_: *const NativeFunction,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_OptionKey {
    pub __begin_: *const OptionKey,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_ParamSpec {
    pub __begin_: *const ParamSpec,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_ShapesGenerator {
    pub __begin_: *const ShapesGenerator,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_Expression_ptr {
    pub __begin_: *const *mut Expression,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_LogicalOp {
    pub __begin_: *const LogicalOp,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_Node_ptr {
    pub __begin_: *const *mut Node,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_Statement_ptr {
    pub __begin_: *const *mut Statement,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_SwitchCase_ptr {
    pub __begin_: *const *mut SwitchCase,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_UnaryOp {
    pub __begin_: *const UnaryOp,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_pair_string_view_i32 {
    pub __begin_: *const pair_string_view_i32,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_pair_u32_f64 {
    pub __begin_: *const pair_u32_f64,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_pair_u32_u8 {
    pub __begin_: *const pair_u32_u8,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_pair_u32_u32 {
    pub __begin_: *const pair_u32_u32,
    pub __size_: usize,
}

impl initializer_list_const_i8_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null::<*const i8>(), __size_: 0 } }
}

impl initializer_list_const_Component_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_FakeComponent_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_ImitationKind {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_Param {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_Rule {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_AmplifyStrategyInfo {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_ApiGenerator {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_ArgSpec {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_BuiltinFunction {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_JsType {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_KnownKey {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_OptionKey {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_ParamSpec {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_ShapesGenerator {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_Expression_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_LogicalOp {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_Node_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_Statement_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_SwitchCase_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_UnaryOp {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_pair_u32_f64 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_pair_u32_u32 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_string_view {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_const_Component_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *const *const Component { self.__begin_ }
}

impl initializer_list_const_string_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *const *const string { self.__begin_ }
}

impl initializer_list_FakeComponent_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *const *mut FakeComponent { self.__begin_ }
}

impl initializer_list_ImitationKind {
    #[inline]
    pub unsafe fn begin(self) -> *const ImitationKind { self.__begin_ }
}

impl initializer_list_Param {
    #[inline]
    pub unsafe fn begin(self) -> *const Param { self.__begin_ }
}

impl initializer_list_Rule {
    #[inline]
    pub unsafe fn begin(self) -> *const Rule { self.__begin_ }
}

impl initializer_list_AmplifyStrategyInfo {
    #[inline]
    pub unsafe fn begin(self) -> *const AmplifyStrategyInfo { self.__begin_ }
}

impl initializer_list_ApiGenerator {
    #[inline]
    pub unsafe fn begin(self) -> *const ApiGenerator { self.__begin_ }
}

impl initializer_list_ArgSpec {
    #[inline]
    pub unsafe fn begin(self) -> *const ArgSpec { self.__begin_ }
}

impl initializer_list_BuiltinFunction {
    #[inline]
    pub unsafe fn begin(self) -> *const BuiltinFunction { self.__begin_ }
}

impl initializer_list_BuiltinGlobal {
    #[inline]
    pub unsafe fn begin(self) -> *const BuiltinGlobal { self.__begin_ }
}

impl initializer_list_BuiltinType {
    #[inline]
    pub unsafe fn begin(self) -> *const BuiltinType { self.__begin_ }
}

impl initializer_list_D8FlagProfile {
    #[inline]
    pub unsafe fn begin(self) -> *const D8FlagProfile { self.__begin_ }
}

impl initializer_list_JsType {
    #[inline]
    pub unsafe fn begin(self) -> *const JsType { self.__begin_ }
}

impl initializer_list_KnownKey {
    #[inline]
    pub unsafe fn begin(self) -> *const KnownKey { self.__begin_ }
}

impl initializer_list_NativeFunction {
    #[inline]
    pub unsafe fn begin(self) -> *const NativeFunction { self.__begin_ }
}

impl initializer_list_OptionKey {
    #[inline]
    pub unsafe fn begin(self) -> *const OptionKey { self.__begin_ }
}

impl initializer_list_ParamSpec {
    #[inline]
    pub unsafe fn begin(self) -> *const ParamSpec { self.__begin_ }
}

impl initializer_list_ShapesGenerator {
    #[inline]
    pub unsafe fn begin(self) -> *const ShapesGenerator { self.__begin_ }
}

impl initializer_list_Expression_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *const *mut Expression { self.__begin_ }
}

impl initializer_list_LogicalOp {
    #[inline]
    pub unsafe fn begin(self) -> *const LogicalOp { self.__begin_ }
}

impl initializer_list_Node_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *const *mut Node { self.__begin_ }
}

impl initializer_list_Statement_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *const *mut Statement { self.__begin_ }
}

impl initializer_list_SwitchCase_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *const *mut SwitchCase { self.__begin_ }
}

impl initializer_list_UnaryOp {
    #[inline]
    pub unsafe fn begin(self) -> *const UnaryOp { self.__begin_ }
}

impl initializer_list_pair_string_view_i32 {
    #[inline]
    pub unsafe fn begin(self) -> *const pair_string_view_i32 { self.__begin_ }
}

impl initializer_list_pair_string_view_string_view {
    #[inline]
    pub unsafe fn begin(self) -> *const pair_string_view_string_view { self.__begin_ }
}

impl initializer_list_pair_u32_f64 {
    #[inline]
    pub unsafe fn begin(self) -> *const pair_u32_f64 { self.__begin_ }
}

impl initializer_list_pair_u32_u8 {
    #[inline]
    pub unsafe fn begin(self) -> *const pair_u32_u8 { self.__begin_ }
}

impl initializer_list_pair_u32_u32 {
    #[inline]
    pub unsafe fn begin(self) -> *const pair_u32_u32 { self.__begin_ }
}

impl initializer_list_const_Component_ptr {
    #[inline]
    pub unsafe fn end(self) -> *const *const Component { self.__begin_.add(self.__size_) }
}

impl initializer_list_const_string_ptr {
    #[inline]
    pub unsafe fn end(self) -> *const *const string { self.__begin_.add(self.__size_) }
}

impl initializer_list_FakeComponent_ptr {
    #[inline]
    pub unsafe fn end(self) -> *const *mut FakeComponent { self.__begin_.add(self.__size_) }
}

impl initializer_list_Param {
    #[inline]
    pub unsafe fn end(self) -> *const Param { self.__begin_.add(self.__size_) }
}

impl initializer_list_Rule {
    #[inline]
    pub unsafe fn end(self) -> *const Rule { self.__begin_.add(self.__size_) }
}

impl initializer_list_AmplifyStrategyInfo {
    #[inline]
    pub unsafe fn end(self) -> *const AmplifyStrategyInfo { self.__begin_.add(self.__size_) }
}

impl initializer_list_ApiGenerator {
    #[inline]
    pub unsafe fn end(self) -> *const ApiGenerator { self.__begin_.add(self.__size_) }
}

impl initializer_list_ArgSpec {
    #[inline]
    pub unsafe fn end(self) -> *const ArgSpec { self.__begin_.add(self.__size_) }
}

impl initializer_list_BuiltinFunction {
    #[inline]
    pub unsafe fn end(self) -> *const BuiltinFunction { self.__begin_.add(self.__size_) }
}

impl initializer_list_BuiltinGlobal {
    #[inline]
    pub unsafe fn end(self) -> *const BuiltinGlobal { self.__begin_.add(self.__size_) }
}

impl initializer_list_BuiltinType {
    #[inline]
    pub unsafe fn end(self) -> *const BuiltinType { self.__begin_.add(self.__size_) }
}

impl initializer_list_D8FlagProfile {
    #[inline]
    pub unsafe fn end(self) -> *const D8FlagProfile { self.__begin_.add(self.__size_) }
}

impl initializer_list_JsType {
    #[inline]
    pub unsafe fn end(self) -> *const JsType { self.__begin_.add(self.__size_) }
}

impl initializer_list_KnownKey {
    #[inline]
    pub unsafe fn end(self) -> *const KnownKey { self.__begin_.add(self.__size_) }
}

impl initializer_list_NativeFunction {
    #[inline]
    pub unsafe fn end(self) -> *const NativeFunction { self.__begin_.add(self.__size_) }
}

impl initializer_list_OptionKey {
    #[inline]
    pub unsafe fn end(self) -> *const OptionKey { self.__begin_.add(self.__size_) }
}

impl initializer_list_ParamSpec {
    #[inline]
    pub unsafe fn end(self) -> *const ParamSpec { self.__begin_.add(self.__size_) }
}

impl initializer_list_ShapesGenerator {
    #[inline]
    pub unsafe fn end(self) -> *const ShapesGenerator { self.__begin_.add(self.__size_) }
}

impl initializer_list_Expression_ptr {
    #[inline]
    pub unsafe fn end(self) -> *const *mut Expression { self.__begin_.add(self.__size_) }
}

impl initializer_list_Node_ptr {
    #[inline]
    pub unsafe fn end(self) -> *const *mut Node { self.__begin_.add(self.__size_) }
}

impl initializer_list_Statement_ptr {
    #[inline]
    pub unsafe fn end(self) -> *const *mut Statement { self.__begin_.add(self.__size_) }
}

impl initializer_list_SwitchCase_ptr {
    #[inline]
    pub unsafe fn end(self) -> *const *mut SwitchCase { self.__begin_.add(self.__size_) }
}

impl initializer_list_pair_string_view_i32 {
    #[inline]
    pub unsafe fn end(self) -> *const pair_string_view_i32 { self.__begin_.add(self.__size_) }
}

impl initializer_list_pair_string_view_string_view {
    #[inline]
    pub unsafe fn end(self) -> *const pair_string_view_string_view { self.__begin_.add(self.__size_) }
}

impl initializer_list_pair_u32_f64 {
    #[inline]
    pub unsafe fn end(self) -> *const pair_u32_f64 { self.__begin_.add(self.__size_) }
}

impl initializer_list_pair_u32_u8 {
    #[inline]
    pub unsafe fn end(self) -> *const pair_u32_u8 { self.__begin_.add(self.__size_) }
}

impl initializer_list_pair_u32_u32 {
    #[inline]
    pub unsafe fn end(self) -> *const pair_u32_u32 { self.__begin_.add(self.__size_) }
}
