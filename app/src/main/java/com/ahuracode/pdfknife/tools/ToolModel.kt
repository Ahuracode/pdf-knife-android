package com.ahuracode.pdfknife.tools

import androidx.annotation.StringRes

/** How an argument of the original CLI is shown and encoded. See spec/spec.py. */
enum class ArgKind { IN_FILE, IN_FILES, OUT_FILE, OUT_FILE_OPT, INT, FLOAT, TEXT, SWITCH, LIST, FIXED }

enum class NumberType { INT, FLOAT }

data class ArgSpec(
    val id: String,
    val kind: ArgKind,
    @StringRes val label: Int,
    @StringRes val help: Int?,
    val positional: Boolean = false,
    val flag: String? = null,
    val default: String? = null,
    val required: Boolean = false,
    val mime: String = "*/*",
    val ext: String = "",
    val choices: List<String> = emptyList(),
    val n: Int = 0,
    val number: NumberType? = null,
    val allowEmpty: Boolean = false,
    val secret: Boolean = false,
)

data class ToolSpec(
    val cmd: String,
    @StringRes val title: Int,
    @StringRes val desc: Int,
    val args: List<ArgSpec>,
)

data class ToolGroup(val id: String, @StringRes val title: Int, val cmds: List<String>)
