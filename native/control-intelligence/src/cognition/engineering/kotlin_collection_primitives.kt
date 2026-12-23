// Original Control generic Kotlin collection syntax corpus. No product
// behavior or held assessment answers are present in these source examples.
package control.language.collections

fun count(values: List<Int>): Int = values.size
fun at(values: List<Int>, index: Int): Int = values[index]
fun contains(values: List<Int>, element: Int): Boolean = values.contains(element)
fun pair(first: Int, second: Int): List<Int> = listOf(first, second)
fun shift(values: List<Int>, delta: Int): List<Int> = values.map { element -> element + delta }
fun scale(values: List<Int>, factor: Int): List<Int> = values.map { element -> element * factor }
fun below(values: List<Int>, bound: Int): List<Int> = values.filter { element -> element < bound }
fun atLeast(values: List<Int>, bound: Int): List<Int> = values.filter { element -> element >= bound }
fun appendSuffix(values: List<String>, suffix: String): List<String> = values.map { element -> element + suffix }
fun retainDifferent(values: List<String>, excluded: String): List<String> = values.filter { element -> element != excluded }
fun invertEach(values: List<Boolean>): List<Boolean> = values.map { element -> !element }
