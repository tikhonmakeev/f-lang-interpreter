// Monthly bills per person
(func cost (old new rate)
  (times (minus new old) rate))

(prog (power water net people total)
  (setq power (cost 12540 12720 6.5))
  (setq water (cost 230 235 42))
  (setq net 600)
  (setq people 3)

  (setq total (plus (plus power water) net))
  (return (divide total people)))
