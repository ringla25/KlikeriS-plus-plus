"""Nove govorne najave koje cita citac pitanja. Uloge i duzine su kao kod originalnih najava:
  uvod nivoa (K059, K065)  -> sta je zadatak + sta je bitno, dve do tri kratke recenice, na "ti"
  objasnjenje dugmeta (K113 "To ti je da vidis kakvi su ti bili raniji rezultati") -> jedna recenica "To ti je da ..."
Pohvale i "ne moze" u mini igrama su ORIGINALNI uzvici voditelja iz igre "Imas li kefalo" (vidi KEFALO)."""
_K='Treba da prebaciš svih {} koturova na desni stub. Pomeraš ih jedan po jedan, a veći nikad ne sme da stane na manji. Klikni na stub sa kog uzimaš, pa na stub na koji stavljaš.'
_B='Poređaj brojeve po redu, od jedan do {}, tako da prazno polje ostane na kraju. Klikni na pločicu pored praznog polja i ona će se pomeriti.'
_R='Broj jedan je na pogrešnom kraju rova. Dovedi ga na početak, a ostale skloni u udubljenja da mu ne smetaju. {}'
NAJAVE={
'M_UVOD':'Malo odmora od pitanja. Ovde te čeka dvanaest mini igara. Sat ne radi, a bodovi ti ostaju kakvi jesu. Izaberi jednu i kreni.',
'M_01':_K.format('pet'),'M_02':_K.format('šest'),'M_03':_K.format('sedam'),
'M_05':_B.format('osam'),'M_06':_B.format('petnaest'),'M_07':_B.format('dvadeset četiri'),
'M_11':_R.format('Nije teško, ako dobro razmisliš.'),'M_12':_R.format('Ovaj rov je duži, pa ti treba i više strpljenja.'),
'M_13':'Žute i crvene kuglice treba da zamene mesta. Kuglica može da pređe na susedno prazno polje, ili da preskoči samo jednu kuglicu.',
'M_14':'Zelene i žute kuglice treba da zamene mesta, ali tako da brojevi rastu prema krajevima. Preskočiti smeš samo jednu kuglicu.',
'M_15':'Kuglice sa leve i sa desne strane treba da zamene mesta. Kreću se samo ukoso, na susedno polje ili preko jedne kuglice.',
'M_20':'Poređaj kuglice u cevi po redu, od nule do devet. Klikni na kuglicu u otvoru i ona odlazi na vrh cevi.',
'D_MINI':'To ti je da se malo odmoriš od pitanja i zaigraš neku mini igru.',
'D_PRIKAZ':'To ti je da promeniš kako ti igra izgleda na ekranu.',
'E_1':'Ovo je originalna slika, ista kao nekada.','E_2':'Originalna slika, razvučena preko celog ekrana.','E_3':'A ovo je nova, široka slika.',
}
# uzvici iz "Imas li kefalo": ime u igri -> snimak na disku te igre
KEFALO={'KF_DA_1':'D2_2','KF_DA_2':'I3_0','KF_DA_3':'K0611','KF_DA_4':'K1035','KF_DA_5':'K0935','KF_DA_6':'K0634','KF_DA_7':'K0734',
'KF_NE_1':'K0321','KF_NE_2':'K0121','KF_NE_3':'K0620','KF_NE_4':'K0331'}
