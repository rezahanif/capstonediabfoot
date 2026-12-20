\NeedsTeXFormat{LaTeX2e}[1995/12/01]
\ProvidesClass{UGMThesis}
              [2013/7/16 v0.1
			  UGM Thesis Class]
%% Based on Report class	
		  
\LoadClass[12pt,a4paper]{report}

%% =================================
%% Package Import

%%	Ukuran Margin UGM
\RequirePackage[a4paper, top=25mm, bottom=25mm, left=25mm, right=20mm]{geometry}

%% Penggunaan Huruf Times New Roman
\usepackage{savesym}
\usepackage{amsmath}
\savesymbol{iint}
\usepackage{mathptmx}
\restoresymbol{TXF}{iint}

%% Pengaturan TOC, LOF dan LOT
\RequirePackage[subfigure]{tocloft}
\providecommand{\UseTaggingSocket}[1]{}

%% Pengaturan Spasi
\usepackage{setspace}

%% Underline
\usepackage[normalem]{ulem}

%% Bookmarks
\usepackage{hyperref}

%% Array Package
\usepackage{array}

%% Menghitung Total Halaman
\usepackage{lastpage}

%% Pengaturan Header dan Footer
\usepackage{fancyhdr}

\usepackage[table,xcdraw]{xcolor}

%% =================================
%% Untuk Bahasa
\RequirePackage[bahasa]{babel}

%% Untuk Mengganti Gaya Judul Bahasa
\RequirePackage{titlesec}

%% Untuk Menambahkan toc ke toc
\RequirePackage{tocbibind}

%% =================================
%% Some Customizations

%% Standarize Underline
\setlength{\ULdepth}{3pt}
\renewcommand{\ULthickness}{1.5pt}

%% Untuk Import Gambar
\RequirePackage{graphicx}
\graphicspath{ {../../fig/} }
\usepackage[export]{adjustbox}

%% Numbering : Equation
\numberwithin{equation}{chapter}
\renewcommand{\theequation}{\arabic{chapter}.\arabic{equation}}

%% Numbering : Figure
\renewcommand{\thefigure}{\arabic{chapter}.\arabic{figure}}

%% Numbering : Table
\renewcommand{\thetable}{\arabic{chapter}.\arabic{table}}

%% Caption : Algoritma
\RequirePackage{algorithm}
\renewcommand{\ALG@name}{Algoritme}

%% Table Command
\newcolumntype{L}[1]{>{\raggedright\let\newline\\\arraybackslash\hspace{0pt}}m{#1}}
\newcolumntype{C}[1]{>{\centering\let\newline\\\arraybackslash\hspace{0pt}}m{#1}}
\newcolumntype{R}[1]{>{\raggedleft\let\newline\\\arraybackslash\hspace{0pt}}m{#1}}
\newcolumntype{M}[1]{>{\raggedright\let\newline\\\arraybackslash\hspace{0pt}}p{#1}}
\newcolumntype{D}[1]{>{\centering\let\newline\\\arraybackslash\hspace{0pt}}p{#1}}

%% Pengaturan Header dan Footer
\fancypagestyle{fancymod}
{
	\fancyhf{}
	\renewcommand{\headrulewidth}{0pt}
	\fancyfoot[R]{\thepage}
}

%% Redefine the Plain Page Style
\fancypagestyle{plain}
{
	\fancyhf{}
	\renewcommand{\headrulewidth}{0pt}
	\fancyfoot[R]{\thepage}
}

%% =================================
%% Pengaturan Daftar Isi, Daftar Gambar, dan Daftar Tabel
%% Gunakan hanya tocloft; tidak perlu titletoc atau dottedcontents.

% Judul daftar di tengah dan tidak mengubah format isi daftar
\renewcommand{\cfttoctitlefont}{\hfill\large\bfseries}
\renewcommand{\cftaftertoctitle}{\hfill}
\renewcommand{\cftloftitlefont}{\hfill\large\bfseries}
\renewcommand{\cftafterloftitle}{\hfill}
\renewcommand{\cftlottitlefont}{\hfill\large\bfseries}
\renewcommand{\cftafterlottitle}{\hfill}

% Spasi judul dan entri
\setlength{\cftbeforetoctitleskip}{0pt}
\setlength{\cftbeforeloftitleskip}{0pt}
\setlength{\cftbeforelottitleskip}{0pt}
\setlength{\cftaftertoctitleskip}{14pt}
\setlength{\cftafterloftitleskip}{14pt}
\setlength{\cftafterlottitleskip}{14pt}

% Daftar isi: nomor bab/subbab dan inden konsisten
\setlength{\cftchapindent}{0pt}
\setlength{\cftchapnumwidth}{2.0cm}
\setlength{\cftsecindent}{2.0cm}
\setlength{\cftsecnumwidth}{1.2cm}
\setlength{\cftsubsecindent}{3.2cm}
\setlength{\cftsubsecnumwidth}{1.5cm}
\setlength{\cftbeforechapskip}{0.45em}

% Daftar gambar: nomor, uraian dan halaman tidak saling bertindihan
\renewcommand{\cftfigpresnum}{Gambar~}
\renewcommand{\cftfigaftersnum}{\quad}
\setlength{\cftfigindent}{0pt}
\setlength{\cftfignumwidth}{2.7cm}
\setlength{\cftbeforefigskip}{0.35em}
\renewcommand{\cftfigfont}{\normalfont}
\renewcommand{\cftfigpagefont}{\normalfont}

% Daftar tabel: sama dengan daftar gambar
\renewcommand{\cfttabpresnum}{Tabel~}
\renewcommand{\cfttabaftersnum}{\quad}
\setlength{\cfttabindent}{0pt}
\setlength{\cfttabnumwidth}{2.7cm}
\setlength{\cftbeforetabskip}{0.35em}
\renewcommand{\cfttabfont}{\normalfont}
\renewcommand{\cfttabpagefont}{\normalfont}

% Titik-titik menuju nomor halaman
\renewcommand{\cftdotsep}{1.5}


% Titik-titik untuk BAB dan bagian awal laporan
\renewcommand{\cftchapdotsep}{1.5}
\renewcommand{\cftchapleader}{\normalfont\cftdotfill{\cftchapdotsep}}

% Prevent internal tagging socket names from printing in the TOC/LOF/LOT
% across different TeX Live / Overleaf versions.
% Use stable TeX dot leaders instead of version-dependent hooks.
\renewcommand{\cftdotfill}[1]{%
  \def\@tempa{#1}%
  \def\@tempb{\cftnodots}%
  \ifx\@tempa\@tempb
    \hfill
  \else
    \leaders\hbox{$\m@th\mkern #1 mu\hbox{.}\mkern #1 mu$}\hfill
  \fi
}
% Explicitly use the stable dot leader for figure/table and section lists.
\renewcommand{\cftfigleader}{\normalfont\cftdotfill{\cftfigdotsep}}
\renewcommand{\cfttableader}{\normalfont\cftdotfill{\cfttabdotsep}}
\renewcommand{\cftsecleader}{\normalfont\cftdotfill{\cftsecdotsep}}
\renewcommand{\cftsubsecleader}{\normalfont\cftdotfill{\cftsubsecdotsep}}


% Pengaturan posisi judul bab laporan
\titlespacing*{\chapter}{0pt}{-2.5em}{20pt}

%% ==================================
%% Pembuatan Command

%% Judul Bahasa Indonesia
\newcommand\judul[1]{\renewcommand\@judul{#1}}
\newcommand\@judul{\@latex@error{"Judul Capstone" belum lengkap}\@ehc}

%% Nomor Dokumen
\newcommand\NoDok[1]{\renewcommand\@NoDok{#1}}
\newcommand\@NoDok{\@latex@error{Data "Nomor Dokumen" belum diinputkan}\@ehc}

%% Nomor Revisi
\newcommand\NoRev[1]{\renewcommand\@NoRev{#1}}
\newcommand\@NoRev{\@latex@error{Data "Nomor Revisi" belum diinputkan}\@ehc}

%% Data Mahasiswa Capstone
\newcommand\MHS[4]{\renewcommand\@MHSNama{#1}
\renewcommand\@MHSNIM{#2}
\renewcommand\@MHSProdiKonsentrasi{#3}
\renewcommand\@MHSEmail{#4}}
\newcommand\@MHSNama{\@latex@error{Data "Mahasiswa" belum lengkap}\@ehc}
\newcommand\@MHSNIM{\@latex@error{Data "Mahasiswa" belum lengkap}\@ehc}
\newcommand\@MHSProdiKonsentrasi{\@latex@error{Data "Mahasiswa" belum lengkap}\@ehc}
\newcommand\@MHSEmail{\@latex@error{Data "Mahasiswa" belum lengkap}\@ehc}

%% Data Dosen Pembimbing 
\newcommand\DPA[2]{\renewcommand\@DPANama{#1}
\renewcommand\@DPANIP{#2}}
\newcommand\@DPANama{\@latex@error{Data "Dosen Pembimbing 1" belum lengkap}\@ehc}
\newcommand\@DPANIP{\@latex@error{Data "Dosen Pembimbing 1" belum lengkap}\@ehc}

%% Tempat Pelaksanaan
\newcommand\Tempat[1]{\renewcommand\@Tempat{#1}}
\newcommand\@Tempat{\@latex@error{Data "Tempat Pelaksanaan" belum diinputkan}\@ehc}

%% Memperbarui Command "maketitle" untuk Membuat Halaman Judul hingga Catatan Revisi Dokumen 
\renewcommand\maketitle{%
    % Pengaturan Caption Gambar, Tabel dan Algoritme
    \captionsetup[figure]{labelfont={default},labelformat={default},labelsep=period,name={Gambar }}
    \captionsetup[table]{labelfont={default},labelformat={default},labelsep=period,name={Tabel }}
    \captionsetup[algorithm]{labelfont={bf},labelformat={default},labelsep=period,name={Algoritme }}
    
 	\let\footnotesize\normalsize
	\let\footnoterule\relax
	\let\footnote\thanks
	
	\global\let\thanks\relax
	\global\let\maketitle\relax
	\global\let\@thanks\@empty
	\global\let\@author\@empty
	\global\let\@date\@empty
	\global\let\title\relax
	\global\let\author\relax
	\global\let\date\relax
	\global\let\and\relax
  
	%% Setting Halaman Baru : Halaman Judul
	\clearpage
	\frontmatters
	\begin{center}%
		{\Large {\MakeUppercase{\textbf{\@judul}}} \par}%
		\vskip 5mm
		{\Large {\textbf{DOKUMEN C-601}} \par}%
		\vskip 20mm%
		
		\includegraphics[width=85mm]{Logo_UGM.pdf}
		\vskip 15mm%
		
		\singlespacing
		{\large {\textbf{Disusun Oleh :}} \par}%
		\vskip 5mm%
		
		\begin{table}[!ht]
			\begin{center}
			\begin{tabular}{l C{1cm} l}
				{\large {\textbf{\@MHSNama}} }	&	{}	&
				{\large {\textbf{\@MHSNIM}} }		\\
			\end{tabular}
			\end{center}
		\end{table}
		\vskip 12mm%
		
		\onehalfspacing
		{\large {\textbf{DOKUMENTASI SKRIPSI \textit{CAPSTONE PROJECT}}} \par}%
		{\large {\textbf{PROGRAM STUDI \MakeUppercase{\@MHSProdiKonsentrasi}}} \par}%
		{\large {\textbf{DEPARTEMEN TEKNIK ELEKTRO DAN TEKNOLOGI INFORMASI}} \par}%
		{\large {\textbf{FAKULTAS TEKNIK UNIVERSITAS GADJAH MADA}} \par}%
		{\large {\textbf{\number\year}}}%
	\end{center}\par
  	
  	%% Setting Halaman Baru : Halaman Pengesahan
  	\clearpage
  	\preface
	\addcontentsline{toc}{chapter}{HALAMAN PENGESAHAN}
	\setcounter{page}{2}%
	\begin{center}
		\begin{small}
			{\large {\textbf{HALAMAN PENGESAHAN}} \par}%
    		\vskip 2em%
    		
    		\begin{table}[!ht]
			\begin{center}
			\setlength{\tabcolsep}{2pt}	% Control the Horizontal Cell Margin
			\setlength{\extrarowheight}{1.5mm}
			\begin{tabular}{|C{0.6cm} L{5.0cm} C{0.2cm} p{10.0cm}|}
				\hline
					{1.}								&
					{USULAN JUDUL SKRIPSI}				&
					{:}									&
					{\@judul}							\\
					
					{ }									&
					{ }									&
					{:}									&
					{\textit{\@title}}					\\
				\hline
					{2.}								&
					{JENIS DOKUMEN}						&
					{:}									&
					{IMPLEMENTASI SOLUSI}\\
				\hline
					{3.}								&
					{KODE DOKUMEN}						&
					{:}									&
					{C-601}							    \\
				\hline
					{4.}								&
					{NOMOR DOKUMEN}						&
					{:}									&
					{C-601-\@NoDok}							\\
				\hline
					{5.}								&
					{NOMOR REVISI}						&
					{:}									&
					{\@NoRev}							\\
				\hline
					{6.}								&
					{TANGGAL PENERBITAN}				&
					{:}									&
					{\protect\foreignlanguage{bahasa}{\today}}  \\
				\hline
					{7.}								&
					{DATA MAHASISWA}					&
					{ }									&
					{\hspace{7.0cm} Tanda Tangan :}		\\
					
					{ }									&
					{a. Nama Lengkap}					&
					{:}									&
					{\@MHSNama}						\\
					
					{ }									&
					{b. NIM}							&
					{:}									&
					{\@MHSNIM}						\\
					
					{ }									&
					{c. Prodi}				&
					{:}									&
					{\@MHSProdiKonsentrasi}			\\
					
					{ }									&
					{d. Email}							&
					{:}									&
					{\@MHSEmail}						\\
				\hline
					{8.}								&
					{DOSEN PEMBIMBING}				&
					{ }									&
					{\hspace{7.0cm} Tanda Tangan :}		\\
					
					{ }									&
					{a. Nama Lengkap}					&
					{:}									&
					{\@DPANama}							\\
					
					{ }									&
					{b. NIP}							&
					{:}									&
					{\@DPANIP}							\\
				\hline
					{9.}								&
					{TEMPAT PELAKSANAAN}				&
					{:}									&
					{\@Tempat}							\\
				\hline
					{10.}								&
					{JUMLAH HALAMAN}					&
					{:}									&
					{\pageref{LastPage}}				\\
				\hline
			\end{tabular}
			\end{center}
			\end{table}		
		\end{small}
	\end{center} \par
	
	%% Setting Halaman Baru : Bukti Bebas Plagiasi
	\newpage
	\addcontentsline{toc}{chapter}{BUKTI BEBAS PLAGIASI}
	\begin{center}%
	    {\large {\textbf{BUKTI BEBAS PLAGIASI}} \par}%
	    
		\vskip 10mm%
		
		\includegraphics[width=\textwidth, frame]{Bukti_Bebas_Plagiasi.pdf}%
	\end{center} \par
	
	\renewcommand{\contentsname}{DAFTAR ISI}
    \renewcommand{\listfigurename}{DAFTAR GAMBAR}
    \renewcommand{\listtablename}{DAFTAR TABEL}
    \renewcommand{\bibname}{REFERENSI}

    \begingroup
    \let\UseTaggingSocket\@gobble
    \let\SuspendTagging\@gobble
    \let\ResumeTagging\@gobble
    \onehalfspacing
    \clearpage
    \tableofcontents
    \clearpage
    \listoffigures
    \clearpage
    \listoftables
    \endgroup
    
    % Setting Halaman Baru :  Catatan Revisi Dokumen
    \begin{revisi}
        \noindent
    	\begin{longtable}{|D{1.5cm} | D{2.5cm} | M{11cm}|}
    		\hline
    			\textbf{VERSI}	& 
    			\textbf{TANGGAL} &
    			\multicolumn{1}{|D{11cm}|}{\textbf{PERBAIKAN}} \\
    		\hline
    		    % Catatan Revisi Ke-0
    			\input{../Catatan_Revisi/Revisi_00.tex}	% Catatan Pembuatan Dokumen
                \\
                \hline
    			%
    			% Catatan Revisi Ke-1 dan seterusnya
    			\ifnum\@NoRev>0
    			    \input{../Catatan_Revisi/Revisi_01.tex}	% Rincian Perbaikan Versi ke-1
                    \\
                    \hline
    			\fi
    			\ifnum\@NoRev>1
    			    \input{../Catatan_Revisi/Revisi_02.tex}	% Rincian Perbaikan Versi ke-2
                    \\
                    \hline
    			\fi
    			\ifnum\@NoRev>2
    			    \input{../Catatan_Revisi/Revisi_03.tex}	% Rincian Perbaikan Versi ke-3
                    \\
                    \hline
    			\fi
    			\ifnum\@NoRev>3
    			    \input{../Catatan_Revisi/Revisi_04.tex}	% Rincian Perbaikan Versi ke-4
                    \\
                    \hline
    			\fi
    			\ifnum\@NoRev>4
    			    \input{../Catatan_Revisi/Revisi_05.tex}	% Rincian Perbaikan Versi ke-5
                    \\
                    \hline
    			\fi
    			\ifnum\@NoRev>5
    			    \input{../Catatan_Revisi/Revisi_06.tex}	% Rincian Perbaikan Versi ke-6
                    \\
                    \hline
    			\fi
    			\ifnum\@NoRev>6
    			    \input{../Catatan_Revisi/Revisi_07.tex}	% Rincian Perbaikan Versi ke-7
                    \\
                    \hline
    			\fi
    			\ifnum\@NoRev>7
    			    \input{../Catatan_Revisi/Revisi_08.tex}	% Rincian Perbaikan Versi ke-8
                    \\
                    \hline
    			\fi
    			\ifnum\@NoRev>8
    			    \input{../Catatan_Revisi/Revisi_09.tex}	% Rincian Perbaikan Versi ke-9
                    \\
                    \hline
    			\fi
    	\end{longtable}	
    \end{revisi}
    
    % Setting Halaman Baru : Intisari
    \begin{intisari}
        \setlength{\parindent}{20pt}
    	\input{Intisari.tex}
    \end{intisari}
    
    % Setting Halaman Baru : Ringkasan Eksekutif
    \begin{ringkasan}
        \setlength{\parindent}{20pt}
    	\input{Ringkasan_Eksekutif.tex}
    \end{ringkasan}
    
    % Memulai Style Page Numbering yang Baru
    \clearpage
    \contents
}

%% Setting Environment Baru : Catatan Revisi Dokumen
\newenvironment{revisi}{%
	\newpage
	\addcontentsline{toc}{chapter}{CATATAN REVISI DOKUMEN}
	\@beginparpenalty\@lowpenalty
	\begin{center}%
		\bfseries \large\textbf{CATATAN REVISI DOKUMEN}
		\@endparpenalty\@M
	\end{center}}%
{\par\vfil\null}

%% Setting Environment Baru : Intisari
\newenvironment{intisari}{%
	\newpage
	\addcontentsline{toc}{chapter}{INTISARI}
	\singlespacing
	\@beginparpenalty\@lowpenalty
	\begin{center}%
		\bfseries \large\textbf{INTISARI}
		\@endparpenalty\@M
	\end{center}}%
{\par\vfil\null}

%% Setting Enviroment Baru : Ringkasan Eksekutif
\newenvironment{ringkasan}{%
	\newpage
	\addcontentsline{toc}{chapter}{RINGKASAN EKSEKUTIF}
	\singlespacing
	\@beginparpenalty\@lowpenalty
	\begin{center}%
		\bfseries \large\textbf{RINGKASAN EKSEKUTIF}
		\@endparpenalty\@M
	\end{center}}%
{\par\vfil\null}

%% Mengganti Gaya Penomoran Bab dan Subbab 
\renewcommand{\thechapter}{BAB \arabic{chapter}}
\renewcommand{\thesection}{\arabic{chapter}.\arabic{section}}
\renewcommand{\thesubsection}{\arabic{chapter}.\arabic{section}.\arabic{subsection}}

%% Mengganti Setting Page Numbering
% Menghilangkan Nomor Halaman pada Halaman Cover
\newcommand\frontmatters{\pagestyle{empty}}
% Memulai Nomor Halaman pada Halaman Pengesahan
\newcommand\preface{\pagestyle{fancymod} \pagenumbering{roman} \doublespacing}
% Memulai Nomor Halaman pada Isi Laporan
\newcommand\contents{\pagestyle{fancymod} \pagenumbering{arabic} \onehalfspacing}

%% Mengganti Gaya Titling Bab dan Subbab
\titleformat{\chapter}[block]
{\bfseries\filcenter\large}{\thechapter}{0.5em}{\\ \MakeUppercase}
\titleformat{\section}[hang]
{\bfseries}{\thesection}{0.5em}{}
\titleformat{\subsection}[hang]
{\bfseries}{\thesubsection}{0.5em}{}