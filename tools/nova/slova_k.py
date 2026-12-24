"""Slova iz natpisa u traci sa savetima (KOMENT_K*), za nove savete."""
import slova as s
s.KOM={'KOMENT_K04':'Nemoguć potez !','KOMENT_K10':'Ajde Jovo nanovo !','KOMENT_K11':'Izlazak','KOMENT_K12':'Autorska ekipa','KOMENT_K13':'Tvoji rezultati !','KOMENT_K16':'Unesi traženi broj','KOMENT_K19':'Upiši traženo ime','KOMENT_K20':'Upiši traženo prezime','KOMENT_K02':'Izaberi pitanje/(klikni na broj)','KOMENT_K03':'Pomeri željenu pločicu/na prazno polje','KOMENT_K14':'Upiši deo odgovora/koji nedostaje','KOMENT_K17':'Unesi precizan/odgovor','KOMENT_K18':'Upiši reč koja/nedostaje','KOMENT_K21':'Unesi odgovor/u obliku broja','KOMENT_K22':'Za povratak u igru/klikni mišom','KOMENT_K08':'Precizno unesi rešenje/postavljenog problema','KOMENT_K05':'Slušaj pitanje i odgovaraj/sa D (da) ili N (ne)!'}
s.TABLE['K']=s.KOM
def pismo(): return s.izvadi('K')
if __name__=='__main__':
    f=pismo(); print(f['ok'],f['lose'],f['mala'],''.join(sorted(f['S'])))
