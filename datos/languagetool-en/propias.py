"""Escribe propias.xml: las reglas inglesas de Palma, en el formato de LanguageTool, con sus frases de prueba.
uso: python3 -I propias.py <salida.xml>
Cada patrón es una lista de fichas separadas por espacios:
  a|b  una de esas palabras     i:go  cualquier forma de «go»     /VBZ  una etiqueta     w/VBZ  las dos cosas
  ~x   salvo x (vale repetirlo) ?     detrás, si puede faltar     >3    detrás, si pueden ir hasta tres palabras por medio
  *    delante, si es lo que se señala"""
import sys
o=[]
def esc(t): return t.replace('&','&amp;').replace('<','&lt;').replace('"','&quot;')
def etiqueta(t): return f' postag="{t}"'+(' postag_regexp="yes"' if any(c in t for c in '|.[?*') else '') if t else ''
def ficha(x):
    m=x.startswith('*'); x=x.lstrip('*'); salto=''
    if '>' in x: x,salto=x.split('>')
    x,*ex=x.split('~'); falta=len(x)>1 and x.endswith('?') and x[-2]!='\\'; x=x[:-1] if falta else x
    inf=x.startswith('i:'); w,_,t=x.removeprefix('i:').partition('/') if hasattr(str,'removeprefix') else (x[2:] if inf else x).partition('/')
    a=(' inflected="yes"' if inf else '')+(' min="0"' if falta else '')+(f' skip="{salto}"' if salto else '')+etiqueta(t)+(' regexp="yes"' if '|' in w else '')
    e=''
    for y in ex:
        yw,_,yt=y.partition('/'); e+=f'<exception{etiqueta(yt)}'+(' regexp="yes"' if '|' in yw else '')+f'>{esc(yw)}</exception>'
    return m,f'<token{a}>{esc(w)}{e}</token>'
def patron(p,tag):
    s='';dentro=False
    for x in p.split():
        m,t=ficha(x)
        if m!=dentro: s+='<marker>' if m else '</marker>'; dentro=m
        s+=t
    return f'<{tag}>{s}{"</marker>" if dentro else ""}</{tag}>'
def regla(idd,p,sug,msg,mal,bien=(),anulan=()):
    s=f'<rule id="{idd}" name="{esc(p)}">'+''.join(patron(a,'antipattern') for a in anulan)+patron(p,'pattern')
    s+=f'<message>{msg} '+' '.join(f'<suggestion>{x}</suggestion>' for x in sug)+'</message>'
    for x,c in mal:
        a,b,z=x.replace(']','[').split('['); s+=f'<example correction="{c}">{a}<marker>{b}</marker>{z}</example>'
    o.append(s+''.join(f'<example>{x}</example>' for x in bien)+'</rule>')
forma=lambda n,t: f'<match no="{n}" postag="{t}"/>'
FIN=r'\.|,|\!|\?'

# People is
bien=['The number of people is growing.','These people are here.','A group of young people is here.']
for v,b in(('is','are'),('was','were'),('has','have'),('does','do')):
    for ant,ej in(('/SENT_START','People [%s] here.'),('the|these|those|many|some|most|other|few|because|that|if|but|when|and','Some people [%s] here.')):
        regla('PEOPLE_ARE',f'{ant} people *{v}',[b],'“People” is plural: use',[(ej%v,b)],bien)
regla('PEOPLE_ARE','many|some|most|few|other|those|these people *thinks|says|wants|knows|likes|needs|goes|believes|makes|gets|comes|lives',[forma(3,'VBP')],'“People” is plural: use',[('Some people [thinks] so.','think')],['Some people think so.'])
# There is many
for v,b in(('is','are'),('was','were')):
    regla('THERE_ARE_MANY',f'there *{v} a? many|several|few|two|three|four|five|six|seven|eight|nine|ten /JJ.*? /NNS~minutes|hours|days|weeks|months|years|dollars|pounds|euros|miles|percent|thirds|quarters|times',[b],'The verb agrees with what follows: use',[(f'There [{v}] many people here.',b),(f'There [{v}] a few good books.',b)],[f'There {v} one book.',f'There {v} ten minutes left.',f'There {v} a man here.'])
    regla('THERE_ARE_MANY',f'there *{v} a? lot|lots of /JJ.*? /NNS~news|politics|mathematics|physics|work|/NN.*',[b],'The verb agrees with what follows: use',[(f'There [{v}] a lot of people here.',b)],[f'There {v} a lot of water.',f'There {v} a lot of news.'])
# Everyone have
for v,b in(('are','is'),('were','was')):
    regla('EVERYONE_HAS',f'/SENT_START|CC everyone|everybody|nobody|someone|somebody *{v}~not',[b],'This word is singular: use',[(f'Everyone [{v}] here.',b)],[f'Were everyone here!',f'Everyone {b} here.'])
regla('EVERYONE_HAS',"/SENT_START|CC everyone|everybody|nobody|someone|somebody *have their|his|to|been|had|already|the|different|seen|always|never",['has'],'This word is singular: use',[('Everyone [have] their own opinion.','has')],['Everyone have a nice day!','Did everyone have their say?','Everyone has one.'])
regla('EVERYONE_HAS','/SENT_START|CC everyone|everybody|nobody *know|want|like|think|need|love|hate|believe|agree|understand',[forma(3,'VBZ')],'This word is singular: use',[('Everybody [know] that.','knows'),('But everyone [want] more.','wants')],['Let everyone know that.','Everyone knows that.','Does everybody know that?'])
# Look forward to hear
regla('LOOK_FORWARD_TO_ING','i:look forward to *hear|see|meet|receive|read|speak|have|be|start|join|make|learn|discuss|continue|spend|watch|attend|discover',[forma(4,'VBG')],'After “look forward to” the verb ends in -ing:',[('I look forward to [hear] from you.','hearing')],['I look forward to hearing from you.','I look forward to work.'])
# Suggested me to
for a,b in(('me','I'),('him','he'),('her','she'),('us','we'),('them','they'),('you','you')):
    regla('SUGGEST_ME_TO',f'*i:suggest *{a} *to /VB',[f'\\1 that {b}'],'“Suggest” does not take a person and “to”:',[(f'They [suggested {a} to] go there.',f'suggested that {b}')],['They suggested that we go.'])
# Tell me what should I do
PIDE='advise|tell|show|explain|remember|wonder|understand|know|knows|knew'
QUIEN='me|us|him|her|them|you?'
regla('INDIRECT_QUESTION',f'{PIDE} {QUIEN} *what|where|how|when|why *should|can|could|would|will|is|are|was|were *I|you|we|they|he|she',['\\3 \\5 \\4'],'Inside another sentence, the subject comes before the verb:',[('Please advise me [what should I] do.','what I should'),('I know [where are you] now.','where you are')],['Please tell me what I should do.','I know where you are.','Tell me, what should I do?','You know what I can do.'],['you know what'])
regla('INDIRECT_QUESTION',f'{PIDE} {QUIEN} *where|what|who *is|are|was|were *the|my|your|this|that|his|our|their */NN.* '+r'\.|\?|\!|/SENT_END'.replace('|/SENT_END',''),['\\3 \\5 \\6 \\4'],'Inside another sentence, the subject comes before the verb:',[('Could you tell me [where is the station]?','where the station is')],['Could you tell me where the station is?','I know what is the best way to do it.'],['you know what'])
# Me and him went
for a,b in(('him','He'),('her','She'),('them','They')):
    regla('ME_AND_HIM',f'/SENT_START *me *and *{a} /VBD|VBP|VBZ|MD',[f'{b} and I'],'As the subject of the sentence, use',[(f'[Me and {a}] went home.',f'{b} and I')],[f'{b} and I went home.',f'She saw me and {a} yesterday.'])
# Your right
TU='right|wrong|welcome|correct|mistaken|amazing|awesome|crazy|hilarious|lucky'
regla('YOUR_RIGHT',f'/SENT_START|CC *your {TU} {FIN}|about|and|but|that',["you're"],'“Your” is the possessive. Here it means “you are”:',[('[Your] right about that.',"You're"),('[Your] welcome!',"You're")],['Your right hand is cold.','Your correct answers are here.'])
regla('YOUR_RIGHT',f'/SENT_START|CC *your {TU}/SENT_END',["you're"],'“Your” is the possessive. Here it means “you are”:',[('[Your] welcome',"You're")])
regla('YOUR_RIGHT',f'*your gonna|kidding|joking|welcome|mistaken|supposed|talking|getting|doing|trying to|a|the|me|it|them|that|this|about|so|too|{FIN}',["you're"],'“Your” is the possessive. Here it means “you are”:',[('I think [your] kidding me.',"you're")],['I like your talking book.'])
# Where you are going?
regla('WORD_ORDER_QUESTION',r'/SENT_START *where|why|when|how|what *you|we|they|he|she|I *are|is|was|were|can|will|should|am>6 ?',['\\2 \\4 \\3'],'In a question, the verb comes before the subject:',[('[Where you are] going?','Where are you'),('[What he is] doing there?','What is he')],['Where are you going?','What you are doing is wrong.','What you are doing is wrong, right?'],['/SENT_START what|how|where|why|when you|we|they|he|she|I are|is|was|were|can|will|should|am>4 is|are|was|were|does|do|did|can|will|would|should|,'])
# The news are
for v,b in(('are','is'),('were','was')):
    regla('NEWS_IS',f'the|this|that|good|bad news *{v}',[b],'“News” is singular: use',[(f'The news [{v}] bad.',b)],[f'The news {b} bad.',f'The news anchors {v} here.'])
# I am living here for five years
for a,b,q in(('am','have','I'),('are','have','We'),('is','has','She')):
    regla('LIVING_FOR_YEARS',f'I|you|we|they|he|she *{a} *living|working|studying|learning|teaching|waiting>3 for /CD|DT|JJ years|months',[f'{b} been \\3'],'For something that began in the past and still goes on, use',[(f'{q} [{a} living] here for five years.',f'{b} been living')],[f'{q} {a} living here for now.',f'{q} {b} been living here for five years.'])
# She can sings
regla('MODAL_BASE','I|you|we|they|he|she|it can|could|will|would|should|must|might */VBZ|NNS~is|has|was|does~/VB~/JJ|RB|IN',[forma(3,'VB')],'After this verb comes the plain form:',[('She can [sings] very well.','sing')],['She can sing very well.','He will always win.','It might perhaps work.'])
regla('MODAL_BASE','want|wants|wanted|need|needs|needed|try|tried|able to */VBZ~is|has|was|does',[forma(3,'VB')],'After “to” comes the plain form:',[('I want to [goes] home.','go')],['I want to go home.'])
regla('MODAL_BASE','I|you|we|they|he|she|it can|could|will|would|should|must|might not? */VBD~/VB|VBP~/JJ|NN|RB|IN',[forma(4,'VB')],'After this verb comes the plain form:',[('He could [found] it.','find')],['He could find it.','They might put it there.'])
# Yesterday I go
regla('YESTERDAY_PAST','/SENT_START yesterday ,? I|we|he|she|they|you *go|goes|see|sees|buy|buys|come|comes|eat|eats|take|takes|meet|meets|am|is|are',[forma(5,'VBD')],'“Yesterday” asks for the past:',[('Yesterday I [go] to the cinema.','went')],['Yesterday I went to the cinema.'])
# Mensajes
regla('SAID_ME','I|you|he|she|we|they|and|who *said me|us|him the|that|a|my|his|her|their|to|he|she|it|they|we',['told'],'With the person, use',[('She [said] me the truth.','told')],['She said the truth.','She told me the truth.'])
regla('ONE_OF_MY','one of my|your|his|her|our|their */NN~/NNS~staff|family|team|crew|group|band|class|people|kin|own|work~/JJ.* is|was|has|said|told|who|came|went',[forma(4,'NNS')],'“One of” takes the plural:',[('One of my [friend] is here.','friends')],['One of my friends is here.','One of my family is here.'])
for a,b,q in(('am','have','I'),('are','have','We'),('is','has','She')):
    regla('LIVING_FOR_YEARS',f'I|you|we|they|he|she *{a} *living|working|studying|learning|teaching|waiting>2 since /CD|DT|JJ|PRP.*|NNP|NN',[f'{b} been \\3'],'For something that began in the past and still goes on, use',[(f'{q} [{a} living] here since 2010.',f'{b} been living')],[f'{q} {b} been living here since 2010.'])
regla('YOUR_GOING_TO','*your going to /VB~school|work|college|university|bed|church|hospital|court|war|sea|town',["you're"],'Did you mean “you are”?',[('I think [your] going to love it.',"you're")],['Your going away party is here.','Your going to school matters.'])
regla('YOUR_GOING_TO','*your gonna',["you're"],'Did you mean “you are”?',[('I think [your] gonna love it.',"you're")])
regla('RATHER_THEN_VB','rather /VB *then /VB~/NN|NNS',['than'],'To compare, use',[('I would rather walk [then] drive.','than')],['I would rather eat, then sleep.'])
regla('EVERYDAY_END',f'/VB.*|NN.*|to|it *everyday \\.|\\!|\\?',['every day'],'As an adverb it is two words:',[('He goes to school [everyday].','every day')],['It is an everyday thing.'])
regla('THANKS_FOR_YOUR','for *you help|time|support|reply|message|advice|feedback|answer|patience|email|kindness|attention|understanding|service|cooperation /SENT_END|.|,|and|!|with|on|in',['your'],'Did you mean',[('Thanks for [you] help.','your')],['This is for you.','Thanks for your help.','I did it for you and him.'])
regla('THANKS_FOR_YOUR','thanks|thank|thx you? for *you help|time|support|reply|message|advice|feedback|answer|patience|email|kindness|attention|understanding|service|cooperation',['your'],'Did you mean',[('Thanks for [you] help','your'),('Thank you for [you] time','your')],['Thanks for your help'])
regla('MUCH_MANY','there i:be too|so *much people|things|cars|problems|errors|mistakes|books|questions|words|friends|children',['many'],'With things that can be counted, use',[('There are too [much] people.','many')],['There is so much noise.'])
regla('THERE_ARE_MANY','there *is too|so much|many people|things|cars|problems|errors|mistakes|books|questions|words|friends|children',['are'],'The verb agrees with what follows: use',[('There [is] too many people.','are')],['There is too much noise.'])
regla('HOW_MUCH_DOES','/SENT_START how much *it|this|that *cost',['does <match no="4"/> cost'],'A question needs “does”:',[('How much [it cost]?','does it cost')],['How much it costs is not important.','How much does it cost?'])
open(sys.argv[1],'w',encoding='utf8').write('<?xml version="1.0" encoding="utf-8"?>\n<!-- Reglas de Palma, en el formato de LanguageTool. Las escribe propias.py. -->\n<rules lang="en">\n<category id="GRAMMAR" name="Palma" prio="20">\n'+'\n'.join(o)+'\n</category>\n</rules>\n')
print(len(o),'reglas propias')
