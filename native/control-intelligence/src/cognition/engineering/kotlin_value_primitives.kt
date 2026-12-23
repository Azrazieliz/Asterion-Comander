// Original Control language syntax corpus. Generic, pure Kotlin value
// operators only; no application-specific behavior or evaluation answers.
package control.language.primitives

fun add(left: Int, right: Int): Int = left + right
fun subtract(left: Int, right: Int): Int = left - right
fun multiply(left: Int, right: Int): Int = left * right
fun quotient(left: Int, right: Int): Int = left / right
fun remainder(left: Int, right: Int): Int = left % right
fun less(left: Int, right: Int): Boolean = left < right
fun equal(left: Int, right: Int): Boolean = left == right
fun choose(condition: Boolean, left: Int, right: Int): Int = if (condition) left else right
fun both(left: Boolean, right: Boolean): Boolean = left && right
fun either(left: Boolean, right: Boolean): Boolean = left || right
fun negate(value: Boolean): Boolean = !value
fun join(left: String, right: String): String = left + right
fun same(left: String, right: String): Boolean = left == right
fun select(condition: Boolean, left: String, right: String): String = if (condition) left else right
fun zero(): Int = 0
fun one(): Int = 1
fun yes(): Boolean = true
fun no(): Boolean = false
fun empty(): String = ""
