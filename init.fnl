(fn on-key [key] (print key))

(wyv.listen "key" on-key)