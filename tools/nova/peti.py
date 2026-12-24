"""Novi zadaci za peti nivo, izabrani iz igre "Imas li kefalo" istog izdavaca (odgovori procitani iz njene baze i ponovo izracunati).
(oznaka slike, minuti, odgovor, tekst, isecak crteza x0,y0,x1,y1 na slici 414x268, raspored)"""
ZADACI=[
('A09_3_01',5,70,'Koliko je do Šapca?',(40,70,358,268),'v'),
('A09_3_02',5,550,'Koliko je do Ljubljane?',(40,70,374,268),'v'),
('A05_3_01',4,3,'Ako bi Petar kupio 9 klikera, preostalo bi mu 10 dinara, a ako bi kupio 15 klikera, nedostajalo bi mu 8 dinara. Koliko staje jedan kliker?',(15,70,247,234),'d'),
('A05_1_01',2,4,'Cigla važi 1 kilogram i još pola cigle. Koliko kilograma važu dve cigle?',(94,98,328,258),'g'),
('A05_1_02',2,10,'Lubenica važi 5 kilograma i još pola takve lubenice. Koliko kilograma važi lubenica?',(60,76,347,258),'g'),
('A05_1_03',4,200,'Kruška i jabuka zajedno teže 300 grama. Kruška i teg od 100 grama uravnoteženi su jabukom i tegom od 200 grama. Koliko grama teži kruška?',(65,81,362,262),'g'),
('A05_2_02',4,12,'Plastična kocka ivice 3 centimetra obojena je spolja zelenom bojom, pa isečena na kockice ivice 1 centimetar. Koliko tih kockica je obojeno zeleno sa dve strane?',(128,96,300,262),'d'),
('B05_1_04',5,24,'Plastična kocka ivice 4 centimetra obojena je spolja žutom bojom, pa isečena na kockice ivice 1 centimetar. Koliko tih kockica je obojeno žuto sa jedne strane?',(118,108,300,250),'d'),
('A04_3_04',4,8,'Sreo čovek jato orlova: "Pomoz bog, dvadeset orlova." Jedan orao odgovori: "Da nas je još toliko i polovina koliko nas je, onda bi nas bilo dvadeset." Koliko je bilo orlova?',(236,45,406,240),'d'),
('A04_3_03',4,7,'Kaže brat: "Sestro, imaš toliko braće koliko i sestara." Kaže sestra: "Brate, ti imaš dva puta više sestara nego braće." Koliko ima dece u ovoj porodici?',None,'t'),
('A04_3_02',2,40,'Brat i sestra su pre 8 godina imali zajedno 8 godina. Koliko će ukupno godina imati za 8 godina?',None,'t'),
('A04_3_01',2,60,'Kada je motociklista prešao 30 kilometara i još polovinu celog puta, bio je na cilju. Koliko je svega kilometara prešao?',(20,55,173,262),'d'),
('A06_2_02',5,240,'Kada je na reliju vozač prevezao polovinu staze i još 20 kilometara, ostalo mu je još četvrtina staze i još 40 kilometara. Koliko je duga cela staza?',(50,103,374,266),'g'),
('A06_2_03',4,2,'Voz dužine 500 metara ide brzinom od 60 kilometara na sat. Koliko mu minuta treba da ceo prođe kroz tunel dužine 1500 metara?',(100,65,314,258),'d'),
('A07_2_01',4,220,'Bure puno vode teži 250 kilograma, a napunjeno do polovine 140 kilograma. Koliko litara vode može stati u bure?',(140,84,278,256),'d'),
('A07_2_03',2,8,'Puž se penje uz banderu visoku 10 metara. Danju se popne 3 metra, a noću sklizne 2 metra. Kojeg dana će puž stići do vrha bandere?',(286,56,386,268),'d'),
('A08_1_01',5,10000,'Ako se kocka ivice jednog metra razreže na kockice ivice jednog centimetra, pa se one slože jedna na drugu, koliko metara će biti visok taj stub?',(100,0,377,268),'d'),
('A09_1_01',5,20,'Mačka i po ulovi miša i po za dan i po. Koliko će miševa uloviti pet mačaka za šest dana?',(125,28,402,254),'d'),
('A09_1_02',5,100,'Veverica i po za dan i po skupi orah i po. Koliko će oraha skupiti deset veverica za petnaest dana?',(9,8,410,264),'f'),
('A06_3_01',4,16,'Koliko trouglova uočavaš na slici?',(90,61,345,242),'v'),
('A06_3_02',3,14,'Koliko kvadrata uočavaš na slici?',(116,86,284,250),'v'),
('A04_2_02',5,20,'Koji broj nedostaje?',(50,84,374,220),'v'),
('A04_2_03',5,29,'Koji broj nedostaje?',(50,84,374,220),'v'),
('A05_3_04',3,4,'Na jednom šahovskom turniru trojica učesnika odigrala su ukupno 6 partija. Koliko partija je odigrao svaki?',(80,96,327,247),'g'),
('A10_2_01',8,31,'U koliko najmanje poteza se svi prstenovi sa levog štapa mogu premestiti na neki od slobodnih, ako se sme stavljati samo manji prsten na veći?',(0,88,414,254),'g'),
('B05_3_01',6,4210,'U kovnici novca bilo je 400 zlatnih poluga. Od svake se izlije 10 dukata i preostane zlata toliko da se od ostatka od 20 poluga izlije nova poluga. Koliko je ukupno dukata izliveno?',(9,9,170,262),'d'),
('B05_3_02',4,153,'Na jednom fudbalskom turniru učestvovalo je 18 timova i svaki je sa svakim odigrao po jednu utakmicu. Koliko je ukupno utakmica odigrano?',(22,20,212,252),'d'),
('B08_1_02',4,15,'Mačka i po ulovi miša i po za dan i po. Za koliko dana će deset mačaka uloviti 100 miševa?',(125,28,402,254),'d'),
('B08_2_01',8,45,'Motorni čamac putuje nizvodno od Višegrada do Ljubovije 9 časova, a uzvodno istu trasu prelazi za 15 časova. Koliko časova bi tuda putovao splav?',(8,101,402,262),'g'),
('B08_2_02',6,12,'Milan ima dva puta više godina nego što je Dragan imao kada je Milanu bilo onoliko godina koliko je Draganu sada. Sada zajedno imaju 28 godina. Koliko godina ima Dragan?',None,'t'),
('B09_3_01',8,12,'Dva broda kreću iz mesta A i B jedan drugom u susret, pa se vraćaju. Prvi put se sreću na 5 kilometara od mesta A, a drugi put na 3 kilometra od mesta B. Koliko je kilometara od A do B?',(0,136,414,268),'g'),
('B05_3_03',5,360,'Kada je vozač formule prevezao četvrtinu staze i još 50 kilometara, ostalo mu je još trećina staze i još 100 kilometara. Koliko kilometara je duga cela staza?',(34,132,374,256),'g'),
('C07_1_01',6,127,'Jato gusaka leti iznad 7 jezera. Na svako jezero sleti pola guske više od polovine jata koje je do njega stiglo. Na sedmo jezero sleti poslednja guska. Koliko je gusaka bilo?',(15,90,405,214),'g'),
('C08_3_01',5,12000,'Prednje gume na automobilu se istroše posle 30000 kilometara, a zadnje posle 20000. Posle koliko kilometara ih treba zameniti međusobno da bi se sve istrošile istovremeno?',(60,108,354,258),'g'),
('C08_1_03',4,2462,'U takmičenju za fudbalski kup učestvuje 2463 ekipe. Koliko utakmica se odigra dok se ne dobije pobednik?',(22,20,212,252),'d'),
('C09_2_02',8,20,'Trava na livadi raste ravnomerno. Livadu bi 70 krava popaslo za 24 dana, a 30 krava za 60 dana. Koliko krava bi je popaslo za 96 dana?',(106,80,354,260),'g'),
('C05_1_03',2,81,'Prozorsko okno propušta 90 odsto svetlosti. Koliko odsto svetlosti prođe kroz dva okna?',(262,8,387,264),'d'),
]
BIRANE={z[0] for z in ZADACI}

# tekst originala koji zalazi u isecak: pravougaonici se izbele (B) ili popune okolnom slikom (P)
BRISI={'A05_3_01':[(104,0,414,74),(126,0,414,118),(197,0,414,176)],'A04_3_04':[(0,0,314,62),(0,0,276,130),(0,0,234,268)],'A08_1_01':[(0,0,330,112)],
'A09_1_01':[(0,0,269,48),(0,0,226,67),(0,0,180,185)],'B08_1_02':[(0,0,269,48),(0,0,226,67),(0,0,180,185)],'A06_3_01':[(0,0,414,60)],'C09_2_02':[(0,0,414,84),(0,0,100,112)]}
POPUNI={'A09_1_02':[(120,6,412,96)],'B05_3_02':[(171,60,414,170)]}
MEKO={'B05_3_02','C08_1_03','C07_1_01'}      # isecak iz sredine fotografije: ivice se stapaju sa papirom kao kod ostalih
IZVOR={'C08_1_03':'B05_3_02'}
FOTO=MEKO|{'A09_1_02','B08_2_01','B09_3_01','B05_3_01'}      # cela fotografija: podloga se ne vidi, pa se i ne uklanja
