// factorial: a function calls itself (recursion)
// exmpl 5! = 5* 4 * 3 * 2 * 1=120
(func factorial (n)  // defines factorial
  (cond (lesseq n 1)
    1
    (times n (factorial (minus n 1)))))
(factorial 5)  // 120
(factorial 10)  // 3628800
